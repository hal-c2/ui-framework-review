//! Text rules of SPEC §3 and §4, written to agree with `corpus/search.py`
//! character for character: Python's `str.isalnum`, `str.split`,
//! `str.splitlines` and `HTMLParser` are the reference, not Rust's own
//! notions of the same things.

use std::cell::{Cell, RefCell};

use html5ever::tendril::StrTendril;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{
    BufferQueue, CharacterTokens, EndTag, StartTag, TagToken, Token, TokenSink, TokenSinkResult, Tokenizer,
    TokenizerOpts,
};
use unicode_general_category::{GeneralCategory as G, get_general_category};

/// Python's `str.isalnum()`: the letter and number categories. Rust's
/// `char::is_alphanumeric` also takes the Other_Alphabetic marks (Arabic
/// vowel signs, Devanagari matras), which would join words Python splits.
pub(crate) fn py_isalnum(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    matches!(
        get_general_category(c),
        G::UppercaseLetter
            | G::LowercaseLetter
            | G::TitlecaseLetter
            | G::ModifierLetter
            | G::OtherLetter
            | G::DecimalNumber
            | G::LetterNumber
            | G::OtherNumber
    )
}

/// Python's `str.isspace()`: Rust's White_Space plus the four information
/// separators Python counts (bidi class B/S).
pub(crate) fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// Python's `" ".join(s.split())`.
pub(crate) fn collapse(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for w in s.split(py_isspace).filter(|w| !w.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    out
}

/// Python's `str.splitlines()` (without the line ends).
pub(crate) fn splitlines(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let brk = matches!(
            c,
            '\n' | '\r' | '\u{0b}' | '\u{0c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        );
        if brk {
            out.push(&s[start..i]);
            let mut next = i + c.len_utf8();
            if c == '\r' && it.peek().is_some_and(|&(_, n)| n == '\n') {
                it.next();
                next += 1;
            }
            start = next;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// The search words of a text: maximal runs of letters and digits, lowercased.
pub fn words(text: &str) -> Vec<String> {
    spans(text).into_iter().map(|(_, _, w)| w).collect()
}

/// (start, end, lowercased word) with code-point offsets into `text`.
fn spans(text: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let mut run: Option<(usize, usize)> = None; // (code-point start, byte start)
    let mut n = 0;
    let mut last_byte = 0;
    for (b, c) in text.char_indices() {
        if py_isalnum(c) {
            if run.is_none() {
                run = Some((n, b));
            }
        } else if let Some((cs, bs)) = run.take() {
            out.push((cs, n, text[bs..b].to_lowercase()));
        }
        n += 1;
        last_byte = b + c.len_utf8();
    }
    if let Some((cs, bs)) = run {
        out.push((cs, n, text[bs..last_byte].to_lowercase()));
    }
    out
}

/// The reference's `CJK` pattern: Hiragana, Katakana, CJK Extension A,
/// the unified and compatibility ideographs, halfwidth Katakana.
pub(crate) fn is_cjk_word(q: &str) -> bool {
    !q.is_empty()
        && q.chars().all(|c| {
            matches!(c,
                '\u{3040}'..='\u{30FF}'
                | '\u{3400}'..='\u{4DBF}'
                | '\u{4E00}'..='\u{9FFF}'
                | '\u{F900}'..='\u{FAFF}'
                | '\u{FF66}'..='\u{FF9F}')
        })
}

/// One query word against one text word.
pub(crate) fn matches(q: &str, w: &str, last: bool, cjk: bool) -> bool {
    if cjk {
        w.contains(q)
    } else if last {
        w.starts_with(q)
    } else {
        w == q
    }
}

/// `[start, end)` code-point ranges of `text` to highlight for the query
/// words `q` (search.py `marks`).
pub fn marks(text: &str, q: &[String]) -> Vec<(usize, usize)> {
    let cjk: Vec<bool> = q.iter().map(|w| is_cjk_word(w)).collect();
    let qlen: Vec<usize> = q.iter().map(|w| w.chars().count()).collect();
    let mut out = Vec::new();
    for (start, end, w) in spans(text) {
        for (i, qw) in q.iter().enumerate() {
            let last = i + 1 == q.len();
            if matches(qw, &w, last, cjk[i]) {
                if cjk[i] {
                    let byte = w.find(qw.as_str()).unwrap_or(0);
                    let k = w[..byte].chars().count();
                    out.push((start + k, start + k + qlen[i]));
                } else if last {
                    out.push((start, start + qlen[i]));
                } else {
                    out.push((start, end));
                }
                break;
            }
        }
    }
    out
}

/// [`marks`] in UTF-16 code units, for Qt strings.
pub fn marks_utf16(text: &str, q: &[String]) -> Vec<(usize, usize)> {
    let mut at = Vec::with_capacity(text.len() + 1); // code point -> UTF-16 offset
    let mut u = 0;
    for c in text.chars() {
        at.push(u);
        u += c.len_utf16();
    }
    at.push(u);
    let map = |i: usize| at[i.min(at.len() - 1)];
    marks(text, q).into_iter().map(|(s, e)| (map(s), map(e))).collect()
}

/// The row's one-line preview: no quoted lines, no attribution line,
/// whitespace collapsed, at most 140 characters.
pub fn snippet(text: &str) -> String {
    let keep: Vec<&str> = splitlines(text)
        .into_iter()
        .filter(|l| {
            let quoted = l.trim_start_matches(py_isspace).starts_with('>');
            let s = l.trim_matches(py_isspace);
            let attribution = s.starts_with("On ") && s[3..].ends_with(" wrote:");
            !quoted && !attribution
        })
        .collect();
    collapse(&keep.join(" ")).chars().take(140).collect()
}

/// The subject without its reply and forward prefixes:
/// `^\s*((re|fwd?|aw|sv|vs)\s*:\s*)+`, case-insensitive.
pub fn strip_prefix(subject: &str) -> String {
    let chars: Vec<char> = subject.chars().collect();
    let ws = |mut i: usize| {
        while i < chars.len() && py_isspace(chars[i]) {
            i += 1;
        }
        i
    };
    // Python's re.IGNORECASE folds U+017F LONG S into s; the other letters
    // here have no such cousins.
    let eq = |c: char, l: char| c.to_ascii_lowercase() == l || (l == 's' && c == '\u{17F}');
    let token = |i: usize| -> Option<usize> {
        for t in ["re", "fwd", "fw", "aw", "sv", "vs"] {
            let n = t.len();
            if i + n <= chars.len() && t.chars().zip(&chars[i..i + n]).all(|(l, &c)| eq(c, l)) {
                let j = ws(i + n);
                if j < chars.len() && chars[j] == ':' {
                    return Some(ws(j + 1));
                }
            }
        }
        None
    };
    let mut i = ws(0);
    let mut matched = false;
    while let Some(j) = token(i) {
        i = j;
        matched = true;
    }
    if matched { chars[i..].iter().collect() } else { subject.to_string() }
}

#[derive(Default)]
struct TextSink {
    out: RefCell<String>,
    skip: Cell<u32>,
}

const SKIP: [&str; 6] = ["head", "style", "script", "template", "noscript", "title"];
const BLOCK: [&str; 16] =
    ["p", "div", "br", "tr", "li", "h1", "h2", "h3", "h4", "h5", "h6", "table", "blockquote", "hr", "td", "th"];

impl TextSink {
    fn tag(&self, name: &str, start: bool) {
        if SKIP.contains(&name) {
            if start {
                self.skip.set(self.skip.get() + 1);
            } else if self.skip.get() > 0 {
                self.skip.set(self.skip.get() - 1);
            }
        }
        self.out.borrow_mut().push(if BLOCK.contains(&name) { '\n' } else { ' ' });
    }
}

impl TokenSink for TextSink {
    type Handle = ();

    fn process_token(&self, token: Token, _line: u64) -> TokenSinkResult<()> {
        match token {
            CharacterTokens(t) => {
                if self.skip.get() == 0 {
                    self.out.borrow_mut().push_str(&t);
                }
            }
            TagToken(tag) => {
                let name: &str = &tag.name;
                match tag.kind {
                    StartTag => {
                        self.tag(name, true);
                        // Python's handle_startendtag is start then end.
                        if tag.self_closing {
                            self.tag(name, false);
                        } else {
                            // The elements Python's HTMLParser reads as raw text.
                            match name {
                                "script" | "style" | "xmp" | "iframe" | "noembed" | "noframes" => {
                                    return TokenSinkResult::RawData(RawKind::Rawtext);
                                }
                                "textarea" | "title" => return TokenSinkResult::RawData(RawKind::Rcdata),
                                _ => {}
                            }
                        }
                    }
                    EndTag => self.tag(name, false),
                }
            }
            _ => {}
        }
        TokenSinkResult::Continue
    }
}

/// The text of an HTML body (search.py `html_text`): head, style, script,
/// template, noscript and title left out, every tag a word break, block
/// tags line breaks, entities decoded, each line's whitespace collapsed,
/// empty lines dropped.
pub fn html_text(html: &str) -> String {
    let tok = Tokenizer::new(TextSink::default(), TokenizerOpts::default());
    let input = BufferQueue::default();
    input.push_back(StrTendril::from(html));
    let _ = tok.feed(&input);
    tok.end();
    let raw = tok.sink.out.take();
    let lines: Vec<String> = splitlines(&raw).into_iter().map(collapse).filter(|l| !l.is_empty()).collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes() {
        assert_eq!(strip_prefix("Re: Re: hi"), "hi");
        assert_eq!(strip_prefix("  FWD : aw:Sv: x"), "x");
        assert_eq!(strip_prefix("Fw: x"), "x");
        assert_eq!(strip_prefix("Re hi"), "Re hi");
        assert_eq!(strip_prefix("Report: Re: x"), "Report: Re: x");
        assert_eq!(strip_prefix("  plain"), "  plain");
        assert_eq!(strip_prefix("re:"), "");
    }

    #[test]
    fn words_and_marks() {
        assert_eq!(words("Þórður's 請求書-2026_x"), ["þórður", "s", "請求書", "2026", "x"]);
        let q = words("quarterly r");
        assert_eq!(marks("Quarterly report: Q3", &q), [(0, 9), (10, 11)]);
        let q = words("請求");
        assert_eq!(marks("ご請求書", &q), [(1, 3)]);
        assert_eq!(marks_utf16("🎉 ご請求書", &q), [(4, 6)]);
    }

    #[test]
    fn html() {
        let t = html_text(
            "<!DOCTYPE html><html><head><title>T</title><style>p{}</style></head>\
             <body><p>A&amp;B&nbsp;c</p><script>x<y</script><div>d<b>e</b>f</div></body></html>",
        );
        assert_eq!(t, "A&B c\nd e f");
    }
}
