// Natively a row whose body start-up did not read (below the Inbox's first 64 rows, or in Sent) shows an
// empty snippet line and asks for its body: an isolate reads the rows a frame built, the store takes them
// into the index and the rows are drawn again with their snippets. The UI isolate opens no message file for
// them, and the reading after the first frame does not read those bodies again.
import 'dart:async';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:mail/app/list.dart';
import 'package:mail/app/model.dart';
import 'package:mail/mail/load_io.dart';
import 'package:material_ui/material_ui.dart';

import 'store_files.dart';

// More Inbox rows than start-up reads the bodies of (64), and a few in Sent, each its own conversation.
const _inbox = 80, _sent = 3;

String _snippet(int n) => 'Message ${word(n)} of the thread.';

Directory _make() {
  final dir = Directory.systemTemp.createTempSync('mail-row-snippets-');
  final start = DateTime.utc(2025, 1, 6);
  for (final (folder, from, count) in [('Inbox', 0, _inbox), ('Sent', _inbox, _sent)]) {
    Directory('${dir.path}/$folder').createSync();
    for (var n = from; n < from + count; n++) {
      File('${dir.path}/$folder/${n.toString().padLeft(5, '0')}.eml')
          .writeAsStringSync(eml(n, start.add(Duration(minutes: n))));
    }
  }
  return dir;
}

/// The rows in view, as built.
List<ConversationRow> _built(WidgetTester tester) =>
    tester.widgetList<ConversationRow>(find.byType(ConversationRow)).toList();

Text _snippetOf(WidgetTester tester, ConversationRow row) =>
    tester.widgetList<Text>(find.descendant(of: find.byWidget(row), matching: find.byType(Text))).last;

/// Lets the isolates run (outside the test's clock) and the store take in what they read, until [done]. The
/// pump moves the test's clock on, so that the rows' batch, which starts once the frame is done (a timer),
/// gets going.
Future<void> _until(WidgetTester tester, bool Function() done, String what) async {
  for (var i = 0; i < 500 && !done(); i++) {
    await tester.runAsync(() => Future<void>.delayed(const Duration(milliseconds: 10)));
    await tester.pump(const Duration(milliseconds: 1));
  }
  expect(done(), isTrue, reason: 'waited 500 turns for $what');
}

void main() {
  final dirs = <String, Directory>{};
  setUpAll(() async {
    await dates();
    dirs['Inbox'] = _make();
    dirs['Sent'] = _make();
  });
  tearDownAll(() {
    for (final d in dirs.values) {
      d.deleteSync(recursive: true);
    }
  });

  for (final folder in ['Inbox', 'Sent']) {
    final where = folder == 'Inbox' ? 'scrolled below the Inbox\'s first 64 rows' : 'in Sent';
    testWidgets('a row $where shows its snippet once an isolate has read its body; the UI isolate opens no '
        'message file for it, and the reading after the first frame does not read it again', (tester) async {
      final dir = dirs[folder]!;
      final store = (await tester.runAsync(() => fromDirectory(dir.path)))!;
      // Indexing is still running while the rows are drawn: it starts only when this test lets it.
      final indexing = Completer<void>();
      final model = AppModel();
      final reads = Reads(dir.path);
      await IOOverrides.runWithIOOverrides(() async {
        await tester.pumpWidget(list(model));
        unawaited(model.load(open: () async => store, index: (_) => indexing.future));
        await tester.pump();
        await tester.pump();
        if (folder == 'Sent') {
          model.openFolder('Sent');
        } else {
          final position = tester.state<ScrollableState>(find.byType(Scrollable).first).position;
          position.jumpTo(position.maxScrollExtent);
        }
        await tester.pump();

        final rows = [
          for (final r in _built(tester))
            if (!store.inIndex(r.row.newest)) r,
        ];
        expect(rows, isNotEmpty, reason: 'rows $where whose bodies start-up did not read');
        if (folder == 'Inbox') expect(rows.map((r) => r.index), everyElement(greaterThanOrEqualTo(64)));
        expect(reads.count, 0, reason: 'drawing those rows opened message files on the UI isolate');
        for (final r in rows) {
          expect(_snippetOf(tester, r).data, '', reason: 'a row shows no snippet before its body is read');
        }

        // The rows' batch lands and the rows are drawn again with their snippets, still with no read here.
        final mails = [for (final r in rows) r.row.newest];
        await _until(tester, () => mails.every(store.inIndex), 'the rows\' bodies');
        await tester.pump();
        expect(store.indexed, isFalse);
        for (final m in mails) {
          final n = int.parse(m.head.subject.split(' ').last);
          expect(find.text(_snippet(n)), findsOneWidget);
        }
        expect(reads.count, 0, reason: 'the rows read their bodies on the UI isolate after all');

        // Those bodies are not read again: their files are gone, and the reading after the first frame
        // still completes.
        for (final m in mails) {
          File(m.source as String).deleteSync();
        }
        // Those were the test's own files, counted like any other.
        reads.count = 0;
        await tester.runAsync(() => indexDirectory(store, dir.path));
        expect(store.indexed, isTrue);
        expect(store.mails.where((m) => !store.inIndex(m)), isEmpty);
        expect(reads.count, 0);
        indexing.complete();
        await tester.pump();
        model.dispose();
      }, reads);
      // As in first_bodies_test: debug builds assert on the list's roles across the scroll view's own node.
    }, semanticsEnabled: false);
  }
}
