// One message read with enough_mail: what the list and search need (SPEC §3, §4), and on opening, what
// the message view needs.
import 'dart:convert';
import 'dart:typed_data';

import 'package:enough_mail/mime.dart';

import 'text.dart';

/// What the list and search keep of a message; plain data, so it crosses isolates.
class Parsed {
  Parsed({
    required this.mid,
    required this.root,
    required this.subject,
    required this.senderName,
    required this.senderAddr,
    required this.date,
    required this.text,
    required this.attachments,
    required this.html,
  });

  final String mid, root, subject, senderName, senderAddr;
  final DateTime date;

  /// The body text (§4): the first text/plain part that is not an attachment, else the first HTML part's text.
  final String text;
  final int attachments;
  final bool html;
}

bool isAttachment(MimePart part) =>
    part.getHeaderContentDisposition()?.disposition == ContentDisposition.attachment;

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

Parsed parse(Uint8List data) {
  final m = MimeMessage.parseFromData(data);
  final mid = (m.getHeaderValue('message-id') ?? '').trim();
  final from = m.from?.firstOrNull;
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
  return Parsed(
    mid: mid,
    root: _root(m, mid),
    subject: m.decodeSubject() ?? '',
    senderName: from?.personalName ?? '',
    senderAddr: from?.email ?? '',
    date: (m.decodeDate() ?? DateTime.utc(1970)).toUtc(),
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
  late final Uint8List bytes = part.decodeContentBinary() ?? Uint8List(0);
  bool get isImage => type.top == MediaToptype.image;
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
