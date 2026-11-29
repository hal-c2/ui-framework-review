//! SPEC §4: someone else's HTML, made safe to show.

use std::borrow::Cow;
use std::collections::HashSet;

use ammonia::{Builder, UrlRelative};

/// Sanitised HTML and how many remote images it had blocked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sanitized {
    pub html: String,
    pub blocked: usize,
}

const TAGS: &[&str] = &[
    "table",
    "thead",
    "tbody",
    "tfoot",
    "tr",
    "td",
    "th",
    "caption",
    "colgroup",
    "col",
    "p",
    "div",
    "span",
    "br",
    "hr",
    "b",
    "i",
    "u",
    "s",
    "strong",
    "em",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "a",
    "img",
    "ul",
    "ol",
    "li",
    "blockquote",
    "pre",
    "code",
    "font",
    "center",
    "small",
    "big",
    "sub",
    "sup",
];
const ATTRIBUTES: &[&str] = &[
    "style",
    "align",
    "valign",
    "width",
    "height",
    "bgcolor",
    "color",
    "cellpadding",
    "cellspacing",
    "border",
    "dir",
    "alt",
    "href",
    "src",
    "class",
    "face",
    "size",
    "colspan",
    "rowspan",
    "title",
];
// Elements whose content is code or chrome, never message text.
const DROP_WITH_CONTENT: &[&str] = &["script", "style", "iframe", "object", "embed", "template", "noscript", "title"];

/// Sanitises `html` for display.
///
/// `cid_url` maps a `cid:` reference (without `cid:` and brackets) to the
/// URL the viewer loads it from; an image whose part is missing is dropped.
/// While `load_remote` is false every `http(s)` image becomes
/// `placeholder_url(width, height)` (its declared size, default 1×1) and is
/// counted in `blocked`, and CSS declarations that load a `url(…)` are
/// removed from `style` attributes.
pub fn sanitize(
    html: &str,
    load_remote: bool,
    cid_url: &dyn Fn(&str) -> Option<String>,
    placeholder_url: &dyn Fn(u32, u32) -> String,
) -> Sanitized {
    clean(html, load_remote, cid_url, placeholder_url, None)
}

/// [`sanitize`], and once remote images are loaded each `http(s)` image's
/// `src` becomes `remote_url(src)` (the app's own copy, a `data:` URL from
/// [`crate::remote::data_url`], say), or the placeholder when that is None.
pub fn sanitize_remote(
    html: &str,
    load_remote: bool,
    cid_url: &dyn Fn(&str) -> Option<String>,
    placeholder_url: &dyn Fn(u32, u32) -> String,
    remote_url: &dyn Fn(&str) -> Option<String>,
) -> Sanitized {
    clean(html, load_remote, cid_url, placeholder_url, Some(remote_url))
}

fn clean(
    html: &str,
    load_remote: bool,
    cid_url: &dyn Fn(&str) -> Option<String>,
    placeholder_url: &dyn Fn(u32, u32) -> String,
    remote_url: Option<&dyn Fn(&str) -> Option<String>>,
) -> Sanitized {
    let mut b = Builder::empty();
    b.tags(TAGS.iter().copied().collect::<HashSet<_>>())
        .clean_content_tags(DROP_WITH_CONTENT.iter().copied().collect())
        .generic_attributes(ATTRIBUTES.iter().copied().collect())
        .url_schemes(["http", "https", "mailto", "cid"].into_iter().collect())
        // Mail has no base URL; a relative or protocol-relative src would
        // be a remote load the blocking does not see.
        .url_relative(UrlRelative::Deny)
        .link_rel(Some("noopener noreferrer"))
        .strip_comments(true)
        .attribute_filter(move |_element, attribute, value| {
            if attribute == "style" && !load_remote { Some(strip_css_urls(value)) } else { Some(Cow::Borrowed(value)) }
        });
    let clean = b.clean(html).to_string();
    rewrite_images(&clean, load_remote, cid_url, placeholder_url, remote_url)
}

fn strip_css_urls(style: &str) -> Cow<'_, str> {
    if !style.to_ascii_lowercase().contains("url(") {
        return Cow::Borrowed(style);
    }
    let kept: Vec<&str> = style.split(';').filter(|d| !d.to_ascii_lowercase().contains("url(")).collect();
    Cow::Owned(kept.join(";"))
}

/// Rewrites the `<img>` tags of ammonia's output, which is html5ever's
/// serialisation: lowercase names, every value double-quoted with `"`
/// escaped, so a quote-aware scan finds each tag's end.
fn rewrite_images(
    html: &str,
    load_remote: bool,
    cid_url: &dyn Fn(&str) -> Option<String>,
    placeholder_url: &dyn Fn(u32, u32) -> String,
    remote_url: Option<&dyn Fn(&str) -> Option<String>>,
) -> Sanitized {
    let mut out = String::with_capacity(html.len());
    let mut blocked = 0;
    let mut rest = html;
    while let Some(at) = rest.find("<img") {
        let after = &rest[at + 4..];
        if !after.starts_with([' ', '>', '/']) {
            out.push_str(&rest[..at + 4]);
            rest = after;
            continue;
        }
        out.push_str(&rest[..at]);
        let (attrs, len) = parse_attrs(after);
        rest = &after[len..];
        let get = |n: &str| attrs.iter().find(|(k, _)| k == n).map(|(_, v)| v.as_str());
        let dim =
            |n: &str| get(n).and_then(|v| v.trim().trim_end_matches("px").trim().parse::<u32>().ok()).unwrap_or(1);
        let src = get("src").map(unescape);
        let new_src = match src.as_deref() {
            Some(s) if s.len() >= 4 && s[..4].eq_ignore_ascii_case("cid:") => {
                let id = s[4..].trim().trim_start_matches('<').trim_end_matches('>');
                match cid_url(id) {
                    Some(u) => Some(u),
                    None => continue, // its part is missing: drop the image
                }
            }
            Some(s) if !load_remote && is_remote(s) => {
                blocked += 1;
                Some(placeholder_url(dim("width"), dim("height")))
            }
            Some(s) if is_remote(s) => {
                remote_url.map(|f| f(s.trim()).unwrap_or_else(|| placeholder_url(dim("width"), dim("height"))))
            }
            _ => None,
        };
        out.push_str("<img");
        for (k, v) in &attrs {
            out.push(' ');
            out.push_str(k);
            out.push_str("=\"");
            match (&new_src, k.as_str()) {
                (Some(u), "src") => out.push_str(&escape_attr(u)),
                _ => out.push_str(v),
            }
            out.push('"');
        }
        out.push('>');
    }
    out.push_str(rest);
    Sanitized { html: out, blocked }
}

fn is_remote(s: &str) -> bool {
    let l = s.trim_start().to_ascii_lowercase();
    l.starts_with("http:") || l.starts_with("https:")
}

/// (name, still-escaped value) pairs and the length up to and including `>`.
fn parse_attrs(s: &str) -> (Vec<(String, String)>, usize) {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut attrs = Vec::new();
    loop {
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'/') {
            i += 1;
        }
        if i >= bytes.len() {
            return (attrs, i);
        }
        if bytes[i] == b'>' {
            return (attrs, i + 1);
        }
        let start = i;
        while i < bytes.len() && !matches!(bytes[i], b'=' | b' ' | b'>' | b'/') {
            i += 1;
        }
        let name = s[start..i].to_string();
        let mut value = String::new();
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            if i < bytes.len() && bytes[i] == b'"' {
                let vs = i + 1;
                let ve = s[vs..].find('"').map_or(s.len(), |e| vs + e);
                value = s[vs..ve].to_string();
                i = (ve + 1).min(s.len());
            }
        }
        attrs.push((name, value));
    }
}

fn unescape(v: &str) -> String {
    v.replace("&quot;", "\"").replace("&nbsp;", "\u{a0}").replace("&amp;", "&")
}

fn escape_attr(v: &str) -> String {
    v.replace('&', "&amp;").replace('"', "&quot;").replace('\u{a0}', "&nbsp;")
}
