// The web builds: each folder's mbox and flags.json fetched from store/ beside the page; drafts in
// memory; Save is a download; remote images through store/remote/ as an image proxy would (SPEC §1).
import 'dart:convert';
import 'dart:js_interop';
import 'dart:typed_data';

import 'package:flutter/services.dart' show FontLoader;
import 'package:web/web.dart' as web;

import '../mail/load.dart';
import '../mail/store.dart';

const isWeb = true;

Future<Uint8List?> _fetch(String url) async {
  final response = await web.window.fetch(url.toJS).toDart;
  if (!response.ok) return null;
  final buffer = await response.arrayBuffer().toDart;
  return buffer.toDart.asUint8List();
}

Future<Store> loadStore() async {
  final results = await Future.wait([for (final f in folders) _fetch('store/$f.mbox'), _fetch('store/flags.json')]);
  final mboxes = {for (var i = 0; i < folders.length; i++) folders[i]: ?results[i]};
  final flags = results.last == null
      ? <String, dynamic>{}
      : jsonDecode(utf8.decode(results.last!)) as Map<String, dynamic>;
  return fromMbox(mboxes, flags);
}

/// The bodies into the search index, between frames (no isolates on the web).
Future<void> indexStore(Store store) => store.index();

/// A saved draft keeps its bytes; an mbox message is a view of its folder, still escaped.
class _Draft {
  _Draft(this.bytes);
  final Uint8List bytes;
}

Uint8List messageBytes(Object source) => source is _Draft ? source.bytes : mboxMessage(source);

/// Drafts stay in memory on the web (SPEC §1).
Future<(String, Object)> saveDraft(String eml, int index) async =>
    ('Drafts/${index.toString().padLeft(5, '0')}.eml', _Draft(Uint8List.fromList(utf8.encode(eml))) as Object);

/// Save on the web is a download of the decoded bytes.
Future<String> saveAttachment(String name, Uint8List bytes) async {
  final blob = web.Blob([bytes.toJS].toJS);
  final url = web.URL.createObjectURL(blob);
  final a = web.HTMLAnchorElement()
    ..href = url
    ..download = name;
  web.document.body!.append(a);
  a.click();
  a.remove();
  web.URL.revokeObjectURL(url);
  return name;
}

final _remote = RegExp(r'^https?://localhost:8737/remote/(.+)$');

/// A remote image as a data: URI. The sandboxed frame has an opaque origin and the page is cross-origin
/// isolated for skwasm, so the page fetches the bytes and hands them in (SPEC §1's image proxy).
Future<String?> remoteImage(String url) async {
  final m = _remote.firstMatch(url);
  final path = m != null ? 'store/remote/${m[1]}' : url;
  try {
    final response = await web.window.fetch(path.toJS).toDart;
    if (!response.ok) return null;
    final type = response.headers.get('content-type') ?? 'image/png';
    final bytes = (await response.arrayBuffer().toDart).toDart.asUint8List();
    return 'data:$type;base64,${base64Encode(bytes)}';
  } catch (_) {
    return null;
  }
}

/// Open shows the bytes in a new tab, as the browser shows that type.
Future<void> openAttachment(String name, String type, Uint8List bytes) async {
  final blob = web.Blob([bytes.toJS].toJS, web.BlobPropertyBag(type: type));
  web.window.open(web.URL.createObjectURL(blob), '_blank');
}

/// The families the text styles name, as subsets of the Noto files cut to the corpus and the UI's
/// strings (tool/fonts.mjs, NOTES.md). Loaded at start-up, so the canvas never asks the CDN for a glyph.
const _fonts = {
  'Noto Sans': ['fonts/NotoSans-Regular.ttf', 'fonts/NotoSans-Bold.ttf'],
  'Noto Sans CJK JP': ['fonts/NotoSansCJKJP-Regular.otf', 'fonts/NotoSansCJKJP-Bold.otf'],
  'Noto Sans Arabic': ['fonts/NotoSansArabic-Regular.ttf', 'fonts/NotoSansArabic-Bold.ttf'],
  'Noto Color Emoji': ['fonts/NotoColorEmoji.ttf'],
};

Future<void> loadFonts() async {
  await Future.wait([
    for (final MapEntry(key: family, value: files) in _fonts.entries)
      () async {
        final loader = FontLoader(family);
        for (final f in files) {
          loader.addFont(_fetch(f).then((b) => ByteData.sublistView(b ?? Uint8List(0))));
        }
        await loader.load();
      }(),
  ]);
}
