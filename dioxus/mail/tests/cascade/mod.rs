//! A small cascade for the tests: what one `.hero` element and its
//! `::before` compute for `content` and `background-image`, from a
//! stylesheet written as the tests write it (`sel { a: b; … }`, no `;` or
//! `}` inside values) and the element's style attribute. Later wins,
//! `!important` wins, the style attribute beats normal rules, custom
//! properties inherit from the element into `::before`, and `var()` takes
//! its fallback when the name is unset or in a cycle.

#![allow(dead_code)]

use std::collections::{HashMap, HashSet};

pub const ELEMENT: &str = ".hero";
pub const BEFORE: &str = ".hero::before";

struct Decl {
    name: String,
    value: String,
    important: bool,
    inline: bool,
}

/// The stylesheet text and the element's style attribute in `html`, as
/// ammonia writes them or as a test does.
pub fn parts(html: &str) -> (String, Option<String>) {
    let css = match (html.find("<style>"), html.find("</style>")) {
        (Some(a), Some(b)) => html[a + 7..b].to_string(),
        _ => String::new(),
    };
    let attr = html.find("<div").and_then(|d| {
        let tag = &html[d..d + html[d..].find('>')?];
        let at = tag.find("style=")? + 6;
        let q = tag[at..].chars().next()?;
        let v = &tag[at + 1..];
        Some(v[..v.find(q)?].replace("&quot;", "\"").replace("&amp;", "&"))
    });
    (css, attr)
}

fn decls(body: &str, inline: bool) -> Vec<Decl> {
    body.split(';')
        .filter_map(|d| {
            let (name, value) = d.split_once(':')?;
            let value = value.trim();
            let (value, important) = match value.strip_suffix("!important") {
                Some(v) => (v.trim(), true),
                None => (value, false),
            };
            Some(Decl { name: name.trim().to_string(), value: value.to_string(), important, inline })
        })
        .collect()
}

fn for_box(css: &str, attr: Option<&str>, selector: &str) -> Vec<Decl> {
    let norm = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = Vec::new();
    for rule in css.split('}') {
        let Some((sel, body)) = rule.split_once('{') else { continue };
        if sel.split(',').any(|s| norm(s) == selector) {
            out.extend(decls(body, false));
        }
    }
    if selector == ELEMENT {
        out.extend(decls(attr.unwrap_or(""), true));
    }
    out
}

/// Each property's winning declaration's value.
fn winners(d: Vec<Decl>) -> HashMap<String, String> {
    let mut d: Vec<(usize, Decl)> =
        d.into_iter().map(|d| ((d.important as usize) * 2 + (d.inline as usize), d)).collect();
    // Stable: source order within a level.
    d.sort_by_key(|(level, _)| *level);
    d.into_iter().map(|(_, d)| (d.name, d.value)).collect()
}

struct Scope<'a> {
    own: &'a HashMap<String, String>,
    parent: Option<&'a HashMap<String, Option<String>>>,
}

impl Scope<'_> {
    fn var(&self, name: &str, stack: &mut HashSet<String>) -> Option<String> {
        match self.own.get(name) {
            Some(v) => {
                if !stack.insert(name.to_string()) {
                    return None;
                }
                let r = self.sub(v, stack);
                stack.remove(name);
                r
            }
            None => self.parent.and_then(|p| p.get(name).cloned().flatten()),
        }
    }

    /// `value` with each `var()` replaced; none when one is unset with no
    /// fallback.
    fn sub(&self, value: &str, stack: &mut HashSet<String>) -> Option<String> {
        let mut out = String::new();
        let mut rest = value;
        while let Some(at) = rest.find("var(") {
            out.push_str(&rest[..at]);
            let inner = &rest[at + 4..];
            let (mut depth, mut quote, mut end, mut comma) = (0usize, None, None, None);
            for (i, c) in inner.char_indices() {
                match (quote, c) {
                    (Some(q), c) if c == q => quote = None,
                    (Some(_), _) => {}
                    (None, '"' | '\'') => quote = Some(c),
                    (None, '(') => depth += 1,
                    (None, ')') if depth == 0 => {
                        end = Some(i);
                        break;
                    }
                    (None, ')') => depth -= 1,
                    (None, ',') if depth == 0 && comma.is_none() => comma = Some(i),
                    _ => {}
                }
            }
            let end = end?;
            let name = inner[..comma.unwrap_or(end)].trim();
            let got = match self.var(name, stack) {
                Some(v) => v,
                None => self.sub(inner[comma? + 1..end].trim(), stack)?,
            };
            out.push_str(&got);
            rest = &inner[end + 1..];
        }
        out.push_str(rest);
        Some(out.trim().to_string())
    }
}

/// What one box computes.
#[derive(Debug, PartialEq, Clone)]
pub struct Computed {
    pub content: Option<String>,
    /// The first string in `background-image`, `None` for none.
    pub image: Option<String>,
}

fn first_string(v: &str) -> Option<String> {
    let a = v.find('"')? + 1;
    Some(v[a..a + v[a..].find('"')?].to_string())
}

/// What the element and its `::before` compute.
pub fn compute(html: &str) -> (Computed, Computed) {
    let (css, attr) = parts(html);
    let el = winners(for_box(&css, attr.as_deref(), ELEMENT));
    let scope = Scope { own: &el, parent: None };
    let customs: HashMap<String, Option<String>> = el
        .keys()
        .filter(|k| k.starts_with("--"))
        .map(|k| (k.clone(), scope.var(k, &mut HashSet::new())))
        .collect();
    let one = |w: &HashMap<String, String>, s: &Scope<'_>| Computed {
        content: w.get("content").and_then(|v| s.sub(v, &mut HashSet::new())),
        image: w.get("background-image").and_then(|v| s.sub(v, &mut HashSet::new())).and_then(|v| first_string(&v)),
    };
    let element = one(&el, &scope);
    let be = winners(for_box(&css, None, BEFORE));
    let before = one(&be, &Scope { own: &be, parent: Some(&customs) });
    (element, before)
}
