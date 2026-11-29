// The entry's own store and search against corpus/search.py: every case of corpus/search-cases.json,
// for the small store (corpus/small) and the large one ($MAIL_LARGE_STORE), read both ways the app
// reads them: the .eml files (native) and the folders' mbox files (web).
import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:mail/mail/load.dart';
import 'package:mail/mail/load_io.dart';
import 'package:mail/mail/store.dart';

final cases = jsonDecode(File('../corpus/search-cases.json').readAsStringSync()) as Map<String, dynamic>;

/// search.py counts in code points; Dart strings index UTF-16 code units.
List<List<int>> codePoints(String text, List<(int, int)> marks) => [
  for (final (a, b) in marks) [text.substring(0, a).runes.length, text.substring(0, b).runes.length],
];

String date(DateTime d) => '${d.toIso8601String().substring(0, 19)}Z';

/// What differs between our answer to [c] and search.py's, or nothing.
List<String> differences(Store store, Map<String, dynamic> c) {
  final folder = c['folder'] as String, query = c['query'] as String;
  final got = store.search(folder, query);
  final out = <String>[];
  if (got.length != c['count']) out.add('count ${got.length}, want ${c['count']}');
  final top = (c['top'] as List).cast<Map<String, dynamic>>();
  for (var i = 0; i < top.length; i++) {
    final want = top[i];
    if (i >= got.length) {
      out.add('#$i missing, want ${want['conversation']}');
      continue;
    }
    final r = got[i];
    final m = r.newest;
    final have = <String, Object?>{
      'conversation': r.id,
      'file': m.file,
      'sender': m.sender,
      'subject': r.subject,
      'date': date(m.date),
      'count': r.count,
      'unread': r.unread,
      'starred': r.starred,
      'attachment': r.attachment,
      'snippet': m.snippet,
      if (want.containsKey('score')) 'score': r.score,
      if (want.containsKey('subject_marks')) 'subject_marks': codePoints(r.subject, marks(r.subject, query)),
      if (want.containsKey('sender_marks')) 'sender_marks': codePoints(m.sender, marks(m.sender, query)),
    };
    for (final MapEntry(:key, :value) in have.entries) {
      if (jsonEncode(value) != jsonEncode(want[key])) {
        out.add('#$i $key ${jsonEncode(value)}, want ${jsonEncode(want[key])}');
      }
    }
  }
  return out;
}

void check(String set, String dir, String how, Future<Store> Function() load) {
  group('$set ($how)', () {
    late Store store;
    final set_ = cases[set] as Map<String, dynamic>;
    setUpAll(() async {
      final t = Stopwatch()..start();
      store = await load();
      // ignore: avoid_print
      print('$set $how: ${store.mails.length} messages in ${t.elapsedMilliseconds} ms');
    });

    test('summary', () {
      final summary = set_['summary'] as Map<String, dynamic>;
      for (final folder in folders) {
        final want = summary[folder] as Map<String, dynamic>;
        expect(
          {
            'messages': store.count(folder),
            'unread': store.unread(folder),
            'conversations': store.conversations(folder).length,
          },
          want,
          reason: folder,
        );
      }
    });

    test('every case agrees with search.py', () {
      final all = (set_['cases'] as List).cast<Map<String, dynamic>>();
      final failed = <String>[];
      for (final c in all) {
        final d = differences(store, c);
        if (d.isNotEmpty) failed.add('${c['folder']} ${jsonEncode(c['query'])}: ${d.take(4).join('; ')}');
      }
      // ignore: avoid_print
      print('$set $how ${all.length - failed.length}/${all.length}${failed.map((f) => '\n  $f').join()}');
      expect(failed, isEmpty);
    });
  });
}

Map<String, dynamic> flagsOf(String dir) =>
    jsonDecode(File('$dir/flags.json').readAsStringSync()) as Map<String, dynamic>;

void both(String set, String? dir) {
  if (dir == null || !Directory(dir).existsSync()) {
    test('$set store', () {}, skip: 'set MAIL_LARGE_STORE to the large store');
    return;
  }
  // As the app does: the headers, then the bodies into the index.
  check(set, dir, 'eml', () async {
    final store = await fromDirectory(dir);
    await indexDirectory(store, dir);
    return store;
  });
  check(set, dir, 'mbox', () async {
    final mboxes = {for (final f in folders) f: File('$dir/$f.mbox').readAsBytesSync()};
    final store = await fromMbox(mboxes, flagsOf(dir));
    await store.index();
    return store;
  });
}

void main() {
  both('small', '../corpus/small');
  both('large', Platform.environment['MAIL_LARGE_STORE']);
}
