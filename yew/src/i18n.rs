//! Fluent (the `fluent-bundle` crate, Mozilla's localisation system) with one .ftl file per language,
//! shared through a Yew context: the usual way a Yew app does i18n without a framework-specific crate
//! (`yew-i18n` needs Yew 0.21).
use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use std::rc::Rc;
use unic_langid::LanguageIdentifier;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ja,
}

impl Lang {
    pub fn tag(self) -> &'static str {
        match self {
            Lang::En => "en-US",
            Lang::Ja => "ja-JP",
        }
    }
    fn source(self) -> &'static str {
        match self {
            Lang::En => include_str!("../locales/en.ftl"),
            Lang::Ja => include_str!("../locales/ja.ftl"),
        }
    }
}

pub struct Catalog {
    pub lang: Lang,
    bundle: FluentBundle<FluentResource>,
}

impl PartialEq for Catalog {
    fn eq(&self, other: &Self) -> bool {
        self.lang == other.lang
    }
}

pub type I18n = Rc<Catalog>;

pub fn load(lang: Lang) -> I18n {
    let id: LanguageIdentifier = lang.tag().parse().expect("language tag");
    let mut bundle = FluentBundle::new(vec![id]);
    bundle.set_use_isolating(false);
    let res = FluentResource::try_new(lang.source().to_string()).expect("ftl parses");
    bundle.add_resource(res).expect("ftl adds");
    Rc::new(Catalog { lang, bundle })
}

impl Catalog {
    pub fn t(&self, key: &str) -> String {
        self.format(key, None)
    }
    pub fn n(&self, key: &str, n: i64, text: &str) -> String {
        let mut args = FluentArgs::new();
        args.set("n", FluentValue::from(n));
        args.set("text", FluentValue::from(text.to_string()));
        self.format(key, Some(&args))
    }
    fn format(&self, key: &str, args: Option<&FluentArgs>) -> String {
        let Some(msg) = self.bundle.get_message(key).and_then(|m| m.value()) else {
            return key.to_string();
        };
        let mut errs = vec![];
        self.bundle.format_pattern(msg, args, &mut errs).into_owned()
    }
}
