// Start-up reads a bounded number of bodies, whatever the first rows hold: one Inbox conversation longer
// than a batch (some of its messages in Archive) still shows its row after at most one batch of bodies,
// and every body is in the index once the rest has been read after the first frame.
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:mail/mail/load_io.dart';
import 'package:mail/mail/store.dart';

const _days = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
const _months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

String rfc2822(DateTime d) =>
    '${_days[d.weekday - 1]}, ${d.day} ${_months[d.month - 1]} ${d.year} '
    '${d.hour.toString().padLeft(2, '0')}:${d.minute.toString().padLeft(2, '0')}:00 +0000';

/// A word only message [n]'s body holds, in letters, since a word is what search splits out.
String word(int n) => 'zq${String.fromCharCodes(n.toString().codeUnits.map((c) => c - 0x30 + 0x61))}';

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
      File('${dir.path}/$folder/${n.toString().padLeft(5, '0')}.eml').writeAsStringSync(
        'From: Sender <s@example.com>\r\n'
        'Subject: ${n == 0 ? 'Plans' : 'Re: Plans'}\r\n'
        'Date: ${rfc2822(start.add(Duration(minutes: n)))}\r\n'
        'Message-ID: <m$n@example.com>\r\n'
        '${n == 0 ? '' : 'References: <m0@example.com>\r\n'}'
        'Content-Type: text/plain; charset=utf-8\r\n\r\n'
        'Message ${word(n)} of the thread.\r\n',
      );
    }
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
