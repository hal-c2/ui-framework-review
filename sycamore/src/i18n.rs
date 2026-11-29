//! Fluent (`fluent-bundle`, Mozilla's localisation system), as round 2 used here: one `.ftl` file
//! per language, the same files and keys as the Dioxus entry.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use mail_core::Lang;
use unic_langid::LanguageIdentifier;

pub struct Catalog {
    bundle: FluentBundle<FluentResource>,
}

pub fn load(lang: Lang) -> Catalog {
    let (tag, src) = match lang {
        Lang::En => ("en-US", include_str!("../locales/en-US.ftl")),
        Lang::Ja => ("ja-JP", include_str!("../locales/ja-JP.ftl")),
    };
    let id: LanguageIdentifier = tag.parse().expect("language tag");
    let mut bundle = FluentBundle::new(vec![id]);
    // Fluent would wrap every value in bidi isolates (U+2068/2069); SPEC's strings have none.
    bundle.set_use_isolating(false);
    bundle.add_resource(FluentResource::try_new(src.to_string()).expect("ftl parses")).expect("ftl adds");
    Catalog { bundle }
}

/// A Fluent argument: numbers choose plural forms, text is put in as written.
pub enum Arg<'a> {
    N(usize),
    S(&'a str),
}

impl Catalog {
    pub fn t(&self, key: &str) -> String {
        self.format(key, None)
    }

    pub fn ta(&self, key: &str, args: &[(&str, Arg)]) -> String {
        let mut a = FluentArgs::new();
        for (k, v) in args {
            match v {
                Arg::N(n) => a.set(*k, FluentValue::from(*n as i64)),
                Arg::S(s) => a.set(*k, FluentValue::from(s.to_string())),
            }
        }
        self.format(key, Some(&a))
    }

    fn format(&self, key: &str, args: Option<&FluentArgs>) -> String {
        let Some(msg) = self.bundle.get_message(key).and_then(|m| m.value()) else {
            return key.to_string();
        };
        let mut errs = vec![];
        self.bundle.format_pattern(msg, args, &mut errs).into_owned()
    }
}
