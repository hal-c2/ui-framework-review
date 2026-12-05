// The web reads every body after the first frame in slices (`Store.index`). A row in view gains its paperclip
// as soon as a slice reaches the message with the attachment, while the rest is still being read: the app
// redraws on the store's attachment events, not only once the index is complete. Two cases: the attachment
// in an older message, a body drawing the row does not read, and in the newest one, whose body the row's
// snippet has read already by the time the slice reaches it.
import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:mail/app/list.dart';
import 'package:mail/app/model.dart';
import 'package:mail/mail/load.dart';
import 'package:mail/mail/store.dart';
import 'package:material_ui/material_ui.dart';

import 'store_files.dart';

// Rows enough that the index is far from done when it reaches the attachment, and few enough to all fit.
const _others = 8;

/// A folder whose newest conversation, the top row, has two messages and comes first in the folder, so a
/// slice reaches it early; the attachment is in its [newest] message or its older one. The message with
/// the attachment is the first in the folder, so the first slice reads it.
Future<Store> _store({required bool newest}) async {
  final start = DateTime.utc(2025, 1, 6);
  final older = eml(0, start.add(const Duration(days: 1)), attachment: !newest);
  final newer = eml(1, start.add(const Duration(days: 1, minutes: 1)), root: 0, attachment: newest);
  final messages = [
    ...newest ? [newer, older] : [older, newer],
    for (var n = 2; n < 2 + _others; n++) eml(n, start.add(Duration(minutes: n))),
  ];
  final mbox = StringBuffer();
  for (final m in messages) {
    mbox.write('From MAILER-DAEMON Mon Jan  6 00:00:00 2025\n${m.replaceAll('\r\n', '\n')}\n');
  }
  return fromMbox({'Inbox': Uint8List.fromList(utf8.encode(mbox.toString()))}, const {});
}

void main() {
  final stores = <bool, Store>{};
  setUpAll(() async {
    await dates();
    for (final newest in [false, true]) {
      stores[newest] = await _store(newest: newest);
    }
  });

  for (final newest in [false, true]) {
    final which = newest ? 'its newest message, whose body the row has read' : 'an older message the row does not read';
    testWidgets('a row in view gains its paperclip while the web\'s indexing runs, before it completes: '
        'the attachment in $which', (tester) async {
      final store = stores[newest]!;
      final model = AppModel();
      await tester.pumpWidget(list(model));
      // A slice is one body. Between slices the index waits on a zero-length timer, and a pump with no
      // duration moves the test's clock not at all: the index stays after its first slice until a pump that
      // does, so the frame in between shows what that one slice told the rows.
      final loading = model.load(
        open: () async => store,
        index: (s) => s.index(slice: Duration.zero),
      );

      // The first frame draws the rows, the conversation with the attachment on top; the index starts after
      // it and its first slice reads the message with the attachment.
      await tester.pump();
      expect(store.thread(model.rows.first.id).first.head.subject, 'Plans 0');
      expect(find.byType(ConversationRow), findsNWidgets(_others + 1));
      expect(store.mails.where(store.inIndex), hasLength(1));
      if (!newest) expect(find.byIcon(Icons.attach_file), findsNothing);

      // The next frame has the paperclip, with the rest of the bodies still unread.
      await tester.pump();
      expect(store.indexed, isFalse);
      expect(store.mails.where(store.inIndex), hasLength(1));
      expect(
        find.byIcon(Icons.attach_file),
        findsOneWidget,
        reason: newest
            ? 'the slice reached a body the row had read already and told the rows nothing'
            : 'the slice found the attachment, but the row was not drawn again: no redraw on the attachment event',
      );

      // The rest of the indexing ends, and the paperclip stays.
      for (var pumps = 0; !store.indexed && pumps <= store.mails.length; pumps++) {
        await tester.pump(Duration.zero);
      }
      expect(store.indexed, isTrue);
      await loading;
      await tester.pump();
      expect(find.byIcon(Icons.attach_file), findsOneWidget);
      model.dispose();
      // As in first_bodies_test: debug builds assert on the list's roles across the scroll view's own node.
    }, semanticsEnabled: false);
  }
}
