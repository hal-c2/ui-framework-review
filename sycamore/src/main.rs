//! The mail reader (SPEC.md) in Sycamore 0.9, client-side, built with trunk. The mail itself
//! (MIME, threads, search, sanitising, formats, drafts) is the shared `mail-core` crate of the
//! Dioxus entry; this crate is the UI, emitting the Dioxus entry's DOM and class names so the one
//! shared stylesheet styles both.

mod i18n;
mod list;
mod pane;
mod platform;

use i18n::{Arg, Catalog};
use list::{List, ListHead};
use mail_core::{self as mail, Lang, Opened, Row, Store};
use pane::Pane;
use platform::ObjUrl;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use sycamore::prelude::*;
use sycamore::reactive::NodeHandle;
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;

pub const ROW_H: f64 = 72.0;
pub const OVERSCAN: usize = 4;
pub const DEBOUNCE_MS: u32 = 150;

pub const I_INBOX: &str = include_str!("../../corpus/icons/inbox.svg");
pub const I_SENT: &str = include_str!("../../corpus/icons/sent.svg");
pub const I_ARCHIVE: &str = include_str!("../../corpus/icons/archive.svg");
pub const I_DRAFTS: &str = include_str!("../../corpus/icons/drafts.svg");
pub const I_SETTINGS: &str = include_str!("../../corpus/icons/settings.svg");
pub const I_SEARCH: &str = include_str!("../../corpus/icons/search.svg");
pub const I_MOON: &str = include_str!("../../corpus/icons/moon.svg");
pub const I_SUN: &str = include_str!("../../corpus/icons/sun.svg");
pub const I_REPLY: &str = include_str!("../../corpus/icons/reply.svg");
pub const I_STAR: &str = include_str!("../../corpus/icons/star.svg");
pub const I_STAR_ON: &str = include_str!("../../corpus/icons/star-filled.svg");
pub const I_MAIL: &str = include_str!("../../corpus/icons/mail.svg");
pub const I_CLIP: &str = include_str!("../../corpus/icons/paperclip.svg");

pub fn file_icon(name: &str) -> &'static str {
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

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Light,
    Dark,
    System,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Closed,
    Open,
    Closing,
}

#[derive(Clone)]
pub struct Draft {
    pub orig: u32,
    pub to: String,
    pub subject: String,
    pub body: String,
}

#[derive(Clone)]
pub struct Preview {
    pub url: Rc<ObjUrl>,
    pub name: String,
}

/// The app's state: one bundle of signals, shared through context.
#[derive(Clone, Copy)]
pub struct St {
    /// The root scope: timers are spawned in it, so a view closing does not cancel them.
    pub root: NodeHandle,
    pub cat: ReadSignal<Rc<Catalog>>,
    pub store: Signal<Store>,
    pub loaded: Signal<Option<Result<(), String>>>,
    pub folder: Signal<u8>,
    pub typed: Signal<String>,
    pub query: Signal<String>,
    pub typing: Signal<u64>,
    pub rows: ReadSignal<Rc<Vec<Row>>>,
    pub sel: Signal<Option<u32>>,
    pub open: Signal<Option<u32>>,
    pub expanded: Signal<Vec<u32>>,
    pub plain: Signal<bool>,
    pub images: Signal<bool>,
    pub scroll: Signal<f64>,
    pub list_h: Signal<f64>,
    pub leaving: Signal<Option<u32>>,
    pub lang: Signal<Lang>,
    pub theme: Signal<Theme>,
    pub reduce: Signal<bool>,
    pub settings: Signal<Phase>,
    pub compose: Signal<Option<Draft>>,
    pub composing: Signal<Phase>,
    pub preview: Signal<Option<Preview>>,
    pub previewing: Signal<Phase>,
    pub drafts: Signal<usize>,
    pub list_el: NodeRef,
    pub settings_el: NodeRef,
}

thread_local! {
    /// Messages parsed for showing, once each: the list needs only what the store indexed.
    static OPENED: RefCell<HashMap<u32, Rc<Opened>>> = RefCell::new(HashMap::new());
}

impl St {
    /// A string of the current language; read in a reactive closure, it follows the language.
    pub fn t(self, key: &str) -> String {
        self.cat.with(|c| c.t(key))
    }

    pub fn ta(self, key: &str, args: &[(&str, Arg)]) -> String {
        self.cat.with(|c| c.ta(key, args))
    }

    pub fn opened(self, id: u32) -> Rc<Opened> {
        if let Some(o) = OPENED.with(|c| c.borrow().get(&id).cloned()) {
            return o;
        }
        let raw = self.store.with_untracked(|s| s.msgs.get(id as usize).map(|m| m.raw.clone()));
        let o = Rc::new(raw.and_then(|r| mail::open(&r)).unwrap_or_else(empty_opened));
        OPENED.with(|c| c.borrow_mut().insert(id, o.clone()));
        o
    }

    fn dark(self) -> bool {
        match self.theme.get_untracked() {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::System => platform::system_dark(),
        }
    }
}

fn empty_opened() -> Opened {
    Opened {
        subject: String::new(),
        from: mail::Person { name: String::new(), addr: String::new() },
        to: Vec::new(),
        cc: Vec::new(),
        date: 0,
        text: String::new(),
        html: None,
        attachments: Vec::new(),
        inline: HashMap::new(),
    }
}

/// Runs `f` after `ms` milliseconds, in the root scope.
pub fn after(st: St, ms: u32, f: impl FnOnce() + 'static) {
    st.root.run_in(|| {
        sycamore::futures::spawn_local_scoped(async move {
            platform::sleep(ms).await;
            f();
        })
    });
}

pub fn html_el(r: NodeRef) -> Option<web_sys::HtmlElement> {
    r.try_get().and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
}

pub fn focus(r: NodeRef) {
    if let Some(e) = html_el(r) {
        let _ = e.focus();
    }
}

pub fn icon(svg: &'static str) -> View {
    view! { span(class="icon", aria-hidden="true", dangerously_set_inner_html=svg) }
}

pub fn tf(b: bool) -> &'static str {
    if b { "true" } else { "false" }
}

fn main() {
    #[cfg(debug_assertions)]
    std::panic::set_hook(Box::new(|p| web_sys::console::error_1(&p.to_string().into())));
    sycamore::render(App);
}

#[component]
fn App() -> View {
    let lang = create_signal(Lang::En);
    let store = create_signal(Store::default());
    let folder = create_signal(mail::INBOX);
    let query = create_signal(String::new());
    let rows = create_selector(move || {
        let q = query.get_clone();
        let f = folder.get();
        store.with(|s| Rc::new(if q.trim().is_empty() { s.rows(f) } else { s.search(f, &q) }))
    });
    let st = St {
        root: use_global_scope(),
        cat: create_memo(move || Rc::new(i18n::load(lang.get()))),
        store,
        loaded: create_signal(None),
        folder,
        typed: create_signal(String::new()),
        query,
        typing: create_signal(0),
        rows,
        sel: create_signal(None),
        open: create_signal(None),
        expanded: create_signal(Vec::new()),
        plain: create_signal(false),
        images: create_signal(false),
        scroll: create_signal(0.0),
        list_h: create_signal(712.0),
        leaving: create_signal(None),
        lang,
        theme: create_signal(Theme::Light),
        reduce: create_signal(platform::system_reduce()),
        settings: create_signal(Phase::Closed),
        compose: create_signal(None),
        composing: create_signal(Phase::Closed),
        preview: create_signal(None),
        previewing: create_signal(Phase::Closed),
        drafts: create_signal(0),
        list_el: create_node_ref(),
        settings_el: create_node_ref(),
    };
    provide_context(st);
    sycamore::futures::spawn_local_scoped(async move {
        let r = platform::load().await.map(|s| st.store.set(s));
        let ok = r.is_ok();
        st.loaded.set(Some(r));
        // The search index is built after the list shows, a few dozen messages between frames;
        // untracked, because the index changes nothing on screen.
        while ok && st.store.with_untracked(|s| s.index_some(40)) {
            platform::sleep(0).await;
        }
    });
    create_effect(move || {
        let title = st.t("app-title");
        if let Some(d) = platform::document() {
            d.set_title(&title);
        }
    });
    let modal = create_selector(move || st.settings.get() != Phase::Closed || st.preview.with(|p| p.is_some()));
    let settings_shown = create_selector(move || st.settings.get() != Phase::Closed);
    let preview_shown = create_selector(move || st.preview.with(|p| p.is_some()));
    let gear = icon(I_SETTINGS);
    view! {
        div(
            class="app",
            data-theme=move || match st.theme.get() {
                Theme::Light => "light",
                Theme::Dark => "dark",
                Theme::System => "system",
            },
            data-motion=move || if st.reduce.get() { "reduce" } else { "full" },
            "lang"=move || if st.lang.get() == Lang::Ja { "ja" } else { "en" },
            on:keydown=move |e: KeyboardEvent| app_key(st, e),
        ) {
            div(
                class="main",
                "inert"=move || modal.get().then_some("true"),
                aria-hidden=move || modal.get().then_some("true"),
            ) {
                TopBar()
                Sidebar()
                ListHead()
                List()
                Pane()
                button(class="settings-btn", r#ref=st.settings_el, on:click=move |_| st.settings.set(Phase::Open)) {
                    (gear)
                    (move || st.t("settings"))
                }
            }
            (move || if settings_shown.get() { view! { Settings() } } else { View::new() })
            (move || if preview_shown.get() { view! { pane::PreviewOverlay() } } else { View::new() })
        }
    }
}

/// Escape closes the topmost overlay, else returns focus from the message to the list.
fn app_key(st: St, e: KeyboardEvent) {
    if e.key() != "Escape" {
        return;
    }
    if st.preview.with_untracked(|p| p.is_some()) {
        close_preview(st);
    } else if st.settings.get_untracked() == Phase::Open {
        close_settings(st);
    } else {
        focus(st.list_el);
    }
}

// ---------------------------------------------------------------- top bar and search

#[component]
fn TopBar() -> View {
    let st = use_context::<St>();
    let dark = create_selector(move || {
        let t = st.theme.get();
        t == Theme::Dark || (t == Theme::System && platform::system_dark())
    });
    let tip = move || if dark.get() { st.t("to-light") } else { st.t("to-dark") };
    let lens = icon(I_SEARCH);
    view! {
        div(class="top") {
            label(class="search") {
                (lens)
                input(
                    "type"="search",
                    "placeholder"=move || st.t("search-placeholder"),
                    aria-label=move || st.t("search-placeholder"),
                    bind:value=st.typed,
                    on:input=move |_| debounce(st),
                    on:keydown=move |e: KeyboardEvent| search_key(st, e),
                )
            }
            button(
                class="theme-btn",
                aria-label=tip,
                "title"=tip,
                on:click=move |_| st.theme.set(if st.dark() { Theme::Light } else { Theme::Dark }),
            ) {
                (move || icon(if dark.get() { I_SUN } else { I_MOON }))
            }
        }
    }
}

/// Results follow the field after 150 ms without a key (DECISION, inside SPEC §3's allowance).
fn debounce(st: St) {
    let n = st.typing.get_untracked() + 1;
    st.typing.set_silent(n);
    after(st, DEBOUNCE_MS, move || {
        if st.typing.get_untracked() == n {
            let q = st.typed.get_clone_untracked();
            if st.query.with_untracked(|x| *x != q) {
                st.query.set(q);
                scroll_to(st, 0.0);
            }
        }
    });
}

fn search_key(st: St, e: KeyboardEvent) {
    match e.key().as_str() {
        "Escape" => {
            e.prevent_default();
            e.stop_propagation();
            st.typing.set_silent(st.typing.get_untracked() + 1);
            st.typed.set(String::new());
            st.query.set(String::new());
            keep_in_view(st);
        }
        "ArrowDown" => {
            e.prevent_default();
            // A pending search applies first, so Down lands on its first result.
            let q = st.typed.get_clone_untracked();
            if st.query.with_untracked(|x| *x != q) {
                st.query.set(q);
            }
            if st.rows.with_untracked(|r| !r.is_empty()) {
                select(st, 0);
            }
            focus(st.list_el);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- folders

#[component]
fn Sidebar() -> View {
    let st = use_context::<St>();
    let keys = ["folder-inbox", "folder-sent", "folder-archive", "folder-drafts"];
    let icons = [I_INBOX, I_SENT, I_ARCHIVE, I_DRAFTS];
    let items: Vec<View> = (0..4u8)
        .map(|f| {
            let key = keys[f as usize];
            let ic = icon(icons[f as usize]);
            view! {
                li {
                    button(
                        class=move || if st.folder.get() == f { "folder active" } else { "folder" },
                        aria-current=move || (st.folder.get() == f).then_some("true"),
                        on:click=move |_| open_folder(st, f),
                    ) {
                        (ic)
                        span(class="name") { (move || st.t(key)) }
                        span(class="n") {
                            (move || {
                                let n = st.store.with(|s| if f == mail::DRAFTS { s.total(f) } else { s.unread(f) });
                                if n > 0 { mail::number(n) } else { String::new() }
                            })
                        }
                    }
                }
            }
        })
        .collect();
    view! {
        nav(class="side", aria-label=move || st.t("folders")) {
            div(class="brand") { (move || st.t("app-title")) }
            ul(class="folders") { (items) }
        }
    }
}

fn open_folder(st: St, f: u8) {
    if st.folder.get_untracked() == f {
        return;
    }
    batch(|| {
        st.folder.set(f);
        st.sel.set(None);
        close_thread(st);
    });
    scroll_to(st, 0.0);
}

// ---------------------------------------------------------------- list movement

pub fn index_of(st: St, thread: Option<u32>) -> Option<usize> {
    let t = thread?;
    st.rows.with_untracked(|r| r.iter().position(|r| r.thread == t))
}

pub fn select(st: St, k: usize) {
    let t = st.rows.with_untracked(|r| r.get(k).map(|r| r.thread));
    st.sel.set(t);
    keep_in_view(st);
}

/// Scrolls the list so the selected row shows, and no further.
pub fn keep_in_view(st: St) {
    let Some(k) = index_of(st, st.sel.get_untracked()) else { return };
    let (top, h) = (st.scroll.get_untracked(), st.list_h.get_untracked());
    let y = k as f64 * ROW_H;
    if y < top {
        scroll_to(st, y);
    } else if y + ROW_H > top + h {
        scroll_to(st, y + ROW_H - h);
    }
}

pub fn scroll_to(st: St, y: f64) {
    st.scroll.set(y);
    if let Some(el) = html_el(st.list_el) {
        el.set_scroll_top(y as i32);
    }
}

// ---------------------------------------------------------------- actions

pub fn open_thread(st: St, t: u32) {
    // One update, so the message shown before is not sanitised again for each reset.
    batch(|| {
        if st.open.get_untracked() != Some(t) {
            st.expanded.set(Vec::new());
            st.plain.set(false);
            st.images.set(false);
            st.compose.set(None);
            st.composing.set(Phase::Closed);
        }
        st.open.set(Some(t));
    });
    let unread = st.store.with_untracked(|s| s.threads[t as usize].msgs.iter().any(|&m| !s.msgs[m as usize].seen));
    if unread {
        st.store.update(|s| s.mark_read(t, true));
    }
}

pub fn close_thread(st: St) {
    st.open.set(None);
    st.compose.set(None);
    st.composing.set(Phase::Closed);
}

fn current(st: St) -> Option<u32> {
    st.open.get_untracked().or(st.sel.get_untracked())
}

pub fn toggle_read(st: St) {
    let Some(t) = current(st) else { return };
    let unread = st.store.with_untracked(|s| s.threads[t as usize].msgs.iter().any(|&m| !s.msgs[m as usize].seen));
    st.store.update(|s| s.mark_read(t, unread));
}

pub fn toggle_star(st: St) {
    let Some(t) = current(st) else { return };
    let f = st.folder.get_untracked();
    st.store.update(|s| s.toggle_star(t, f));
}

/// Archive fades the row out and closes its gap over 200 ms, then opens the next row.
pub fn archive(st: St) {
    let f = st.folder.get_untracked();
    let Some(t) = current(st) else { return };
    if f == mail::ARCHIVE || st.leaving.with_untracked(|l| l.is_some()) {
        return;
    }
    let Some(k) = index_of(st, Some(t)) else { return };
    let next = st.rows.with_untracked(|rows| {
        rows.get(k + 1).or_else(|| k.checked_sub(1).and_then(|p| rows.get(p))).map(|r| r.thread)
    });
    st.leaving.set(Some(t));
    after(st, 200, move || {
        st.store.update(|s| s.archive(t, f));
        st.leaving.set(None);
        match next {
            Some(n) => {
                st.sel.set(Some(n));
                open_thread(st, n);
                keep_in_view(st);
            }
            None => {
                st.sel.set(None);
                close_thread(st);
            }
        }
    });
}

pub fn newest(st: St, t: u32) -> u32 {
    st.store.with_untracked(|s| *s.thread_msgs(t).last().unwrap_or(&0))
}

pub fn start_reply(st: St) {
    let Some(t) = st.open.get_untracked() else { return };
    if st.compose.with_untracked(|c| c.is_some()) {
        return;
    }
    let id = newest(st, t);
    let o = st.opened(id);
    let r = st.cat.with_untracked(|c| {
        mail::reply(&o, st.lang.get_untracked(), |date, name| {
            c.ta("compose-wrote", &[("date", Arg::S(date)), ("name", Arg::S(name))])
        })
    });
    st.compose.set(Some(Draft { orig: id, to: r.to, subject: r.subject, body: r.body }));
    st.composing.set(Phase::Open);
}

pub fn end_compose(st: St) {
    st.composing.set(Phase::Closing);
    after(st, 180, move || {
        if st.composing.get_untracked() == Phase::Closing {
            st.compose.set(None);
            st.composing.set(Phase::Closed);
        }
    });
}

pub fn close_preview(st: St) {
    if st.previewing.get_untracked() == Phase::Closing {
        return;
    }
    st.previewing.set(Phase::Closing);
    after(st, 150, move || {
        st.preview.set(None);
        st.previewing.set(Phase::Closed);
    });
}

// ---------------------------------------------------------------- settings

fn checked(e: &web_sys::Event) -> bool {
    e.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()).is_some_and(|i| i.checked())
}

#[component]
fn Settings() -> View {
    let st = use_context::<St>();
    let en = create_node_ref();
    let ja = create_node_ref();
    on_mount(move || focus(if st.lang.get_untracked() == Lang::En { en } else { ja }));
    let theme_radio = move |key: &'static str, cls: &'static str, th: Theme| {
        view! {
            label(class=cls) {
                input(
                    "type"="radio",
                    "name"="theme",
                    prop:checked=move || st.theme.get() == th,
                    on:change=move |_| st.theme.set(th),
                )
                (move || st.t(key))
            }
        }
    };
    let light = theme_radio("light", "radio r-light", Theme::Light);
    let dark = theme_radio("dark", "radio r-dark", Theme::Dark);
    let system = theme_radio("system", "radio r-system", Theme::System);
    view! {
        div(class=move || if st.settings.get() == Phase::Closing { "scrim closing" } else { "scrim" }) {
            div(
                class="dialog",
                "role"="dialog",
                aria-modal="true",
                aria-labelledby="settings-title",
                on:click=move |e: web_sys::MouseEvent| e.stop_propagation(),
            ) {
                h2("id"="settings-title") { (move || st.t("settings")) }
                div(class="lbl l-lang", "id"="lbl-lang") { (move || st.t("language")) }
                div("role"="radiogroup", aria-labelledby="lbl-lang") {
                    label(class="radio r-en") {
                        input(
                            r#ref=en,
                            "type"="radio",
                            "name"="lang",
                            prop:checked=move || st.lang.get() == Lang::En,
                            on:change=move |_| st.lang.set(Lang::En),
                        )
                        "English"
                    }
                    label(class="radio r-ja", "lang"="ja") {
                        input(
                            r#ref=ja,
                            "type"="radio",
                            "name"="lang",
                            prop:checked=move || st.lang.get() == Lang::Ja,
                            on:change=move |_| st.lang.set(Lang::Ja),
                        )
                        "日本語"
                    }
                }
                div(class="lbl l-theme", "id"="lbl-theme") { (move || st.t("theme")) }
                div("role"="radiogroup", aria-labelledby="lbl-theme") {
                    (light)
                    (dark)
                    (system)
                }
                label(class="check") {
                    input(
                        "type"="checkbox",
                        prop:checked=move || st.reduce.get(),
                        on:change=move |e: web_sys::Event| st.reduce.set(checked(&e)),
                    )
                    (move || st.t("reduce"))
                }
                button(class="b-close", on:click=move |_| close_settings(st)) { (move || st.t("close")) }
            }
        }
    }
}

fn close_settings(st: St) {
    if st.settings.get_untracked() != Phase::Open {
        return;
    }
    st.settings.set(Phase::Closing);
    after(st, 150, move || {
        st.settings.set(Phase::Closed);
        focus(st.settings_el);
    });
}
