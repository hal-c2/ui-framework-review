// Someone else's HTML, made safe to show (SPEC §4): the html package's parser (the one Dart's
// sanitisers build on) and a mail allow-list. No script, event handler, form, iframe or javascript: URL
// survives; CSS is kept, without anything that fetches. DECISION: not sanitize_html, which drops every
// style attribute and so every newsletter's layout.
import 'package:html/dom.dart' as dom;
import 'package:html/parser.dart' as html_parser;

/// Elements shown as they are.
const _allowed = {
  'html', 'head', 'body', 'style', 'title', //
  'a', 'abbr', 'address', 'b', 'bdi', 'bdo', 'big', 'blockquote', 'br', 'caption', 'center', 'cite', 'code',
  'col', 'colgroup', 'dd', 'del', 'dfn', 'div', 'dl', 'dt', 'em', 'figcaption', 'figure', 'font', 'h1', 'h2',
  'h3', 'h4', 'h5', 'h6', 'hr', 'i', 'img', 'ins', 'kbd', 'li', 'mark', 'ol', 'p', 'pre', 'q', 's', 'samp',
  'small', 'span', 'strike', 'strong', 'sub', 'sup', 'table', 'tbody', 'td', 'tfoot', 'th', 'thead', 'tr', 'tt',
  'u', 'ul', 'var', 'wbr',
};

/// Elements dropped with everything inside them; any other unknown element keeps its text.
const _dropped = {
  'script', 'iframe', 'frame', 'frameset', 'object', 'embed', 'applet', 'form', 'input', 'button', 'select',
  'textarea', 'option', 'base', 'link', 'meta', 'noscript', 'template', 'svg', 'math', 'audio', 'video',
  'source', 'track', 'canvas', 'portal', 'dialog',
};

const _attributes = {
  'align', 'alt', 'bgcolor', 'border', 'cellpadding', 'cellspacing', 'class', 'color', 'cols', 'colspan',
  'dir', 'face', 'headers', 'height', 'href', 'lang', 'role', 'rowspan', 'scope', 'size', 'span', 'src',
  'start', 'style', 'summary', 'title', 'type', 'valign', 'width',
};

final _fetches = RegExp(r'url\s*\(|expression\s*\(|javascript:|@import|behavior\s*:|-moz-binding', caseSensitive: false);
final _cssUrl = RegExp(r'url\s*\([^)]*\)', caseSensitive: false);
final _cssImport = RegExp(r'@import[^;]*;?', caseSensitive: false);

/// A style attribute without the declarations that fetch or escape the sheet.
String _style(String style) => style
    .split(';')
    .where((d) {
      final property = d.split(':').first.trim().toLowerCase();
      return d.trim().isNotEmpty && !_fetches.hasMatch(d) && property != 'position';
    })
    .map((d) => d.trim())
    .join('; ');

bool _safeLink(String href) {
  final h = href.trim().toLowerCase();
  return h.startsWith('http://') || h.startsWith('https://') || h.startsWith('mailto:');
}

bool isRemote(String src) {
  final s = src.trim().toLowerCase();
  return s.startsWith('http://') || s.startsWith('https://') || s.startsWith('//');
}

class Sanitized {
  Sanitized(this.document, this.remote);
  final dom.Document document;

  /// The remote images, in order; blocked until the reader loads them.
  final List<String> remote;

  String get html => document.outerHtml;
}

/// [html] without anything active. [image] picks what each `<img>` shows: a new `src`, or null for an
/// empty box of the image's declared size; without it every src stays for the caller to resolve.
Sanitized sanitize(String html, {String? Function(String src)? image}) {
  final doc = html_parser.parse(html);
  final remote = <String>[];
  void clean(dom.Node node) {
    for (final child in [...node.nodes]) {
      if (child is dom.Comment) {
        child.remove();
        continue;
      }
      if (child is! dom.Element) continue;
      final tag = child.localName ?? '';
      if (_dropped.contains(tag)) {
        child.remove();
        continue;
      }
      if (!_allowed.contains(tag)) {
        // Unknown elements go, their content stays where they were.
        clean(child);
        final kids = [...child.nodes];
        for (final k in kids) {
          k.remove();
        }
        node.nodes.insertAll(node.nodes.indexOf(child), kids);
        child.remove();
        continue;
      }
      final attrs = child.attributes;
      for (final key in [...attrs.keys]) {
        final name = key.toString().toLowerCase();
        if (!_attributes.contains(name)) attrs.remove(key);
      }
      if (attrs['style'] case final s?) attrs['style'] = _style(s);
      if (tag == 'style') child.text = child.text.replaceAll(_cssImport, '').replaceAll(_cssUrl, 'none');
      if (tag == 'a') {
        final href = attrs['href'];
        if (href == null || !_safeLink(href)) {
          attrs.remove('href');
        } else {
          attrs['target'] = '_blank';
          attrs['rel'] = 'noopener noreferrer';
        }
      } else {
        attrs.remove('href');
      }
      if (tag == 'img') {
        final src = attrs['src'] ?? '';
        final s = src.trim().toLowerCase();
        if (!(isRemote(s) || s.startsWith('cid:') || s.startsWith('data:image/'))) {
          attrs.remove('src');
        } else {
          if (isRemote(s)) remote.add(src.trim());
          if (image != null) {
            final to = image(src.trim());
            if (to != null) {
              attrs['src'] = to;
            } else {
              child.replaceWith(_box(child));
              continue;
            }
          }
        }
      } else {
        attrs.remove('src');
      }
      clean(child);
    }
  }

  clean(doc);
  return Sanitized(doc, remote);
}

/// A blocked image: an empty box of its declared size.
dom.Element _box(dom.Element img) {
  final w = int.tryParse(img.attributes['width'] ?? '');
  final h = int.tryParse(img.attributes['height'] ?? '');
  final box = dom.Element.tag('span');
  box.attributes['class'] = 'blocked-image';
  box.attributes['style'] = [
    'display:inline-block',
    'box-sizing:border-box',
    'vertical-align:top',
    'max-width:100%',
    'width:${w ?? 24}px',
    'height:${h ?? 24}px',
    'border:1px dashed #b8bec6',
    'background:#f3f4f6',
  ].join(';');
  if (img.attributes['alt'] case final alt? when alt.isNotEmpty) box.attributes['title'] = alt;
  return box;
}
