//! The shell: top bar, sidebar, list pane, detail pane, settings dialog.
use crate::detail::Detail;
use crate::i18n::{self, I18n, Lang};
use crate::list::{nav_move, List};
use crate::model::*;
use crate::state::*;
use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlDialogElement, HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

fn media(q: &str) -> bool {
    web_sys::window().and_then(|w| w.match_media(q).ok().flatten()).is_some_and(|m| m.matches())
}

async fn fetch_issues() -> Result<Vec<Issue>, String> {
    let text = Request::get("data/issues.json").send().await.map_err(|e| e.to_string())?.text().await.map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

#[function_component(App)]
pub fn app() -> Html {
    let state = use_reducer(|| State::new(media("(prefers-reduced-motion: reduce)")));
    let dispatch = state.dispatcher();

    // Load the fixture once.
    {
        let d = dispatch.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                match fetch_issues().await {
                    Ok(list) => d.dispatch(Action::Loaded(list)),
                    Err(e) => web_sys::console::error_1(&format!("cannot load issues: {e}").into()),
                }
            });
        });
    }

    // Theme, motion and language live on <html>, where the stylesheet reads them.
    use_effect_with((state.theme, state.reduced, state.lang), |(theme, reduced, lang)| {
        if let Some(root) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.document_element()) {
            match theme {
                ThemePref::Light => root.set_attribute("data-theme", "light").ok(),
                ThemePref::Dark => root.set_attribute("data-theme", "dark").ok(),
                ThemePref::System => root.remove_attribute("data-theme").ok(),
            };
            root.set_attribute("data-reduced", &reduced.to_string()).ok();
            root.set_attribute("lang", if *lang == Lang::Ja { "ja" } else { "en" }).ok();
        }
    });

    // Row insert/remove animations end by themselves; nothing else runs on a timer.
    {
        let d = dispatch.clone();
        use_effect_with((state.entering, state.ghost.as_ref().map(|g| g.issue.id)), move |(e, g)| {
            let timer = (e.is_some() || g.is_some()).then(|| Timeout::new(240, move || d.dispatch(Action::MotionDone)));
            move || drop(timer)
        });
    }

    let catalog = use_memo(state.lang, |l| i18n::load(*l));
    let t: I18n = (*catalog).clone();
    let tag = state.lang.tag();

    let on_search = {
        let d = dispatch.clone();
        Callback::from(move |e: InputEvent| d.dispatch(Action::SetQuery(e.target_unchecked_into::<HtmlInputElement>().value())))
    };
    let on_search_key = {
        let d = dispatch.clone();
        Callback::from(move |e: KeyboardEvent| {
            if e.key() == "Escape" {
                d.dispatch(Action::SetQuery(String::new()));
            } else if let Some(m) = nav_move(&e, true) {
                e.prevent_default();
                d.dispatch(Action::Move(m));
            }
        })
    };
    let on_sort = {
        let d = dispatch.clone();
        Callback::from(move |e: Event| d.dispatch(Action::SetSort(Sort::from_key(&e.target_unchecked_into::<HtmlSelectElement>().value()))))
    };
    let on_new = {
        let d = dispatch.clone();
        Callback::from(move |_| d.dispatch(Action::NewIssue))
    };
    let on_theme = {
        let (d, theme) = (dispatch.clone(), state.theme);
        Callback::from(move |_| {
            let dark = match theme {
                ThemePref::Dark => true,
                ThemePref::Light => false,
                ThemePref::System => media("(prefers-color-scheme: dark)"),
            };
            d.dispatch(Action::ToggleTheme(dark));
        })
    };
    let on_settings = {
        let d = dispatch.clone();
        Callback::from(move |_| d.dispatch(Action::OpenSettings))
    };

    let nav = |filter: Filter, label: String| {
        let d = dispatch.clone();
        let active = state.filter == filter;
        let f = filter.clone();
        html! {
            <button class="nav-row" aria-current={active.then_some("true")} onclick={Callback::from(move |_| d.dispatch(Action::SetFilter(f.clone())))}>
                { label }
            </button>
        }
    };

    let n = state.view.len();
    let selected = state.selected_issue();
    html! {
        <ContextProvider<I18n> context={t.clone()}>
            <div class="shell">
                <header class="topbar">
                    <input class="search" type="text" value={state.query.clone()} placeholder={t.t("search-placeholder")}
                           aria-label={t.t("search-placeholder")} oninput={on_search} onkeydown={on_search_key} />
                    <select class="sort" aria-label={t.t("sort-label")} onchange={on_sort}>
                        { for Sort::ALL.map(|s| html! { <option value={s.key()} selected={state.sort == s}>{ t.t(s.key()) }</option> }) }
                    </select>
                    <button class="new-btn" onclick={on_new}>{ t.t("new") }</button>
                    <button class="theme-btn" aria-label={t.t("toggle-theme")} onclick={on_theme}><svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" stroke-width="1.5" /><path d="M8 2a6 6 0 0 1 0 12z" fill="currentColor" /></svg></button>
                </header>
                <nav class="sidebar" aria-label={t.t("app-title")}>
                    <div class="brand">{ t.t("app-title") }</div>
                    <div class="nav">
                        { nav(Filter::Inbox, t.t("nav-inbox")) }
                        { nav(Filter::Assigned, t.t("nav-assigned")) }
                        { nav(Filter::Starred, t.t("nav-starred")) }
                        { nav(Filter::Closed, t.t("nav-closed")) }
                        <div class="nav-heading">{ t.t("nav-labels") }</div>
                        { for state.tags.iter().map(|g| html! { <div key={g.clone()}>{ nav(Filter::Tag(g.clone()), g.clone()) }</div> }) }
                    </div>
                    <div class="settings-btn-wrap">
                        <button class="settings-btn" onclick={on_settings}>{ format!("⚙ {}", t.t("settings")) }</button>
                    </div>
                </nav>
                <section class="list-pane">
                    <div class="list-header">
                        <span>{ if state.loaded { t.n("count", n as i64, &format_number(tag, n as f64)) } else { String::new() } }</span>
                        <span>{ t.t(state.sort.key()) }</span>
                    </div>
                    <List issues={state.issues.clone()} view={state.view.clone()} selected_pos={state.selected_pos()}
                          entering={state.entering} ghost={state.ghost.clone()} reduced={state.reduced} dispatch={dispatch.clone()} />
                </section>
                <Detail issue={selected} issues={state.issues.clone()} view={state.view.clone()} people={state.people.clone()}
                        tab={state.tab} tab_dir={state.tab_dir} dispatch={dispatch.clone()} />
                <SettingsDialog open={state.settings_open} lang={state.lang} theme={state.theme} reduced={state.reduced} dispatch={dispatch.clone()} />
            </div>
        </ContextProvider<I18n>>
    }
}

#[derive(Properties, PartialEq)]
struct DialogProps {
    open: bool,
    lang: Lang,
    theme: ThemePref,
    reduced: bool,
    dispatch: UseReducerDispatcher<State>,
}

#[function_component(SettingsDialog)]
fn settings_dialog(p: &DialogProps) -> Html {
    let t = use_context::<I18n>().expect("i18n context");
    let node = use_node_ref();
    // The native <dialog> does the modality, the focus trap and returning focus to the button.
    {
        let node = node.clone();
        use_effect_with(p.open, move |open| {
            if let Some(dlg) = node.cast::<HtmlDialogElement>() {
                if *open && !dlg.open() {
                    let _ = dlg.show_modal();
                } else if !*open && dlg.open() {
                    dlg.close();
                }
            }
        });
    }
    let on_close = {
        let d = p.dispatch.clone();
        Callback::from(move |_: Event| d.dispatch(Action::CloseSettings))
    };
    let close_btn = {
        let d = p.dispatch.clone();
        Callback::from(move |_| d.dispatch(Action::CloseSettings))
    };
    let lang = |l: Lang, name: &'static str| {
        let d = p.dispatch.clone();
        html! {
            <label><input type="radio" name="lang" checked={p.lang == l} onchange={Callback::from(move |_| d.dispatch(Action::SetLang(l)))} />{ name }</label>
        }
    };
    let theme = |th: ThemePref, key: &'static str| {
        let d = p.dispatch.clone();
        html! {
            <label><input type="radio" name="theme" checked={p.theme == th} onchange={Callback::from(move |_| d.dispatch(Action::SetTheme(th)))} />{ t.t(key) }</label>
        }
    };
    let on_reduce = {
        let d = p.dispatch.clone();
        Callback::from(move |e: Event| d.dispatch(Action::SetReduced(e.target_unchecked_into::<HtmlInputElement>().checked())))
    };
    html! {
        <dialog class="settings" ref={node} aria-labelledby="dlg-title" onclose={on_close}>
            <div class="dlg">
                <h2 id="dlg-title">{ t.t("settings") }</h2>
                <div class="cap" style="top: 56px">{ t.t("language") }</div>
                <div class="opts" role="radiogroup" aria-label={t.t("language")} style="top: 80px">
                    { lang(Lang::En, "English") }{ lang(Lang::Ja, "日本語") }
                </div>
                <div class="cap" style="top: 120px">{ t.t("theme") }</div>
                <div class="opts" role="radiogroup" aria-label={t.t("theme")} style="top: 144px">
                    { theme(ThemePref::Light, "light") }{ theme(ThemePref::Dark, "dark") }{ theme(ThemePref::System, "system") }
                </div>
                <div class="opts" style="top: 224px">
                    <label><input type="checkbox" checked={p.reduced} onchange={on_reduce} />{ t.t("reduce") }</label>
                </div>
                <button type="button" class="btn close" onclick={close_btn}>{ t.t("close") }</button>
            </div>
        </dialog>
    }
}
