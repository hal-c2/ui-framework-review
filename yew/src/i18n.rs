//! Fluent (`fluent-bundle`, Mozilla's localisation system), the usual way a Yew app does i18n
//! without a framework crate (`yew-i18n` needs Yew 0.21). The catalogues are the lane's shared
//! `dioxus/locales/*.ftl`, so every Rust web entry reads the same strings.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use mail_core::Lang;

fn bundle(tag: &str, ftl: &str) -> FluentBundle<FluentResource> {
    let mut b = FluentBundle::new(vec![tag.parse().expect("a language tag")]);
    // Fluent wraps each value in bidi isolates by default; SPEC's strings have none.
    b.set_use_isolating(false);
    b.add_resource(FluentResource::try_new(ftl.to_string()).expect("the catalogue parses"))
        .expect("one resource");
    b
}

thread_local! {
    static EN: FluentBundle<FluentResource> = bundle("en-US", include_str!("../../dioxus/locales/en-US.ftl"));
    static JA: FluentBundle<FluentResource> = bundle("ja-JP", include_str!("../../dioxus/locales/ja-JP.ftl"));
}

pub fn targs(lang: Lang, key: &str, args: &[(&str, FluentValue)]) -> String {
    let fa: FluentArgs = args.iter().map(|(k, v)| (*k, v.clone())).collect();
    let run = |b: &FluentBundle<FluentResource>| {
        let Some(p) = b.get_message(key).and_then(|m| m.value()) else {
            return key.to_string();
        };
        b.format_pattern(p, Some(&fa), &mut Vec::new()).into_owned()
    };
    match lang {
        Lang::En => EN.with(run),
        Lang::Ja => JA.with(run),
    }
}

pub fn t(lang: Lang, key: &str) -> String {
    targs(lang, key, &[])
}
