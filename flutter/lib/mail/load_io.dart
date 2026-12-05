// The native store: the `.eml` files under $MAIL_STORE (SPEC §1), read in a few isolates (`Isolate.run`)
// that the UI isolate awaits. Every message's header section is read before the list shows, with the
// bodies the Inbox's first rows show, one batch at most. The other bodies follow while it is up, their
// batches handed out in the list's order. An isolate reads a batch of bodies and splits them into words of a vocabulary of its own (a
// segment of the search index), so the UI isolate takes each batch in without touching a word.
//
// Inside an isolate the files are read with dart:io's synchronous calls: the isolate has nothing else to
// do meanwhile, and each asynchronous call is a round trip to dart:io's threads and back, which on a busy
// machine kept the isolates reading long after the window was up (flutter/NOTES.md, Session).
import 'dart:convert';
import 'dart:io';
import 'dart:isolate';
import 'dart:typed_data';

import 'parse.dart';
import 'store.dart';
import 'text.dart';

/// How many isolates read at once. They share the app's heap, and each holds a batch of messages while
/// it parses them, so a few are enough: the reads are small and come in the order the list shows them.
final _workers = (Platform.numberOfProcessors ~/ 2).clamp(1, 4);

/// Messages per segment.
const _batch = 512;

/// The Inbox rows whose bodies are read before the list shows: more than one window of rows.
const _firstRows = 64;

/// The most bodies read before the list shows, whatever the first rows' conversations hold: one batch.
const _firstBodies = _batch;

Future<List<(String, String)>> _files(String dir) async {
  final files = <(String, String)>[];
  for (final folder in folders) {
    final d = Directory('$dir/$folder');
    if (!await d.exists()) continue;
    final names = [
      await for (final e in d.list())
        if (e is File && e.path.endsWith('.eml')) e.uri.pathSegments.last,
    ]..sort();
    files.addAll([for (final n in names) (folder, n)]);
  }
  return files;
}

/// A message's headers: the file read from its start until the first empty line. In an isolate.
Head _head(String path) {
  final file = File(path).openSync();
  try {
    for (var n = 8192; ; n *= 4) {
      final data = file.readSync(n);
      final end = headerEnd(data);
      if (end < data.length || data.length < n) return parseHead(Uint8List.sublistView(data, 0, end));
      file.setPositionSync(0);
    }
  } finally {
    file.closeSync();
  }
}

/// [read] of every path, in order, in an isolate. Top-level, so the isolate's closure holds nothing but
/// its arguments.
Future<List<T>> _readInIsolate<T>(List<String> paths, T Function(String) read) =>
    Isolate.run(() => [for (final p in paths) read(p)]);

/// [paths] split over [_workers] isolates, each reading its share with [read]; in order.
Future<List<T>> _inIsolates<T>(List<String> paths, T Function(String) read) async {
  if (paths.isEmpty) return [];
  final size = (paths.length / _workers).ceil();
  final parts = await Future.wait([
    for (var i = 0; i < paths.length; i += size) _readInIsolate(paths.sublist(i, (i + size).clamp(0, paths.length)), read),
  ]);
  return [for (final p in parts) ...p];
}

/// A message's body. In an isolate.
Body _body(String path) => parseBody(File(path).readAsBytesSync());

/// The bodies of [paths], read in an isolate, with the ids of each one's words in a vocabulary of
/// their own.
Future<(List<Body>, Vocabulary, List<Int32List>)> _segment(List<String> paths) => Isolate.run(() {
  final bodies = [for (final p in paths) _body(p)];
  final segment = Vocabulary();
  return (bodies, segment, [for (final b in bodies) segment.ids(words(b.text))]);
});

/// [mails]' bodies into [store]'s index, a segment of at most [_batch] at a time, [_workers] at once.
/// The batches are handed out in [mails]' order, and each goes into the store as soon as its isolate is
/// done: a later batch can show its paperclips before a slower earlier one. Nothing on screen depends on
/// that order (SPEC §2 says which rows carry the mark, not when), and holding a finished batch back for
/// the one before it would only show it later.
Future<void> _index(Store store, List<Mail> mails, int batch) async {
  var next = 0;
  Future<void> worker() async {
    while (next < mails.length) {
      final start = next;
      next = (next + batch).clamp(0, mails.length);
      final part = mails.sublist(start, next);
      final (bodies, segment, ids) = await _segment([for (final m in part) m.source as String]);
      store.put(part, bodies, segment, ids);
    }
  }

  await Future.wait([for (var k = 0; k < _workers; k++) worker()]);
}

/// Every message, the Inbox's conversations first (newest first), then the rest: the order the bodies
/// are read in after the first frame, so the rows on screen have theirs first. Each row's newest message
/// (its snippet) leads its conversation, and the rest of the conversation, in every folder, follows newest
/// first (its paperclip); a conversation's own list is in the order its files were found, not by date.
List<Mail> listOrder(Store store) {
  final seen = <Mail>{};
  final out = <Mail>[];
  for (final row in store.conversations('Inbox')) {
    if (seen.add(row.newest)) out.add(row.newest);
    for (final m in store.thread(row.id).reversed) {
      if (seen.add(m)) out.add(m);
    }
  }
  for (final m in store.mails) {
    if (seen.add(m)) out.add(m);
  }
  return out;
}

/// The bodies the Inbox's first [rows] rows show, at most [limit] of them: each row's newest message (its
/// snippet) first, then the rest of each row's conversation (its attachment mark), newest first, row by
/// row. A conversation spans folders, and one can hold thousands of messages; whatever does not fit is
/// read after the first frame, with the other bodies.
List<Mail> firstBodies(Store store, {int rows = _firstRows, int limit = _firstBodies}) {
  final first = store.conversations('Inbox').take(rows).toList();
  final out = <Mail>{};
  for (final row in first) {
    if (out.length == limit) return out.toList();
    out.add(row.newest);
  }
  for (final row in first) {
    for (final m in store.thread(row.id).reversed) {
      if (out.length == limit) return out.toList();
      out.add(m);
    }
  }
  return out.toList();
}

/// The store: every message's headers, and the bodies of the Inbox's first [_firstRows] rows (the rows'
/// snippets and attachment marks), at most [_firstBodies] of them. [indexDirectory] adds the other bodies.
Future<Store> fromDirectory(String dir) async {
  final flagsFile = File('$dir/flags.json');
  final flags = await flagsFile.exists()
      ? jsonDecode(await flagsFile.readAsString()) as Map<String, dynamic>
      : <String, dynamic>{};
  final files = await _files(dir);
  final heads = await _inIsolates([for (final (f, n) in files) '$dir/$f/$n'], _head);
  final store = Store(emlMessage);
  for (var k = 0; k < files.length; k++) {
    final (folder, name) = files[k];
    final file = '$folder/$name';
    store.add(folder, file, '$dir/$file', heads[k], [...?(flags[file] as List?)?.cast<String>()]);
  }
  final first = firstBodies(store);
  await _index(store, first, (first.length / _workers).ceil());
  return store;
}

/// The other bodies of [store] into its search index, their batches handed out in the list's order.
Future<void> indexDirectory(Store store, String dir) async {
  await _index(store, [
    for (final m in listOrder(store))
      if (!store.inIndex(m)) m,
  ], _batch);
  // Drafts saved meanwhile are read here.
  await store.index();
}

/// A message's bytes, for the pane, which opens one message at a time: read on the UI isolate.
Uint8List emlMessage(Object source) => File(source as String).readAsBytesSync();
