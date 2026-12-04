// An attachment card's size is counted from the encoded part (parse.dart, `_decodedSize`); it has to be the
// length of the bytes Open and Save get, including for base64 that enough_mail accepts but is malformed.
import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:mail/mail/parse.dart';

/// A message with one attachment whose base64 body is [encoded].
Uint8List message(String encoded) => Uint8List.fromList(
  utf8.encode(
    'From: a@example.com\r\nSubject: s\r\nMIME-Version: 1.0\r\n'
    'Content-Type: multipart/mixed; boundary="b"\r\n\r\n'
    '--b\r\nContent-Type: text/plain\r\n\r\nhello\r\n'
    '--b\r\nContent-Type: application/octet-stream\r\nContent-Transfer-Encoding: base64\r\n'
    'Content-Disposition: attachment; filename="x.bin"\r\n\r\n'
    '$encoded\r\n'
    '--b--\r\n',
  ),
);

void main() {
  final lines = base64Encode(List.generate(1000, (i) => i % 251))
      .replaceAllMapped(RegExp('.{76}'), (m) => '${m[0]}\r\n');
  for (final (name, encoded, want) in [
    ('wrapped base64 of 1000 bytes', lines, 1000),
    ('padded base64 of one byte', 'TQ==', 1),
    ('digits after the padding (TQ==AAAA)', 'TQ==AAAA', 1),
    ('a single trailing digit', 'TWFuT', 3),
    // dart:convert rejects a tail whose last digit has unused bits set, and enough_mail gives no bytes.
    ('two digits with unused bits set (TR==)', 'TR==', 0),
    ('three digits with unused bits set (TWF=)', 'TWF=', 0),
    ('a set unused bit after whole groups (TWFuTR)', 'TWFuTR', 0),
    ('three digits with unused bits clear (TWE=)', 'TWE=', 2),
  ]) {
    test('the size is the decoded length: $name', () {
      final attachment = Content.parse(message(encoded)).attachments.single;
      final size = attachment.size;
      expect(attachment.bytes.length, want);
      expect(size, attachment.bytes.length);
    });
  }
}
