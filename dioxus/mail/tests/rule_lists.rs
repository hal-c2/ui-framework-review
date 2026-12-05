//! The Rust half of `check/rule-lists.mjs`, which checks where
//! [`css_urls`] takes a stylesheet's rules to start and end, and which
//! `@property` rules it takes to register, against Chromium. Reads a JSON
//! array of stylesheets from `RULE_LISTS_IN` and writes, for each, what
//! [`css_urls`] makes of it (`http://r/N` becoming `data:,N`, or, with
//! `RULE_LISTS_BLOCKED` set, nothing, as before Load images) and what
//! [`css_rules`] reads in it, to `RULE_LISTS_OUT`. Ignored: the check runs
//! it (`cargo test --test rule_lists -- --ignored`).

use mail_core::*;

#[test]
#[ignore = "run by check/rule-lists.mjs"]
fn dump() {
    let (Ok(input), Ok(output)) = (std::env::var("RULE_LISTS_IN"), std::env::var("RULE_LISTS_OUT")) else {
        panic!("RULE_LISTS_IN and RULE_LISTS_OUT name the files");
    };
    let sheets: Vec<String> = serde_json::from_str(&std::fs::read_to_string(input).unwrap()).unwrap();
    let blocked = std::env::var_os("RULE_LISTS_BLOCKED").is_some();
    let f = |url: &str| -> Option<String> {
        if url.starts_with("data:") {
            return Some(url.to_string());
        }
        url.strip_prefix("http://r/").filter(|_| !blocked).map(|n| format!("data:,{n}"))
    };
    let out: Vec<serde_json::Value> = sheets
        .iter()
        .map(|css| {
            let CssRules { top, registers } = css_rules(css);
            serde_json::json!({ "out": css_urls(css, &f), "rules": top, "registers": registers })
        })
        .collect();
    std::fs::write(output, serde_json::to_string(&out).unwrap()).unwrap();
}
