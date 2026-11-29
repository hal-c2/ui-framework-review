// Building the store from each folder's mbox: what the web build fetches, and what the tests check.
import 'dart:typed_data';

import 'mbox.dart';
import 'parse.dart';
import 'store.dart';

/// The store from [mboxes] (folder name → its `.mbox` bytes) and flags.json's map, headers only: the
/// bodies are read when a row or the pane asks, and all of them by [Store.index]. It waits a turn every
/// 8 ms, so a page keeps painting while it reads.
Future<Store> fromMbox(Map<String, Uint8List> mboxes, Map<String, dynamic> flags) async {
  final store = Store(mboxMessage);
  final slice = Stopwatch()..start();
  for (final folder in folders) {
    final data = mboxes[folder];
    if (data == null) continue;
    final messages = splitMbox(data);
    for (var i = 0; i < messages.length; i++) {
      // The mbox keeps the folder's file order, so the i-th message is the file flags.json names.
      final file = '$folder/${(i + 1).toString().padLeft(5, '0')}.eml';
      final source = messages[i];
      // Only the header section is unescaped and read; no header line starts with `From `.
      final head = parseHead(unescapeMessage(Uint8List.sublistView(source, 0, headerEnd(source))));
      store.add(folder, file, source, head, [...?(flags[file] as List?)?.cast<String>()]);
      if (slice.elapsedMilliseconds >= 8) {
        await Future<void>.delayed(Duration.zero);
        slice.reset();
      }
    }
  }
  return store;
}

/// The bytes enough_mail reads for a message whose source is a view of an mbox.
Uint8List mboxMessage(Object source) => unescapeMessage(source as Uint8List);
