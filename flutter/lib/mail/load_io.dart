// The native store: the `.eml` files under $MAIL_STORE (SPEC §1), read in a few isolates (`Isolate.run`)
// that the UI isolate awaits. Every message's header section is read before the list shows, with the
// bodies the Inbox's first rows show, one batch at most. The other bodies follow while it is up, their
// batches handed out in the list's order. An isolate reads a batch of bodies and splits them into words of a vocabulary of its own (a
// segment of the search index), so the UI isolate takes each batch in without touching a word. A row whose
// body is not read yet (below the first rows, or another folder's) asks for it: the rows a frame builds
// get one isolate of their own, and no body is read twice.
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

/// A message's body; null when its file cannot be read (gone since its headers were read, say), so the
/// other messages of its batch still come in. In an isolate.
Body? _body(String path) {
  final Uint8List data;
  try {
    data = File(path).readAsBytesSync();
  } on FileSystemException {
    return null;
  }
  return parseBody(data);
}

/// The bodies of [paths], read in an isolate, with the ids of each one's words in a vocabulary of
/// their own; a body whose file could not be read is null, with no words.
Future<(List<Body?>, Vocabulary, List<Int32List>)> _segment(List<String> paths) => Isolate.run(() {
  final bodies = [for (final p in paths) _body(p)];
  final segment = Vocabulary();
  return (bodies, segment, [for (final b in bodies) segment.ids(words(b?.text ?? ''))]);
});

/// What the index holds for a message whose file could not be read: no text and no attachment, as a
/// message with no text part reads.
final _unreadable = Body(text: '', attachments: 0, html: false);

/// Who reads [store]'s bodies, and which are being read now: the batches the index hands out and the
/// bodies rows ask for ([Store.request]) never take the same message twice.
final class _Reader {
  late final Store store;

  /// The messages an isolate is reading now.
  final _reading = <Mail>{};

  /// Bodies rows asked for that no isolate has in hand yet; read in one isolate of their own, a batch at a
  /// time, so a row below the first ones shows its snippet without waiting for the index to get there.
  final _asked = <Mail>[];
  Future<void>? _answering;

  /// A row asks for [mail]'s body. The rows a frame builds ask together: their bodies go in one batch once
  /// the frame is done.
  void ask(Mail mail) {
    if (store.inIndex(mail) || _reading.contains(mail)) return;
    _asked.add(mail);
    _answering ??= Future(_answer);
  }

  Future<void> _answer() async {
    try {
      while (_asked.isNotEmpty) {
        final take = _asked.length.clamp(0, _batch);
        final part = _take(_asked.sublist(0, take));
        _asked.removeRange(0, take);
        if (part.isNotEmpty) await _read(part, settle: false);
      }
    } finally {
      // Cleared whatever happened, so the next row's ask starts a batch and the index does not wait on
      // this one again.
      _answering = null;
    }
  }

  /// Those of [mails] no isolate has read or is reading, now marked as being read.
  List<Mail> _take(Iterable<Mail> mails) => [
    for (final m in mails)
      if (!store.inIndex(m) && _reading.add(m)) m,
  ];

  /// [part]'s bodies, read in an isolate, into the store's index. A message whose file could not be read
  /// goes in with no text when the index reads it ([settle]), so search still becomes ready and the store
  /// does not read it again on the UI isolate; a row's ask lets it go instead ([Store.release]), so the row
  /// asks again the next time it is drawn and the index's batch still has it to read.
  Future<void> _read(List<Mail> part, {required bool settle}) async {
    try {
      final (bodies, segment, ids) = await _segment([for (final m in part) m.source as String]);
      final take = [
        for (var i = 0; i < part.length; i++)
          if (settle || bodies[i] != null) i,
      ];
      if (take.length < part.length) {
        store.release([
          for (var i = 0; i < part.length; i++)
            if (bodies[i] == null) part[i],
        ]);
      }
      if (take.isNotEmpty) {
        store.put(
          [for (final i in take) part[i]],
          [for (final i in take) bodies[i] ?? _unreadable],
          segment,
          [for (final i in take) ids[i]],
        );
      }
    } catch (_) {
      // The isolate itself failed: nothing of [part] came in, and its rows may ask again.
      if (!settle) store.release(part);
      rethrow;
    } finally {
      _reading.removeAll(part);
    }
  }

  /// [mails]' bodies into the index, a segment of at most [batch] at a time, [_workers] at once, leaving
  /// out those already read or being read. The batches are handed out in [mails]' order, and each goes into
  /// the store as soon as its isolate is done: a later batch can show its paperclips before a slower
  /// earlier one. Nothing on screen depends on that order (SPEC §2 says which rows carry the mark, not
  /// when), and holding a finished batch back for the one before it would only show it later.
  Future<void> index(List<Mail> mails, int batch) async {
    var next = 0;
    Future<void> worker() async {
      while (next < mails.length) {
        final part = <Mail>[];
        while (next < mails.length && part.length < batch) {
          part.addAll(_take([mails[next++]]));
        }
        if (part.isNotEmpty) await _read(part, settle: true);
      }
    }

    await Future.wait([for (var k = 0; k < _workers; k++) worker()]);
    // A body a row asked for may still be on its way; the store's own pass after this one must not read it
    // again on the UI isolate.
    for (var answering = _answering; answering != null; answering = _answering) {
      await answering;
    }
    // A row's batch lets go of a message whose file it could not read, and the batches above skipped it
    // while that batch had it: it goes in here, with no text if its file still cannot be read.
    final rest = _take(mails);
    if (rest.isNotEmpty) await _read(rest, settle: true);
  }
}

final _readers = Expando<_Reader>();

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
  final reader = _Reader();
  final store = reader.store = Store(emlMessage, request: reader.ask);
  _readers[store] = reader;
  for (var k = 0; k < files.length; k++) {
    final (folder, name) = files[k];
    final file = '$folder/$name';
    store.add(folder, file, '$dir/$file', heads[k], [...?(flags[file] as List?)?.cast<String>()]);
  }
  final first = firstBodies(store);
  await reader.index(first, (first.length / _workers).ceil());
  return store;
}

/// The other bodies of [store] into its search index, their batches handed out in the list's order.
Future<void> indexDirectory(Store store, String dir) async {
  await _readers[store]!.index([
    for (final m in listOrder(store))
      if (!store.inIndex(m)) m,
  ], _batch);
  // Drafts saved meanwhile are read here.
  await store.index();
}

/// A message's bytes, for the pane, which opens one message at a time: read on the UI isolate. A row's
/// snippet never reads here; it asks the store's [_Reader].
Uint8List emlMessage(Object source) => File(source as String).readAsBytesSync();
