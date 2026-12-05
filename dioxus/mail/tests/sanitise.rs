//! CSS `url()` goes the way `<img src>` goes (FAIRNESS B25): blocked and
//! counted until Load images, then through `store/remote/`, never straight
//! to its host.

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
fn an_import_by_bare_string_is_blocked_like_a_url() {
    let html = r#"<style>@import "https://tracker.example/s.css"; @import/**/'http://localhost:8737/remote/t.css' screen; a{content:"https://tracker.example/text"}</style>"#;
    let s = sanitise(&opened(html), false, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (2, 2), "{}", s.html);
    assert!(s.html.contains(r#"content:"https://tracker.example/text""#), "a plain string is not a URL: {}", s.html);
    assert!(!s.html.contains("s.css") && !s.html.contains("t.css"), "{}", s.html);
    let s = sanitise(&opened(html), true, Remote::StoreProxy);
    assert!(s.html.contains("store/remote/t.css"), "{}", s.html);
    assert!(!s.html.contains("s.css"), "{}", s.html);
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
fn a_name_reused_in_unrelated_rules_is_decided_per_declaration() {
    let html = r#"<style>
.label::before { --value: "https://example.org/help"; content: var(--value); }
.hero { --value: "http://localhost:8737/remote/hero.png"; background-image: image-set(var(--value)); }
</style>"#;
    let s = sanitise(&opened(html), false, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (1, 1), "one image, not two: {}", s.html);
    assert!(s.html.contains(r#"--value: "https://example.org/help""#), "the label stays: {}", s.html);
    assert!(!s.html.contains("hero.png"), "{}", s.html);
    let s = sanitise(&opened(html), true, Remote::StoreProxy);
    assert_eq!((s.remote, s.blocked), (1, 0), "{}", s.html);
    assert!(s.html.contains(r#"--value: "https://example.org/help""#), "{}", s.html);
    assert!(s.html.contains(r#"--value: "store/remote/hero.png";--mail-image--value:var(--value);"#), "{}", s.html);
    assert!(s.html.contains("image-set(var(--mail-image--value))"), "{}", s.html);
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
    let missed = Sanitised { html: html.to_string(), blocked: 0, remote: 0 };
    let doc = srcdoc(&missed, true, Some(PROXY));
    assert_eq!(img_src(&doc), ["data:", PROXY], "{doc}");
    assert!(doc.contains("default-src 'none'"), "{doc}");
    assert_eq!(img_src(&srcdoc(&s, false, Some(PROXY))), ["data:"]);
    assert_eq!(img_src(&srcdoc(&s, true, None)), ["data:", "http:", "https:", "*"]);
}

#[test]
fn the_proxy_source_cannot_widen_the_policy() {
    let s = Sanitised { html: String::new(), blocked: 0, remote: 0 };
    let doc = srcdoc(&s, true, Some("http://h:1/a;b,c d\"e/store/remote/?q=1;x#f"));
    assert_eq!(img_src(&doc), ["data:", "http://h:1/a%3Bb%2Cc%20d%22e/store/remote/"], "{doc}");
}
