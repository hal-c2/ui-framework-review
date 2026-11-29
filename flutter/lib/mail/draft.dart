// The reply composer's rules and the draft it saves (SPEC §5).
import 'package:enough_mail/mime.dart';

import 'text.dart';

/// The corpus's "now": the app never reads the clock (SPEC §1).
final now = DateTime.utc(2026, 11, 27, 12);
const me = MailAddress('Ada Okafor', 'ada@example.com');

final _bare = RegExp(r'^[^\s@<>,"]+@[^\s@<>,.]+(\.[^\s@<>,.]+)+$');
final _named = RegExp(r'^([^<>]*?)\s*<\s*([^\s@<>,"]+@[^\s@<>,.]+(?:\.[^\s@<>,.]+)+)\s*>$');

/// What is wrong with an address field, or null. [required] fields need at least one address.
sealed class FieldError {
  const FieldError();
}

class Required extends FieldError {
  const Required();
}

class NotAnAddress extends FieldError {
  const NotAnAddress(this.entry);
  final String entry;
}

class TooLong extends FieldError {
  const TooLong(this.max);
  final int max;
}

List<String> _entries(String field) => [
  for (final e in field.split(',')) if (e.trim().isNotEmpty) e.trim(),
];

FieldError? checkAddresses(String field, {required bool required}) {
  final entries = _entries(field);
  if (entries.isEmpty) return required ? const Required() : null;
  for (final e in entries) {
    if (!_bare.hasMatch(e) && !_named.hasMatch(e)) return NotAnAddress(e);
  }
  return null;
}

FieldError? checkLength(String text, int max) => text.runes.length > max ? TooLong(max) : null;

List<MailAddress> addresses(String field) => [
  for (final e in _entries(field))
    if (_named.firstMatch(e) case final m?)
      MailAddress(m[1]!.replaceAll('"', '').trim().isEmpty ? null : m[1]!.replaceAll('"', '').trim(), m[2]!)
    else
      MailAddress(null, e),
];

/// The address as the To field shows it.
String format(MailAddress a) => (a.personalName ?? '').isEmpty ? a.email : '${a.personalName} <${a.email}>';

String replySubject(String subject) => 'Re: ${bareSubject(subject)}';

/// An empty line, the "On … wrote:" line and the original's body text quoted with `> `.
String replyBody(String wrote, String text) {
  final quoted = text.split('\n').map((l) => l.isEmpty ? '>' : '> $l').join('\n');
  return '\n$wrote\n$quoted\n';
}

/// The draft as an RFC 5322 message: In-Reply-To and References from [original], Date = NOW,
/// UTF-8 and quoted-printable where the text needs it.
String renderDraft({
  required MimeMessage original,
  required String to,
  required String cc,
  required String subject,
  required String body,
}) {
  final builder = MessageBuilder()
    ..originalMessage = original
    ..from = [me]
    ..to = addresses(to)
    ..subject = subject
    ..date = now
    ..text = body.replaceAll('\n', '\r\n');
  final ccs = addresses(cc);
  if (ccs.isNotEmpty) builder.cc = ccs;
  return builder.buildMimeMessage().renderMessage();
}
