// The native store: the `.eml` files under $MAIL_STORE (SPEC §1), read on every core at once: the headers
// before the list shows, then the bodies for the search index while it is up.
import 'dart:convert';
import 'dart:io';
import 'dart:isolate';
import 'dart:typed_data';

import 'parse.dart';
import 'store.dart';

List<(String, String)> _files(String dir) {
  final files = <(String, String)>[];
  for (final folder in folders) {
    final d = Directory('$dir/$folder');
    if (!d.existsSync()) continue;
    final names = [
      for (final e in d.listSync())
        if (e is File && e.path.endsWith('.eml')) e.uri.pathSegments.last,
    ]..sort();
    files.addAll([for (final n in names) (folder, n)]);
  }
  return files;
}

/// [read] of every file, in file order, split over up to 16 isolates.
Future<List<T>> _onEveryCore<T>(String dir, List<(String, String)> files, T Function(Uint8List) read) async {
  final workers = Platform.numberOfProcessors.clamp(1, 16);
  final size = (files.length / workers).ceil().clamp(1, files.length + 1);
  final chunks = [for (var i = 0; i < files.length; i += size) files.sublist(i, (i + size).clamp(0, files.length))];
  final parsed = await Future.wait([
    for (final chunk in chunks)
      Isolate.run(() => [for (final (f, n) in chunk) read(File('$dir/$f/$n').readAsBytesSync())]),
  ]);
  return [for (final c in parsed) ...c];
}

/// The store, headers only; [indexDirectory] adds the bodies.
Future<Store> fromDirectory(String dir) async {
  final flagsFile = File('$dir/flags.json');
  final flags = flagsFile.existsSync() ? jsonDecode(flagsFile.readAsStringSync()) as Map<String, dynamic> : {};
  final files = _files(dir);
  final heads = await _onEveryCore(dir, files, parseHead);
  final store = Store(emlMessage);
  for (var k = 0; k < files.length; k++) {
    final (folder, name) = files[k];
    final file = '$folder/$name';
    store.add(folder, file, '$dir/$file', heads[k], [...?(flags[file] as List?)?.cast<String>()]);
  }
  return store;
}

/// Every body of [store] (as [fromDirectory] read it from [dir]) into its search index: read in
/// isolates, indexed here a slice at a time.
Future<void> indexDirectory(Store store, String dir) async {
  final files = _files(dir);
  final bodies = await _onEveryCore(dir, files, parseBody);
  await store.index(
    parsed: (i) => i < bodies.length && store.mails[i].file == '${files[i].$1}/${files[i].$2}' ? bodies[i] : null,
  );
}

Uint8List emlMessage(Object source) => File(source as String).readAsBytesSync();
