// mboxrd, as the web build fetches each folder (SPEC §1): one `From ` line per message, LF line ends,
// and a `>` added before every line that reads `From ` once its `>`s are taken off.
import 'dart:typed_data';

const _lf = 0x0A, _cr = 0x0D, _gt = 0x3E;
final _from = 'From '.codeUnits;

bool _fromAt(Uint8List data, int i) {
  if (i + _from.length > data.length) return false;
  for (var j = 0; j < _from.length; j++) {
    if (data[i + j] != _from[j]) return false;
  }
  return true;
}

/// Each message of [mbox] as a view of its bytes: after its `From ` line, up to the next one.
List<Uint8List> splitMbox(Uint8List mbox) {
  final out = <Uint8List>[];
  int? start;
  var i = 0;
  while (i < mbox.length) {
    if (_fromAt(mbox, i)) {
      // The message before ends with the blank line mboxrd puts between messages.
      if (start != null) out.add(Uint8List.sublistView(mbox, start, i - 1));
      final eol = mbox.indexOf(_lf, i);
      if (eol < 0) return out;
      start = eol + 1;
      i = start;
      continue;
    }
    final eol = mbox.indexOf(_lf, i);
    if (eol < 0) break;
    i = eol + 1;
  }
  if (start != null) {
    var end = mbox.length;
    if (end > start && mbox[end - 1] == _lf) end--;
    out.add(Uint8List.sublistView(mbox, start, end));
  }
  return out;
}

/// The message as it was before it went into the mbox: CRLF line ends (what RFC 5322 and enough_mail's
/// parser expect) and one `>` taken off every escaped `From ` line.
Uint8List unescapeMessage(Uint8List message) {
  var lines = 0;
  for (final b in message) {
    if (b == _lf) lines++;
  }
  final out = Uint8List(message.length + lines);
  var n = 0;
  var i = 0;
  while (i < message.length) {
    var eol = message.indexOf(_lf, i);
    final last = eol < 0;
    if (last) eol = message.length;
    var s = i;
    var k = s;
    while (k < eol && message[k] == _gt) {
      k++;
    }
    if (k > s && _fromAt(message, k)) s++;
    out.setRange(n, n + eol - s, message, s);
    n += eol - s;
    if (!last) {
      out[n++] = _cr;
      out[n++] = _lf;
    }
    i = eol + 1;
  }
  return Uint8List.sublistView(out, 0, n);
}
