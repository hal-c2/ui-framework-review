//! The text the qt entry formats through QLocale and QRegularExpression,
//! written out in Rust: qtbridge exposes neither, so dates, sizes and the
//! plain-text body are made here and the QML only shows them.

use serde_json::{Value, json};

struct Utc {
    y: u32,
    m: u32,
    d: u32,
    hh: u32,
    mm: u32,
}

fn utc(ts: i64) -> Utc {
    // `2026-11-27T12:00:00Z`
    let s = mailstore::format_utc(ts);
    let n = |a: usize, b: usize| s.get(a..b).and_then(|x| x.parse().ok()).unwrap_or(0);
    Utc { y: n(0, 4), m: n(5, 7), d: n(8, 10), hh: n(11, 13), mm: n(14, 16) }
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

fn month(m: u32) -> &'static str {
    MONTHS[(m.clamp(1, 12) - 1) as usize]
}

/// The list row's date (SPEC §2): the time today, the day this year, else the full date.
pub fn date_text(ts: i64, ja: bool) -> String {
    let (t, now) = (utc(ts), utc(mailstore::NOW));
    if (t.y, t.m, t.d) == (now.y, now.m, now.d) {
        format!("{:02}:{:02}", t.hh, t.mm)
    } else if t.y == now.y {
        if ja { format!("{}月{}日", t.m, t.d) } else { format!("{} {}", month(t.m), t.d) }
    } else {
        format!("{:04}-{:02}-{:02}", t.y, t.m, t.d)
    }
}

/// The open message's header date: `MMM d, yyyy, HH:mm`, `yyyy年M月d日 H:mm`.
pub fn header_date(ts: i64, ja: bool) -> String {
    let t = utc(ts);
    if ja {
        format!("{}年{}月{}日 {}:{:02}", t.y, t.m, t.d, t.hh, t.mm)
    } else {
        format!("{} {}, {}, {:02}:{:02}", month(t.m), t.d, t.y, t.hh, t.mm)
    }
}

/// SI sizes with one decimal, QLocale::formattedDataSize's SI form.
pub fn format_size(bytes: usize) -> String {
    if bytes < 1000 {
        return format!("{bytes} bytes");
    }
    const UNITS: [&str; 5] = ["kB", "MB", "GB", "TB", "PB"];
    let mut v = bytes as f64;
    let mut k = 0;
    while v >= 1000.0 && k < UNITS.len() {
        v /= 1000.0;
        k += 1;
    }
    format!("{v:.1} {}", UNITS[k - 1])
}

/// The attachment chip's icon (SPEC §4).
pub fn file_icon(mime: &str, name: &str) -> &'static str {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    if mime.starts_with("image/") {
        "file-image"
    } else if mime == "application/pdf" {
        "file-pdf"
    } else if mime == "text/calendar" || ext == "ics" {
        "file-calendar"
    } else if mime == "text/csv" || ext == "csv" {
        "file-table"
    } else if mime.contains("zip") {
        "file-zip"
    } else if mime.starts_with("text/") {
        "file-text"
    } else {
        "file"
    }
}

/// Python's `str.splitlines()`: every line boundary Unicode knows.
pub fn split_lines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut it = text.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let end = match c {
            '\r' => {
                if let Some(&(_, '\n')) = it.peek() {
                    it.next();
                    i + 2
                } else {
                    i + 1
                }
            }
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}' => i + c.len_utf8(),
            _ => continue,
        };
        out.push(&text[start..i]);
        start = end;
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

fn escape(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

/// The end of a link starting at `at` (the qt entry's
/// `https?://[^\s<>"]+[^\s<>".,;:!?)\]]|mailto:[^\s<>"]+`), if one does.
fn link_end(line: &str, at: usize) -> Option<usize> {
    let rest = &line[at..];
    let (prefix, mailto) = if rest.starts_with("https://") {
        (8, false)
    } else if rest.starts_with("http://") {
        (7, false)
    } else if rest.starts_with("mailto:") {
        (7, true)
    } else {
        return None;
    };
    let body = &rest[prefix..];
    let run = &body[..body.find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"')).unwrap_or(body.len())];
    if mailto {
        return (!run.is_empty()).then_some(at + prefix + run.len());
    }
    // Greedy: the longest run of two or more that ends on a non-punctuation character.
    let end = run
        .char_indices()
        .rev()
        .find(|&(i, c)| i > 0 && !matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']'))
        .map(|(i, c)| i + c.len_utf8())?;
    Some(at + prefix + end)
}

/// The line, escaped, its links made links.
pub fn linkify(line: &str) -> String {
    let mut out = String::new();
    let mut from = 0;
    let mut i = 0;
    while i < line.len() {
        if let Some(end) = link_end(line, i) {
            escape(&line[from..i], &mut out);
            let mut u = String::new();
            escape(&line[i..end], &mut u);
            out.push_str(&format!("<a href=\"{u}\">{u}</a>"));
            from = end;
            i = end;
        } else {
            i += line[i..].chars().next().map_or(1, char::len_utf8);
        }
    }
    escape(&line[from..], &mut out);
    out
}

/// The body as paragraphs (SPEC §4): {text (escaped, links), level (quote depth), plain}.
pub fn plain_blocks(text: &str, flowed: bool) -> Vec<Value> {
    let mut lines: Vec<String> = Vec::new();
    for l in split_lines(text) {
        // RFC 3676: a line ending in a space continues on the next.
        match lines.last_mut() {
            Some(last) if flowed && last.ends_with(' ') && last != "-- " => last.push_str(l),
            _ => lines.push(l.to_string()),
        }
    }
    lines
        .iter()
        .map(|line| {
            let mut level = 0;
            let mut i = 0;
            for c in line.chars() {
                if c == '>' {
                    level += 1;
                } else if !(level > 0 && c == ' ') {
                    break;
                }
                i += c.len_utf8();
            }
            let t = if level > 0 { &line[i..] } else { &line[..] };
            json!({"text": linkify(t), "level": level, "plain": t})
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_stop_before_punctuation() {
        assert_eq!(
            linkify("see https://a.example/x). & <b>"),
            "see <a href=\"https://a.example/x\">https://a.example/x</a>). &amp; &lt;b&gt;"
        );
        assert_eq!(linkify("mailto:a@b.c."), "<a href=\"mailto:a@b.c.\">mailto:a@b.c.</a>");
        assert_eq!(linkify("http:// x"), "http:// x");
    }

    #[test]
    fn lines_split_like_python() {
        assert_eq!(split_lines("a\r\nb\rc\n\nd\u{2028}e\n"), ["a", "b", "c", "", "d", "e"]);
        assert_eq!(split_lines("a\n\n"), ["a", ""]);
    }

    #[test]
    fn dates_and_sizes() {
        assert_eq!(date_text(mailstore::NOW - 3600, false), "11:00");
        assert_eq!(date_text(mailstore::NOW - 86_400 * 30, true), "10月28日");
        assert_eq!(date_text(mailstore::NOW - 86_400 * 30, false), "Oct 28");
        assert_eq!(header_date(mailstore::NOW, false), "Nov 27, 2026, 12:00");
        assert_eq!(header_date(mailstore::NOW, true), "2026年11月27日 12:00");
        assert_eq!(format_size(999), "999 bytes");
        assert_eq!(format_size(1234), "1.2 kB");
        assert_eq!(format_size(2_500_000), "2.5 MB");
    }

    #[test]
    fn quotes_count_levels() {
        let b = plain_blocks("> > a\n>b\nc ", false);
        assert_eq!(b[0]["level"], 2);
        assert_eq!(b[0]["plain"], "a");
        assert_eq!(b[1]["level"], 1);
        assert_eq!(b[2]["level"], 0);
        assert_eq!(plain_blocks("a \nb\n-- \nsig", true).len(), 3);
    }
}
