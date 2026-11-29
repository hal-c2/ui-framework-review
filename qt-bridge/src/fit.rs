//! Fits sanitised HTML into the message view's text width (SPEC §4: a
//! newsletter laid out for 600 px is read in a 540 px pane, no sideways
//! scroll). Qt's rich text honours fixed widths, so the fixed widths,
//! paddings and margins that add up past the width are scaled down here.
//!
//! The input is ammonia's output, html5ever's serialisation: lowercase
//! names, every attribute value double-quoted, `"` escaped as `&quot;`
//! (a `>` may still occur inside a value, hence the quote-aware scan).

enum Token<'a> {
    Text(&'a str),
    Open { name: String, attrs: Vec<(String, String)> },
    Close(String),
}

const VOID: &[&str] = &["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"];

fn tokens(html: &str) -> Vec<Token<'_>> {
    let b = html.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'<' {
            let e = html[i..].find('<').map_or(b.len(), |e| i + e);
            out.push(Token::Text(&html[i..e]));
            i = e;
            continue;
        }
        let start = i;
        i += 1;
        let close = i < b.len() && b[i] == b'/';
        if close {
            i += 1;
        }
        let ns = i;
        while i < b.len() && b[i].is_ascii_alphanumeric() {
            i += 1;
        }
        if i == ns {
            // Not a tag (`<` in text is escaped, so this is only a stray).
            out.push(Token::Text(&html[start..i]));
            continue;
        }
        let name = html[ns..i].to_ascii_lowercase();
        let mut attrs = Vec::new();
        loop {
            while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\n' | b'\r' | b'/') {
                i += 1;
            }
            if i >= b.len() {
                break;
            }
            if b[i] == b'>' {
                i += 1;
                break;
            }
            let a = i;
            while i < b.len() && !matches!(b[i], b'=' | b' ' | b'>' | b'/' | b'\t' | b'\n' | b'\r') {
                i += 1;
            }
            let key = html[a..i].to_ascii_lowercase();
            let mut value = String::new();
            if i < b.len() && b[i] == b'=' {
                i += 1;
                if i < b.len() && b[i] == b'"' {
                    let vs = i + 1;
                    let ve = html[vs..].find('"').map_or(b.len(), |e| vs + e);
                    value = html[vs..ve].to_string();
                    i = (ve + 1).min(b.len());
                } else {
                    let vs = i;
                    while i < b.len() && !matches!(b[i], b' ' | b'>') {
                        i += 1;
                    }
                    value = html[vs..i].to_string();
                }
            }
            if i == a {
                i += 1; // a lone `=`: step over it
                continue;
            }
            attrs.push((key, value));
        }
        out.push(if close { Token::Close(name) } else { Token::Open { name, attrs } });
    }
    out
}

fn px(v: &str) -> Option<f64> {
    let v = v.trim();
    let n = v.strip_suffix("px").unwrap_or(v).trim();
    if n.is_empty() || n.ends_with('%') {
        return None;
    }
    n.parse::<f64>().ok().filter(|x| x.is_finite() && *x >= 0.0)
}

fn declarations(style: &str) -> impl Iterator<Item = (String, &str)> {
    style.split(';').filter_map(|d| {
        let (k, v) = d.split_once(':')?;
        Some((k.trim().to_ascii_lowercase(), v.trim()))
    })
}

/// The left and right of a `margin`/`padding` shorthand, in px.
fn sides(v: &str) -> (f64, f64) {
    let p: Vec<f64> = v.split_whitespace().map(|t| px(t).unwrap_or(0.0)).collect();
    match p.as_slice() {
        [a] => (*a, *a),
        [_, b] | [_, b, _] => (*b, *b),
        [_, r, _, l, ..] => (*l, *r),
        [] => (0.0, 0.0),
    }
}

fn attr<'a>(attrs: &'a [(String, String)], k: &str) -> Option<&'a str> {
    attrs.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
}

struct Frame {
    name: String,
    own: f64,
    extra: f64,
    content: f64,
    /// The table's cellpadding and cellspacing, for its cells.
    cell: (f64, f64),
}

/// What a tag claims for itself: (own width, horizontal margin + padding).
fn claims(name: &str, attrs: &[(String, String)], table: (f64, f64)) -> (f64, f64) {
    let mut own = attr(attrs, "width").and_then(px).unwrap_or(0.0);
    let mut extra = 0.0;
    let (mut ml, mut mr, mut pl, mut pr) = (0.0, 0.0, 0.0, 0.0);
    for (k, v) in declarations(attr(attrs, "style").unwrap_or("")) {
        match k.as_str() {
            "width" | "min-width" => own = own.max(px(v).unwrap_or(0.0)),
            "margin" => (ml, mr) = sides(v),
            "padding" => (pl, pr) = sides(v),
            "margin-left" => ml = px(v).unwrap_or(0.0),
            "margin-right" => mr = px(v).unwrap_or(0.0),
            "padding-left" => pl = px(v).unwrap_or(0.0),
            "padding-right" => pr = px(v).unwrap_or(0.0),
            _ => {}
        }
    }
    extra += ml + mr + pl + pr;
    match name {
        "td" | "th" => extra += 2.0 * table.0 + table.1,
        "table" => {
            let spacing = attr(attrs, "cellspacing").and_then(px).unwrap_or(2.0);
            extra += spacing + 2.0 * attr(attrs, "border").and_then(px).unwrap_or(0.0);
        }
        _ => {}
    }
    (own, extra)
}

/// The widest fixed layout in the HTML, in px.
pub fn measure(html: &str) -> f64 {
    let mut stack = vec![Frame { name: String::new(), own: 0.0, extra: 0.0, content: 0.0, cell: (0.0, 2.0) }];
    fn add(stack: &mut [Frame], w: f64) {
        let p = stack.last_mut().expect("the root frame stays");
        if p.name == "tr" { p.content += w } else { p.content = p.content.max(w) }
    }
    fn pop(stack: &mut Vec<Frame>) {
        let f = stack.pop().expect("not the root");
        add(stack, f.own.max(f.content) + f.extra);
    }
    for t in tokens(html) {
        match t {
            Token::Text(_) => {}
            Token::Open { name, attrs } => {
                let cell = stack.last().map_or((0.0, 2.0), |f| f.cell);
                let (own, extra) = claims(&name, &attrs, cell);
                if VOID.contains(&name.as_str()) {
                    add(&mut stack, own + extra);
                    continue;
                }
                let cell = if name == "table" {
                    (
                        attr(&attrs, "cellpadding").and_then(px).unwrap_or(0.0),
                        attr(&attrs, "cellspacing").and_then(px).unwrap_or(2.0),
                    )
                } else {
                    cell
                };
                stack.push(Frame { name, own, extra, content: 0.0, cell });
            }
            Token::Close(name) => {
                if let Some(at) = stack.iter().rposition(|f| f.name == name)
                    && at > 0
                {
                    while stack.len() > at {
                        pop(&mut stack);
                    }
                }
            }
        }
    }
    while stack.len() > 1 {
        pop(&mut stack);
    }
    stack[0].content
}

fn scale_px(v: f64, f: f64) -> f64 {
    if v > 0.0 { (v * f).floor().max(1.0) } else { v }
}

/// Every px number in a CSS value scaled; `auto`, `%`, `em` kept.
fn scale_value(v: &str, f: f64) -> String {
    v.split_whitespace()
        .map(|t| match px(t) {
            Some(n) if !t.trim().is_empty() => {
                let s = scale_px(n, f);
                if t.ends_with("px") { format!("{s}px") } else { format!("{s}") }
            }
            _ => t.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn scale_style(style: &str, img: bool, f: f64) -> String {
    style
        .split(';')
        .map(|d| match d.split_once(':') {
            Some((k, v)) => {
                let key = k.trim().to_ascii_lowercase();
                let scaled = matches!(
                    key.as_str(),
                    "width"
                        | "min-width"
                        | "max-width"
                        | "margin"
                        | "margin-left"
                        | "margin-right"
                        | "padding"
                        | "padding-left"
                        | "padding-right"
                ) || (img && key == "height");
                if scaled { format!("{}:{}", k, scale_value(v, f)) } else { d.to_string() }
            }
            None => d.to_string(),
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// The HTML with every fixed horizontal length (and an image's height) times `f`.
pub fn scale(html: &str, f: f64) -> String {
    let mut out = String::with_capacity(html.len());
    for t in tokens(html) {
        match t {
            Token::Text(s) => out.push_str(s),
            Token::Close(n) => {
                out.push_str("</");
                out.push_str(&n);
                out.push('>');
            }
            Token::Open { name, attrs } => {
                let img = name == "img";
                out.push('<');
                out.push_str(&name);
                for (k, v) in attrs {
                    let v = match k.as_str() {
                        "width" | "cellpadding" | "cellspacing" => {
                            px(&v).map_or(v, |n| format!("{}", scale_px(n, f)))
                        }
                        "height" if img => px(&v).map_or(v, |n| format!("{}", scale_px(n, f))),
                        "style" => scale_style(&v, img, f),
                        _ => v,
                    };
                    out.push(' ');
                    out.push_str(&k);
                    out.push_str("=\"");
                    out.push_str(&v);
                    out.push('"');
                }
                out.push('>');
            }
        }
    }
    out
}

/// The HTML scaled until its fixed layout fits `width` (three rounds: the
/// floors and the unscaled defaults can leave a few px over).
pub fn fit(html: String, width: f64) -> String {
    let mut html = html;
    for _ in 0..3 {
        let w = measure(&html);
        if w <= width + 0.5 {
            break;
        }
        html = scale(&html, width / w);
    }
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_600_px_table_fits_516() {
        let h = r#"<table width="600" cellpadding="10" cellspacing="0"><tbody><tr><td style="padding:0 20px">x</td><td width="200">y</td></tr></tbody></table><img src="a" width="640" height="320">"#;
        assert!(measure(h) > 600.0);
        let out = fit(h.to_string(), 516.0);
        assert!(measure(&out) <= 516.5, "{out}");
        assert!(out.contains(r#"height="#));
    }

    #[test]
    fn narrow_html_is_left_alone() {
        let h = r#"<p style="margin:0">hi <a href="https://x/?a=1&amp;b=&quot;&gt;">l</a></p>"#;
        assert_eq!(fit(h.to_string(), 516.0), h);
    }

    #[test]
    fn percent_and_auto_are_kept() {
        assert_eq!(scale_value("0 auto", 0.5), "0 auto");
        assert_eq!(scale_value("10px 50%", 0.5), "5px 50%");
        assert_eq!(scale(r#"<div width="100%"></div>"#, 0.5), r#"<div width="100%"></div>"#);
    }
}
