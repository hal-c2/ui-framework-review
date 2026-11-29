// Building the store from each folder's mbox: what the web build fetches, and what the tests check.
import 'dart:typed_data';

import 'mbox.dart';
import 'parse.dart';
import 'store.dart';

/// The store from [mboxes] (folder name → its `.mbox` bytes) and flags.json's map. Every [yieldEvery]
/// messages it waits a turn, so a page keeps painting while it parses.
Future<Store> fromMbox(
  Map<String, Uint8List> mboxes,
  Map<String, dynamic> flags, {
  int yieldEvery = 200,
}) async {
  final store = Store();
  var n = 0;
  for (final folder in folders) {
    final data = mboxes[folder];
    if (data == null) continue;
    final messages = splitMbox(data);
    for (var i = 0; i < messages.length; i++) {
      // The mbox keeps the folder's file order, so the i-th message is the file flags.json names.
      final file = '$folder/${(i + 1).toString().padLeft(5, '0')}.eml';
      final source = messages[i];
      store.add(folder, file, source, parse(unescapeMessage(source)), [...?(flags[file] as List?)?.cast<String>()]);
      if (++n % yieldEvery == 0) await Future<void>.delayed(Duration.zero);
    }
  }
  return store;
}

/// The bytes enough_mail reads for a message whose source is a view of an mbox.
Uint8List mboxMessage(Object source) => unescapeMessage(source as Uint8List);
