// The desktop: the .eml files under $MAIL_STORE, drafts in $MAIL_DRAFTS_DIR, saved files in $MAIL_SAVE_DIR.
import 'dart:io';
import 'dart:typed_data';

import 'package:url_launcher/url_launcher.dart';

import '../mail/load_io.dart';
import '../mail/store.dart';

const isWeb = false;

String _env(String name, String fallback) {
  final v = Platform.environment[name];
  return v == null || v.isEmpty ? fallback : v;
}

final _storeDir = _env('MAIL_STORE', 'corpus/small');

Future<Store> loadStore() => fromDirectory(_storeDir);

/// The bodies into the search index, read on the other cores.
Future<void> indexStore(Store store) => indexDirectory(store, _storeDir);

/// A message's bytes: its file, or a saved draft's bytes.
Uint8List messageBytes(Object source) => source is Uint8List ? source : File(source as String).readAsBytesSync();

/// Writes [eml] as the next free `NNNNN.eml` in the drafts directory and returns its store key.
Future<(String, Object)> saveDraft(String eml, int index) async {
  final dir = Directory(_env('MAIL_DRAFTS_DIR', '$_storeDir/Drafts'))..createSync(recursive: true);
  var n = index;
  late File file;
  do {
    file = File('${dir.path}/${(n++).toString().padLeft(5, '0')}.eml');
  } while (file.existsSync());
  await file.writeAsString(eml, flush: true);
  return ('Drafts/${file.uri.pathSegments.last}', file.path as Object);
}

/// Writes an attachment's decoded bytes into the save directory; returns where it went.
Future<String> saveAttachment(String name, Uint8List bytes) async {
  final dir = Directory(_env('MAIL_SAVE_DIR', Directory.current.path))..createSync(recursive: true);
  final safe = name.replaceAll(RegExp(r'[/\\]'), '_');
  final file = File('${dir.path}/$safe');
  await file.writeAsBytes(bytes, flush: true);
  return file.path;
}

/// Remote images load from the URL in the mail (serve-remote.py off-screen): the HTML view fetches them.
Future<String?> remoteImage(String url) async => url;

/// Open hands the decoded bytes to the system's handler for the file type, from a temporary copy.
Future<void> openAttachment(String name, String type, Uint8List bytes) async {
  final dir = await Directory.systemTemp.createTemp('mail-open-');
  final file = File('${dir.path}/${name.replaceAll(RegExp(r'[/\\]'), '_')}');
  await file.writeAsBytes(bytes, flush: true);
  await launchUrl(file.uri);
}

/// The desktop finds the Noto families through fontconfig.
Future<void> loadFonts() async {}
