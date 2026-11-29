//! The mail reader (SPEC.md) in Yew 0.23, client-side rendered, built with trunk. The DOM and its
//! class names are the Dioxus entry's, so the lane's one stylesheet (`dioxus/assets/mail.css`)
//! styles it the same.

mod compose;
mod i18n;
mod list;
mod message;
mod platform;
mod settings;
mod state;

use mail_core::{self as mail, Lang};
use state::{Action, Mail, Phase, Refs, St, Theme, use_refs, use_st};
use yew::prelude::*;

const DEBOUNCE_MS: u32 = 150;

pub mod icons {
    pub const INBOX: &str = include_str!("../../corpus/icons/inbox.svg");
    pub const SENT: &str = include_str!("../../corpus/icons/sent.svg");
    pub const ARCHIVE: &str = include_str!("../../corpus/icons/archive.svg");
    pub const DRAFTS: &str = include_str!("../../corpus/icons/drafts.svg");
    pub const SETTINGS: &str = include_str!("../../corpus/icons/settings.svg");
    pub const SEARCH: &str = include_str!("../../corpus/icons/search.svg");
    pub const MOON: &str = include_str!("../../corpus/icons/moon.svg");
    pub const SUN: &str = include_str!("../../corpus/icons/sun.svg");
    pub const REPLY: &str = include_str!("../../corpus/icons/reply.svg");
    pub const STAR: &str = include_str!("../../corpus/icons/star.svg");
    pub const STAR_ON: &str = include_str!("../../corpus/icons/star-filled.svg");
    pub const MAIL: &str = include_str!("../../corpus/icons/mail.svg");
    pub const CLIP: &str = include_str!("../../corpus/icons/paperclip.svg");

    pub fn file(name: &str) -> &'static str {
        match name {
            "file-image" => include_str!("../../corpus/icons/file-image.svg"),
            "file-pdf" => include_str!("../../corpus/icons/file-pdf.svg"),
            "file-calendar" => include_str!("../../corpus/icons/file-calendar.svg"),
            "file-table" => include_str!("../../corpus/icons/file-table.svg"),
            "file-text" => include_str!("../../corpus/icons/file-text.svg"),
            "file-zip" => include_str!("../../corpus/icons/file-zip.svg"),
            _ => include_str!("../../corpus/icons/file.svg"),
        }
    }
}

/// An icon from `corpus/icons/`, inlined as SVG.
pub fn icon(svg: &'static str) -> Html {
    html! { <span class="icon" aria-hidden="true">{ Html::from_html_unchecked(AttrValue::Static(svg)) }</span> }
}

fn main() {
    yew::Renderer::<App>::new().render();
}

#[function_component]
fn App() -> Html {
    let st = St::new(use_reducer(|| Mail::new(platform::system_reduce())));
    let refs = use_memo((), |_| Refs::default());
    {
        let st = st.clone();
        use_effect_with((), move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                let r = platform::load().await.map(|s| *st.store.borrow_mut() = s);
                let ok = r.is_ok();
                st.go(Action::Loaded(r));
                // The search index is built after the list shows, a few dozen messages between
                // frames; through the shared store, so building it renders nothing.
                let store = st.store.clone();
                while ok && store.borrow().index_some(40) {
                    platform::sleep(0).await;
                }
            });
        });
    }
    let title = st.t("app-title");
    use_effect_with(title.clone(), |t| platform::set_title(t));
    let theme = match st.theme {
        Theme::Light => "light",
        Theme::Dark => "dark",
        Theme::System => "system",
    };
    let modal = st.settings != Phase::Closed || st.preview.is_some();
    let onkeydown = {
        let (st, refs) = (st.clone(), (*refs).clone());
        Callback::from(move |e: KeyboardEvent| app_key(&st, &refs, e))
    };
    let open_settings = {
        let st = st.clone();
        Callback::from(move |_| st.go(Action::Settings(Phase::Open)))
    };
    html! {
        <ContextProvider<St> context={st.clone()}>
        <ContextProvider<Refs> context={(*refs).clone()}>
            <div class="app" data-theme={theme} data-motion={if st.reduce { "reduce" } else { "full" }}
                lang={if st.lang == Lang::Ja { "ja" } else { "en" }} {onkeydown}>
                <div class="main" inert={modal} aria-hidden={modal.then_some("true")}>
                    <TopBar />
                    <Sidebar />
                    <list::ListHead />
                    <list::List />
                    <message::Pane />
                    <button class="settings-btn" ref={refs.settings.clone()} onclick={open_settings}>
                        { icon(icons::SETTINGS) }{ st.t("settings") }
                    </button>
                </div>
                if st.settings != Phase::Closed { <settings::Settings /> }
                if st.preview.is_some() { <message::PreviewOverlay /> }
            </div>
        </ContextProvider<Refs>>
        </ContextProvider<St>>
    }
}

/// Escape closes the topmost overlay, else returns focus from the message to the list.
fn app_key(st: &St, refs: &Refs, e: KeyboardEvent) {
    if e.key() != "Escape" {
        return;
    }
    if st.preview.is_some() {
        message::close_preview(st);
    } else if st.settings == Phase::Open {
        settings::close_settings(st, refs);
    } else {
        platform::focus(&refs.list);
    }
}

// ---------------------------------------------------------------- top bar and search

#[function_component]
fn TopBar() -> Html {
    let st = use_st();
    let refs = use_refs();
    let dark = st.dark();
    let label = if dark {
        st.t("to-light")
    } else {
        st.t("to-dark")
    };
    let oninput = {
        let st = st.clone();
        Callback::from(move |e: InputEvent| {
            st.go(Action::Typed(
                e.target_unchecked_into::<web_sys::HtmlInputElement>()
                    .value(),
            ));
            // Results follow the field after 150 ms without a key (DECISION, inside SPEC §3).
            let (st, n) = (st.clone(), st.typing);
            wasm_bindgen_futures::spawn_local(async move {
                platform::sleep(DEBOUNCE_MS).await;
                st.go(Action::Debounced(n));
            });
        })
    };
    let onkeydown = {
        let st = st.clone();
        Callback::from(move |e: KeyboardEvent| match e.key().as_str() {
            "Escape" => {
                e.prevent_default();
                e.stop_propagation();
                st.go(Action::SearchEscape);
            }
            "ArrowDown" => {
                e.prevent_default();
                st.go(Action::SearchDown);
                platform::focus(&refs.list);
            }
            _ => {}
        })
    };
    let toggle = {
        let st = st.clone();
        Callback::from(move |_| {
            st.go(Action::Theme(if st.dark() {
                Theme::Light
            } else {
                Theme::Dark
            }))
        })
    };
    html! {
        <div class="top">
            <label class="search">
                { icon(icons::SEARCH) }
                <input type="search" placeholder={st.t("search-placeholder")} aria-label={st.t("search-placeholder")}
                    value={st.typed.clone()} {oninput} {onkeydown} />
            </label>
            <button class="theme-btn" aria-label={label.clone()} title={label} onclick={toggle}>
                { icon(if dark { icons::SUN } else { icons::MOON }) }
            </button>
        </div>
    }
}

// ---------------------------------------------------------------- folders

#[function_component]
fn Sidebar() -> Html {
    let st = use_st();
    let names = [
        "folder-inbox",
        "folder-sent",
        "folder-archive",
        "folder-drafts",
    ];
    let icons = [icons::INBOX, icons::SENT, icons::ARCHIVE, icons::DRAFTS];
    let store = st.store.borrow();
    html! {
        <nav class="side" aria-label={st.t("folders")}>
            <div class="brand">{ st.t("app-title") }</div>
            <ul class="folders">
                { for names.iter().enumerate().map(|(f, name)| {
                    let f = f as u8;
                    let active = st.folder == f;
                    let n = if f == mail::DRAFTS { store.total(f) } else { store.unread(f) };
                    let s = st.clone();
                    html! {
                        <li key={f}>
                            <button class={if active { "folder active" } else { "folder" }}
                                aria-current={active.then_some("true")} onclick={move |_| s.go(Action::Folder(f))}>
                                { icon(icons[f as usize]) }
                                <span class="name">{ st.t(name) }</span>
                                <span class="n">{ if n > 0 { mail::number(n) } else { String::new() } }</span>
                            </button>
                        </li>
                    }
                }) }
            </ul>
        </nav>
    }
}
