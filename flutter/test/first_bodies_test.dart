// Start-up reads a bounded number of bodies, whatever the first rows hold: one Inbox conversation longer
// than a batch (some of its messages in Archive) still shows its row after at most one batch of bodies,
// drawing that row reads no other, and every body is in the index once the rest has been read after the
// first frame, newest first.
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:mail/app/list.dart';
import 'package:mail/app/model.dart';
import 'package:mail/mail/load_io.dart';
import 'package:mail/mail/store.dart';

import 'store_files.dart';

void main() {
  const messages = 1300;
  late Directory dir;
  late Store store;
  late Set<Mail> atStart;

  setUpAll(() async {
    dir = Directory.systemTemp.createTempSync('mail-first-bodies-');
    for (final f in ['Inbox', 'Archive']) {
      Directory('${dir.path}/$f').createSync();
    }
    final start = DateTime.utc(2025, 1, 6);
    for (var n = 0; n < messages; n++) {
      // Every tenth message of the conversation was archived: it is still part of the Inbox's row.
      final folder = n % 10 == 5 ? 'Archive' : 'Inbox';
      File('${dir.path}/$folder/${n.toString().padLeft(5, '0')}.eml')
          .writeAsStringSync(eml(n, start.add(Duration(minutes: n)), root: n == 0 ? null : 0));
    }
    await dates();
    store = await fromDirectory(dir.path);
    atStart = {...store.mails.where(store.inIndex)};
  });

  tearDownAll(() => dir.deleteSync(recursive: true));

  test('the store is one Inbox conversation longer than a batch', () {
    expect(store.mails, hasLength(messages));
    expect(store.conversations('Inbox'), hasLength(1));
    expect(store.conversations('Inbox').single.count, messages);
  });

  test('start-up reads at most one batch of bodies, the row\'s newest first', () {
    expect(atStart.length, lessThanOrEqualTo(512));
    final row = store.conversations('Inbox').single;
    expect(atStart, contains(row.newest));
    // Newest first: the messages read are the conversation's latest.
    final newest = store.thread(row.id).reversed.take(atStart.length).toSet();
    expect(atStart, newest);
  });

  testWidgets('drawing the first rows reads no body: the paperclip counts the bodies read so far', (tester) async {
    final model = AppModel()
      ..store = store
      ..rows = store.conversations('Inbox');
    final reads = Reads(dir.path);
    await IOOverrides.runWithIOOverrides(() => tester.pumpWidget(list(model)), reads);
    expect(find.byType(ConversationRow), findsOneWidget);
    expect(reads.count, 0);
    // None of the bodies read at start has an attachment, and the rest are not read yet.
    expect(store.conversations('Inbox').single.attachment, isFalse);
    // The row still builds its semantics label (the paperclip is in it); the semantics tree itself is off,
    // since debug builds assert on the list's roles across the scroll view's own node.
  }, semanticsEnabled: false);

  test('after the first frame the rest of the conversation is read newest first', () {
    final row = store.conversations('Inbox').single;
    final queue = [
      for (final m in listOrder(store))
        if (!store.inIndex(m)) m.mid,
    ];
    // The Archive's messages were found after every Inbox file, so the conversation's own list is not by date.
    expect(row.thread, isNot(store.thread(row.id)));
    expect(queue, [
      for (final m in store.thread(row.id).reversed)
        if (!atStart.contains(m)) m.mid,
    ]);
  });

  test('after the first frame every body is in the index, and search finds the last one read', () async {
    // The oldest message is read last; its word is in its body only (subjects and senders say nothing).
    final oldest = store.thread(store.conversations('Inbox').single.id).first;
    expect(atStart, isNot(contains(oldest)));
    expect(store.search('Inbox', word(0)), isEmpty);
    await indexDirectory(store, dir.path);
    expect(store.indexed, isTrue);
    expect(store.mails.where((m) => !store.inIndex(m)), isEmpty);
    expect(store.search('Inbox', word(0)), hasLength(1));
    expect(store.search('Inbox', word(messages - 1)), hasLength(1));
  });
}
