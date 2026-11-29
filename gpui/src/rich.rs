//! HTML mail as styled lines, through html2text's rich renderer (SPEC §4): the same lines the
//! egui and Iced entries draw, rather than gpui-component's markdown/HTML `TextView`, so the mail
//! core stays one copy. The input is already sanitised.

use html2text::render::RichAnnotation;

#[derive(Clone, Debug, Default)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub strike: bool,
    pub link: Option<String>,
    pub color: Option<[u8; 3]>,
    pub bg: Option<[u8; 3]>,
}

#[derive(Clone, Debug)]
pub enum Line {
    /// A paragraph line; `level` 1–6 for headings, 0 otherwise.
    Text { level: u8, rtl: bool, spans: Vec<Span> },
    /// An `<img>`: its source and declared size (0 when not given).
    Image { src: String, w: f32, h: f32, alt: String },
    Gap,
}

/// Declared sizes of the `<img>` tags in sanitised HTML, by source.
fn image_sizes(clean: &str) -> Vec<(String, f32, f32)> {
    let mut out = Vec::new();
    for tag in clean.split("<img ").skip(1) {
        let tag = &tag[..tag.find('>').unwrap_or(tag.len())];
        let attr = |name: &str| {
            let at = tag.find(&format!(" {name}=\"")).map(|a| a + 1).or_else(|| tag.starts_with(&format!("{name}=\"")).then_some(0))?
                + name.len()
                + 2;
            Some(tag[at..at + tag[at..].find('"')?].to_string())
        };
        let num = |n: &str| attr(n).and_then(|v| v.trim_end_matches("px").parse().ok()).unwrap_or(0.0);
        if let Some(src) = attr("src") {
            out.push((src.replace("&amp;", "&"), num("width"), num("height")));
        }
    }
    out
}

fn rgb(c: &html2text::Colour) -> [u8; 3] {
    [c.r, c.g, c.b]
}

/// Lays sanitised HTML out as lines. Tables become one cell per line (html2text's raw mode):
/// it has no notion of columns as boxes, so a two-column layout would otherwise be padded text.
pub fn lines(clean: &str) -> Vec<Line> {
    let sizes = image_sizes(clean);
    let rendered = html2text::config::rich()
        .raw_mode(true)
        .use_doc_css()
        .empty_img_mode(html2text::config::ImageRenderMode::Replace("\u{fffc}"))
        .lines_from_read(clean.as_bytes(), 10_000)
        .unwrap_or_default();
    let mut out: Vec<Line> = Vec::new();
    let mut seen_images = 0usize;
    for line in rendered {
        let mut spans: Vec<Span> = Vec::new();
        for ts in line.tagged_strings() {
            if let Some(src) = ts.tag.iter().find_map(|a| if let RichAnnotation::Image(s) = a { Some(s.clone()) } else { None }) {
                if !spans.is_empty() {
                    out.push(text_line(std::mem::take(&mut spans)));
                }
                // One `<img>` can come back as several strings when its alt text wraps.
                if matches!(out.last(), Some(Line::Image { src: s, .. }) if *s == src) && ts.s != "\u{fffc}" {
                    continue;
                }
                let (w, h) = sizes.iter().skip(seen_images).find(|s| s.0 == src).map(|s| (s.1, s.2)).unwrap_or((0.0, 0.0));
                seen_images += 1;
                let alt = if ts.s == "\u{fffc}" { String::new() } else { ts.s.clone() };
                out.push(Line::Image { src, w, h, alt });
                continue;
            }
            let mut sp = Span { text: ts.s.clone(), ..Default::default() };
            for a in &ts.tag {
                match a {
                    RichAnnotation::Strong => sp.bold = true,
                    RichAnnotation::Emphasis => sp.italic = true,
                    RichAnnotation::Code | RichAnnotation::Preformat(_) => sp.code = true,
                    RichAnnotation::Strikeout => sp.strike = true,
                    RichAnnotation::Link(u) => sp.link = Some(u.clone()),
                    RichAnnotation::Colour(c) => sp.color = Some(rgb(c)),
                    RichAnnotation::BgColour(c) => sp.bg = Some(rgb(c)),
                    _ => {}
                }
            }
            match spans.last_mut() {
                Some(last) if same_style(last, &sp) => last.text.push_str(&sp.text),
                _ => spans.push(sp),
            }
        }
        if spans.iter().all(|s| s.text.trim().is_empty()) {
            if !matches!(out.last(), None | Some(Line::Gap)) {
                out.push(Line::Gap);
            }
        } else {
            out.push(text_line(spans));
        }
    }
    while matches!(out.last(), Some(Line::Gap)) {
        out.pop();
    }
    out
}

fn same_style(a: &Span, b: &Span) -> bool {
    a.bold == b.bold && a.italic == b.italic && a.code == b.code && a.strike == b.strike && a.link == b.link && a.color == b.color && a.bg == b.bg
}

/// The rich renderer writes headings as `# `…`###### `: turn that back into a level.
fn text_line(mut spans: Vec<Span>) -> Line {
    let mut level = 0u8;
    if let Some(first) = spans.first_mut() {
        let hashes = first.text.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&hashes) && first.text[hashes..].starts_with(' ') {
            level = hashes as u8;
            first.text = first.text[hashes + 1..].to_string();
        }
    }
    let all: String = spans.iter().map(|s| s.text.as_str()).collect();
    Line::Text { level, rtl: crate::mail::is_rtl(&all), spans }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostile_html_keeps_no_script_and_shows_the_link_text() {
        let raw = r#"<body onload="alert(1)"><script>alert(1)</script><form action="x"><input></form>
            <iframe src="http://x"></iframe><p><a href="javascript:alert(2)">Claim your prize</a></p></body>"#;
        let clean = crate::mail::sanitize(raw);
        assert!(!clean.contains("script") && !clean.contains("onload") && !clean.contains("iframe") && !clean.contains("javascript"));
        let l = lines(&clean);
        let text: String = l
            .iter()
            .filter_map(|l| if let Line::Text { spans, .. } = l { Some(spans.iter().map(|s| s.text.clone()).collect::<String>()) } else { None })
            .collect();
        assert!(text.contains("Claim your prize"), "{text}");
    }

    #[test]
    fn images_keep_their_declared_size() {
        let clean = crate::mail::sanitize(
            r#"<p>Hi</p><img src="http://localhost:8737/remote/banner-1.png" width="600" height="200" alt="Banner"><img src="cid:logo1@mail.example.com">"#,
        );
        let l = lines(&clean);
        let imgs: Vec<_> = l.iter().filter_map(|l| if let Line::Image { src, w, h, .. } = l { Some((src.clone(), *w, *h)) } else { None }).collect();
        assert_eq!(imgs[0], ("http://localhost:8737/remote/banner-1.png".into(), 600.0, 200.0));
        assert_eq!(imgs[1].0, "cid:logo1@mail.example.com");
    }
}
