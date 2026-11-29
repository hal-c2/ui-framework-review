// Dates, numbers and sizes for the locale, and the avatar (SPEC §2, §3, §6). Dates print in UTC.
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../mail/draft.dart' show now;
import '../mail/text.dart';

/// `14:05` today, `Nov 26` (`11月26日`) this year, `2025-03-01` before.
String rowDate(DateTime d, String locale) {
  if (d.year == now.year && d.month == now.month && d.day == now.day) return DateFormat('HH:mm', locale).format(d);
  if (d.year == now.year) return DateFormat.MMMd(locale).format(d);
  return DateFormat('yyyy-MM-dd', locale).format(d);
}

/// The header's and the quote line's date and time.
String longDate(DateTime d, String locale) => DateFormat.yMMMd(locale).add_Hm().format(d);

String number(int n, String locale) => NumberFormat.decimalPattern(locale).format(n);

/// `1.2 MB`, `640 KB`, `12 B`, with the locale's decimal mark.
String size(int bytes, String locale) {
  final f = NumberFormat('0.0', locale);
  if (bytes < 1024) return '$bytes B';
  if (bytes < 1024 * 1024) return '${f.format(bytes / 1024)} KB';
  return '${f.format(bytes / (1024 * 1024))} MB';
}

final _crcTable = List<int>.generate(256, (n) {
  var c = n;
  for (var k = 0; k < 8; k++) {
    c = (c & 1) != 0 ? 0xEDB88320 ^ (c >> 1) : c >> 1;
  }
  return c;
});

int crc32(List<int> bytes) {
  var c = 0xFFFFFFFF;
  for (final b in bytes) {
    c = _crcTable[(c ^ b) & 0xFF] ^ (c >> 8);
  }
  return (c ^ 0xFFFFFFFF) & 0xFFFFFFFF;
}

/// hsl(crc32(lowercased address) mod 360, 45 %, 42 %).
Color avatarColor(String address) =>
    HSLColor.fromAHSL(1, (crc32(address.toLowerCase().codeUnits) % 360).toDouble(), 0.45, 0.42).toColor();

/// The first letters of the first two words of the name, else of the address.
String initials(String name, String address) {
  final ws = words(name);
  final from = ws.isNotEmpty ? ws : words(address);
  return from.take(2).map((w) => String.fromCharCodes(w.runes.take(1)).toUpperCase()).join();
}
