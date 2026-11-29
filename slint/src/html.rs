//! HTML mail as Slint can show it (SPEC §4).
//!
//! Slint has no HTML view. Its rich-text element is `StyledText`, which takes a CommonMark
//! subset plus `<u>` and `<font color>`. So the sanitised HTML (ammonia) is walked with
//! scraper into blocks: paragraphs of styled text, images and rules, each carrying the block
//! styles StyledText cannot (size, weight, alignment, background).

use std::collections::HashSet;

use scraper::{ElementRef, Html, Node};

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Text,
    Image,
    Rule,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub kind: Kind,
    /// CommonMark for StyledText.
    pub markdown: String,
    pub size: f32,
    pub bold: bool,
    pub color: Option<[u8; 3]>,
    pub bg: Option<[u8; 3]>,
    /// 0 start, 1 center, 2 end.
    pub align: i32,
    pub rtl: bool,
    /// Quote depth (plain text) or blockquote depth (HTML).
    pub quote: i32,
    /// Space above, in px.
    pub gap: f32,
    pub src: String,
    pub width: f32,
    pub height: f32,
}

impl Block {
    fn text(markdown: String, s: &Style, gap: f32) -> Block {
        Block {
            kind: Kind::Text,
            markdown,
            size: s.size,
            bold: s.bold,
            color: s.color,
            bg: s.bg,
            align: s.align,
            rtl: false,
            quote: s.quote,
            gap,
            src: String::new(),
            width: 0.0,
            height: 0.0,
        }
    }
}

/// The ecosystem's usual sanitiser, widened only by the presentational attributes mail uses.
pub fn sanitise(html: &str) -> String {
    ammonia::Builder::default()
        .add_tags(["font"])
        .add_tag_attributes("font", ["color", "size", "face"])
        .add_generic_attributes(["style", "align", "bgcolor", "width", "height", "valign", "dir", "color"])
        .add_url_schemes(["cid"])
        // The head's <title> is not part of the message (<script> and <style> already go).
        .add_clean_content_tags(["title"])
        .clean(html)
        .to_string()
}

#[derive(Clone)]
struct Style {
    size: f32,
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    color: Option<[u8; 3]>,
    bg: Option<[u8; 3]>,
    align: i32,
    quote: i32,
    link: Option<String>,
}

#[derive(Clone)]
struct Run {
    text: String,
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    color: Option<[u8; 3]>,
    link: Option<String>,
}

struct Walker {
    blocks: Vec<Block>,
    runs: Vec<Run>,
    block_style: Option<Style>,
    pending_gap: f32,
}

const BLOCKS: [&str; 22] = [
    "p", "div", "table", "tbody", "thead", "tr", "td", "th", "li", "ul", "ol", "h1", "h2", "h3", "h4", "h5", "h6",
    "blockquote", "center", "pre", "section", "body",
];

pub fn to_blocks(html: &str) -> Vec<Block> {
    let clean = sanitise(html);
    let doc = Html::parse_document(&clean);
    let base = Style {
        size: 14.0,
        bold: false,
        italic: false,
        underline: false,
        strike: false,
        color: None,
        bg: None,
        align: 0,
        quote: 0,
        link: None,
    };
    let mut w = Walker { blocks: Vec::new(), runs: Vec::new(), block_style: None, pending_gap: 0.0 };
    w.walk(doc.root_element(), &base);
    w.flush(8.0);
    w.blocks
}

impl Walker {
    fn walk(&mut self, el: ElementRef, inherited: &Style) {
        for child in el.children() {
            match child.value() {
                Node::Text(t) => {
                    if self.block_style.is_none() {
                        if t.trim().is_empty() {
                            continue;
                        }
                        self.block_style = Some(inherited.clone());
                    }
                    self.push_text(t, inherited);
                }
                Node::Element(_) => {
                    let e = ElementRef::wrap(child).unwrap();
                    self.element(e, inherited);
                }
                _ => {}
            }
        }
    }

    fn element(&mut self, e: ElementRef, inherited: &Style) {
        let name = e.value().name();
        let mut s = inherited.clone();
        apply_attrs(e, &mut s);
        match name {
            "b" | "strong" => s.bold = true,
            "i" | "em" | "cite" => s.italic = true,
            "u" | "ins" => s.underline = true,
            "s" | "strike" | "del" => s.strike = true,
            "a" => s.link = e.value().attr("href").map(str::to_string),
            "center" => s.align = 1,
            "blockquote" => s.quote += 1,
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                s.size = [28.0, 22.0, 18.0, 16.0, 14.0, 12.0][(name.as_bytes()[1] - b'1') as usize];
                s.bold = true;
            }
            _ => {}
        }
        match name {
            "br" => {
                // A line break: the next line starts a new block with no space above.
                self.flush(0.0);
                self.pending_gap = 0.0;
                return;
            }
            "hr" => {
                self.flush(8.0);
                let mut b = Block::text(String::new(), &s, 8.0);
                b.kind = Kind::Rule;
                self.blocks.push(b);
                return;
            }
            "img" => {
                self.flush(4.0);
                let attr = |n: &str| e.value().attr(n).and_then(|v| v.trim_end_matches("px").parse::<f32>().ok());
                let src = e.value().attr("src").unwrap_or("").to_string();
                let mut b = Block::text(String::new(), &s, 4.0);
                b.kind = Kind::Image;
                b.src = src;
                b.width = attr("width").unwrap_or(0.0);
                b.height = attr("height").unwrap_or(0.0);
                b.markdown = e.value().attr("alt").unwrap_or("").to_string();
                self.blocks.push(b);
                return;
            }
            _ => {}
        }
        if BLOCKS.contains(&name) {
            let gap = match name {
                "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "blockquote" | "table" | "ul" | "ol" => 10.0,
                _ => 4.0,
            };
            self.flush(gap);
            if name == "li" {
                self.block_style = Some(s.clone());
                self.runs.push(Run { text: "• ".into(), ..run(&s) });
            }
            self.walk(e, &s);
            self.flush(gap);
        } else {
            self.walk(e, &s);
        }
    }

    fn push_text(&mut self, t: &str, s: &Style) {
        // HTML collapses white space; runs keep single spaces at their edges.
        let mut text = String::with_capacity(t.len());
        let mut space = false;
        for c in t.chars() {
            if c.is_whitespace() {
                space = true;
            } else {
                if space && !(text.is_empty() && self.runs.is_empty()) {
                    text.push(' ');
                }
                space = false;
                text.push(c);
            }
        }
        if space && !text.is_empty() {
            text.push(' ');
        }
        if text.is_empty() {
            if space && !self.runs.is_empty() {
                text.push(' ');
            } else {
                return;
            }
        }
        self.runs.push(Run { text, ..run(s) });
    }

    fn flush(&mut self, gap: f32) {
        let Some(style) = self.block_style.take() else {
            self.pending_gap = self.pending_gap.max(gap);
            return;
        };
        let runs = std::mem::take(&mut self.runs);
        let plain: String = runs.iter().map(|r| r.text.as_str()).collect();
        if !plain.trim().is_empty() {
            let mut b = Block::text(markdown(&runs), &style, self.pending_gap);
            b.rtl = is_rtl(&plain);
            self.blocks.push(b);
        }
        self.pending_gap = gap;
    }
}

fn run(s: &Style) -> Run {
    Run {
        text: String::new(),
        bold: s.bold,
        italic: s.italic,
        underline: s.underline,
        strike: s.strike,
        color: s.color,
        link: s.link.clone(),
    }
}

fn apply_attrs(e: ElementRef, s: &mut Style) {
    let el = e.value();
    if let Some(c) = el.attr("color").and_then(parse_color) {
        s.color = Some(c);
    }
    if let Some(c) = el.attr("bgcolor").and_then(parse_color) {
        s.bg = Some(c);
    }
    if let Some(a) = el.attr("align") {
        s.align = align(a, s.align);
    }
    if let Some(style) = el.attr("style") {
        for decl in style.split(';') {
            let Some((k, v)) = decl.split_once(':') else { continue };
            let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
            match k.as_str() {
                "color" => s.color = parse_color(v).or(s.color),
                "background" | "background-color" => s.bg = v.split_whitespace().find_map(parse_color).or(s.bg),
                "font-size" => s.size = font_size(v, s.size),
                "font-weight" => s.bold = v == "bold" || v == "bolder" || v.parse::<u32>().is_ok_and(|n| n >= 600),
                "font-style" => s.italic = v == "italic",
                "text-align" => s.align = align(v, s.align),
                "text-decoration" => s.underline = v.contains("underline"),
                "font" => {
                    for tok in v.split_whitespace() {
                        if tok.ends_with("px") || tok.ends_with("pt") || tok.ends_with("em") {
                            s.size = font_size(tok.split('/').next().unwrap_or(tok), s.size);
                        }
                        if tok == "bold" || tok.parse::<u32>().is_ok_and(|n| n >= 600) {
                            s.bold = true;
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn align(v: &str, cur: i32) -> i32 {
    match v.trim().to_ascii_lowercase().as_str() {
        "center" => 1,
        "right" | "end" => 2,
        "left" | "start" | "justify" => 0,
        _ => cur,
    }
}

fn font_size(v: &str, cur: f32) -> f32 {
    let v = v.trim();
    let num = |suffix: &str| v.strip_suffix(suffix).and_then(|n| n.trim().parse::<f32>().ok());
    let px = if let Some(n) = num("px") {
        n
    } else if let Some(n) = num("pt") {
        n * 4.0 / 3.0
    } else if let Some(n) = num("em") {
        n * cur
    } else if let Some(n) = num("%") {
        n * cur / 100.0
    } else {
        match v {
            "small" => 13.0,
            "x-small" => 10.0,
            "large" => 18.0,
            "x-large" => 24.0,
            _ => cur,
        }
    };
    px.clamp(8.0, 48.0)
}

pub fn parse_color(v: &str) -> Option<[u8; 3]> {
    let v = v.trim().trim_end_matches("!important").trim().to_ascii_lowercase();
    if let Some(hex) = v.strip_prefix('#') {
        let h = |s: &str| u8::from_str_radix(s, 16).ok();
        return match hex.len() {
            3 => {
                let d: Vec<u8> = hex.chars().filter_map(|c| h(&c.to_string().repeat(2))).collect();
                (d.len() == 3).then(|| [d[0], d[1], d[2]])
            }
            6 => Some([h(&hex[0..2])?, h(&hex[2..4])?, h(&hex[4..6])?]),
            _ => None,
        };
    }
    if let Some(inner) = v.strip_prefix("rgb(").or_else(|| v.strip_prefix("rgba(")) {
        let n: Vec<u8> = inner.trim_end_matches(')').split(',').take(3).filter_map(|x| x.trim().parse().ok()).collect();
        return (n.len() == 3).then(|| [n[0], n[1], n[2]]);
    }
    Some(match v.as_str() {
        "white" => [255, 255, 255],
        "black" => [0, 0, 0],
        "red" => [255, 0, 0],
        "green" => [0, 128, 0],
        "blue" => [0, 0, 255],
        "gray" | "grey" => [128, 128, 128],
        "navy" => [0, 0, 128],
        "orange" => [255, 165, 0],
        _ => return None,
    })
}

/// SPEC §4: a paragraph whose first strong character is right to left.
pub fn is_rtl(text: &str) -> bool {
    for c in text.chars() {
        let u = c as u32;
        if (0x0590..=0x08FF).contains(&u) || (0xFB1D..=0xFDFF).contains(&u) || (0xFE70..=0xFEFF).contains(&u) {
            return true;
        }
        if c.is_alphabetic() {
            return false;
        }
    }
    false
}

/// Escapes text so StyledText's CommonMark shows it literally.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for c in text.chars() {
        if c.is_ascii_punctuation() {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// Runs to CommonMark. Emphasis markers must touch non-space text, so each run's edge
/// spaces go outside its markers.
fn markdown(runs: &[Run]) -> String {
    let mut merged: Vec<Run> = Vec::new();
    for r in runs {
        if let Some(last) = merged.last_mut() {
            if (last.bold, last.italic, last.underline, last.strike, last.color, &last.link)
                == (r.bold, r.italic, r.underline, r.strike, r.color, &r.link)
            {
                last.text.push_str(&r.text);
                continue;
            }
        }
        merged.push(r.clone());
    }
    let mut out = String::new();
    for r in &merged {
        let core = r.text.trim();
        if core.is_empty() {
            if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
            continue;
        }
        if r.text.starts_with(' ') && !out.ends_with(' ') && !out.is_empty() {
            out.push(' ');
        }
        let mut s = escape(core);
        if let Some(c) = r.color {
            s = format!("<font color=\"{}\">{s}</font>", hex(c));
        }
        if r.underline && r.link.is_none() {
            s = format!("<u>{s}</u>");
        }
        if r.strike {
            s = format!("~~{s}~~");
        }
        if r.italic {
            s = format!("*{s}*");
        }
        if r.bold {
            s = format!("**{s}**");
        }
        if let Some(href) = &r.link {
            s = format!("[{s}]({})", href.replace(' ', "%20").replace('(', "%28").replace(')', "%29"));
        }
        out.push_str(&s);
        if r.text.ends_with(' ') {
            out.push(' ');
        }
    }
    out.trim_end().to_string()
}

/// Plain text (SPEC §4) as one block per line: quote depth from leading `>`, links made
/// clickable, right-to-left paragraphs marked.
pub fn plain_blocks(text: &str) -> Vec<Block> {
    let url = regex::Regex::new(r"(https?://[^\s<>()]+[^\s<>().,;:!?'\x22])|(mailto:[^\s<>()]+)").unwrap();
    let base = Style {
        size: 14.0,
        bold: false,
        italic: false,
        underline: false,
        strike: false,
        color: None,
        bg: None,
        align: 0,
        quote: 0,
        link: None,
    };
    let mut out = Vec::new();
    let mut para_rtl = None;
    for line in text.lines() {
        let mut depth = 0;
        let mut rest = line;
        loop {
            let t = rest.trim_start();
            if let Some(r) = t.strip_prefix('>') {
                depth += 1;
                rest = r;
            } else {
                break;
            }
        }
        let content = if depth > 0 { rest.strip_prefix(' ').unwrap_or(rest) } else { line };
        if content.trim().is_empty() {
            para_rtl = None;
        } else if para_rtl.is_none() {
            para_rtl = Some(is_rtl(content));
        }
        let mut md = String::new();
        let mut last = 0;
        for m in url.find_iter(content) {
            md.push_str(&escape(&content[last..m.start()]));
            md.push_str(&format!("[{}]({})", escape(m.as_str()), m.as_str()));
            last = m.end();
        }
        md.push_str(&escape(&content[last..]));
        let mut b = Block::text(md, &Style { quote: depth, ..base.clone() }, 0.0);
        b.rtl = para_rtl.unwrap_or(false);
        out.push(b);
    }
    out
}

/// The remote image URLs a message would load.
pub fn remote_urls(blocks: &[Block]) -> Vec<String> {
    let mut seen = HashSet::new();
    blocks
        .iter()
        .filter(|b| b.kind == Kind::Image && (b.src.starts_with("http://") || b.src.starts_with("https://")))
        .filter(|b| seen.insert(b.src.clone()))
        .map(|b| b.src.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostile_markup_is_gone() {
        let b = to_blocks(
            r#"<p onclick="x()">Hi <script>alert(1)</script><a href="javascript:alert(2)">Claim</a></p>
            <form action="http://x"><input name=a></form><iframe src="http://x"></iframe>"#,
        );
        let all: String = b.iter().map(|b| b.markdown.clone()).collect();
        assert!(!all.contains("alert"), "{all}");
        assert!(!all.contains("javascript"), "{all}");
    }

    #[test]
    fn the_head_is_not_shown() {
        let b = to_blocks("<html><head><title>Hidden</title><style>p{}</style></head><body><p>Shown</p></body></html>");
        let all: String = b.iter().map(|b| b.markdown.clone()).collect();
        assert_eq!(all, "Shown");
    }

    #[test]
    fn emphasis_markers_touch_text() {
        let b = to_blocks("<p>a <b> bold </b>c</p>");
        assert_eq!(b[0].markdown, "a **bold** c");
    }
}
