//! SPEC §4: a newsletter laid out for 600 px is scaled down evenly to the
//! 516 px the reading pane gives its HTML text (540 px less the sheet's
//! 12 px insets), so nothing is cut off and nothing scrolls sideways.
//!
//! The input is the sanitiser's output, html5ever's serialisation: tag and
//! attribute names in lower case, every value double-quoted with `"` and `<`
//! escaped, so a quote-aware scan finds each tag's end.

/// The HTML text's width in the reading pane.
pub const WIDTH: f64 = 516.0;

/// Elements whose declared width sets the layout's width.
const SIZED: &[&str] = &["table", "td", "th", "img", "div", "col", "p", "center"];
/// Attributes that hold pixel lengths.
const LENGTH_ATTRS: &[&str] = &["width", "height", "cellpadding", "cellspacing", "hspace", "vspace"];
/// CSS properties whose pixel lengths scale with the layout (font sizes do not).
const LENGTH_PROPS: &[&str] = &[
    "width", "height", "min-width", "max-width", "min-height", "max-height", "padding", "padding-top",
    "padding-right", "padding-bottom", "padding-left", "margin", "margin-top", "margin-right", "margin-bottom",
    "margin-left",
];

struct Tag<'a> {
    name: &'a str,
    attrs: Vec<(&'a str, String)>,
    self_closing: bool,
}

/// The HTML with every fixed length scaled by `width / widest`, when the
/// widest fixed width is over `width`; otherwise the HTML unchanged.
pub fn fit(html: &str, width: f64) -> String {
    let widest = tags(html).filter_map(|(_, t)| declared_width(&t)).fold(0.0, f64::max);
    if widest <= width {
        return html.to_string();
    }
    let f = width / widest;
    let mut out = String::with_capacity(html.len());
    let mut at = 0;
    for ((start, end), mut t) in tags(html) {
        out.push_str(&html[at..start]);
        for (name, value) in &mut t.attrs {
            if LENGTH_ATTRS.contains(name) {
                if let Some(px) = px_number(value) {
                    *value = scaled(px, f);
                }
            } else if *name == "style" {
                *value = scale_style(value, f);
            }
        }
        out.push('<');
        out.push_str(t.name);
        for (name, value) in &t.attrs {
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            out.push_str(&value.replace('"', "&quot;"));
            out.push('"');
        }
        out.push_str(if t.self_closing { "/>" } else { ">" });
        at = end;
    }
    out.push_str(&html[at..]);
    out
}

fn scaled(px: f64, f: f64) -> String {
    format!("{}", (px * f).floor().max(if px > 0.0 { 1.0 } else { 0.0 }))
}

/// `280` or `280px`; not `100%`.
fn px_number(v: &str) -> Option<f64> {
    let v = v.trim();
    let n = v.strip_suffix("px").unwrap_or(v).trim();
    n.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0)
}

fn declared_width(t: &Tag<'_>) -> Option<f64> {
    if !SIZED.contains(&t.name) {
        return None;
    }
    let attr = t.attrs.iter().find(|(n, _)| *n == "width").and_then(|(_, v)| px_number(v));
    let style = t.attrs.iter().find(|(n, _)| *n == "style").and_then(|(_, v)| {
        declarations(v)
            .filter(|(p, _)| *p == "width" || *p == "min-width")
            .filter_map(|(_, v)| px_number(&v.replace("!important", "")))
            .reduce(f64::max)
    });
    match (attr, style) {
        (Some(a), Some(s)) => Some(a.max(s)),
        (a, s) => a.or(s),
    }
}

fn declarations(style: &str) -> impl Iterator<Item = (String, &str)> {
    style.split(';').filter_map(|d| {
        let (p, v) = d.split_once(':')?;
        Some((p.trim().to_ascii_lowercase(), v))
    })
}

fn scale_style(style: &str, f: f64) -> String {
    let mut out = Vec::new();
    for d in style.split(';') {
        match d.split_once(':') {
            Some((p, v)) if LENGTH_PROPS.contains(&p.trim().to_ascii_lowercase().as_str()) => {
                out.push(format!("{p}:{}", scale_px_tokens(v, f)));
            }
            _ => out.push(d.to_string()),
        }
    }
    out.join(";")
}

/// Every `<number>px` in a CSS value, scaled.
fn scale_px_tokens(v: &str, f: f64) -> String {
    let mut out = String::with_capacity(v.len());
    let b = v.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let starts = c.is_ascii_digit() && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'.'));
        if starts {
            let s = i;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            let num = &v[s..i];
            if v[i..].to_ascii_lowercase().starts_with("px")
                && let Ok(n) = num.parse::<f64>()
            {
                out.push_str(&scaled(n, f));
                out.push_str("px");
                i += 2;
            } else {
                out.push_str(num);
            }
        } else {
            let ch = v[i..].chars().next().unwrap_or(' ');
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

/// The start tags, with their byte spans.
fn tags(html: &str) -> impl Iterator<Item = ((usize, usize), Tag<'_>)> {
    let mut at = 0;
    std::iter::from_fn(move || {
        loop {
            let rel = html[at..].find('<')?;
            let start = at + rel;
            let rest = &html[start + 1..];
            if !rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
                at = start + 1;
                continue;
            }
            let (tag, len) = parse_tag(rest)?;
            at = start + 1 + len;
            return Some(((start, at), tag));
        }
    })
}

/// Parses `name attr="v" …>` (the text after `<`); the tag and its length
/// including the closing `>`.
fn parse_tag(s: &str) -> Option<(Tag<'_>, usize)> {
    let name_end = s.find(|c: char| c.is_whitespace() || c == '>' || c == '/')?;
    let name = &s[..name_end];
    let mut i = name_end;
    let b = s.as_bytes();
    let mut attrs = Vec::new();
    loop {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= b.len() {
            return None;
        }
        match b[i] {
            b'>' => return Some((Tag { name, attrs, self_closing: false }, i + 1)),
            b'/' if b.get(i + 1) == Some(&b'>') => return Some((Tag { name, attrs, self_closing: true }, i + 2)),
            b'/' => i += 1,
            _ => {
                let n0 = i;
                while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'=' && b[i] != b'>' && b[i] != b'/' {
                    i += 1;
                }
                let an = &s[n0..i];
                let mut value = String::new();
                if b.get(i) == Some(&b'=') && b.get(i + 1) == Some(&b'"') {
                    let v0 = i + 2;
                    let v1 = v0 + s[v0..].find('"')?;
                    value = s[v0..v1].replace("&quot;", "\"");
                    i = v1 + 1;
                }
                attrs.push((an, value));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_600_px_newsletter_fits_516() {
        let html = r#"<table width="600" class="wrap"><tbody><tr><td style="padding:8px 32px;font:14px/1.5 Arial"><img src="x" width="280" height="160" style="display:block"></td></tr></tbody></table>"#;
        let out = fit(html, WIDTH);
        assert!(out.contains(r#"width="516""#), "{out}");
        assert!(out.contains("padding:6px 27px"), "{out}");
        assert!(out.contains("font:14px/1.5 Arial"), "{out}");
        assert!(out.contains(r#"width="240" height="137""#), "{out}");
    }

    #[test]
    fn narrow_mail_is_unchanged() {
        let html = r#"<p style="margin:0">Hi <b>there</b></p><table width="100%"><tr><td>x</td></tr></table>"#;
        assert_eq!(fit(html, WIDTH), html);
    }
}
