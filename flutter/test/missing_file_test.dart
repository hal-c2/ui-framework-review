// Natively a message file can be gone by the time its body is read (deleted after its headers were). The
// isolate that reads it still brings in the other bodies of its batch: a row asked for after it gets its
// snippet, the missing one is asked for again the next time its row is drawn, and the reading after the
// first frame takes it into the index with no text, so search becomes ready, also when it starts while a
// row's batch still holds the gone file. Nothing is thrown at the app.
import 'dart:async';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:mail/mail/load_io.dart';
import 'package:mail/mail/store.dart';

import 'store_files.dart';

// Sent and the Inbox's rows below the first 64 are not read before the list shows.
const _inbox = 80, _sent = 4;

Directory _make() {
  final dir = Directory.systemTemp.createTempSync('mail-missing-file-');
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

int _n(Mail m) => int.parse(m.head.subject.split(' ').last);

String _snippet(Mail m) => 'Message ${word(_n(m))} of the thread.';

/// The rows a search for [m]'s own body word finds in its folder. That word is not the query's last, so it
/// matches whole, not as the start of another message's word.
Iterable<Mail> _found(Store store, Mail m) => store.search(m.folder, '${word(_n(m))} thread').map((r) => r.newest);

/// Runs [body], failing on what it throws and on any error it leaves uncaught (a batch that failed with
/// no one awaiting it).
Future<void> _noUncaught(Future<void> Function() body) async {
  final uncaught = <Object>[];
  final done = Completer<void>();
  runZonedGuarded(() async {
    try {
      await body();
      done.complete();
    } catch (e, s) {
      done.completeError(e, s);
    }
  }, (e, _) => uncaught.add(e));
  await done.future;
  expect(uncaught, isEmpty, reason: 'errors nobody caught');
}

/// Until [mail]'s body is in [store]'s index, or 20 s.
Future<void> _inIndex(Store store, Mail mail, String what) async {
  final deadline = DateTime.now().add(const Duration(seconds: 20));
  while (!store.inIndex(mail) && DateTime.now().isBefore(deadline)) {
    await Future<void>.delayed(const Duration(milliseconds: 10));
  }
  expect(store.inIndex(mail), isTrue, reason: '$what not in the index after 20 s');
}

/// The rest of the bodies into the index, failing on what it throws or after 30 s.
Future<void> _indexAll(Store store, Directory dir) async {
  await indexDirectory(store, dir.path).timeout(const Duration(seconds: 30));
  expect(store.indexed, isTrue, reason: 'search never became ready');
  expect(store.mails.where((m) => !store.inIndex(m)), isEmpty);
}

void main() {
  final dirs = <Directory>[];
  tearDownAll(() {
    for (final d in dirs) {
      d.deleteSync(recursive: true);
    }
  });

  test('a row whose file is gone asks again; a row asked for after it, or with it, gets its snippet, and the '
      'reading after the first frame takes a gone one in with no text', () async {
    final dir = _make();
    dirs.add(dir);
    final store = await fromDirectory(dir.path);
    final [back, intact, gone, together] = store.mails.where((m) => m.folder == 'Sent').toList();
    expect([back, intact, gone, together].where(store.inIndex), isEmpty, reason: 'Sent is read after the list shows');
    final backFile = File(back.source as String);
    final bytes = backFile.readAsBytesSync();
    backFile.deleteSync();
    File(gone.source as String).deleteSync();

    await _noUncaught(() async {
      // The gone file's row asks first, alone: its batch has started when the next row asks.
      expect(back.snippet, '');
      await Future<void>.delayed(Duration.zero);
      expect(intact.snippet, '');
      await _inIndex(store, intact, 'the row asked for after the gone one');
      expect(intact.snippet, _snippet(intact));
      expect(store.inIndex(back), isFalse, reason: 'a row lets a gone file go, to ask again');

      // The file is back, and its row asks again, in one batch with a gone file and a readable one: both
      // readable ones come in.
      backFile.writeAsBytesSync(bytes);
      expect(back.snippet, '');
      expect(gone.snippet, '');
      expect(together.snippet, '');
      await _inIndex(store, together, 'a row asked for in the same batch as a gone one');
      await _inIndex(store, back, 'a row whose file came back');
      expect(together.snippet, _snippet(together));
      expect(back.snippet, _snippet(back));
      expect(store.inIndex(gone), isFalse);

      await _indexAll(store, dir);
      expect(gone.snippet, '', reason: 'a gone file has no text');
      for (final m in [back, intact, together]) {
        expect(_found(store, m), [m]);
      }
      expect(_found(store, gone), isEmpty);
    });
  });

  test('a file gone before the reading after the first frame gets to it: the rest of its batch is in the '
      'index and search becomes ready', () async {
    final dir = _make();
    dirs.add(dir);
    final store = await fromDirectory(dir.path);
    final rest = store.mails.where((m) => !store.inIndex(m)).toList();
    final gone = [rest.firstWhere((m) => m.folder == 'Inbox'), rest.firstWhere((m) => m.folder == 'Sent')];
    for (final m in gone) {
      File(m.source as String).deleteSync();
    }

    await _noUncaught(() async {
      await _indexAll(store, dir);
      for (final m in rest.where((m) => !gone.contains(m))) {
        expect(m.snippet, _snippet(m));
        expect(_found(store, m), [m]);
      }
      for (final m in gone) {
        expect(m.snippet, '', reason: 'a gone file has no text');
        expect(_found(store, m), isEmpty);
      }
    });
  });

  test('the reading after the first frame starts while a row batch holding a gone file is still being read: '
      'it waits for that batch, takes the gone one in once the batch lets it go, and search becomes ready', () async {
    final dir = _make();
    dirs.add(dir);
    final store = await fromDirectory(dir.path);
    // The gone file comes first in the store: were the store's own pass after the reading to get to it on the
    // UI isolate, it would throw there before it reached the held one.
    final [gone, held, after, unasked] = store.mails.where((m) => m.folder == 'Sent').toList();
    File(gone.source as String).deleteSync();
    // The held message's file becomes a named pipe with its bytes kept aside: the row isolate that reads it
    // blocks until [release] writes them, so its batch stays in flight for as long as the test needs.
    final heldPath = held.source as String;
    final bytes = File('$heldPath.bytes')..writeAsBytesSync(File(heldPath).readAsBytesSync());
    File(heldPath).deleteSync();
    expect(Process.runSync('mkfifo', [heldPath]).exitCode, 0, reason: 'mkfifo');
    var released = false;
    // `cat > pipe` opens the pipe for writing, which waits for the row isolate's reader.
    Future<void> release() async {
      if (released) return;
      released = true;
      expect((await Process.run('sh', ['-c', r'cat "$1" > "$2"', 'sh', bytes.path, heldPath])).exitCode, 0);
    }

    // A test that fails before the release still lets the row isolate go: opened for reading and writing, the
    // pipe takes the bytes without waiting for a reader.
    addTearDown(() async {
      if (!released) await Process.run('sh', ['-c', r'exec 3<>"$2" && cat "$1" >&3', 'sh', bytes.path, heldPath]);
    });

    await _noUncaught(() async {
      // Three rows drawn in one frame ask together: one batch, the gone file between two readable ones.
      expect(held.snippet, '');
      expect(gone.snippet, '');
      expect(after.snippet, '');
      // The batch starts on the turn after the asks and marks its messages as being read before it awaits its
      // isolate, which blocks on the held file: the reading after the first frame starts with it in flight.
      await Future<void>.delayed(Duration.zero);
      expect([gone, held, after].where(store.inIndex), isEmpty, reason: 'the row batch is held');
      final indexing = _indexAll(store, dir);
      // Every other body comes in, the unasked Sent one too, while the row batch is still held: the reading
      // after the first frame left the batch's three out, and search is not ready before the batch is done.
      for (final m in store.mails.where((m) => ![gone, held, after].contains(m))) {
        await _inIndex(store, m, 'a body outside the held row batch');
      }
      expect([gone, held, after].where(store.inIndex), isEmpty, reason: 'the row batch is held');
      expect(store.indexed, isFalse, reason: 'search ready while a row batch was still being read');

      await release();
      await indexing;
      for (final m in [held, after, unasked]) {
        expect(m.snippet, _snippet(m));
        expect(_found(store, m), [m]);
      }
      expect(gone.snippet, '', reason: 'a gone file has no text');
      expect(_found(store, gone), isEmpty);
    });
  });
}
