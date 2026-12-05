//! Review 4809267818, as a class: wherever a sender puts a custom
//! property's URL, the aliases that carry it, its image use and its text
//! use, the text stays as written and the image reads only a rewritten
//! copy (nothing before Load images, the store's proxy after). Every
//! arrangement of a fixed set of declarations over one to three rules is
//! enumerated, in every order and every split, and checked against a small
//! cascade ([`cascade`]) in both load states, again with every rule
//! wrapped in `<!--` and `-->` (review 4809604046), which a browser skips
//! between a stylesheet's rules, and again so wrapped after a stray `;`
//! (review 4809718327), which makes the first rule's prelude `; <!-- …`,
//! one rule a browser drops whole.

mod cascade;

use cascade::{BEFORE, ELEMENT};
use mail_core::*;
use std::collections::HashMap;

const URL: &str = "http://localhost:8737/remote/hero.png";
const OTHER: &str = "http://localhost:8737/remote/other.png";
const CHAIN: [&str; 3] = ["--v", "--w", "--x"];

fn opened(html: &str) -> Opened {
    Opened {
        subject: String::new(),
        from: Person { name: String::new(), addr: String::new() },
        to: Vec::new(),
        cc: Vec::new(),
        date: 0,
        text: String::new(),
        html: Some(html.to_string()),
        attachments: Vec::new(),
        inline: HashMap::new(),
    }
}

/// Every order of `items`.
fn orders<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let first = rest.remove(i);
        for mut o in orders(&rest) {
            o.insert(0, first.clone());
            out.push(o);
        }
    }
    out
}

/// Every way to cut `items` into one to three runs, in order.
fn splits<T: Clone>(items: &[T]) -> Vec<Vec<Vec<T>>> {
    let n = items.len();
    let mut out = vec![vec![items.to_vec()]];
    for a in 1..n {
        out.push(vec![items[..a].to_vec(), items[a..].to_vec()]);
        for b in a + 1..n {
            out.push(vec![items[..a].to_vec(), items[a..b].to_vec(), items[b..].to_vec()]);
        }
    }
    out
}

/// How [`html`] writes a message's rules.
#[derive(Clone, Copy, PartialEq)]
enum Wrap {
    /// As they are.
    None,
    /// Each between `<!--` and `-->`.
    Comment,
    /// As [`Wrap::Comment`], after a `;`: a top-level `;` does not end a
    /// rule, so the first rule's prelude starts with it and no browser
    /// keeps the rule.
    Stray,
}

/// Where a run of declarations goes.
#[derive(Clone, Copy, PartialEq)]
enum At {
    Rule(&'static str),
    Style,
}

/// A message: its runs, each a rule (with some whitespace around its
/// selector, so rules written differently are still the same selector,
/// written as `wrap` says) or the element's style attribute.
fn html(runs: &[(At, Vec<String>)], wrap: Wrap) -> String {
    const PAD: [(&str, &str); 3] = [("", " "), ("\n  ", "\n"), (" ", "\t")];
    let mut css = if wrap == Wrap::Stray { ";".to_string() } else { String::new() };
    let mut style = String::new();
    for (i, (at, decls)) in runs.iter().enumerate() {
        match at {
            At::Rule(sel) => {
                let (a, b) = PAD[i % 3];
                let (open, close) = if wrap == Wrap::None { ("", "") } else { ("<!--", "-->") };
                css.push_str(&format!("{open}{a}{sel}{b}{{ {}; }}{close}\n", decls.join("; ")));
            }
            At::Style => style = decls.join(";"),
        }
    }
    let attr = if style.is_empty() { String::new() } else { format!(" style='{style}'") };
    format!("<style>{css}</style><div class=\"hero\"{attr}>x</div>")
}

/// What an image URL in the message becomes in a rendering: a `data:` URL
/// stays.
fn rewritten(url: &str, load: bool) -> Option<String> {
    if url.starts_with("data:") {
        return Some(url.to_string());
    }
    match url.strip_prefix("http://localhost:8737/remote/") {
        Some(name) if load => Some(format!("store/remote/{name}")),
        _ => None,
    }
}

/// `None` for an image that shows nothing.
fn shown(image: Option<String>) -> Option<String> {
    image.filter(|u| u != "data:,")
}

/// What went wrong with one arrangement in one load state, if anything.
fn check(html: &str, urls: usize, exact: bool, load: bool) -> Option<String> {
    let s = sanitise(&opened(html), load, Remote::StoreProxy);
    let (oe, ob) = cascade::compute(html);
    let (se, sb) = cascade::compute(&s.html);
    let mut wrong = Vec::new();
    let mut fetched = false;
    for (b, o, n) in [(ELEMENT, &oe, &se), (BEFORE, &ob, &sb)] {
        if o.content != n.content {
            wrong.push(format!("{b} content {:?} became {:?}", o.content, n.content));
        }
        fetched |= o.image.as_deref().is_some_and(|u| u.starts_with("http"));
        let want = shown(o.image.as_deref().and_then(|u| rewritten(u, load)));
        let got = shown(n.image.clone());
        if got != want {
            wrong.push(format!("{b} image {:?} became {:?}, wanted {want:?}", o.image, n.image));
        }
    }
    if !load && s.html.contains("store/remote/") {
        wrong.push("a proxied URL before Load images".into());
    }
    let counted = if exact { s.remote == urls } else { s.remote <= urls && (s.remote > 0) >= fetched };
    if !counted || s.blocked != if load { 0 } else { s.remote } {
        wrong.push(format!("counted ({}, {}) of {urls} URLs", s.remote, s.blocked));
    }
    (!wrong.is_empty()).then(|| format!("load {load}: {}\n{html}\n{}", wrong.join("; "), s.html))
}

/// The declarations of one family: the URL, `aliases` properties each
/// declared from the one before, an image use and a text use of members
/// `image` and `text` of that chain, and `extra`.
fn family(aliases: usize, image: usize, text: usize, alias: &dyn Fn(usize) -> String, extra: &[String]) -> Vec<String> {
    let mut d = vec![format!("--v: \"{URL}\"")];
    for k in 1..=aliases {
        d.push(alias(k));
    }
    d.push(format!("background-image: image-set(var({}))", CHAIN[image]));
    d.push(format!("content: var({})", CHAIN[text]));
    d.extend(extra.iter().cloned());
    d
}

fn plain(k: usize) -> String {
    format!("{}: var({})", CHAIN[k], CHAIN[k - 1])
}

/// Runs `place` on every family with up to `max` aliases, every order and
/// every split, its rules written each way [`Wrap`] has, and fails with
/// what went wrong. Returns how many arrangements were checked.
fn enumerate(
    max: usize,
    alias: &dyn Fn(usize) -> String,
    extra: &[String],
    urls: usize,
    place: &dyn Fn(&[Vec<String>]) -> Vec<Vec<(At, Vec<String>)>>,
    exact: bool,
) -> (usize, Vec<String>) {
    let mut n = 0;
    let mut failures = Vec::new();
    for aliases in 0..=max {
        for image in 0..=aliases {
            for text in 0..=aliases {
                let items = family(aliases, image, text, alias, extra);
                for order in orders(&items) {
                    for split in splits(&order) {
                        for runs in place(&split) {
                            for wrap in [Wrap::None, Wrap::Comment, Wrap::Stray] {
                                n += 1;
                                let h = html(&runs, wrap);
                                let wrong: Vec<String> =
                                    [false, true].into_iter().filter_map(|load| check(&h, urls, exact, load)).collect();
                                if !wrong.is_empty() {
                                    failures.push(wrong.join("\n"));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    (n, failures)
}

fn same(sel: &'static str) -> impl Fn(&[Vec<String>]) -> Vec<Vec<(At, Vec<String>)>> {
    move |split| vec![split.iter().map(|r| (At::Rule(sel), r.clone())).collect()]
}

fn report(what: &str, n: usize, expected: usize, failures: &[String]) {
    assert_eq!(n, expected, "{what}: arrangements enumerated");
    let reviewers = failures.iter().any(|f| f.contains(REVIEWERS_CSS));
    assert!(
        failures.is_empty(),
        "{what}: {} of {n} arrangements fail (review 4809267818's three rules among them: {reviewers}); first:\n{}",
        failures.len(),
        failures.iter().take(4).cloned().collect::<Vec<_>>().join("\n\n")
    );
}

/// The arrangement review 4809267818 gave, as [`html`] writes it.
const REVIEWERS_CSS: &str = ".hero::before { --v: \"http://localhost:8737/remote/hero.png\"; background-image: image-set(var(--v)); }\n\n  .hero::before\n{ --w: var(--v); }\n .hero::before\t{ content: var(--w); }";

#[test]
fn every_arrangement_of_one_pseudo_elements_rules_keeps_its_text_and_rewrites_its_image() {
    // 0 aliases: 3 items, 6 orders x 4 splits; 1: 4 x 24 x 7; 2: 9 x 120 x 11;
    // each as written, wrapped, and wrapped after a stray `;`.
    let (n, failures) = enumerate(2, &plain, &[], 1, &same(BEFORE), true);
    report("same ::before rules", n, 3 * (24 + 672 + 11_880), &failures);
}

#[test]
fn every_arrangement_with_a_later_url_keeps_its_text_and_rewrites_its_image() {
    let extra = [format!("--v: \"{OTHER}\"")];
    let (n, failures) = enumerate(1, &plain, &extra, 2, &same(BEFORE), true);
    report("a second URL", n, 3 * (24 * 7 + 4 * 120 * 11), &failures);
}

#[test]
fn every_arrangement_with_a_later_text_value_keeps_its_text_and_rewrites_its_image() {
    let extra = ["--v: \"Hello\"".to_string()];
    let (n, failures) = enumerate(1, &plain, &extra, 1, &same(BEFORE), true);
    report("a text redefinition", n, 3 * (24 * 7 + 4 * 120 * 11), &failures);
}

#[test]
fn every_arrangement_with_an_important_url_keeps_its_text_and_rewrites_its_image() {
    // The URL wins over a later text value only by `!important`.
    let extra = ["--v: \"Hello\"".to_string()];
    let important = |split: &[Vec<String>]| -> Vec<Vec<(At, Vec<String>)>> {
        vec![
            split
                .iter()
                .map(|r| {
                    let r = r.iter().map(|d| if d.contains(URL) { format!("{d} !important") } else { d.clone() });
                    (At::Rule(BEFORE), r.collect())
                })
                .collect(),
        ]
    };
    let (n, failures) = enumerate(1, &plain, &extra, 1, &important, true);
    report("an !important URL", n, 3 * (24 * 7 + 4 * 120 * 11), &failures);
}

#[test]
fn every_arrangement_through_a_fallback_keeps_its_text_and_rewrites_its_image() {
    let fallback = |k: usize| format!("{}: var(--missing, var({}))", CHAIN[k], CHAIN[k - 1]);
    let (n, failures) = enumerate(2, &fallback, &[], 1, &same(BEFORE), true);
    report("aliases through fallbacks", n, 3 * (24 + 672 + 11_880), &failures);
}

#[test]
fn every_arrangement_over_rules_and_a_style_attribute_keeps_its_text_and_rewrites_its_image() {
    // Each split's runs as `.hero` rules, or one of them as the element's
    // style attribute.
    let place = |split: &[Vec<String>]| -> Vec<Vec<(At, Vec<String>)>> {
        let mut out: Vec<Vec<(At, Vec<String>)>> = Vec::new();
        for style in 0..=split.len() {
            out.push(
                split
                    .iter()
                    .enumerate()
                    .map(|(i, r)| (if i == style { At::Style } else { At::Rule(ELEMENT) }, r.clone()))
                    .collect(),
            );
        }
        out
    };
    let (n, failures) = enumerate(1, &plain, &[], 1, &place, true);
    // Per order, splits into 1, 2 and 3 runs have 2, 3 and 4 placings.
    report("rules and a style attribute", n, 3 * (6 * (2 + 2 * 3 + 4) + 4 * 24 * (2 + 3 * 3 + 3 * 4)), &failures);
}

#[test]
fn every_arrangement_over_an_element_and_its_before_keeps_its_text_and_rewrites_its_image() {
    // Each run for the element or its `::before`, which inherits the
    // element's custom properties and passes nothing back.
    let place = |split: &[Vec<String>]| -> Vec<Vec<(At, Vec<String>)>> {
        (0..1usize << split.len())
            .map(|mask| {
                split
                    .iter()
                    .enumerate()
                    .map(|(i, r)| (At::Rule(if mask >> i & 1 == 1 { BEFORE } else { ELEMENT }), r.clone()))
                    .collect()
            })
            .collect()
    };
    let (n, failures) = enumerate(1, &plain, &[], 1, &place, false);
    report("an element and its ::before", n, 3 * (6 * (2 + 2 * 4 + 8) + 4 * 24 * (2 + 3 * 4 + 3 * 8)), &failures);
}

/// Each run for the element or its `::before`, after `reg`.
fn after(reg: &[String]) -> impl Fn(&[Vec<String>]) -> Vec<Vec<(At, Vec<String>)>> + '_ {
    move |split| {
        (0..1usize << split.len())
            .map(|mask| {
                let runs = split
                    .iter()
                    .enumerate()
                    .map(|(i, r)| (At::Rule(if mask >> i & 1 == 1 { BEFORE } else { ELEMENT }), r.clone()));
                std::iter::once((At::Rule("@property --v"), reg.to_vec())).chain(runs).collect()
            })
            .collect()
    }
}

#[test]
fn every_arrangement_of_a_registered_property_keeps_its_text_and_rewrites_its_image() {
    // Review 4809446974: `@property` decides whether `::before` (as any
    // child) inherits `--v`, and what it is where nothing declares it; the
    // shadow must do the same. Its initial value is a second URL, or a GIF.
    let mut n = 0;
    let mut failures = Vec::new();
    for inherits in ["false", "true"] {
        for initial in [format!("\"{OTHER}\""), "\"data:image/gif,GIF89a\"".to_string()] {
            let reg = ["syntax: \"*\"".to_string(), format!("inherits: {inherits}"), format!("initial-value: {initial}")];
            let (k, f) = enumerate(1, &plain, &[], 2, &after(&reg), false);
            n += k;
            failures.extend(f);
        }
    }
    report("a registered property", n, 3 * 4 * (6 * (2 + 2 * 4 + 8) + 4 * 24 * (2 + 3 * 4 + 3 * 8)), &failures);
}
