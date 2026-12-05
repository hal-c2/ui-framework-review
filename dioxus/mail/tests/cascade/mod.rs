//! A small cascade for the tests: what one `.hero` element and its
//! `::before` compute for `content` and `background-image`, from a
//! stylesheet written as the tests write it (`sel { a: b; … }`, no `;` or
//! `}` inside values) and the element's style attribute. Later wins,
//! `!important` wins, the style attribute beats normal rules, custom
//! properties inherit from the element into `::before`, and `var()` takes
//! its fallback when the name is unset or in a cycle. An `@property`
//! rule (`syntax`, `inherits`, `initial-value`) registers a name: unset, or
//! invalid when computed, it inherits only with `inherits: true` and
//! otherwise takes its initial value. A `<!--` or `-->` before a rule is
//! skipped, as a browser skips it at a stylesheet's top level.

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

/// A top-level rule's prelude, after the `<!--` and `-->` before it.
fn prelude(mut sel: &str) -> &str {
    loop {
        sel = sel.trim_start();
        match sel.strip_prefix("<!--").or_else(|| sel.strip_prefix("-->")) {
            Some(rest) => sel = rest,
            None => return sel,
        }
    }
}

fn for_box(css: &str, attr: Option<&str>, selector: &str) -> Vec<Decl> {
    let norm = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = Vec::new();
    for rule in css.split('}') {
        let Some((sel, body)) = rule.split_once('{') else { continue };
        if prelude(sel).split(',').any(|s| norm(s) == selector) {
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

/// A registered custom property.
struct Reg {
    inherits: bool,
    initial: Option<String>,
}

/// The `@property` rules in `css`, the last for a name winning; one
/// without `syntax` and `inherits`, or with a `syntax` other than `"*"`
/// and no initial value, registers nothing.
fn registry(css: &str) -> HashMap<String, Reg> {
    let mut out = HashMap::new();
    for rule in css.split('}') {
        let Some((sel, body)) = rule.split_once('{') else { continue };
        let Some(name) = prelude(sel).trim().strip_prefix("@property") else { continue };
        let d = decls(body, false);
        let get = |k: &str| d.iter().rev().find(|x| x.name == k).map(|x| x.value.clone());
        let (Some(syntax), Some(inherits)) = (get("syntax"), get("inherits")) else { continue };
        let initial = get("initial-value");
        if !matches!(inherits.as_str(), "true" | "false") || (syntax != "\"*\"" && initial.is_none()) {
            continue;
        }
        out.insert(name.trim().to_string(), Reg { inherits: inherits == "true", initial });
    }
    out
}

struct Scope<'a> {
    own: &'a HashMap<String, String>,
    parent: Option<&'a HashMap<String, Option<String>>>,
    reg: &'a HashMap<String, Reg>,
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
                // A registered property invalid when computed is unset.
                if r.is_none() && self.reg.contains_key(name) { self.unset(name) } else { r }
            }
            None => self.unset(name),
        }
    }

    /// What `name` is where nothing declares it.
    fn unset(&self, name: &str) -> Option<String> {
        let parent = || self.parent.and_then(|p| p.get(name).cloned().flatten());
        match self.reg.get(name) {
            Some(r) if !r.inherits => r.initial.clone(),
            // The element's parent declares nothing.
            Some(r) if self.parent.is_none() => r.initial.clone(),
            Some(_) | None => parent(),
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
    let reg = registry(&css);
    let el = winners(for_box(&css, attr.as_deref(), ELEMENT));
    let scope = Scope { own: &el, parent: None, reg: &reg };
    let customs: HashMap<String, Option<String>> = el
        .keys()
        .filter(|k| k.starts_with("--"))
        .chain(reg.keys())
        .map(|k| (k.clone(), scope.var(k, &mut HashSet::new())))
        .collect();
    let one = |w: &HashMap<String, String>, s: &Scope<'_>| Computed {
        content: w.get("content").and_then(|v| s.sub(v, &mut HashSet::new())),
        image: w.get("background-image").and_then(|v| s.sub(v, &mut HashSet::new())).and_then(|v| first_string(&v)),
    };
    let element = one(&el, &scope);
    let be = winners(for_box(&css, None, BEFORE));
    let before = one(&be, &Scope { own: &be, parent: Some(&customs), reg: &reg });
    (element, before)
}
