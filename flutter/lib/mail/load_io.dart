// The native store: the `.eml` files under $MAIL_STORE (SPEC §1), parsed on every core at once.
import 'dart:convert';
import 'dart:io';
import 'dart:isolate';
import 'dart:typed_data';

import 'parse.dart';
import 'store.dart';

Future<Store> fromDirectory(String dir) async {
  final flagsFile = File('$dir/flags.json');
  final flags = flagsFile.existsSync() ? jsonDecode(flagsFile.readAsStringSync()) as Map<String, dynamic> : {};
  final files = <(String, String)>[];
  for (final folder in folders) {
    final d = Directory('$dir/$folder');
    if (!d.existsSync()) continue;
    final names = [
      for (final e in d.listSync()) if (e is File && e.path.endsWith('.eml')) e.uri.pathSegments.last,
    ]..sort();
    files.addAll([for (final n in names) (folder, n)]);
  }
  final workers = Platform.numberOfProcessors.clamp(1, 16);
  final size = (files.length / workers).ceil().clamp(1, files.length + 1);
  final chunks = [for (var i = 0; i < files.length; i += size) files.sublist(i, (i + size).clamp(0, files.length))];
  final parsed = await Future.wait([
    for (final chunk in chunks)
      Isolate.run(() => [for (final (f, n) in chunk) parse(File('$dir/$f/$n').readAsBytesSync())]),
  ]);
  final store = Store();
  var k = 0;
  for (final chunk in parsed) {
    for (final p in chunk) {
      final (folder, name) = files[k++];
      final file = '$folder/$name';
      store.add(folder, file, '$dir/$file', p, [...?(flags[file] as List?)?.cast<String>()]);
    }
  }
  return store;
}

Uint8List emlMessage(Object source) => File(source as String).readAsBytesSync();
