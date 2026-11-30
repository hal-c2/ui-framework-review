//! What the window writes: dates, sizes, the plain view's paragraphs, the
//! search highlight and the avatar colour (SPEC §2, §4, §6). The same
//! rules as `ljos/logic/view.ts` and `mail.ts`, in Rust.

/// The corpus's "now" in milliseconds (SPEC §1): never the clock.
pub const NOW_MS: i64 = mailstore::NOW * 1000;

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
// 1970-01-01 was a Thursday.
const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
const DAYS_JA: [&str; 7] = ["木", "金", "土", "日", "月", "火", "水"];

/// A UTC civil date and time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Civil {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
}

/// Days-from-civil inverted (Howard Hinnant's algorithm), in UTC.
pub fn civil(ms: i64) -> Civil {
    let days = ms.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let secs = (ms - days * 86_400_000) / 1000;
    Civil { year: yoe + era * 400 + i64::from(month <= 2), month, day, hour: secs / 3600, minute: (secs / 60) % 60 }
}

fn weekday(ms: i64) -> usize {
    // rem_euclid of 7 is 0..7, so the cast cannot lose anything.
    ms.div_euclid(86_400_000).rem_euclid(7) as usize
}

fn is_ja(lang: &str) -> bool {
    lang.starts_with("ja")
}

/// The list row's date: `14:05` today, `Nov 26` (`11月26日`) this year,
/// `2025-03-01` before.
pub fn row_date(ms: i64, lang: &str) -> String {
    let d = civil(ms);
    let n = civil(NOW_MS);
    if (d.year, d.month, d.day) == (n.year, n.month, n.day) {
        format!("{:02}:{:02}", d.hour, d.minute)
    } else if d.year == n.year {
        if is_ja(lang) { format!("{}月{}日", d.month, d.day) } else { format!("{} {}", month(d), d.day) }
    } else {
        format!("{}-{:02}-{:02}", d.year, d.month, d.day)
    }
}

fn month(d: Civil) -> &'static str {
    MONTHS[(d.month - 1).clamp(0, 11) as usize]
}

/// The header's date and time.
pub fn long_date(ms: i64, lang: &str) -> String {
    let d = civil(ms);
    let w = weekday(ms);
    if is_ja(lang) {
        format!("{}年{}月{}日({}) {:02}:{:02}", d.year, d.month, d.day, DAYS_JA[w], d.hour, d.minute)
    } else {
        format!("{}, {} {}, {}, {:02}:{:02}", DAYS[w], month(d), d.day, d.year, d.hour, d.minute)
    }
}

/// The date the composer's quote line names.
pub fn quote_date(ms: i64, lang: &str) -> String {
    let d = civil(ms);
    if is_ja(lang) {
        format!("{}年{}月{}日 {:02}:{:02}", d.year, d.month, d.day, d.hour, d.minute)
    } else {
        format!("{} {}, {} at {:02}:{:02}", month(d), d.day, d.year, d.hour, d.minute)
    }
}

/// `12,012`.
pub fn grouped(n: f64) -> String {
    let s = format!("{}", js_round(n) as i64);
    let (sign, digits) = s.strip_prefix('-').map_or(("", s.as_str()), |d| ("-", d));
    let mut out = String::from(sign);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `Math.round`: halves go up.
fn js_round(n: f64) -> f64 {
    (n + 0.5).floor()
}

/// One decimal as JavaScript writes `Math.round(x * 10) / 10`: `1.5`, `2`.
fn one_decimal(x: f64) -> String {
    let tenths = js_round(x * 10.0) as i64;
    if tenths % 10 == 0 { format!("{}", tenths / 10) } else { format!("{}.{}", tenths / 10, tenths % 10) }
}

/// `1.2 MB`: English and Japanese write sizes alike.
pub fn size_text(n: f64) -> String {
    if n < 1024.0 {
        return format!("{n} B");
    }
    if n < 1024.0 * 1024.0 {
        let k = n / 1024.0;
        return if k < 10.0 { format!("{} KB", one_decimal(k)) } else { format!("{} KB", grouped(k)) };
    }
    let mb = n / (1024.0 * 1024.0);
    if mb < 10.0 { format!("{} MB", one_decimal(mb)) } else { format!("{} MB", grouped(mb)) }
}

/// The type as a card writes it: the subtype, `TXT` for plain text,
/// `ICS` for a calendar, `FILE` for a vendor type.
pub fn type_text(mime: &str) -> String {
    let sub = mime.split_once('/').map_or(mime, |(_, s)| s).to_uppercase();
    match sub.as_str() {
        "PLAIN" => "TXT".into(),
        "CALENDAR" => "ICS".into(),
        s if s.starts_with("VND.") => "FILE".into(),
        _ => sub,
    }
}

/// Which file icon a card draws.
pub fn icon_of(mime: &str, name: &str) -> &'static str {
    let lower = name.to_lowercase();
    if mime.starts_with("image/") {
        "image"
    } else if mime == "application/pdf" || lower.ends_with(".pdf") {
        "pdf"
    } else if mime == "text/calendar" || lower.ends_with(".ics") {
        "calendar"
    } else if mime == "text/csv" || lower.ends_with(".csv") {
        "table"
    } else if mime.starts_with("text/") {
        "text"
    } else if mime == "application/zip" || lower.ends_with(".zip") {
        "zip"
    } else {
        "file"
    }
}

/// The image types the card shows as a picture and the preview opens.
pub fn shows_image(mime: &str) -> bool {
    matches!(mime, "image/png" | "image/jpeg" | "image/gif" | "image/webp" | "image/bmp")
}

/// `& < >` escaped for styled and rich text.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
    out
}

/// The links of one line (`\bhttps?://…`, trailing punctuation left out),
/// as `<a>`, and the rest escaped.
pub fn linkify(line: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    let mut i = 0;
    while i < line.len() {
        let rest = &line[i..];
        let start = rest.starts_with("http://") || rest.starts_with("https://");
        let boundary = line[..i].chars().next_back().is_none_or(|c| !is_word(c));
        if start && boundary {
            let scheme = if rest.starts_with("https://") { 8 } else { 7 };
            let run = rest.find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"')).unwrap_or(rest.len());
            // `[^\s<>"]+` then one char outside the trailing set: back off
            // the trailing punctuation, keeping at least one char after the
            // scheme.
            let mut end = run;
            while end > scheme {
                let c = rest[..end].chars().next_back().unwrap_or(' ');
                if matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '\'') {
                    end -= c.len_utf8();
                } else {
                    break;
                }
            }
            if end > scheme {
                let url = &rest[..end];
                out.push_str(&escape(&line[at..i]));
                let e = escape(url);
                out.push_str(&format!("<a href=\"{e}\">{e}</a>"));
                i += end;
                at = i;
                continue;
            }
        }
        i += rest.chars().next().map_or(1, char::len_utf8);
    }
    out.push_str(&escape(&line[at..]));
    out
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// One paragraph of the plain view: its quote depth and styled text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Para {
    pub level: usize,
    pub text: String,
}

/// The body as paragraphs: runs of lines at one quote depth, broken at
/// empty lines, each line's `>` marks taken off and its links made links.
pub fn paragraphs(text: &str) -> Vec<Para> {
    let mut out = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    let mut level = 0;
    let flush = |lines: &mut Vec<String>, out: &mut Vec<Para>, level: usize| {
        if !lines.is_empty() {
            out.push(Para { level, text: lines.join("<br>") });
            lines.clear();
        }
    };
    for raw in text.split('\n') {
        let (depth, body) = quote_marks(raw);
        if depth != level {
            flush(&mut lines, &mut out, level);
            level = depth;
        }
        if body.trim().is_empty() {
            flush(&mut lines, &mut out, level);
            continue;
        }
        lines.push(linkify(body));
    }
    flush(&mut lines, &mut out, level);
    out
}

/// `^((?:\s*>)*)\s?(.*)$`: how many `>` lead the line, and what follows
/// them and one optional space.
fn quote_marks(line: &str) -> (usize, &str) {
    let mut depth = 0;
    let mut end = 0;
    loop {
        let rest = &line[end..];
        let trimmed = rest.trim_start();
        if let Some(after) = trimmed.strip_prefix('>') {
            depth += 1;
            end = line.len() - after.len();
        } else {
            break;
        }
    }
    let rest = &line[end..];
    let body = rest.strip_prefix(|c: char| c.is_whitespace()).unwrap_or(rest);
    (depth, body)
}

/// `text` with its search matches on `background`, as rich text, or ""
/// when the query's words are nowhere in it.
pub fn highlight(text: &str, query: &str, background: &str) -> String {
    let q = mailstore::words(query);
    if q.is_empty() {
        return String::new();
    }
    let ranges = mailstore::marks(text, &q);
    if ranges.is_empty() {
        return String::new();
    }
    marked(text, &ranges, background)
}

/// `ranges` are code-point offsets, in order; one that starts inside the
/// last is skipped.
pub fn marked(text: &str, ranges: &[(usize, usize)], background: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let slice = |a: usize, b: usize| -> String { chars[a.min(chars.len())..b.min(chars.len())].iter().collect() };
    let mut out = String::from("<span style=\"white-space:pre\">");
    let mut at = 0;
    for &(start, end) in ranges {
        if start < at {
            continue;
        }
        out.push_str(&escape(&slice(at, start)));
        out.push_str(&format!("<span style=\"background-color:{background}\">{}</span>", escape(&slice(start, end))));
        at = end;
    }
    out.push_str(&escape(&slice(at, chars.len())));
    out.push_str("</span>");
    out
}

/// The avatar's fill: HSL(crc32(address) mod 360, 45 %, 42 %).
pub fn avatar_color(addr: &str) -> String {
    let h = f64::from(mailstore::avatar_hue(addr));
    let (s, l) = (0.45, 0.42);
    let c = (1.0 - (2.0 * l - 1.0f64).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let hex = |v: f64| format!("{:02x}", js_round((v + m) * 255.0) as u8);
    format!("#{}{}{}", hex(r), hex(g), hex(b))
}

/// A blocked image: an empty box of its declared size, edged so it shows.
pub fn box_url(w: u32, h: u32) -> String {
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}'><rect x='0.5' y='0.5' width='{}' height='{}' fill='%23f1f3f5' stroke='%23b8bec6'/></svg>",
        f64::from(w) - 1.0,
        f64::from(h) - 1.0
    );
    format!("data:image/svg+xml,{}", svg.replace('<', "%3C").replace('>', "%3E").replace(' ', "%20"))
}

/// Bytes as a `data:` URL.
pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", base64(bytes))
}

/// Standard base64 with padding.
pub fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(A[(n >> 18) as usize & 63] as char);
        out.push(A[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { A[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { A[n as usize & 63] as char } else { '=' });
    }
    out
}

/// A name from a message (an attachment's filename) as one file in the
/// directory it is saved to: the sender chose it, so control characters
/// go, only its last path part is kept, and a name that is no file
/// becomes `attachment`.
pub fn file_name(name: &str) -> String {
    let clean: String = name.chars().filter(|c| !c.is_control() || *c > '\u{9f}').collect();
    let clean: String = clean.chars().filter(|&c| c > '\u{1f}' && c != '\u{7f}').collect();
    let last = clean.rsplit(['/', '\\']).next().unwrap_or("");
    if last.is_empty() || last == "." || last == ".." { "attachment".into() } else { last.into() }
}

/// As many names as fit one header line (about 64 characters), and how
/// many are left for "+ n more".
pub fn fit(all: &[String]) -> (String, usize) {
    let mut kept: Vec<&str> = Vec::new();
    let mut used = 0;
    for n in all {
        let len = n.encode_utf16().count();
        if !kept.is_empty() && used + len + 2 > 64 {
            break;
        }
        kept.push(n);
        used += len + 2;
    }
    (kept.join(", "), all.len() - kept.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates_read_the_corpus_now() {
        assert_eq!(civil(NOW_MS), Civil { year: 2026, month: 11, day: 27, hour: 12, minute: 0 });
        assert_eq!(long_date(NOW_MS, "en"), "Fri, Nov 27, 2026, 12:00");
        assert_eq!(long_date(NOW_MS, "ja"), "2026年11月27日(金) 12:00");
        assert_eq!(quote_date(NOW_MS, "en"), "Nov 27, 2026 at 12:00");
    }

    #[test]
    fn a_row_date_has_three_forms() {
        assert_eq!(row_date(NOW_MS - 3_600_000, "en"), "11:00");
        assert_eq!(row_date(NOW_MS - 86_400_000, "en"), "Nov 26");
        assert_eq!(row_date(NOW_MS - 86_400_000, "ja"), "11月26日");
        assert_eq!(row_date(NOW_MS - 400 * 86_400_000, "en"), "2025-10-23");
    }

    #[test]
    fn sizes_and_counts_are_written_as_the_scripts_wrote_them() {
        assert_eq!(size_text(512.0), "512 B");
        assert_eq!(size_text(1536.0), "1.5 KB");
        assert_eq!(size_text(2048.0), "2 KB");
        assert_eq!(size_text(20.0 * 1024.0 * 1024.0), "20 MB");
        assert_eq!(size_text(1_250_000.0 * 1024.0), "1,221 MB");
        assert_eq!(grouped(12_012.0), "12,012");
        assert_eq!(grouped(0.0), "0");
    }

    #[test]
    fn a_card_names_its_type_and_icon() {
        assert_eq!(type_text("text/plain"), "TXT");
        assert_eq!(type_text("text/calendar"), "ICS");
        assert_eq!(type_text("application/vnd.ms-excel"), "FILE");
        assert_eq!(type_text("application/pdf"), "PDF");
        assert_eq!(icon_of("application/octet-stream", "Report.PDF"), "pdf");
        assert_eq!(icon_of("text/csv", "x"), "table");
        assert_eq!(icon_of("application/x-tar", "a.tar"), "file");
    }

    #[test]
    fn paragraphs_follow_the_quote_depth_and_link_urls() {
        let p = paragraphs("Hi,\nsee https://example.com/a.\n\n> quoted\n>> deeper\nback");
        assert_eq!(
            p,
            vec![
                Para { level: 0, text: "Hi,<br>see <a href=\"https://example.com/a\">https://example.com/a</a>.".into() },
                Para { level: 1, text: "quoted".into() },
                Para { level: 2, text: "deeper".into() },
                Para { level: 0, text: "back".into() },
            ]
        );
        assert_eq!(linkify("a<b> http://x"), "a&lt;b&gt; <a href=\"http://x\">http://x</a>");
        assert_eq!(linkify("xhttp://no"), "xhttp://no");
    }

    #[test]
    fn a_highlight_marks_code_points() {
        assert_eq!(highlight("Þórður", "zzz", "#fff"), "");
        let h = highlight("Re: Quarterly report", "quarterly", "#fff0a0");
        assert_eq!(
            h,
            "<span style=\"white-space:pre\">Re: <span style=\"background-color:#fff0a0\">Quarterly</span> report</span>"
        );
    }

    #[test]
    fn saved_names_keep_their_last_part() {
        assert_eq!(file_name("../../etc/passwd"), "passwd");
        assert_eq!(file_name("a\\b.txt"), "b.txt");
        assert_eq!(file_name(".\t."), "..".replace("..", "attachment"));
        assert_eq!(file_name(""), "attachment");
    }

    #[test]
    fn base64_pads() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
    }

    #[test]
    fn an_avatar_colour_is_hsl() {
        let c = avatar_color("ada@example.com");
        assert_eq!(c.len(), 7);
        assert!(c.starts_with('#'));
    }

    #[test]
    fn names_fit_one_line() {
        let all: Vec<String> = (0..10).map(|i| format!("Person Number {i}")).collect();
        let (shown, more) = fit(&all);
        assert_eq!(shown, "Person Number 0, Person Number 1, Person Number 2");
        assert_eq!(more, 7);
    }
}
