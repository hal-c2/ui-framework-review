//! The shell: top bar, sidebar, list pane, detail pane, settings dialog.
use crate::detail::Detail;
use crate::i18n::{self, I18n, Lang};
use crate::list::{nav_move, List};
use crate::model::*;
use crate::state::*;
use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use std::cell::RefCell;
use std::rc::Rc;
use sycamore::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Event, HtmlDialogElement, HtmlInputElement, HtmlSelectElement, KeyboardEvent};

fn media(q: &str) -> bool {
    web_sys::window().and_then(|w| w.match_media(q).ok().flatten()).is_some_and(|m| m.matches())
}

async fn fetch_issues() -> Result<Vec<Issue>, String> {
    let text = Request::get("data/issues.json").send().await.map_err(|e| e.to_string())?.text().await.map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

#[component]
pub fn App() -> View {
    let store = Store::new(media("(prefers-reduced-motion: reduce)"));
    // Language changes rebuild the catalog; everything that reads it follows.
    let catalog: ReadSignal<I18n> = create_memo(move || i18n::load(store.lang.get()));
    provide_context(store);
    provide_context(catalog);

    // Load the fixture once.
    sycamore::futures::spawn_local_scoped(async move {
        match fetch_issues().await {
            Ok(list) => store.load(list),
            Err(e) => web_sys::console::error_1(&format!("cannot load issues: {e}").into()),
        }
    });

    // Theme, motion and language live on <html>, where the stylesheet reads them.
    create_effect(move || {
        let (theme, reduced, lang) = (store.theme.get(), store.reduced.get(), store.lang.get());
        if let Some(root) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.document_element()) {
            match theme {
                ThemePref::Light => root.set_attribute("data-theme", "light").ok(),
                ThemePref::Dark => root.set_attribute("data-theme", "dark").ok(),
                ThemePref::System => root.remove_attribute("data-theme").ok(),
            };
            root.set_attribute("data-reduced", &reduced.to_string()).ok();
            root.set_attribute("lang", if lang == Lang::Ja { "ja" } else { "en" }).ok();
        }
    });

    // Row insert/remove animations end by themselves; nothing else runs on a timer.
    // A browser timer fires outside the reactive runtime, so the callback re-enters the root scope.
    let scope = use_global_scope();
    let timer: Rc<RefCell<Option<Timeout>>> = Rc::default();
    create_effect(move || {
        let busy = store.entering.get().is_some() || store.ghost.with(|g| g.is_some());
        *timer.borrow_mut() = busy.then(|| {
            Timeout::new(240, move || {
                scope.run_in(|| {
                    batch(|| {
                        store.entering.set(None);
                        store.ghost.set(None);
                    })
                })
            })
        });
    });

    let t = move |k: &str| catalog.with(|c| c.t(k));
    let on_search_key = move |e: KeyboardEvent| {
        if e.key() == "Escape" {
            store.query.set(String::new());
        } else if let Some(m) = nav_move(&e, true) {
            e.prevent_default();
            store.do_move(m);
        }
    };
    let on_theme = move |_| {
        let dark = match store.theme.get_untracked() {
            ThemePref::Dark => true,
            ThemePref::Light => false,
            ThemePref::System => media("(prefers-color-scheme: dark)"),
        };
        store.theme.set(if dark { ThemePref::Light } else { ThemePref::Dark });
    };
    let nav = move |filter: Filter, label: Box<dyn Fn() -> String>| {
        let f = filter.clone();
        let g = filter.clone();
        view! {
            button(class="nav-row", aria-current=move || if store.filter.with(|c| *c == g) { "true" } else { "false" },
                   on:click=move |_| { if store.filter.with_untracked(|c| *c != f) { store.filter.set(f.clone()) } }) { (label) }
        }
    };
    let count_text = move || {
        if !store.loaded.get() {
            return String::new();
        }
        let n = store.view.with(|v| v.len());
        catalog.with(|c| c.n("count", n as i64, &format_number(c.lang.tag(), n as f64)))
    };

    view! {
        div(class="shell") {
            header(class="topbar") {
                input(class="search", r#type="text", prop:value=move || store.query.get_clone(),
                      placeholder=move || t("search-placeholder"), aria-label=move || t("search-placeholder"),
                      on:input=move |e: Event| store.query.set(e.target().map(|t| t.unchecked_into::<HtmlInputElement>().value()).unwrap_or_default()),
                      on:keydown=on_search_key)
                select(class="sort", aria-label=move || t("sort-label"),
                       on:change=move |e: Event| store.sort.set(Sort::from_key(&e.target().map(|t| t.unchecked_into::<HtmlSelectElement>().value()).unwrap_or_default()))) {
                    Indexed(list=Sort::ALL.to_vec(), view=move |s| view! { option(value=s.key(), prop:selected=move || store.sort.get() == s) { (t(s.key())) } })
                }
                button(class="new-btn", on:click=move |_| store.new_issue()) { (t("new")) }
                button(class="theme-btn", aria-label=move || t("toggle-theme"), on:click=on_theme) {
                    svg(viewBox="0 0 16 16", width="16", height="16", aria-hidden="true") {
                        circle(cx="8", cy="8", r="6", fill="none", stroke="currentColor", stroke-width="1.5")
                        path(d="M8 2a6 6 0 0 1 0 12z", fill="currentColor")
                    }
                }
            }
            nav(class="sidebar", aria-label=move || t("app-title")) {
                div(class="brand") { (t("app-title")) }
                div(class="nav") {
                    (nav(Filter::Inbox, Box::new(move || t("nav-inbox"))))
                    (nav(Filter::Assigned, Box::new(move || t("nav-assigned"))))
                    (nav(Filter::Starred, Box::new(move || t("nav-starred"))))
                    (nav(Filter::Closed, Box::new(move || t("nav-closed"))))
                    div(class="nav-heading") { (t("nav-labels")) }
                    Keyed(list=move || store.tags.get_clone().to_vec(), key=|g| g.clone(),
                          view=move |g| { let l = g.clone(); let b = nav(Filter::Tag(g), Box::new(move || l.clone())); view! { div { (b) } } })
                }
                div(class="settings-btn-wrap") {
                    button(class="settings-btn", on:click=move |_| store.settings_open.set(true)) { (move || format!("⚙ {}", t("settings"))) }
                }
            }
            section(class="list-pane") {
                div(class="list-header") {
                    span { (count_text) }
                    span { (move || t(store.sort.get().key())) }
                }
                List()
            }
            Detail()
            SettingsDialog()
        }
    }
}

#[component]
fn SettingsDialog() -> View {
    let store = use_context::<Store>();
    let cat = use_context::<ReadSignal<I18n>>();
    let node = create_node_ref();
    let t = move |k: &str| cat.with(|c| c.t(k));
    // The native <dialog> does the modality, the focus trap and returning focus to the button.
    create_effect(move || {
        let open = store.settings_open.get();
        if let Some(n) = node.try_get() {
            let dlg: HtmlDialogElement = n.unchecked_into();
            if open && !dlg.open() {
                let _ = dlg.show_modal();
            } else if !open && dlg.open() {
                dlg.close();
            }
        }
    });
    let lang = move |l: Lang, name: &'static str| {
        view! { label { input(r#type="radio", name="lang", prop:checked=move || store.lang.get() == l, on:change=move |_| store.lang.set(l)) (name) } }
    };
    let theme = move |th: ThemePref, key: &'static str| {
        view! { label { input(r#type="radio", name="theme", prop:checked=move || store.theme.get() == th, on:change=move |_| store.theme.set(th)) (move || t(key)) } }
    };
    view! {
        dialog(class="settings", r#ref=node, aria-labelledby="dlg-title", on:close=move |_| store.settings_open.set(false)) {
            div(class="dlg") {
                h2(id="dlg-title") { (move || t("settings")) }
                div(class="cap", style="top: 56px") { (move || t("language")) }
                div(class="opts", role="radiogroup", aria-label=move || t("language"), style="top: 80px") {
                    (lang(Lang::En, "English")) (lang(Lang::Ja, "日本語"))
                }
                div(class="cap", style="top: 120px") { (move || t("theme")) }
                div(class="opts", role="radiogroup", aria-label=move || t("theme"), style="top: 144px") {
                    (theme(ThemePref::Light, "light")) (theme(ThemePref::Dark, "dark")) (theme(ThemePref::System, "system"))
                }
                div(class="opts", style="top: 224px") {
                    label {
                        input(r#type="checkbox", prop:checked=move || store.reduced.get(),
                              on:change=move |e: Event| store.reduced.set(e.target().map(|t| t.unchecked_into::<HtmlInputElement>().checked()).unwrap_or(false)))
                        (move || t("reduce"))
                    }
                }
                button(r#type="button", class="btn close", on:click=move |_| store.settings_open.set(false)) { (move || t("close")) }
            }
        }
    }
}
