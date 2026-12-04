// The bodies read after the first frame: rows below the first ones get each conversation's newest message
// first (the row's snippet), then the rest newest first, and a row's paperclip shows once that reading finds
// its attachment, with no body read on the UI isolate to draw it.
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:mail/mail/load_io.dart';
import 'package:mail/mail/store.dart';

import 'store_files.dart';

void main() {
  // More rows than start-up reads the bodies of (64), three messages each.
  const conversations = 80, each = 3;
  // Row 70 (conversation 9, the rows being newest first) has an attachment in its oldest message.
  const withAttachment = 9;
  late Directory dir;
  late Store store;

  setUpAll(() async {
    dir = Directory.systemTemp.createTempSync('mail-background-bodies-');
    Directory('${dir.path}/Inbox').createSync();
    final start = DateTime.utc(2025, 1, 6);
    for (var c = 0; c < conversations; c++) {
      for (var j = 0; j < each; j++) {
        // File names follow the dates, so each conversation's own list is oldest first.
        final n = c * each + j;
        File('${dir.path}/Inbox/${n.toString().padLeft(5, '0')}.eml').writeAsStringSync(
          eml(
            n,
            start.add(Duration(minutes: n)),
            root: j == 0 ? null : c * each,
            attachment: c == withAttachment && j == 0,
          ),
        );
      }
    }
    store = await fromDirectory(dir.path);
  });

  tearDownAll(() => dir.deleteSync(recursive: true));

  test('the rows below the first 64 have their bodies read after the first frame', () {
    final rows = store.conversations('Inbox');
    expect(rows, hasLength(conversations));
    for (final row in rows.skip(64)) {
      expect(row.thread.where(store.inIndex), isEmpty);
    }
  });

  test('after the first frame each row\'s newest message is read first, then the rest newest first', () {
    final queue = [
      for (final m in listOrder(store))
        if (!store.inIndex(m)) m.mid,
    ];
    expect(queue, [
      for (final row in store.conversations('Inbox').skip(64))
        for (final m in [row.newest, ...store.thread(row.id).reversed.skip(1)]) m.mid,
    ]);
  });

  test('a row\'s paperclip shows once the bodies read after the first frame find its attachment', () async {
    final row = store.conversations('Inbox')[conversations - 1 - withAttachment];
    expect(store.thread(row.id).first.head.subject, 'Plans ${withAttachment * each}');
    final reads = Reads(dir.path);
    final before = IOOverrides.runWithIOOverrides(() => row.attachment, reads);
    expect(reads.count, 0);
    expect(before, isFalse);

    var found = 0;
    final events = store.attachmentsFound.listen((_) => found++);
    await indexDirectory(store, dir.path);
    await events.cancel();
    expect(found, greaterThan(0));
    expect(row.attachment, isTrue);
    expect(
      [
        for (final r in store.conversations('Inbox'))
          if (r.attachment) r.id,
      ],
      [row.id],
    );
  });
}
