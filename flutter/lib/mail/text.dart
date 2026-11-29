// Words, body text and snippets, as SPEC §3 and §4 define them (corpus/search.py is the reference).
import 'package:html/dom.dart' as dom;
import 'package:html/parser.dart' as html_parser;

/// A word is a maximal run of Unicode letters and digits.
final _word = RegExp(r'[\p{L}\p{N}]+', unicode: true);

/// Han, Hiragana, Katakana (with the prolonged sound mark) and their halfwidth forms:
/// a query word made only of these matches as a substring (Japanese has no spaces).
final _cjk = RegExp(r'^[぀-ヿ㐀-䶿一-鿿豈-﫿ｦ-ﾟ]+$');

final _prefix = RegExp(r'^\s*((re|fwd?|aw|sv|vs)\s*:\s*)+', caseSensitive: false);
final _wrote = RegExp(r'^On .* wrote:$');

List<String> words(String text) => [for (final m in _word.allMatches(text)) m[0]!.toLowerCase()];

/// Every word with its [start, end) in UTF-16 code units.
Iterable<(int, int, String)> spans(String text) =>
    _word.allMatches(text).map((m) => (m.start, m.end, m[0]!.toLowerCase()));

bool isCjk(String q) => _cjk.hasMatch(q);

/// Whether query word [q] matches word [w]; the last query word matches as a prefix.
bool wordMatches(String q, String w, bool last) {
  if (isCjk(q)) return w.contains(q);
  return last ? w.startsWith(q) : w == q;
}

/// The subject without its `Re:` / `Fwd:` / `AW:` prefixes.
String bareSubject(String subject) => subject.replaceFirst(_prefix, '');

/// The first 140 characters of [text], whitespace collapsed, quotes and the "On … wrote:" line left out.
String snippetOf(String text) {
  final keep = text
      .split('\n')
      .where((l) => !l.trimLeft().startsWith('>') && !_wrote.hasMatch(l.trim()));
  final flat = keep.join(' ').split(RegExp(r'\s+')).where((s) => s.isNotEmpty).join(' ');
  final runes = flat.runes;
  return runes.length <= 140 ? flat : String.fromCharCodes(runes.take(140));
}

const _skip = {'head', 'style', 'script', 'template', 'noscript', 'title'};
const _block = {
  'p', 'div', 'br', 'tr', 'li', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'table', 'blockquote', 'hr', 'td', 'th', //
};

/// The text of an HTML body: `<body>` without head, style, script, template and noscript, entities decoded,
/// every tag a word break and block elements line breaks.
String htmlText(String html) {
  final doc = html_parser.parse(html);
  final out = StringBuffer();
  void walk(dom.Node node) {
    if (node is dom.Text) {
      out.write(node.data);
      return;
    }
    if (node is dom.Element) {
      final tag = node.localName ?? '';
      if (_skip.contains(tag)) return;
      final sep = _block.contains(tag) ? '\n' : ' ';
      out.write(sep);
      node.nodes.forEach(walk);
      out.write(sep);
      return;
    }
    node.nodes.forEach(walk);
  }

  final body = doc.body;
  if (body != null) walk(body);
  return out
      .toString()
      .split('\n')
      .map((l) => l.split(RegExp(r'\s+')).where((s) => s.isNotEmpty).join(' '))
      .where((l) => l.isNotEmpty)
      .join('\n');
}
