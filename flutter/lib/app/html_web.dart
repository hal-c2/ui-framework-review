// The web's HTML body: the browser's own DOM in an iframe with no scripts (sandbox without
// allow-scripts), a CSP that fetches nothing, and links that open a new tab after a click.
import 'dart:js_interop';

import 'package:material_ui/material_ui.dart';
import 'package:web/web.dart' as web;

import 'theme.dart';

/// The iframe scrolls its own document.
const htmlScrollsItself = true;

const _head = '<meta charset="utf-8">'
    '<meta http-equiv="Content-Security-Policy" content="default-src \'none\'; img-src data:; style-src \'unsafe-inline\'">'
    '<base target="_blank">'
    '<style>html{background:#fff;color:#1b1f24}body{margin:12px;font:14px/1.4 "Noto Sans",sans-serif}'
    'img{max-width:100%}</style>';

Widget htmlBody(String html, {required String label}) => _Frame(html: html, label: label);

class _Frame extends StatefulWidget {
  const _Frame({required this.html, required this.label});
  final String html, label;

  @override
  State<_Frame> createState() => _FrameState();
}

class _FrameState extends State<_Frame> {
  web.HTMLIFrameElement? _frame;

  // The page's own styles come after ours, so the mail keeps the look its author gave it.
  String get _document =>
      widget.html.replaceFirstMapped(RegExp(r'<head[^>]*>', caseSensitive: false), (m) => '${m[0]}$_head');

  @override
  void didUpdateWidget(_Frame old) {
    super.didUpdateWidget(old);
    if (old.html != widget.html) _frame?.srcdoc = _document.toJS;
  }

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return Container(
      decoration: BoxDecoration(
        color: Colors.white,
        border: Border.all(color: p.sheetEdge),
        borderRadius: BorderRadius.circular(4),
      ),
      padding: const EdgeInsets.all(1),
      child: HtmlElementView.fromTagName(
        tagName: 'iframe',
        onElementCreated: (element) {
          final frame = element as web.HTMLIFrameElement;
          frame.setAttribute('sandbox', 'allow-popups allow-popups-to-escape-sandbox');
          frame.setAttribute('referrerpolicy', 'no-referrer');
          frame.title = widget.label;
          frame.style
            ..border = 'none'
            ..width = '100%'
            ..height = '100%'
            ..background = '#fff';
          frame.srcdoc = _document.toJS;
          _frame = frame;
        },
      ),
    );
  }
}
