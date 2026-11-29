// The web build reads each folder's mbox: every message it splits out must be the .eml file, byte for byte.
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:mail/mail/mbox.dart';
import 'package:mail/mail/store.dart';

void main() {
  const dir = '../corpus/small';
  for (final folder in folders) {
    test('$folder.mbox holds the $folder files', () {
      final messages = splitMbox(File('$dir/$folder.mbox').readAsBytesSync());
      final files = Directory('$dir/$folder').listSync().whereType<File>().map((f) => f.path).toList()..sort();
      expect(messages.length, files.length);
      for (var i = 0; i < files.length; i++) {
        expect(unescapeMessage(messages[i]), File(files[i]).readAsBytesSync(), reason: files[i]);
      }
    });
  }

  test('a body line reading "From " is escaped once and comes back', () {
    final mbox = Uint8List.fromList(
      'From MAILER-DAEMON Sat Oct 25 13:49:00 2025\nSubject: a\n\n>From here\n>>From there\nFrom-less\n\n'
                  'From MAILER-DAEMON Sun Oct 26 13:49:00 2025\nSubject: b\n\nx\n\n'
          .codeUnits,
    );
    final messages = splitMbox(mbox);
    expect(messages, hasLength(2));
    expect(String.fromCharCodes(unescapeMessage(messages[0])),
        'Subject: a\r\n\r\nFrom here\r\n>From there\r\nFrom-less\r\n');
    expect(String.fromCharCodes(unescapeMessage(messages[1])), 'Subject: b\r\n\r\nx\r\n');
  });
}
