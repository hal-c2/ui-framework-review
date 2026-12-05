//! CSS `url()` goes the way `<img src>` goes (FAIRNESS B25): blocked and
//! counted until Load images, then through `store/remote/`, never straight
//! to its host.

mod cascade;

use mail_core::*;
use std::collections::HashMap;
use std::sync::Arc;

fn opened(html: &str) -> Opened {
    let mut inline = HashMap::new();
    inline.insert("logo@x".to_string(), ("image/png".to_string(), Arc::from(&b"\x89PNG"[..])));
    Opened {
        subject: String::new(),
        from: Person { name: String::new(), addr: String::new() },
        to: Vec::new(),
        cc: Vec::new(),
        date: 0,
        text: String::new(),
        html: Some(html.to_string()),
        attachments: Vec::new(),
        inline,
    }
}

const MAIL: &str = r#"<html><head><style>
.hero { background: url(http://localhost:8737/remote/hero.png) no-repeat; }
.side { background-image: url( "https://tracker.example/p.gif" ); }
.set { background-image: image-set("http://localhost:8737/remote/a.png" 1x, url('//cdn.example/b.png') 2x); }
.esc { background: \75 rl(http://localhost:8737/remote/esc.png); }
.cid { background: url(cid:logo@x); }
</style></head><body>
<table><tr><td style="background:url('http://localhost:8737/remote/cell.png')">x</td></tr></table>
<div style="background-image:URL(HTTPS://other.example/q.png)">y</div>
<p title="<style>a{background:url(http://localhost:8737/remote/no.png)}</style>">z</p>
<img src="http://localhost:8737/remote/img.png">
</body></html>"#;

/// Every URL in a rendering that would be fetched from somewhere other than
/// the page itself.
fn hosts(html: &str) -> Vec<&str> {
    ["localhost:8737", "tracker.example", "cdn.example", "other.example"]
        .into_iter()
        .filter(|h| {
            // The one `<p title>` mentions a URL as text, which loads nothing.
            html.replace("http://localhost:8737/remote/no.png", "").contains(h)
        })
        .collect()
}

#[test]
fn css_urls_are_blocked_and_counted_before_load_images() {
    let s = sanitise(&opened(MAIL), false, Remote::StoreProxy);
    // img + hero + side + two in the image-set + esc + cell + div.
    assert_eq!(s.remote, 8, "{}", s.html);
    assert_eq!(s.blocked, 8, "{}", s.html);
    assert_eq!(hosts(&s.html), Vec::<&str>::new(), "{}", s.html);
    assert!(!s.html.contains("store/remote/"), "{}", s.html);
    assert!(s.html.contains("data:image/png;base64,"), "cid: is inlined: {}", s.html);
}

#[test]
fn css_urls_go_through_the_store_proxy_after_load_images() {
    let s = sanitise(&opened(MAIL), true, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (8, 0), "{}", s.html);
    for name in ["hero.png", "a.png", "esc.png", "cell.png", "img.png"] {
        assert!(s.html.contains(&format!("store/remote/{name}")), "{name}: {}", s.html);
    }
    // Hosts the proxy does not serve are dropped, not fetched.
    assert_eq!(hosts(&s.html), Vec::<&str>::new(), "{}", s.html);
    assert!(!s.html.contains("store/remote/no.png"), "an attribute's text is not CSS: {}", s.html);
}

#[test]
fn direct_keeps_css_urls_as_written_once_loaded() {
    let s = sanitise(&opened(MAIL), true, Remote::Direct);
    assert!(s.html.contains("http://localhost:8737/remote/hero.png"), "{}", s.html);
    assert!(s.html.contains("https://tracker.example/p.gif"), "{}", s.html);
}

#[test]
fn a_rewritten_url_cannot_close_its_style_element() {
    let html = r#"<style>a{background:url("http://localhost:8737/remote/\3c/style\3e\3cscript\3e")}</style>"#;
    let s = sanitise(&opened(html), true, Remote::StoreProxy);
    assert_eq!(s.html.matches("</style>").count(), 1, "{}", s.html);
    assert!(!s.html.contains("<script"), "{}", s.html);
}

#[test]
fn css_without_urls_is_unchanged() {
    let css = ".a { color: red; } /* url(http://x) in a comment */ .b{margin:0 auto}";
    assert_eq!(css_urls(css, &|_| None), css);
}

#[test]
fn imports_and_fonts_are_never_fetched_nor_counted_as_images() {
    // CodeRabbit 4809282540: a stylesheet or a font is no image; the frame's
    // policy refuses both, so each is blanked in both load states and Load
    // images is not offered for it.
    let html = r#"<style>@import "https://tracker.example/s.css"; @import/**/'http://localhost:8737/remote/t.css' screen; @import url(http://localhost:8737/remote/u.css);
@font-face { font-family: F; src: url(http://localhost:8737/remote/f.woff) format("woff"), local("F"); }
a{content:"https://tracker.example/text"}</style>"#;
    for load in [false, true] {
        let s = sanitise(&opened(html), load, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (0, 0), "load {load}: {}", s.html);
        assert!(s.html.contains(r#"content:"https://tracker.example/text""#), "a plain string is not a URL: {}", s.html);
        for gone in ["s.css", "t.css", "u.css", "f.woff"] {
            assert!(!s.html.contains(gone), "load {load}: {gone}: {}", s.html);
        }
        assert!(s.html.contains(r#"format("woff"), local("F")"#), "{}", s.html);
    }
}

#[test]
fn strings_that_var_can_put_into_an_image_set_are_urls() {
    let html = r#"<style>
.a { background-image: image-set(var(--missing, "https://tracker.example/a.gif") 1x type("image/png")); }
.b { --x: "https://tracker.example/b.gif"; --label: "Inbox"; background-image: image-set(var(--x)); content: var(--label); }
</style><div style='--y:"//cdn.example/c.gif";background-image:image-set(var(--y))'>x</div>"#;
    let s = sanitise(&opened(html), false, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (3, 3), "{}", s.html);
    assert_eq!(hosts(&s.html), Vec::<&str>::new(), "{}", s.html);
    assert!(s.html.contains(r#"type("image/png")"#), "type() is not a URL: {}", s.html);
    assert!(s.html.contains(r#"--label: "Inbox""#), "text in a custom property stays: {}", s.html);
}

#[test]
fn a_url_shaped_label_in_a_custom_property_stays_text() {
    let html = r#"<style>.h { --label: "https://example.org/help"; content: var(--label); }</style><p style='--tip:"//example.org/tip";content:var(--tip)'>x</p>"#;
    for load in [false, true] {
        let s = sanitise(&opened(html), load, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (0, 0), "no image here: {}", s.html);
        assert!(s.html.contains(r#"--label: "https://example.org/help""#), "{}", s.html);
        assert!(s.html.contains("--tip:&quot;//example.org/tip&quot;"), "{}", s.html);
    }
}

#[test]
fn a_custom_property_that_reaches_an_image_elsewhere_is_a_url() {
    // Set in a stylesheet, put into an image by a style attribute, and
    // through a second property.
    let html = r#"<style>.a { --x: "https://tracker.example/b.gif"; --y: var(--x); }</style><div class="a" style="background-image:image-set(var(--y))">x</div>"#;
    let s = sanitise(&opened(html), false, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (1, 1), "{}", s.html);
    assert_eq!(hosts(&s.html), Vec::<&str>::new(), "{}", s.html);
    let s = sanitise(&opened(html.replace("https://tracker.example/b.gif", "http://localhost:8737/remote/b.gif").as_str()), true, Remote::StoreProxy);
    assert!(s.html.contains(r#"--x: "store/remote/b.gif""#), "{}", s.html);
}

#[test]
fn a_name_reused_in_unrelated_rules_keeps_every_text_that_could_inherit_it() {
    // `.label::before`'s `--value` is read only by `::before` rules, and none
    // of them puts it into an image: it stays. `.hero`'s is inherited by
    // whatever is inside a `.hero`, which may be a `.label`, so its text
    // stays too and its image reads the rewritten copy (CodeRabbit
    // 4809282529).
    let html = r#"<style>
.label::before { --value: "https://example.org/help"; content: var(--value); }
.hero { --value: "http://localhost:8737/remote/hero.png"; background-image: image-set(var(--value)); }
</style>"#;
    for (load, image) in [(false, "data:,"), (true, "store/remote/hero.png")] {
        let s = sanitise(&opened(html), load, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "one image, not two: {}", s.html);
        assert!(s.html.contains(r#"--value: "https://example.org/help"; content"#), "the label stays: {}", s.html);
        assert!(
            s.html.contains(&format!(r#"--value: "http://localhost:8737/remote/hero.png";--mail-image--value: "{image}";"#)),
            "{}",
            s.html
        );
        assert!(s.html.contains("image-set(var(--mail-image--value))"), "{}", s.html);
    }
}

#[test]
fn a_string_that_is_both_text_and_an_image_stays_and_its_image_reads_a_rewritten_copy() {
    // The two layouts a sender can use: one rule, and the same selector
    // split over two rules.
    for html in [
        r#"<style>.hero::before { --value: "http://localhost:8737/remote/hero.png"; content: var(--value); background-image: image-set(var(--value)); }</style>"#,
        r#"<style>
.hero::before { --value: "http://localhost:8737/remote/hero.png"; content: var(--value); }
.hero::before { background-image: image-set(var(--value)); }
</style>"#,
    ] {
        let s = sanitise(&opened(html), false, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (1, 1), "Load images is offered: {}", s.html);
        assert!(
            s.html.contains(r#"--value: "http://localhost:8737/remote/hero.png";--mail-image--value: "data:,";"#),
            "the text stays: {}",
            s.html
        );
        assert!(s.html.contains("image-set(var(--mail-image--value))"), "{}", s.html);
        let s = sanitise(&opened(html), true, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (1, 0), "{}", s.html);
        assert!(
            s.html.contains(r#"--value: "http://localhost:8737/remote/hero.png";--mail-image--value: "store/remote/hero.png";"#),
            "{}",
            s.html
        );
        assert!(s.html.contains("image-set(var(--mail-image--value))"), "{}", s.html);
    }
}

#[test]
fn a_string_whose_text_is_in_another_rule_with_its_selector_stays() {
    // Review 4809056856: the declaration and its image in one rule, the
    // text in another rule with the same selector; and the text reached
    // through a property that rule declares.
    for (html, text) in [
        (
            r#"<style>.hero::before { --v: "http://localhost:8737/remote/hero.png"; background-image: image-set(var(--v)); } .hero::before { content: var(--v); }</style>"#,
            ".hero::before { content: var(--v); }",
        ),
        (
            r#"<style>.hero::before { --v: "http://localhost:8737/remote/hero.png"; background-image: image-set(var(--v)); } .hero::before { --w: var(--v); content: var(--w); }</style>"#,
            ".hero::before { --w: var(--v); content: var(--w); }",
        ),
    ] {
        for (load, image) in [(false, "data:,"), (true, "store/remote/hero.png")] {
            let s = sanitise(&opened(html), load, Remote::StoreProxy);
            assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "load {load}: {}", s.html);
            assert!(
                s.html.contains(&format!(r#"--v: "http://localhost:8737/remote/hero.png";--mail-image--v: "{image}";"#)),
                "load {load}: the text stays, the image reads the copy: {}",
                s.html
            );
            assert!(s.html.contains("background-image: image-set(var(--mail-image--v)); }"), "load {load}: {}", s.html);
            assert!(s.html.contains(text), "load {load}: {}", s.html);
            if !load {
                assert!(!s.html.contains("store/remote/"), "{}", s.html);
            }
        }
    }
}

#[test]
fn a_declaration_that_may_reach_text_or_an_image_keeps_its_text() {
    // `.x` does not use its `--v`; the message puts `--v` into both text and
    // an image. The string stays for `.t`, and `.i` reads the rewritten copy
    // `.x` declares beside it.
    let html = r#"<style>
.x { --v: "https://tracker.example/t.gif"; }
.t { content: var(--v); }
.i { background-image: image-set(var(--v)); }
</style>"#;
    let s = sanitise(&opened(html), false, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (1, 1), "{}", s.html);
    assert!(s.html.contains(r#"--v: "https://tracker.example/t.gif";--mail-image--v: "data:,";"#), "{}", s.html);
    assert!(s.html.contains(r#".i { background-image: image-set(var(--mail-image--v)); }"#), "{}", s.html);
}

#[test]
fn an_image_use_whose_value_varies_reads_each_declarations_rewritten_copy() {
    // Two declarations give `--v` two values, and a fallback says `--w` may
    // not be set: the cascade still picks between them, through the copies,
    // and the fallback is rewritten like any image string.
    let html = r#"<style>
.x { --v: "https://tracker.example/t.gif"; --w: "https://tracker.example/w.gif"; }
.y { --v: "https://tracker.example/u.gif"; }
.t { content: var(--v) var(--w); }
.i { background-image: image-set(var(--v)); }
.j { background-image: image-set(var(--w, "data:,")); }
</style>"#;
    let s = sanitise(&opened(html), false, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (3, 3), "{}", s.html);
    let images = ["t", "w", "u"].iter().fold(s.html.clone(), |h, x| {
        h.replace(&format!(r#""https://tracker.example/{x}.gif";--mail-image"#), "")
    });
    assert_eq!(hosts(&images), Vec::<&str>::new(), "only the text has a host: {}", s.html);
    assert!(s.html.contains(r#"--v: "https://tracker.example/t.gif";--mail-image--v: "data:,";"#), "{}", s.html);
    assert!(s.html.contains(r#"--v: "https://tracker.example/u.gif";--mail-image--v: "data:,";"#), "{}", s.html);
    assert!(s.html.contains("image-set(var(--mail-image--v))"), "{}", s.html);
    assert!(s.html.contains(r#"image-set(var(--mail-image--w, "data:,"))"#), "{}", s.html);
    assert_eq!(img_src(&srcdoc(&s, true, Some("http://127.0.0.1:8080/app/store/remote/"))), ["data:", "http://127.0.0.1:8080/app/store/remote/"]);
}

#[test]
fn text_declared_for_another_rule_gives_an_image_nothing() {
    // `.hero` is not inside `.label::before`, so in a browser its image
    // reads no `--value` and shows nothing; it must not get the label's URL.
    let html = r#"<style>
.label::before { --value: "http://localhost:8737/remote/hero.png"; content: var(--value); }
.hero { background-image: image-set(var(--value)); }
</style>"#;
    for load in [false, true] {
        let s = sanitise(&opened(html), load, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (0, 0), "no image here: {}", s.html);
        assert!(s.html.contains(r#".label::before { --value: "http://localhost:8737/remote/hero.png"; content: var(--value); }"#), "{}", s.html);
        assert!(s.html.contains(".hero { background-image: image-set(var(--mail-image--value)); }"), "{}", s.html);
        assert!(!s.html.contains("store/remote/"), "{}", s.html);
    }
}

#[test]
fn an_alias_carries_the_rewritten_copy_into_an_image() {
    let html = r#"<style>.hero::before { --value: "http://localhost:8737/remote/hero.png"; --alias: var(--value); content: var(--value); background-image: image-set(var(--alias)); }</style>"#;
    let s = sanitise(&opened(html), false, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (1, 1), "Load images is offered: {}", s.html);
    assert!(s.html.contains(r#"--value: "http://localhost:8737/remote/hero.png";--mail-image--value: "data:,";"#), "{}", s.html);
    assert!(s.html.contains("--alias: var(--mail-image--value);"), "{}", s.html);
    assert!(s.html.contains("content: var(--value);"), "the text stays: {}", s.html);
    let s = sanitise(&opened(html), true, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (1, 0), "{}", s.html);
    assert!(s.html.contains(r#"--mail-image--value: "store/remote/hero.png";"#), "{}", s.html);
    assert!(s.html.contains("--alias: var(--mail-image--value);"), "{}", s.html);
}

#[test]
fn many_custom_properties_are_decided_in_one_pass() {
    // A long chain and a wide block: each name is worked out once per block,
    // so this stays quick in a debug build.
    let mut css = String::from(".a { --p0: \"http://localhost:8737/remote/p.png\";");
    for i in 1..3000 {
        css.push_str(&format!(" --p{i}: var(--p{}) \"https://example.org/{i}\";", i - 1));
    }
    css.push_str(" background-image: image-set(var(--p2999)); }");
    for i in 0..3000 {
        css.push_str(&format!(" .b{i} {{ --q{i}: \"https://example.org/q\"; content: var(--q{i}); }}"));
    }
    let html = format!("<style>{css}</style>");
    let started = std::time::Instant::now();
    let s = sanitise(&opened(&html), false, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (3000, 3000));
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "{:?}", started.elapsed());
}

/// The sources a frame's policy lets images load from.
fn img_src(doc: &str) -> Vec<&str> {
    let at = doc.find("img-src ").expect("an img-src directive") + "img-src ".len();
    doc[at..].split(';').next().unwrap().split_whitespace().collect()
}

#[test]
fn a_loaded_frame_takes_images_from_the_store_proxy_only() {
    const PROXY: &str = "http://app.test:8080/web/store/remote/";
    let html = r#"<style>.b { --x: "https://tracker.example/b.gif"; background-image: image-set(var(--x)); }</style>"#;
    let s = sanitise(&opened(html), true, Remote::StoreProxy);
    assert_eq!(hosts(&s.html), Vec::<&str>::new(), "{}", s.html);
    assert_eq!(img_src(&srcdoc(&s, true, Some(PROXY))), ["data:", PROXY]);
    // A URL the sanitiser did not see still cannot leave: the browser is told
    // to refuse every image source but the proxy.
    let mut missed = sanitise(&opened(""), true, Remote::StoreProxy);
    missed.html = html.to_string();
    let doc = srcdoc(&missed, true, Some(PROXY));
    assert_eq!(img_src(&doc), ["data:", PROXY], "{doc}");
    assert!(doc.contains("default-src 'none'"), "{doc}");
    assert_eq!(img_src(&srcdoc(&s, false, Some(PROXY))), ["data:"]);
    // CodeRabbit 4809282557: with no proxy to name, a rendering through
    // the proxy loads inline images only; only a direct one allows any host.
    assert_eq!(img_src(&srcdoc(&s, true, None)), ["data:"]);
    let direct = sanitise(&opened(html), true, Remote::Direct);
    assert_eq!(img_src(&srcdoc(&direct, true, None)), ["data:", "http:", "https:", "*"]);
}

#[test]
fn the_proxy_source_cannot_widen_the_policy() {
    let s = sanitise(&opened(""), true, Remote::StoreProxy);
    let doc = srcdoc(&s, true, Some("http://h:1/a;b,c d\"e/store/remote/?q=1;x#f"));
    assert_eq!(img_src(&doc), ["data:", "http://h:1/a%3Bb%2Cc%20d%22e/store/remote/"], "{doc}");
}

/// The element's and its `::before`'s `content` and image, before and
/// after, for a message whose element is `<div class="hero">`.
fn computed(html: &str, load: bool) -> ((cascade::Computed, cascade::Computed), (cascade::Computed, cascade::Computed), Sanitised) {
    let html = format!("{html}<div class=\"hero\">x</div>");
    let s = sanitise(&opened(&html), load, Remote::StoreProxy);
    (cascade::compute(&html), cascade::compute(&s.html), s)
}

#[test]
fn review_4809267818_an_alias_in_a_rule_of_its_own_carries_text() {
    let html = r#"<style>.hero::before { --v: "http://localhost:8737/remote/hero.png"; background-image: image-set(var(--v)); } .hero::before { --w: var(--v); } .hero::before { content: var(--w); }</style>"#;
    for (load, image) in [(false, None), (true, Some("store/remote/hero.png"))] {
        let ((_, before), (_, after), s) = computed(html, load);
        assert_eq!(after.content, before.content, "load {load}: the text stays: {}", s.html);
        assert_eq!(after.image.filter(|u| u != "data:,").as_deref(), image, "load {load}: {}", s.html);
        assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "{}", s.html);
        // What c/probe/shadow-probe.mjs ("three-now-") runs in Chromium.
        let copy = image.unwrap_or("data:,");
        assert!(
            s.html.contains(&format!(
                r#"<style>.hero::before {{ --v: "http://localhost:8737/remote/hero.png";--mail-image--v: "{copy}"; background-image: image-set(var(--mail-image--v)); }} .hero::before {{ --w: var(--v); }} .hero::before {{ content: var(--w); }}</style>"#
            )),
            "{}",
            s.html
        );
    }
}

#[test]
fn an_elements_text_is_kept_for_what_inherits_it() {
    // CodeRabbit 4809282529: `.hero`'s own rules put `--v` into an image
    // only, but its `::before` and anything inside it inherit `--v`.
    let html = r#"<style>.hero { --v: "http://localhost:8737/remote/hero.png"; background-image: image-set(var(--v)); } .hero::before { content: var(--v); } .hero .label { content: var(--v); }</style>"#;
    for (load, image) in [(false, None), (true, Some("store/remote/hero.png"))] {
        let ((_, b0), (e1, b1), s) = computed(html, load);
        assert_eq!(b1.content, b0.content, "load {load}: the ::before text stays: {}", s.html);
        assert_eq!(e1.image.filter(|u| u != "data:,").as_deref(), image, "load {load}: {}", s.html);
        let copy = image.unwrap_or("data:,");
        assert!(
            s.html.contains(&format!(
                r#".hero {{ --v: "http://localhost:8737/remote/hero.png";--mail-image--v: "{copy}"; background-image: image-set(var(--mail-image--v)); }} .hero::before {{ content: var(--v); }}"#
            )),
            "{}",
            s.html
        );
    }
}

#[test]
fn selectors_that_differ_only_inside_quotes_are_not_one_rule() {
    // CodeRabbit 4809282523: `[title="x  y"]` and `[title="x y"]` match
    // different elements; neither decides for the other, and `.b::before`
    // can inherit the first one's `--v` as text.
    let html = r#"<style>.a[title="x  y"] { --v: "http://localhost:8737/remote/hero.png"; } .a[title="x y"] { background-image: image-set(var(--v)); } .b::before { content: var(--v); }</style>"#;
    let s = sanitise(&opened(html), false, Remote::StoreProxy);
    assert!(s.html.contains(r#"--v: "http://localhost:8737/remote/hero.png";--mail-image--v: "data:,";"#), "{}", s.html);
    assert!(s.html.contains("image-set(var(--mail-image--v))"), "{}", s.html);
    assert_eq!((s.remote, s.blocked), (1, 1), "{}", s.html);
}

#[test]
fn a_shadow_is_never_one_of_the_senders_properties() {
    // CodeRabbit 4809282513: the sender's own `--mail-image--v` stays theirs.
    let html = r#"<style>.hero::before { --mail-image--v: "Label"; --v: "http://localhost:8737/remote/hero.png"; content: var(--mail-image--v) var(--v); background-image: image-set(var(--v)); }</style>"#;
    for (load, image) in [(false, None), (true, Some("store/remote/hero.png"))] {
        let ((_, b0), (_, b1), s) = computed(html, load);
        assert_eq!(b1.content, b0.content, "load {load}: {}", s.html);
        assert_eq!(b1.image.filter(|u| u != "data:,").as_deref(), image, "load {load}: {}", s.html);
        let copy = image.unwrap_or("data:,");
        assert!(
            s.html.contains(&format!(
                r#"--mail-image--v: "Label"; --v: "http://localhost:8737/remote/hero.png";--mail-image1--v: "{copy}"; content: var(--mail-image--v) var(--v); background-image: image-set(var(--mail-image1--v));"#
            )),
            "{}",
            s.html
        );
    }
}

#[test]
fn an_important_declaration_rewritten_in_place_keeps_its_shadow() {
    // CodeRabbit 4809282550: `--v` is rewritten in place for `::before`,
    // where only an image reads it; its shadow, `var(--v)`, must win where
    // `--v` wins, over the copy a later rule for the same box declares.
    let html = r#"<style>.hero::before { --v: "http://localhost:8737/remote/hero.png" !important; background-image: image-set(var(--v)); } .hero::before, .other { --v: "http://localhost:8737/remote/other.png"; } .label { content: var(--v); }</style>"#;
    for (load, image) in [(false, None), (true, Some("store/remote/hero.png"))] {
        let ((_, _), (_, b1), s) = computed(html, load);
        assert_eq!(b1.image.filter(|u| u != "data:,").as_deref(), image, "load {load}: {}", s.html);
        let (hero, other) = if load { ("store/remote/hero.png", "store/remote/other.png") } else { ("data:,", "data:,") };
        assert!(
            s.html.contains(&format!(
                r#"--v: "{hero}" !important;--mail-image--v:var(--v) !important; background-image: image-set(var(--mail-image--v)); }} .hero::before, .other {{ --v: "http://localhost:8737/remote/other.png";--mail-image--v: "{other}"; }}"#
            )),
            "{}",
            s.html
        );
    }
}

#[test]
fn a_url_a_shadow_copies_is_counted_once() {
    // CodeRabbit 4809282554.
    let html = r#"<style>.hero::before { --v: url(http://localhost:8737/remote/hero.png); content: var(--v); background-image: image-set(var(--v)); }</style>"#;
    let s = sanitise(&opened(html), false, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (1, 1), "{}", s.html);
    let s = sanitise(&opened(html), true, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (1, 0), "{}", s.html);
    assert_eq!(s.html.matches("store/remote/hero.png").count(), 2, "in place and in the copy: {}", s.html);
}

#[test]
fn a_relative_string_an_image_reads_is_not_fetched() {
    // CodeRabbit 4809282546: in an image every string is a URL, a relative
    // one too, which would load from the page's own origin.
    let html = r#"<style>.hero::before { --v: "hero.png"; background-image: image-set(var(--v)); } .side::before { --w: "side.png"; content: var(--w); background-image: image-set(var(--w)); }</style>"#;
    for load in [false, true] {
        let s = sanitise(&opened(html), load, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (0, 0), "{}", s.html);
        assert!(!s.html.contains("hero.png"), "load {load}: {}", s.html);
        assert!(s.html.contains(r#"--w: "side.png";--mail-image--w: "data:,";"#), "load {load}: the text stays: {}", s.html);
    }
}

#[test]
fn review_4809446974_a_shadow_is_registered_as_its_property_is() {
    // `--v` does not inherit and starts as a GIF: `.hero`'s `data:,` stays
    // on `.hero`, and its `::before` (as a child would) shows the GIF.
    let reg = r#"@property --v { syntax: "*"; inherits: false; initial-value: "data:image/gif,GIF89a"; }"#;
    let html = format!(
        r#"<style>{reg} .hero {{ --v: "data:,"; content: var(--v); }} .hero::before {{ background-image: image-set(var(--v)); }}</style>"#
    );
    for load in [false, true] {
        let ((e0, b0), (e1, b1), s) = computed(&html, load);
        assert_eq!(b0.image.as_deref(), Some("data:image/gif,GIF89a"));
        assert_eq!((e1.content, b1.image), (e0.content, b0.image), "load {load}: {}", s.html);
        assert_eq!((s.remote, s.blocked), (0, 0), "{}", s.html);
        // What c/probe/shadow-probe.mjs ("child-now") runs in Chromium.
        assert!(
            s.html.contains(&format!(
                r#"<style>@property --mail-image--v{{ syntax: "*"; inherits: false; initial-value: "data:image/gif,GIF89a"; }}{reg} .hero {{ --v: "data:,";--mail-image--v: "data:,"; content: var(--v); }} .hero::before {{ background-image: image-set(var(--mail-image--v)); }}</style>"#
            )),
            "{}",
            s.html
        );
    }
}

#[test]
fn a_registered_initial_value_that_is_text_and_an_image_stays_and_its_image_reads_a_rewritten_copy() {
    for inherits in ["true", "false"] {
        let html = format!(
            r#"<style>@property --v {{ syntax: "*"; inherits: {inherits}; initial-value: "http://localhost:8737/remote/hero.png"; }} .hero::before {{ content: var(--v); background-image: image-set(var(--v)); }}</style>"#
        );
        for (load, image) in [(false, None), (true, Some("store/remote/hero.png"))] {
            let ((_, b0), (_, b1), s) = computed(&html, load);
            assert_eq!(b0.image.as_deref(), Some("http://localhost:8737/remote/hero.png"));
            assert_eq!(b1.content, b0.content, "load {load}: the text stays: {}", s.html);
            assert_eq!(b1.image.filter(|u| u != "data:,").as_deref(), image, "load {load}: {}", s.html);
            assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "{}", s.html);
            let copy = image.unwrap_or("data:,");
            assert!(
                s.html.contains(&format!(
                    r#"<style>@property --mail-image--v{{ syntax: "*"; inherits: {inherits}; initial-value: "{copy}"; }}@property --v {{ syntax: "*"; inherits: {inherits}; initial-value: "http://localhost:8737/remote/hero.png"; }}"#
                )),
                "{}",
                s.html
            );
        }
    }
}

#[test]
fn a_registered_initial_value_only_an_image_reads_is_rewritten_in_place() {
    let html = r#"<style>@property --v { syntax: "*"; inherits: false; initial-value: "http://localhost:8737/remote/hero.png"; } .hero::before { background-image: image-set(var(--v)); } .label { content: "Hi"; }</style>"#;
    for (load, image) in [(false, None), (true, Some("store/remote/hero.png"))] {
        let ((_, _), (_, b1), s) = computed(html, load);
        assert_eq!(b1.image.filter(|u| u != "data:,").as_deref(), image, "load {load}: {}", s.html);
        assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "{}", s.html);
        let copy = image.unwrap_or("data:,");
        // `syntax`'s string is never a URL, and nothing needs a shadow.
        assert!(
            s.html.contains(&format!(r#"@property --v {{ syntax: "*"; inherits: false; initial-value: "{copy}"; }}"#)),
            "{}",
            s.html
        );
        assert!(!s.html.contains("--mail-image"), "{}", s.html);
    }
}

#[test]
fn a_registration_left_open_at_the_end_gets_no_copy_and_keeps_its_text() {
    // DECISION: the copy's `}` could land in a string the end left open.
    let html = r#"<style>.hero::before { content: var(--v); background-image: image-set(var(--v)); } @property --v { syntax: "*"; inherits: false; initial-value: "http://localhost:8737/remote/hero.png"#;
    for load in [false, true] {
        let s = sanitise(&opened(html), load, Remote::StoreProxy);
        assert!(!s.html.contains("@property --mail-image"), "{}", s.html);
        assert!(
            s.html.contains(r#"@property --v { syntax: "*"; inherits: false; initial-value: "http://localhost:8737/remote/hero.png"#),
            "{}",
            s.html
        );
        assert!(!s.html.contains("store/remote/"), "{}", s.html);
    }
}

const REG: &str = r#"@property --v { syntax: "*"; inherits: false; initial-value: "http://localhost:8737/remote/hero.png"; }"#;
const IMAGE: &str = ".hero::before { background-image: image-set(var(--v)); }";

#[test]
fn review_4809604046_a_registration_after_a_top_level_cdo_or_cdc_is_one() {
    // A browser skips `<!--` and `-->` between a stylesheet's rules, so
    // each of these registers `--v` and its image shows the initial value.
    for css in [
        format!("<!-- {REG} {IMAGE} -->"),
        format!("<!--\n{REG}\n-->\n<!--\n{IMAGE}\n-->"),
        format!(".label {{ content: \"Hi\"; }} --> {REG} <!-- --> {IMAGE}"),
        format!("-->{REG}{IMAGE}"),
        format!("<!--{REG}-->{IMAGE}<!--"),
    ] {
        let html = format!("<style>{css}</style>");
        for (load, image) in [(false, None), (true, Some("store/remote/hero.png"))] {
            let ((_, b0), (_, b1), s) = computed(&html, load);
            assert_eq!(b0.image.as_deref(), Some("http://localhost:8737/remote/hero.png"), "{css}");
            assert_eq!(b1.image.filter(|u| u != "data:,").as_deref(), image, "load {load}: {}", s.html);
            assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "load {load}: {}", s.html);
            assert!(!s.html.contains("localhost:8737"), "load {load}: {}", s.html);
        }
    }
}

#[test]
fn a_registration_after_a_cdo_between_comments_is_one() {
    let html = format!("<style>/* a */ <!-- /* b */ --> /* c */ {REG} {IMAGE}</style>");
    for (load, copy) in [(false, "data:,"), (true, "store/remote/hero.png")] {
        let s = sanitise(&opened(&html), load, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "load {load}: {}", s.html);
        assert!(s.html.contains(&format!(r#"initial-value: "{copy}";"#)), "load {load}: {}", s.html);
    }
}

#[test]
fn a_wrapped_registration_that_is_text_and_an_image_gets_its_shadows_copy() {
    let html = format!(
        "<style><!-- {REG} --> <!-- .hero::before {{ content: var(--v); background-image: image-set(var(--v)); }} --></style>"
    );
    for (load, image) in [(false, None), (true, Some("store/remote/hero.png"))] {
        let ((_, b0), (_, b1), s) = computed(&html, load);
        assert_eq!(b1.content, b0.content, "load {load}: the text stays: {}", s.html);
        assert_eq!(b1.image.filter(|u| u != "data:,").as_deref(), image, "load {load}: {}", s.html);
        assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "{}", s.html);
        let copy = image.unwrap_or("data:,");
        // The copy goes where the rule starts, right after the `<!--` and
        // before the whitespace the sender wrote there.
        assert!(
            s.html.contains(&format!(
                r#"<style><!--@property --mail-image--v{{ syntax: "*"; inherits: false; initial-value: "{copy}"; }} {REG} -->"#
            )),
            "{}",
            s.html
        );
    }
}

#[test]
fn a_font_or_an_import_after_a_top_level_cdo_or_cdc_is_still_no_image() {
    let html = r#"<style><!-- @import "https://tracker.example/s.css"; --> <!-- @font-face { font-family: F; src: url(http://localhost:8737/remote/f.woff) format("woff"); } --></style>"#;
    for load in [false, true] {
        let s = sanitise(&opened(html), load, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (0, 0), "load {load}: {}", s.html);
        for gone in ["s.css", "f.woff"] {
            assert!(!s.html.contains(gone), "load {load}: {gone}: {}", s.html);
        }
    }
}

#[test]
fn a_cdo_inside_a_block_or_a_string_is_not_skipped() {
    // Inside `@media`'s block, `<!-- @property --v {…}` is a style rule
    // with a selector no browser accepts: `--v` stays unregistered, and the
    // string is text that nothing reads.
    let nested = format!("<style>@media all {{ <!-- {REG} }} {IMAGE}</style>");
    for load in [false, true] {
        let ((_, _), (_, b1), s) = computed(&nested, load);
        assert_eq!(b1.image, None, "load {load}: {}", s.html);
        assert_eq!((s.remote, s.blocked), (0, 0), "load {load}: {}", s.html);
        assert!(s.html.contains(&format!("<!-- {REG} }}")), "load {load}: {}", s.html);
    }
    // A `<!--` in a string is text: the rule after it still registers.
    let quoted = format!("<style>.label {{ content: \"<!--\"; }} {REG} {IMAGE}</style>");
    for (load, copy) in [(false, "data:,"), (true, "store/remote/hero.png")] {
        let s = sanitise(&opened(&quoted), load, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "load {load}: {}", s.html);
        assert!(s.html.contains(r#"content: "<!--";"#), "load {load}: {}", s.html);
        assert!(s.html.contains(&format!(r#"initial-value: "{copy}";"#)), "load {load}: {}", s.html);
    }
}

/// A registration whose initial value is text, so nothing is counted.
const TEXT_REG: &str = r#"@property --v { syntax: "*"; inherits: false; initial-value: "original"; }"#;

#[test]
fn review_4809718327_a_top_level_semicolon_does_not_end_a_rule() {
    // At a stylesheet's top level `;` ends only an at-rule: a qualified
    // rule runs on to its `{…}`, so `; <!-- @property --v {…}` is one rule
    // whose selector no browser accepts (the `<!--` comes after it has
    // begun, so it is not skipped either). `--v` is never registered and
    // `content` stays `normal`. A copy put before `@property` would end
    // that rule and set the original free, and `content` would become
    // "original".
    let html = format!(
        "<style>; <!-- {TEXT_REG} .hero {{ content: var(--v); background-image: image-set(var(--v)); }}</style>"
    );
    for load in [false, true] {
        let ((e0, _), (e1, _), s) = computed(&html, load);
        assert_eq!(e0.content, None, "the cascade drops the rule, as a browser does");
        assert_eq!((e1.content, e1.image), (e0.content, e0.image), "load {load}: {}", s.html);
        assert!(!s.html.contains("@property --mail-image"), "load {load}: {}", s.html);
        assert!(s.html.contains(&format!("; <!-- {TEXT_REG}")), "load {load}: {}", s.html);
    }
}

/// Whether the sanitised `css` (in a `<style>`, the `.hero` rule reading
/// `--v` as text and as an image after it) copies `--v`'s registration for
/// its shadow: `syntax` and `inherits` as written, and `"original"`, which
/// an image would read as a relative URL, as nothing.
fn copies(css: &str, load: bool) -> bool {
    let html = format!(r#"<style>{css} .hero {{ content: var(--v); background-image: image-set(var(--v)); }}</style>"#);
    let s = sanitise(&opened(&html), load, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (0, 0), "load {load}: {}", s.html);
    assert!(s.html.contains(TEXT_REG), "the registration stays as written: {}", s.html);
    let copy = r#"@property --mail-image--v{ syntax: "*"; inherits: false; initial-value: "data:,"; }"#;
    assert_eq!(s.html.matches("@property --mail-image").count(), s.html.matches(copy).count(), "{}", s.html);
    s.html.contains(copy)
}

#[test]
fn a_registration_counts_only_where_a_browser_reads_one() {
    // Each was checked in Chromium (check/rule-lists.mjs runs thousands
    // like them): a registration that does not count gets no copy, and one
    // that does gets its copy.
    let swallowed = [
        // A qualified rule runs past `;` to its `{…}`, at the top level
        // and in a group rule's list of rules.
        format!("; {TEXT_REG}"),
        format!(".a {{}} ; {TEXT_REG}"),
        format!("}} {TEXT_REG}"),
        format!("@media all {{ ; {TEXT_REG} }}"),
        format!("@media all {{ color: red; {TEXT_REG} }}"),
        format!("@supports (color: red) {{ <!-- {TEXT_REG} }}"),
        format!("@layer l {{ ; {TEXT_REG} }}"),
        // Nothing registers inside a style rule or a declaration at-rule.
        format!(".a {{ {TEXT_REG} }}"),
        format!(".a {{ @media all {{ {TEXT_REG} }} }}"),
        format!("@font-face {{ {TEXT_REG} }}"),
        format!("@scope (.a) {{ <!-- {TEXT_REG} }}"),
        // An at-rule's prelude runs to its `;` or its `{…}`.
        format!("@foo {TEXT_REG}"),
    ];
    let registered = [
        TEXT_REG.to_string(),
        format!("@layer a, b; {TEXT_REG}"),
        format!("@foo }} ; {TEXT_REG}"),
        format!("--x: {{a:b}} {TEXT_REG}"),
        format!("@media all {{ {TEXT_REG} }}"),
        format!("@media all {{ @foo; {TEXT_REG} }}"),
        format!("@supports (color: red) {{ @layer l {{ {TEXT_REG} }} }}"),
        // `@scope` holds declarations as a style rule does: `;` ends one.
        format!("@scope (.a) {{ ; {TEXT_REG} }}"),
        format!("@scope (.a) {{ color: red; {TEXT_REG} }}"),
        format!("@scope (.a) {{ @media all {{ {TEXT_REG} }} }}"),
    ];
    for load in [false, true] {
        for css in &swallowed {
            assert!(!copies(css, load), "load {load}: {css}");
        }
        for css in &registered {
            assert!(copies(css, load), "load {load}: {css}");
        }
    }
}

/// `.hero`'s `--v` is text and its `::before`'s image, so its declarations
/// get shadows.
const SHADOWED: &str = r#".hero { --v: "http://localhost:8737/remote/hero.png"; content: var(--v); } .hero::before { background-image: image-set(var(--v)); }"#;

#[test]
fn review_4810103666_a_condition_gets_no_shadow() {
    // CodeRabbit 4810103666: what `@supports` tests is no declaration, and a
    // shadow put in it would end the condition (c/probe/shadow-probe.mjs
    // "cond-supports-": the sender's rule applies, b00bb3e's did not). The
    // condition tests `--v`, so its shadow's nothing is one of its own
    // (CodeRabbit 4810935232).
    let html = format!(r#"<style>{SHADOWED} @supports (--v: "Label") {{ .hero::before {{ content: "in"; }} }}</style>"#);
    for (load, copy) in [(false, "data:,#1"), (true, "store/remote/hero.png")] {
        let s = sanitise(&opened(&html), load, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "{}", s.html);
        assert!(
            s.html.contains(&format!(
                r#"<style>.hero {{ --v: "http://localhost:8737/remote/hero.png";--mail-image--v: "{copy}"; content: var(--v); }} .hero::before {{ background-image: image-set(var(--mail-image--v)); }} @supports (--v: "Label") {{ .hero::before {{ content: "in"; }} }}</style>"#
            )),
            "load {load}: {}",
            s.html
        );
    }
}

#[test]
fn a_condition_in_a_prelude_tests_a_value_and_declares_nothing() {
    // Every `(…)` and function in an at-rule's prelude, and what it nests,
    // is a condition: `@supports`, `@container style()`, `@media`, nested
    // in a style rule too. Each stays as sent (shadow-probe.mjs "cond-",
    // check/rule-lists.mjs's condition heads).
    let kept = [
        r#"@supports (--v: "Label") {}"#,
        r#"@supports not ((--v: "Label") or (color: red)) {}"#,
        r#"@supports (--v: var(--v)) {}"#,
        // A string a style query compares with a name that is also text
        // is the text, which the element keeps.
        r#"@container style(--v: "http://localhost:8737/remote/hero.png") {}"#,
        r#"@media (--v: 1) {}"#,
        r#"@media all { .a { @supports (--v: "Label") { color: red; } } }"#,
    ];
    for load in [false, true] {
        for cond in kept {
            let s = sanitise(&opened(&format!("<style>{SHADOWED} {cond}</style>")), load, Remote::StoreProxy);
            assert!(s.html.contains(&format!(" {cond}</style>")), "load {load}: {}", s.html);
            assert_eq!(s.html.matches("--mail-image--v:").count(), 1, "only .hero's shadow: {}", s.html);
            assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "{}", s.html);
        }
    }
    // A name a style query tests keeps the sender's value even where only
    // an image reads it, and the image reads its shadow: the query compares
    // what the sender wrote (CodeRabbit 4810423656; before, both sides were
    // rewritten in place and two unequal URLs became one `data:,`).
    let html = r#"<style>.hero { --i: "http://localhost:8737/remote/hero.png"; } .hero::before { content: "x"; background-image: image-set(var(--i)); } @container style(--i: "http://localhost:8737/remote/hero.png") { .hero::before { content: "in"; } }</style>"#;
    for (load, to) in [(false, "data:,#1"), (true, "store/remote/hero.png")] {
        let s = sanitise(&opened(html), load, Remote::StoreProxy);
        assert!(
            s.html.contains(&format!(
                r#"<style>.hero {{ --i: "http://localhost:8737/remote/hero.png";--mail-image--i: "{to}"; }} .hero::before {{ content: "x"; background-image: image-set(var(--mail-image--i)); }} @container style(--i: "http://localhost:8737/remote/hero.png") {{"#
            )),
            "load {load}: {}",
            s.html
        );
        // The query's string is text now, so only the shadow's URL counts.
        assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "{}", s.html);
    }
}

#[test]
fn review_4810423653_a_name_a_style_query_reads_through_var_keeps_its_text() {
    // CodeRabbit 4810423653: `style(--label: var(--poster))` compares
    // `--label` with `--poster`'s value, so `--poster`, which elsewhere only
    // an image reads, keeps the sender's string and the two still compare
    // equal; the image reads its shadow (check/rule-lists.mjs
    // `style(--w: var(--i))`). Before, `--poster` was rewritten in place and
    // the query stopped holding.
    let url = "http://localhost:8737/remote/hero.png";
    let html = format!(
        r#"<style>.hero {{ --label: "{url}"; --poster: "{url}"; content: var(--label); }} .hero::before {{ background-image: image-set(var(--poster)); }} @container style(--label: var(--poster)) {{ .hero::before {{ content: "in"; }} }}</style>"#
    );
    for (load, copy) in [(false, "data:,#1"), (true, "store/remote/hero.png")] {
        let s = sanitise(&opened(&html), load, Remote::StoreProxy);
        assert!(
            s.html.contains(&format!(
                r#"<style>.hero {{ --label: "{url}"; --poster: "{url}";--mail-image--poster: "{copy}"; content: var(--label); }} .hero::before {{ background-image: image-set(var(--mail-image--poster)); }} @container style(--label: var(--poster)) {{ .hero::before {{ content: "in"; }} }}</style>"#
            )),
            "load {load}: {}",
            s.html
        );
        assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "{}", s.html);
        // A name read further down a fallback, or through another name, is
        // read by the query too.
        for cond in ["style(--label: var(--missing, var(--poster)))", "style(--label: var(--alias))"] {
            let html = format!(
                r#"<style>.hero {{ --alias: var(--poster); --poster: "{url}"; }} .hero::before {{ background-image: image-set(var(--poster)); }} @container {cond} {{ .hero::before {{ content: "in"; }} }}</style>"#
            );
            let s = sanitise(&opened(&html), load, Remote::StoreProxy);
            assert!(s.html.contains(&format!(r#"--poster: "{url}";--mail-image--poster: "{copy}";"#)), "load {load}, {cond}: {}", s.html);
            assert!(s.html.contains(&format!("@container {cond} {{")), "load {load}, {cond}: {}", s.html);
        }
    }
}

#[test]
fn review_4810423656_unequal_style_query_operands_stay_unequal() {
    // CodeRabbit 4810423656: a style query on a name an image reads holds
    // for the URL the sender declared and for no other, before and after
    // Load images. A quoted string keeps the sender's text; a `url()`, which
    // anything can fetch, is rewritten on both sides, and one that comes to
    // nothing is a `data:` URL of its own for each URL, so two the sender
    // told apart are never one `data:,` (check/rule-lists.mjs --blocked). A
    // shadow of a compared name numbers its nothing too (CodeRabbit
    // 4810935232).
    let a = "http://localhost:8737/remote/a.png";
    let b = "http://localhost:8737/remote/b.png";
    for q in [a, b] {
        let quoted = format!(
            r#"<style>.hero {{ --poster: "{a}"; }} .hero::before {{ content: "x"; background-image: image-set(var(--poster)); }} @container style(--poster: "{q}") {{ .hero::before {{ content: "in"; }} }}</style>"#
        );
        let url = format!(
            r#"<style>.hero {{ --poster: url({a}); }} .hero::before {{ content: "x"; background-image: var(--poster); }} @container style(--poster: url({q})) {{ .hero::before {{ content: "in"; }} }}</style>"#
        );
        for load in [false, true] {
            let s = sanitise(&opened(&quoted), load, Remote::StoreProxy);
            let copy = if load { "store/remote/a.png" } else { "data:,#1" };
            assert!(s.html.contains(&format!(r#"--poster: "{a}";--mail-image--poster: "{copy}";"#)), "load {load}: {}", s.html);
            assert!(s.html.contains(&format!(r#"@container style(--poster: "{q}") {{"#)), "load {load}: {}", s.html);
            let s = sanitise(&opened(&url), load, Remote::StoreProxy);
            let to = |u: &str| match (load, u == a) {
                (true, _) => u.replace("http://localhost:8737/remote/", "store/remote/"),
                (false, true) => "data:,#1".to_string(),
                (false, false) => "data:,#2".to_string(),
            };
            assert!(s.html.contains(&format!(r#".hero {{ --poster: url("{}"); }}"#, to(a))), "load {load}: {}", s.html);
            assert!(s.html.contains(&format!(r#"@container style(--poster: url("{}")) {{"#, to(q))), "load {load}: {}", s.html);
            assert_eq!(s.blocked, if load { 0 } else { 2 }, "{}", s.html);
        }
    }
    // A URL no condition tests still comes to the one `data:,`.
    let s = sanitise(&opened(&format!(r#"<style>.a {{ background: url({a}); }} .b {{ background: url({b}); }}</style>"#)), false, Remote::StoreProxy);
    assert_eq!(s.html.matches(r#"url("data:,")"#).count(), 2, "{}", s.html);
}

#[test]
fn review_4810935232_a_blocked_url_a_style_query_reads_through_a_shadow_keeps_its_identity() {
    // CodeRabbit 4810935232: `style(--a: var(--b))` compares `--a`'s
    // `image-set("…/a.png")` with `--b`'s `image-set(var(--u))`, which reads
    // `--u`'s shadow. With images blocked the literal came to `data:,#1` and
    // the shadow to plain `data:,`, so a query that held for the sender
    // stopped holding. A shadow of a name a condition compares now comes to
    // the nothing of the URL it copies, the same URL to the same one and
    // another URL to another. So does a query that reads the name in an
    // image itself (`style(--a: image-set(var(--u)))`), which read `--u`'s
    // text before, against `--a`'s rewritten URL.
    let a = "http://localhost:8737/remote/a.png";
    let b = "http://localhost:8737/remote/b.png";
    // What follows `from` up to the next `"`.
    fn after<'h>(html: &'h str, from: &str) -> &'h str {
        let i = html.find(from).unwrap_or_else(|| panic!("no {from} in {html}")) + from.len();
        &html[i..i + html[i..].find('"').unwrap()]
    }
    for u in [a, b] {
        let through_b = format!(
            r#"<style>.hero {{ --u: "{u}"; --a: image-set("{a}"); --b: image-set(var(--u)); }} @container style(--a: var(--b)) {{ .child {{ color: red; }} }}</style>"#
        );
        let in_query = format!(
            r#"<style>.hero {{ --u: "{u}"; --a: image-set("{a}"); }} @container style(--a: image-set(var(--u))) {{ .child {{ color: red; }} }}</style>"#
        );
        for (html, reads) in [
            (&through_b, "--b: image-set(var(--mail-image--u));"),
            (&in_query, "@container style(--a: image-set(var(--mail-image--u))) {"),
        ] {
            for load in [false, true] {
                let s = sanitise(&opened(html), load, Remote::StoreProxy);
                assert!(s.html.contains(reads), "load {load}, {u}: {}", s.html);
                let shadow = after(&s.html, r#"--mail-image--u: ""#);
                let literal = after(&s.html, r#"--a: image-set(""#);
                assert_eq!(shadow == literal, u == a, "load {load}, {u}: {}", s.html);
                if !load {
                    assert!(shadow.starts_with("data:,") && literal.starts_with("data:,"), "{}", s.html);
                }
                // `--u`'s declaration keeps the sender's text; nothing else
                // names the remote host, so nothing fetches from it.
                let rest = s.html.replace(&format!(r#"--u: "{u}";"#), "");
                assert!(!rest.contains("localhost:8737"), "load {load}, {u}: {}", s.html);
            }
        }
    }
}

#[test]
fn review_4810103676_a_mime_type_an_image_reads_stays_text() {
    // CodeRabbit 4810103676: `type()` takes a MIME type, not a URL, so the
    // name it reads is text and no alias of the URL beside it
    // (shadow-probe.mjs "mime-": the image loads from store/remote/).
    let only = r#"<style>.hero::before { --mime: "image/png"; --candidate: "http://localhost:8737/remote/hero.png" type(var(--mime)); content: "x"; background-image: image-set(var(--candidate)); }</style>"#;
    // `--candidate` also text, so its image reads a copy ("mime-both-").
    let both = r#"<style>.hero::before { --mime: "image/png"; --candidate: "http://localhost:8737/remote/hero.png" type(var(--mime)); content: var(--candidate); background-image: image-set(var(--candidate)); }</style>"#;
    for (load, to) in [(false, "data:,"), (true, "store/remote/hero.png")] {
        let s = sanitise(&opened(only), load, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "{}", s.html);
        assert!(
            s.html.contains(&format!(
                r#"<style>.hero::before {{ --mime: "image/png"; --candidate: "{to}" type(var(--mime)); content: "x"; background-image: image-set(var(--candidate)); }}</style>"#
            )),
            "load {load}: {}",
            s.html
        );
        let s = sanitise(&opened(both), load, Remote::StoreProxy);
        assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "{}", s.html);
        assert!(
            s.html.contains(&format!(
                r#"<style>.hero::before {{ --mime: "image/png"; --candidate: "http://localhost:8737/remote/hero.png" type(var(--mime));--mail-image--candidate: "{to}" type(var(--mime)); content: var(--candidate); background-image: image-set(var(--mail-image--candidate)); }}</style>"#
            )),
            "load {load}: {}",
            s.html
        );
    }
}

#[test]
fn review_4810103686_a_css_wide_keyword_shadows_with_itself() {
    // CodeRabbit 4810103686: `::before`'s `--v` is only an image, so it is
    // rewritten in place, but `inherit` takes `.hero`'s, which is text and
    // keeps the sender's URL; its shadow takes `.hero`'s shadow instead
    // (shadow-probe.mjs "wide-": the image loads from store/remote/, where
    // `var(--v)` asked the sender). The same for every CSS-wide keyword.
    let keywords = ["inherit", "initial", "unset", "revert", "revert-layer", "Inherit", "inherit !important", "/* c */ unset"];
    for (load, copy) in [(false, "data:,"), (true, "store/remote/hero.png")] {
        for kw in keywords {
            let html = format!(
                r#"<style>.hero {{ --v: "http://localhost:8737/remote/hero.png"; }} .hero::after {{ content: var(--v); }} .hero::before {{ --v: {kw}; content: "x"; background-image: image-set(var(--v)); }}</style>"#
            );
            let s = sanitise(&opened(&html), load, Remote::StoreProxy);
            assert_eq!((s.remote, s.blocked), (1, usize::from(!load)), "{}", s.html);
            assert!(
                s.html.contains(&format!(
                    r#"<style>.hero {{ --v: "http://localhost:8737/remote/hero.png";--mail-image--v: "{copy}"; }} .hero::after {{ content: var(--v); }} .hero::before {{ --v: {kw};--mail-image--v: {kw}; content: "x"; background-image: image-set(var(--mail-image--v)); }}</style>"#
                )),
                "load {load}, {kw}: {}",
                s.html
            );
        }
        // Anything else rewritten in place is still read through `var()`.
        let html = r#"<style>.hero { --v: "http://localhost:8737/remote/hero.png"; } .hero::after { content: var(--v); } .hero::before { --v: inherit 1; content: "x"; background-image: image-set(var(--v)); }</style>"#;
        let s = sanitise(&opened(html), load, Remote::StoreProxy);
        assert!(s.html.contains("--v: inherit 1;--mail-image--v:var(--v);"), "load {load}: {}", s.html);
    }
}
