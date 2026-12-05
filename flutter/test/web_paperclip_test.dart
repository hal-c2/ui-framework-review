// The web reads every body after the first frame in slices (`Store.index`). A row in view whose attachment is
// in an older message, one drawing the row does not read, gains its paperclip as soon as a slice finds that
// attachment, while the rest is still being read: the app redraws on the store's attachment events, not only
// once the index is complete.
import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:mail/app/list.dart';
import 'package:mail/app/model.dart';
import 'package:mail/mail/load.dart';
import 'package:mail/mail/store.dart';
import 'package:material_ui/material_ui.dart';

import 'store_files.dart';

void main() {
  // Rows enough that the index is far from done when it reaches the attachment, and few enough to all fit.
  const others = 8;
  late Store store;

  setUpAll(() async {
    await dates();
    final start = DateTime.utc(2025, 1, 6);
    // The conversation with the attachment comes first in the folder, so a slice reaches it early, and is
    // the newest, so it is the top row. Its attachment is in its older message; the row shows the newer.
    final messages = [
      eml(0, start.add(const Duration(days: 1)), attachment: true),
      eml(1, start.add(const Duration(days: 1, minutes: 1)), root: 0),
      for (var n = 2; n < 2 + others; n++) eml(n, start.add(Duration(minutes: n))),
    ];
    final mbox = StringBuffer();
    for (final m in messages) {
      mbox.write('From MAILER-DAEMON Mon Jan  6 00:00:00 2025\n${m.replaceAll('\r\n', '\n')}\n');
    }
    store = await fromMbox({'Inbox': Uint8List.fromList(utf8.encode(mbox.toString()))}, const {});
  });

  testWidgets('a row in view gains its paperclip while the web\'s indexing runs, before it completes', (tester) async {
    final model = AppModel();
    await tester.pumpWidget(list(model));
    // A slice is one body. Between slices the index waits on a zero-length timer, and a pump with no
    // duration moves the test's clock not at all: the index stays after its first slice until a pump that
    // does, so the frame in between shows what that one slice told the rows.
    final loading = model.load(open: () async => store, index: (s) => s.index(slice: Duration.zero));

    // The first frame draws the rows, the conversation with the attachment on top, and reads no body; the
    // index starts after it and its first slice reads that conversation's older message.
    await tester.pump();
    expect(model.rows.first.thread.first.head.subject, 'Plans 0');
    expect(find.byType(ConversationRow), findsNWidgets(others + 1));
    expect(find.byIcon(Icons.attach_file), findsNothing);
    expect(store.mails.where(store.inIndex), hasLength(1));

    // The next frame has the paperclip, with the rest of the bodies still unread.
    await tester.pump();
    expect(store.indexed, isFalse);
    expect(store.mails.where(store.inIndex), hasLength(1));
    expect(
      find.byIcon(Icons.attach_file),
      findsOneWidget,
      reason: 'the slice found the attachment, but the row was not drawn again: no redraw on the attachment event',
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
