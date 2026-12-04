// What the store tests share: a generated store's messages, and a count of the message files the UI isolate
// opens (the bodies a row or the pane reads synchronously).
import 'dart:io';

import 'package:intl/date_symbol_data_local.dart';
import 'package:mail/app/list.dart';
import 'package:mail/app/model.dart';
import 'package:mail/app/theme.dart';
import 'package:mail/l10n/strings.dart';
import 'package:material_ui/material_ui.dart';

const _days = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
const _months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

String rfc2822(DateTime d) =>
    '${_days[d.weekday - 1]}, ${d.day} ${_months[d.month - 1]} ${d.year} '
    '${d.hour.toString().padLeft(2, '0')}:${d.minute.toString().padLeft(2, '0')}:00 +0000';

/// A word only message [n]'s body holds, in letters, since a word is what search splits out.
String word(int n) => 'zq${String.fromCharCodes(n.toString().codeUnits.map((c) => c - 0x30 + 0x61))}';

/// One message: [n] names it, [root] is the message its conversation starts with (none for that one), and
/// [attachment] adds a small file to it.
String eml(int n, DateTime date, {int? root, bool attachment = false}) {
  final head =
      'From: Sender <s@example.com>\r\n'
      'Subject: ${root == null ? 'Plans $n' : 'Re: Plans $root'}\r\n'
      'Date: ${rfc2822(date)}\r\n'
      'Message-ID: <m$n@example.com>\r\n'
      '${root == null ? '' : 'References: <m$root@example.com>\r\n'}';
  final text = 'Message ${word(n)} of the thread.\r\n';
  if (!attachment) return '${head}Content-Type: text/plain; charset=utf-8\r\n\r\n$text';
  return '${head}MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary="b"\r\n\r\n'
      '--b\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n$text'
      '--b\r\nContent-Type: application/octet-stream\r\nContent-Transfer-Encoding: base64\r\n'
      'Content-Disposition: attachment; filename="plan.bin"\r\n\r\nTWFu\r\n'
      '--b--\r\n';
}

/// Counts the `.eml` files under [dir] that are opened while it is the zone's [IOOverrides].
final class Reads extends IOOverrides {
  Reads(this.dir);
  final String dir;
  int count = 0;

  @override
  File createFile(String path) {
    if (path.startsWith(dir) && path.endsWith('.eml')) count++;
    return super.createFile(path);
  }
}

Future<void> dates() => initializeDateFormatting();

/// The list as the app draws it, 800 px tall, with [model]'s rows.
Widget list(AppModel model) => MaterialApp(
  theme: themeFor(Brightness.light),
  supportedLocales: Strings.supportedLocales,
  localizationsDelegates: const [Strings.delegate, ...GlobalMaterialLocalizations.delegates],
  home: Model(
    model: model,
    child: Scaffold(
      body: SizedBox(width: 480, height: 800, child: ConversationList(focusNode: FocusNode())),
    ),
  ),
);
