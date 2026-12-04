// One message read with enough_mail: its headers for the list (SPEC §3), its body for search and the
// snippet (§4), and on opening, what the message view needs.
import 'dart:convert';
import 'dart:typed_data';

import 'package:enough_mail/mime.dart';

import 'text.dart';

/// What the list needs of a message before anything else: its headers (SPEC §3). Plain data, so it
/// crosses isolates.
class Head {
  Head({
    required this.mid,
    required this.root,
    required this.subject,
    required this.senderName,
    required this.senderAddr,
    required this.date,
  });

  final String mid, root, subject, senderName, senderAddr;
  final DateTime date;
}

/// What search and the snippet need of a message's body (§3, §4). Plain data too.
class Body {
  Body({required this.text, required this.attachments, required this.html});

  /// The body text (§4): the first text/plain part that is not an attachment, else the first HTML part's text.
  final String text;
  final int attachments;
  final bool html;
}

bool isAttachment(MimePart part) => part.getHeaderContentDisposition()?.disposition == ContentDisposition.attachment;

/// Every part in pre-order, the message itself first, as Python's `walk()` visits them.
Iterable<MimePart> walk(MimePart part) sync* {
  yield part;
  for (final child in part.parts ?? const <MimePart>[]) {
    yield* walk(child);
  }
}

bool _isMultipart(MimePart p) => p.mediaType.isMultipart || (p.parts?.isNotEmpty ?? false);

/// A message's References, In-Reply-To and Message-ID decide its conversation (§1).
String _root(MimeMessage m, String mid) {
  final refs = (m.getHeaderValue('references') ?? '').trim();
  if (refs.isNotEmpty) return refs.split(RegExp(r'\s+')).first;
  final irt = (m.getHeaderValue('in-reply-to') ?? '').trim();
  return irt.isNotEmpty ? irt : mid;
}

/// Where the header section ends: after its first empty line (CRLF or LF), or at the message's end.
int headerEnd(Uint8List data) {
  for (var i = 0; i + 1 < data.length; i++) {
    if (data[i] != 0x0A) continue;
    if (data[i + 1] == 0x0A) return i + 2;
    if (i + 2 < data.length && data[i + 1] == 0x0D && data[i + 2] == 0x0A) return i + 3;
  }
  return data.length;
}

/// The headers alone: enough_mail reads only the header section, so a message with a large attachment
/// costs no more than any other.
Head parseHead(Uint8List data) {
  final m = MimeMessage.parseFromData(Uint8List.sublistView(data, 0, headerEnd(data)));
  final mid = (m.getHeaderValue('message-id') ?? '').trim();
  final from = m.from?.firstOrNull;
  return Head(
    mid: mid,
    root: _root(m, mid),
    subject: m.decodeSubject() ?? '',
    senderName: from?.personalName ?? '',
    senderAddr: from?.email ?? '',
    date: (m.decodeDate() ?? DateTime.utc(1970)).toUtc(),
  );
}

Body parseBody(Uint8List data) {
  final m = MimeMessage.parseFromData(data);
  String? plain, html;
  var attachments = 0;
  for (final part in walk(m)) {
    if (_isMultipart(part)) continue;
    if (isAttachment(part)) {
      attachments++;
      continue;
    }
    final type = part.mediaType.sub;
    if (type == MediaSubtype.textPlain && plain == null) {
      plain = part.decodeContentText() ?? '';
    } else if (type == MediaSubtype.textHtml && html == null) {
      html = part.decodeContentText() ?? '';
    }
  }
  return Body(
    text: plain != null ? plain.replaceAll('\r\n', '\n') : (html != null ? htmlText(html) : ''),
    attachments: attachments,
    html: html != null,
  );
}

/// One attachment of an opened message.
class Attachment {
  Attachment(this.name, this.type, this.part);
  final String name;
  final MediaType type;
  final MimePart part;

  /// The decoded bytes, decoded the first time Open, Save or an image's preview asks for them.
  late final Uint8List bytes = part.decodeContentBinary() ?? Uint8List(0);

  /// The decoded size, counted from the encoded part, so a card shows it without decoding the part.
  late final int size = _decodedSize(part) ?? bytes.length;
  bool get isImage => type.top == MediaToptype.image;
}

/// A base64 digit's six bits; -1 for anything else (line breaks, `=`).
int _base64Value(int c) => switch (c) {
  >= 0x41 && <= 0x5A => c - 0x41,
  >= 0x61 && <= 0x7A => c - 0x61 + 26,
  >= 0x30 && <= 0x39 => c - 0x30 + 52,
  0x2B => 62,
  0x2F => 63,
  _ => -1,
};

/// What [MimePart.decodeContentBinary] would return the length of, without decoding: base64 gives three
/// bytes for every four digits, counted up to the first `=` (enough_mail's decoder ends the data there,
/// even when more digits follow) and skipping line breaks; 7bit, 8bit and binary are the body as it is.
/// Null for anything else (quoted-printable), which is decoded to be measured.
///
/// A tail of two or three digits is padded and handed to dart:convert, which rejects the whole data when
/// the last digit's unused bits are not zero (`TR==`); enough_mail then returns no bytes, so neither does
/// the count. A single trailing digit encodes nothing and is dropped.
int? _decodedSize(MimePart part) {
  final data = part.mimeData;
  if (data is! BinaryMimeData || data.headersList == null) return null;
  final bytes = data.data;
  switch (part.getHeaderValue('content-transfer-encoding')?.trim().toLowerCase()) {
    case 'base64':
      var digits = 0, last = 0;
      for (var i = bytes.length - data.bodySize; i < bytes.length && bytes[i] != 0x3D; i++) {
        final v = _base64Value(bytes[i]);
        if (v < 0) continue;
        digits++;
        last = v;
      }
      final unused = switch (digits % 4) {
        2 => 0x0F,
        3 => 0x03,
        _ => 0,
      };
      return (last & unused) != 0 ? 0 : digits * 3 ~/ 4;
    case null || '7bit' || '8bit' || 'binary':
      return data.bodySize;
    default:
      return null;
  }
}

/// What the message view shows of one message.
class Content {
  Content._(this.message, this.html, this.text, this.attachments, this.to, this.cc);

  factory Content.parse(Uint8List data) {
    final m = MimeMessage.parseFromData(data);
    String? plain, html;
    final attachments = <Attachment>[];
    for (final part in walk(m)) {
      if (_isMultipart(part)) continue;
      if (isAttachment(part)) {
        attachments.add(Attachment(part.decodeFileName() ?? 'attachment', part.mediaType, part));
        continue;
      }
      final type = part.mediaType.sub;
      if (type == MediaSubtype.textPlain && plain == null) plain = part.decodeContentText() ?? '';
      if (type == MediaSubtype.textHtml && html == null) html = part.decodeContentText() ?? '';
    }
    final text = plain != null ? plain.replaceAll('\r\n', '\n') : (html != null ? htmlText(html) : '');
    return Content._(m, html, text, attachments, m.to ?? const [], m.cc ?? const []);
  }

  final MimeMessage message;
  final String? html;
  final String text;
  final List<Attachment> attachments;
  final List<MailAddress> to, cc;

  /// The bytes of the part a `cid:` URL names, from the message's own parts.
  Uint8List? cid(String id) {
    final part = message.getPartWithContentId(id);
    return part?.decodeContentBinary();
  }

  /// A `cid:` image as a data: URI of its part, for the HTML view.
  String? cidUri(String src) {
    final part = message.getPartWithContentId(src.substring(4).trim());
    final bytes = part?.decodeContentBinary();
    if (part == null || bytes == null) return null;
    return 'data:${part.mediaType.text};base64,${base64Encode(bytes)}';
  }
}
