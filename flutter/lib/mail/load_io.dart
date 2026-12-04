// The native store: the `.eml` files under $MAIL_STORE (SPEC §1), read with dart:io's asynchronous
// files in a few isolates (`Isolate.run`). Every message's header section is read before the list shows,
// with the bodies of the Inbox's first rows. The other bodies follow in the list's order while it is up.
// An isolate reads a batch of bodies and splits them into words of a vocabulary of its own (a segment of
// the search index), so the UI isolate takes each batch in without touching a word.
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

/// Reads an isolate keeps in flight, so it parses one message while dart:io fetches the next.
const _inFlight = 8;

/// Messages per segment.
const _batch = 512;

/// The Inbox rows whose bodies are read before the list shows: more than one window of rows.
const _firstRows = 64;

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

/// A message's headers: the file read from its start until the first empty line.
Future<Head> _head(String path) async {
  final file = await File(path).open();
  try {
    for (var n = 8192; ; n *= 4) {
      final data = await file.read(n);
      final end = headerEnd(data);
      if (end < data.length || data.length < n) return parseHead(Uint8List.sublistView(data, 0, end));
      await file.setPosition(0);
    }
  } finally {
    await file.close();
  }
}

/// [read] of every path, in order, [_inFlight] at a time.
Future<List<T>> _each<T>(List<String> paths, Future<T> Function(String) read) async {
  final out = List<T?>.filled(paths.length, null);
  var next = 0;
  Future<void> reader() async {
    while (next < paths.length) {
      final i = next++;
      out[i] = await read(paths[i]);
    }
  }

  await Future.wait([for (var k = 0; k < _inFlight; k++) reader()]);
  return out.cast<T>();
}

/// [_each] in an isolate. Top-level, so the isolate's closure holds nothing but its arguments.
Future<List<T>> _eachInIsolate<T>(List<String> paths, Future<T> Function(String) read) =>
    Isolate.run(() => _each(paths, read));

/// [paths] split over [_workers] isolates, each reading its share with [read]; in order.
Future<List<T>> _inIsolates<T>(List<String> paths, Future<T> Function(String) read) async {
  if (paths.isEmpty) return [];
  final size = (paths.length / _workers).ceil();
  final parts = await Future.wait([
    for (var i = 0; i < paths.length; i += size) _eachInIsolate(paths.sublist(i, (i + size).clamp(0, paths.length)), read),
  ]);
  return [for (final p in parts) ...p];
}

Future<Body> _body(String path) async => parseBody(await File(path).readAsBytes());

/// The bodies of [paths], read in an isolate, with the ids of each one's words in a vocabulary of
/// their own.
Future<(List<Body>, Vocabulary, List<Int32List>)> _segment(List<String> paths) => Isolate.run(() async {
  final bodies = await _each(paths, _body);
  final segment = Vocabulary();
  return (bodies, segment, [for (final b in bodies) segment.ids(words(b.text))]);
});

/// [mails]' bodies into [store]'s index, a segment of at most [_batch] at a time, [_workers] at once.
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

/// Every message, the Inbox's conversations first (newest first), each conversation's messages in every
/// folder, then the rest: the order the bodies are read in, so the rows on screen have theirs first.
List<Mail> _listOrder(Store store) {
  final seen = <Mail>{};
  final out = <Mail>[];
  for (final row in store.conversations('Inbox')) {
    for (final m in row.thread) {
      if (seen.add(m)) out.add(m);
    }
  }
  for (final m in store.mails) {
    if (seen.add(m)) out.add(m);
  }
  return out;
}

/// The store: every message's headers, and the bodies of the Inbox's first [_firstRows] rows (the rows'
/// snippets and attachment marks). [indexDirectory] adds the other bodies.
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
  final first = <Mail>{
    for (final row in store.conversations('Inbox').take(_firstRows)) ...row.thread,
  }.toList();
  await _index(store, first, (first.length / _workers).ceil());
  return store;
}

/// The other bodies of [store] into its search index, in the list's order.
Future<void> indexDirectory(Store store, String dir) async {
  await _index(store, [
    for (final m in _listOrder(store))
      if (!store.inIndex(m)) m,
  ], _batch);
  // Drafts saved meanwhile are read here.
  await store.index();
}

/// A message's bytes, for the pane, which opens one message at a time: read on the UI isolate.
Uint8List emlMessage(Object source) => File(source as String).readAsBytesSync();
