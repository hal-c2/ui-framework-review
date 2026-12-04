//! The mail reader (SPEC.md) in Leptos, client-side rendered. The mail itself (MIME, threads,
//! search, sanitising, formats) is the framework-free `mail-core` crate shared with the Dioxus
//! entry (`../dioxus/mail`); this file is the UI, with the same DOM and class names as the Dioxus
//! one so the one stylesheet (`../dioxus/assets/mail.css`) styles both.

mod platform;

use leptos::ev::KeyboardEvent;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_i18n::{I18nContext, t_string};
use mail_core::{self as mail, Lang, Opened, Row, Store, ToError};
use platform::ObjUrl;
use std::collections::HashMap;
use std::sync::Arc;

include!(concat!(env!("OUT_DIR"), "/i18n/mod.rs"));
use i18n::*;

/// A translated string as an owned `String`; `t_string!` reads the locale from the context, so a
/// closure around it tracks the locale.
fn tr(s: impl std::fmt::Display) -> String {
    s.to_string()
}

const ROW_H: f64 = 72.0;
const OVERSCAN: usize = 4;
const DEBOUNCE_MS: u32 = 150;

const I_INBOX: &str = include_str!("../../corpus/icons/inbox.svg");
const I_SENT: &str = include_str!("../../corpus/icons/sent.svg");
const I_ARCHIVE: &str = include_str!("../../corpus/icons/archive.svg");
const I_DRAFTS: &str = include_str!("../../corpus/icons/drafts.svg");
const I_SETTINGS: &str = include_str!("../../corpus/icons/settings.svg");
const I_SEARCH: &str = include_str!("../../corpus/icons/search.svg");
const I_MOON: &str = include_str!("../../corpus/icons/moon.svg");
const I_SUN: &str = include_str!("../../corpus/icons/sun.svg");
const I_REPLY: &str = include_str!("../../corpus/icons/reply.svg");
const I_STAR: &str = include_str!("../../corpus/icons/star.svg");
const I_STAR_ON: &str = include_str!("../../corpus/icons/star-filled.svg");
const I_MAIL: &str = include_str!("../../corpus/icons/mail.svg");
const I_CLIP: &str = include_str!("../../corpus/icons/paperclip.svg");

fn file_icon(name: &str) -> &'static str {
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
enum Theme {
    Light,
    Dark,
    System,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Closed,
    Open,
    Closing,
}

#[derive(Clone, PartialEq)]
struct Draft {
    orig: u32,
    to: String,
    subject: String,
    body: String,
}

#[derive(Clone, PartialEq)]
struct Preview {
    url: Arc<ObjUrl>,
    name: String,
}

/// The app's state: one bundle of signals, shared through context. The store holds a `RefCell`
/// (its lazily built index), so it lives in a thread-local signal.
#[derive(Clone, Copy)]
struct St {
    i18n: I18nContext<Locale>,
    store: RwSignal<Store, LocalStorage>,
    loaded: RwSignal<Option<Result<(), String>>>,
    folder: RwSignal<u8>,
    typed: RwSignal<String>,
    query: RwSignal<String>,
    typing: StoredValue<u64>,
    rows: Memo<Vec<Row>>,
    sel: RwSignal<Option<u32>>,
    open: RwSignal<Option<u32>>,
    expanded: RwSignal<Vec<u32>>,
    plain: RwSignal<bool>,
    images: RwSignal<bool>,
    scroll: RwSignal<f64>,
    list_h: RwSignal<f64>,
    leaving: RwSignal<Option<u32>>,
    theme: RwSignal<Theme>,
    reduce: RwSignal<bool>,
    settings: RwSignal<Phase>,
    compose: RwSignal<Option<Draft>>,
    composing: RwSignal<Phase>,
    preview: RwSignal<Option<Preview>>,
    previewing: RwSignal<Phase>,
    drafts: RwSignal<usize>,
    cache: StoredValue<HashMap<u32, Arc<Opened>>>,
    list_el: NodeRef<html::Div>,
    settings_el: NodeRef<html::Button>,
}

impl St {
    /// A message parsed for showing, once: the list needs only what the store indexed.
    fn opened(self, id: u32) -> Arc<Opened> {
        if let Some(o) = self.cache.with_value(|c| c.get(&id).cloned()) {
            return o;
        }
        let raw = self.store.with_untracked(|s| s.msgs[id as usize].raw.clone());
        let o = Arc::new(mail::open(&raw).unwrap_or_else(empty_opened));
        self.cache.update_value(|c| {
            c.insert(id, o.clone());
        });
        o
    }

    fn lang(self) -> Lang {
        if self.i18n.get_locale() == Locale::ja { Lang::Ja } else { Lang::En }
    }

    fn lang_untracked(self) -> Lang {
        if self.i18n.get_locale_untracked() == Locale::ja { Lang::Ja } else { Lang::En }
    }

    fn dark(self) -> bool {
        match self.theme.get() {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::System => platform::system_dark(),
        }
    }
}

fn st() -> St {
    expect_context::<St>()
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

fn main() {
    leptos::mount::mount_to_body(|| view! { <I18nContextProvider><App /></I18nContextProvider> });
}

#[component]
fn App() -> impl IntoView {
    let i18n = use_i18n();
    // DECISION: the UI starts in English whatever the browser's languages; 日本語 is in Settings.
    i18n.set_locale_untracked(Locale::en);
    let store = RwSignal::new_local(Store::default());
    let folder = RwSignal::new(mail::INBOX);
    let query = RwSignal::new(String::new());
    let rows = Memo::new(move |_| {
        let f = folder.get();
        query.with(|q| store.with(|s| if q.trim().is_empty() { s.rows(f) } else { s.search(f, q) }))
    });
    let st = St {
        i18n,
        store,
        loaded: RwSignal::new(None),
        folder,
        typed: RwSignal::new(String::new()),
        query,
        typing: StoredValue::new(0),
        rows,
        sel: RwSignal::new(None),
        open: RwSignal::new(None),
        expanded: RwSignal::new(Vec::new()),
        plain: RwSignal::new(false),
        images: RwSignal::new(false),
        scroll: RwSignal::new(0.0),
        list_h: RwSignal::new(712.0),
        leaving: RwSignal::new(None),
        theme: RwSignal::new(Theme::Light),
        reduce: RwSignal::new(platform::system_reduce()),
        settings: RwSignal::new(Phase::Closed),
        compose: RwSignal::new(None),
        composing: RwSignal::new(Phase::Closed),
        preview: RwSignal::new(None),
        previewing: RwSignal::new(Phase::Closed),
        drafts: RwSignal::new(0),
        cache: StoredValue::new(HashMap::new()),
        list_el: NodeRef::new(),
        settings_el: NodeRef::new(),
    };
    provide_context(st);
    spawn_local(async move {
        match platform::load().await {
            Ok(s) => {
                st.store.set(s);
                st.loaded.set(Some(Ok(())));
                // The search index is built after the list shows, a few dozen messages between
                // frames; untracked because the index changes nothing on screen.
                while st.store.with_untracked(|s| s.index_some(40)) {
                    platform::sleep(0).await;
                }
            }
            Err(e) => st.loaded.set(Some(Err(e))),
        }
    });
    Effect::new(move |_| platform::set_title(&tr(t_string!(i18n, app_title))));
    let theme = move || match st.theme.get() {
        Theme::Light => "light",
        Theme::Dark => "dark",
        Theme::System => "system",
    };
    let motion = move || if st.reduce.get() { "reduce" } else { "full" };
    let lang = move || if st.lang() == Lang::Ja { "ja" } else { "en" };
    let modal = Memo::new(move |_| st.settings.get() != Phase::Closed || st.preview.with(|p| p.is_some()));
    view! {
        <div class="app" data-theme=theme data-motion=motion lang=lang on:keydown=move |e| app_key(st, e)>
            <div class="main" inert=move || modal.get().then_some("true") aria-hidden=move || modal.get().then_some("true")>
                <TopBar />
                <Sidebar />
                <ListHead />
                <List />
                <Pane />
                <button class="settings-btn" node_ref=st.settings_el on:click=move |_| st.settings.set(Phase::Open)>
                    <Icon svg=I_SETTINGS />
                    {move || tr(t_string!(i18n, settings))}
                </button>
            </div>
            <Show when=move || st.settings.get() != Phase::Closed>
                <Settings />
            </Show>
            <Show when=move || st.preview.with(|p| p.is_some())>
                <PreviewOverlay />
            </Show>
        </div>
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
        focus_list(st);
    }
}

#[component]
fn Icon(svg: &'static str) -> impl IntoView {
    view! { <span class="icon" aria-hidden="true" inner_html=svg></span> }
}

// ---------------------------------------------------------------- top bar and search

#[component]
fn TopBar() -> impl IntoView {
    let st = st();
    let i18n = st.i18n;
    let dark = Memo::new(move |_| st.dark());
    let label = move || if dark.get() { tr(t_string!(i18n, to_light)) } else { tr(t_string!(i18n, to_dark)) };
    view! {
        <div class="top">
            <label class="search">
                <Icon svg=I_SEARCH />
                <input
                    type="search"
                    placeholder=move || tr(t_string!(i18n, search_placeholder))
                    aria-label=move || tr(t_string!(i18n, search_placeholder))
                    prop:value=move || st.typed.get()
                    on:input=move |e| {
                        st.typed.set(event_target_value(&e));
                        debounce(st);
                    }
                    on:keydown=move |e| search_key(st, e)
                />
            </label>
            <button
                class="theme-btn"
                aria-label=label
                title=label
                on:click=move |_| st.theme.set(if st.dark() { Theme::Light } else { Theme::Dark })
            >
                {move || view! { <Icon svg=if dark.get() { I_SUN } else { I_MOON } /> }}
            </button>
        </div>
    }
}

/// Results follow the field after 150 ms without a key (DECISION, inside SPEC §3's allowance).
fn debounce(st: St) {
    let n = st.typing.get_value() + 1;
    st.typing.set_value(n);
    spawn_local(async move {
        platform::sleep(DEBOUNCE_MS).await;
        if st.typing.get_value() == n {
            let q = st.typed.get_untracked();
            if st.query.get_untracked() != q {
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
            st.typing.update_value(|n| *n += 1);
            st.typed.set(String::new());
            st.query.set(String::new());
            keep_in_view(st);
        }
        "ArrowDown" => {
            e.prevent_default();
            // A pending search applies first, so Down lands on its first result.
            let q = st.typed.get_untracked();
            if st.query.get_untracked() != q {
                st.query.set(q);
            }
            if st.rows.with_untracked(|r| !r.is_empty()) {
                select(st, 0);
            }
            focus_list(st);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- folders

#[component]
fn Sidebar() -> impl IntoView {
    let st = st();
    let i18n = st.i18n;
    let icons = [I_INBOX, I_SENT, I_ARCHIVE, I_DRAFTS];
    let name = move |f: u8| match f {
        0 => tr(t_string!(i18n, folder_inbox)),
        1 => tr(t_string!(i18n, folder_sent)),
        2 => tr(t_string!(i18n, folder_archive)),
        _ => tr(t_string!(i18n, folder_drafts)),
    };
    let count = move |f: u8| {
        let n = st.store.with(|s| if f == mail::DRAFTS { s.total(f) } else { s.unread(f) });
        if n > 0 { mail::number(n) } else { String::new() }
    };
    view! {
        <nav class="side" aria-label=move || tr(t_string!(i18n, folders))>
            <div class="brand">{move || tr(t_string!(i18n, app_title))}</div>
            <ul class="folders">
                {(0..4u8)
                    .map(|f| {
                        let active = move || st.folder.get() == f;
                        view! {
                            <li>
                                <button
                                    class=move || if active() { "folder active" } else { "folder" }
                                    aria-current=move || active().then_some("true")
                                    on:click=move |_| open_folder(st, f)
                                >
                                    <Icon svg=icons[f as usize] />
                                    <span class="name">{move || name(f)}</span>
                                    <span class="n">{move || count(f)}</span>
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </nav>
    }
}

fn open_folder(st: St, f: u8) {
    if st.folder.get_untracked() == f {
        return;
    }
    st.folder.set(f);
    st.sel.set(None);
    close_thread(st);
    scroll_to(st, 0.0);
}

// ---------------------------------------------------------------- the list

#[component]
fn ListHead() -> impl IntoView {
    let st = st();
    let i18n = st.i18n;
    let n = Memo::new(move |_| st.rows.with(|r| r.len()));
    let searching = move || st.query.with(|q| !q.trim().is_empty());
    view! {
        <div class="list-head">
            <span>{move || tr(t_string!(i18n, conversations, count = n.get() as u64, num = mail::number(n.get())))}</span>
            <span>{move || if searching() { tr(t_string!(i18n, order_relevance)) } else { tr(t_string!(i18n, order_newest)) }}</span>
        </div>
    }
}

/// The virtualised list: a sizer of the full height, and only the rows in view (plus 4 above and
/// below) placed in it with `translateY`, keyed by conversation and what the row shows.
#[component]
fn List() -> impl IntoView {
    let st = st();
    let i18n = st.i18n;
    // The list is as tall as the window lets it be: measured once it is in the page, and again
    // whenever the window changes size, so a taller window shows more rows before any scroll.
    let fit = move || {
        if let Some(el) = st.list_el.get_untracked() {
            let ch = el.client_height() as f64;
            if ch > 0.0 && ch != st.list_h.get_untracked() {
                st.list_h.set(ch);
            }
        }
    };
    Effect::new(move |_| {
        if st.list_el.get().is_some() {
            fit();
        }
    });
    let resize = window_event_listener(leptos::ev::resize, move |_| fit());
    on_cleanup(move || resize.remove());
    let n = Memo::new(move |_| st.rows.with(|r| r.len()));
    let shown = Memo::new(move |_| {
        let (top, h) = (st.scroll.get(), st.list_h.get());
        st.rows.with(|rows| {
            let n = rows.len();
            let first = ((top / ROW_H) as usize).saturating_sub(OVERSCAN).min(n);
            let last = (((top + h) / ROW_H).ceil() as usize + OVERSCAN).min(n);
            (first..last).map(|k| (k, rows[k])).collect::<Vec<_>>()
        })
    });
    let leaving = Memo::new(move |_| st.leaving.get().and_then(|t| st.rows.with(|r| r.iter().position(|r| r.thread == t))));
    let active = move || {
        st.sel.get().filter(|t| st.rows.with(|r| r.iter().any(|r| r.thread == *t))).map(|t| format!("row-{t}"))
    };
    let ready = move || matches!(st.loaded.with(|l| l.as_ref().map(|r| r.is_ok())), Some(true));
    view! {
        <div
            class=move || if leaving.get().is_some() { "list archiving" } else { "list" }
            role="listbox"
            tabindex="0"
            aria-label=move || tr(t_string!(i18n, list))
            aria-activedescendant=active
            node_ref=st.list_el
            on:scroll=move |e| {
                let el = event_target::<web_sys::HtmlElement>(&e);
                st.scroll.set(el.scroll_top() as f64);
                let ch = el.client_height() as f64;
                if ch > 0.0 && ch != st.list_h.get_untracked() {
                    st.list_h.set(ch);
                }
            }
            on:keydown=move |e| list_key(st, e)
        >
            {move || match st.loaded.get() {
                Some(Err(e)) => Some(view! { <div class="empty-list">{e}</div> }.into_any()),
                _ if ready() && n.get() == 0 => Some(view! { <div class="empty-list">{move || tr(t_string!(i18n, empty))}</div> }.into_any()),
                _ => None,
            }}
            <div class="sizer" style=move || format!("height: {}px", n.get() as f64 * ROW_H)>
                <For
                    each=move || shown.get()
                    key=|(k, r)| (*k, r.thread, r.newest, r.count, r.unread, r.starred, r.attachment)
                    children=move |(k, row)| view! { <RowView row pos=k size=n leaving /> }
                />
            </div>
        </div>
    }
}

#[component]
fn RowView(row: Row, pos: usize, size: Memo<usize>, leaving: Memo<Option<usize>>) -> impl IntoView {
    let st = st();
    let i18n = st.i18n;
    let m = st.store.with_untracked(|s| s.msgs[row.newest as usize].clone());
    let from = m.from.display().to_string();
    let subject = mail::clean_subject(&m.subject).to_string();
    let thread = row.thread;
    let selected = Memo::new(move |_| st.sel.get() == Some(thread));
    let q = Memo::new(move |_| st.query.with(|q| mail::words(q)));
    let (f2, s2) = (from.clone(), subject.clone());
    let from_runs = move || q.with(|q| mail::runs(&f2, &mail::marks(&f2, q)));
    let subject_runs = move || q.with(|q| mail::runs(&s2, &mail::marks(&s2, q)));
    let date = m.date;
    let (f3, s3) = (from.clone(), subject.clone());
    let name = move || {
        let mut name = format!("{f3}, {s3}");
        if row.unread {
            name += &format!(", {}", tr(t_string!(i18n, unread)));
        }
        if row.starred {
            name += &format!(", {}", tr(t_string!(i18n, starred)));
        }
        name
    };
    let class = move || {
        let mut class = String::from("row");
        if row.unread {
            class += " unread";
        }
        if selected.get() {
            class += " selected";
        }
        if leaving.get() == Some(pos) {
            class += " leaving";
        }
        class
    };
    let y = move || {
        let slide = !st.reduce.get() && leaving.get().is_some_and(|l| pos > l);
        format!("transform: translateY({}px)", if slide { (pos - 1) as f64 * ROW_H } else { pos as f64 * ROW_H })
    };
    view! {
        <div
            id=format!("row-{thread}")
            class=class
            role="option"
            aria-selected=move || if selected.get() { "true" } else { "false" }
            aria-posinset=pos + 1
            aria-setsize=move || size.get()
            aria-label=name
            style=y
            on:click=move |_| {
                st.sel.set(Some(thread));
                open_thread(st, thread);
            }
        >
            <div class="avatar" style=format!("background: {}", mail::avatar_color(&m.from)) aria-hidden="true">
                {mail::initials(&m.from)}
            </div>
            <div class="lines">
                <div class="line">
                    <span class="grow from" dir="auto">{move || marked(from_runs())}</span>
                    {(row.count > 1).then(|| view! { <span class="fix count">{format!("({})", row.count)}</span> })}
                    <span class="fill"></span>
                    <span class="fix date">{move || mail::row_date(date, st.lang())}</span>
                </div>
                <div class="line">
                    <span class="grow subject" dir="auto">{move || marked(subject_runs())}</span>
                    <span class="fill"></span>
                    {row.attachment.then(|| view! { <span class="fix"><Icon svg=I_CLIP /></span> })}
                    {row.starred.then(|| view! { <span class="fix star"><Icon svg=I_STAR_ON /></span> })}
                </div>
                <span class="snippet" dir="auto">{m.snippet.clone()}</span>
            </div>
        </div>
    }
}

/// Text with the search's hits drawn in `<mark>`.
fn marked(runs: Vec<(String, bool)>) -> impl IntoView {
    runs.into_iter()
        .map(|(text, hit)| if hit { view! { <mark>{text}</mark> }.into_any() } else { view! { <span>{text}</span> }.into_any() })
        .collect_view()
}

fn index_of(st: St, thread: Option<u32>) -> Option<usize> {
    let t = thread?;
    st.rows.with_untracked(|r| r.iter().position(|r| r.thread == t))
}

fn list_key(st: St, e: KeyboardEvent) {
    let n = st.rows.with_untracked(|r| r.len());
    if n == 0 {
        return;
    }
    let cur = index_of(st, st.sel.get_untracked());
    let step = |d: isize| match cur {
        Some(c) => (c as isize + d).clamp(0, n as isize - 1) as usize,
        None => 0,
    };
    let to = match e.key().as_str() {
        "ArrowDown" => Some(step(1)),
        "ArrowUp" => Some(step(-1)),
        "PageDown" => Some(step(10)),
        "PageUp" => Some(step(-10)),
        "Home" => Some(0),
        "End" => Some(n - 1),
        "Enter" => {
            e.prevent_default();
            if let Some(t) = st.sel.get_untracked() {
                open_thread(st, t);
            }
            None
        }
        c if !e.ctrl_key() && !e.meta_key() && !e.alt_key() => {
            match c {
                "u" => toggle_read(st),
                "s" => toggle_star(st),
                "e" => archive(st),
                "r" => start_reply(st),
                _ => {}
            }
            None
        }
        _ => None,
    };
    if let Some(k) = to {
        e.prevent_default();
        select(st, k);
    }
}

fn select(st: St, k: usize) {
    let t = st.rows.with_untracked(|r| r.get(k).map(|r| r.thread));
    st.sel.set(t);
    keep_in_view(st);
}

/// Scrolls the list so the selected row shows, and no further.
fn keep_in_view(st: St) {
    let Some(k) = index_of(st, st.sel.get_untracked()) else { return };
    let (top, h) = (st.scroll.get_untracked(), st.list_h.get_untracked());
    let y = k as f64 * ROW_H;
    if y < top {
        scroll_to(st, y);
    } else if y + ROW_H > top + h {
        scroll_to(st, y + ROW_H - h);
    }
}

fn scroll_to(st: St, y: f64) {
    st.scroll.set(y);
    if let Some(el) = st.list_el.get_untracked() {
        el.set_scroll_top(y as i32);
    }
}

fn focus_list(st: St) {
    if let Some(el) = st.list_el.get_untracked() {
        let _ = el.focus();
    }
}

// ---------------------------------------------------------------- actions

fn unread_in(st: St, t: u32) -> bool {
    st.store.with_untracked(|s| s.threads[t as usize].msgs.iter().any(|&m| !s.msgs[m as usize].seen))
}

fn open_thread(st: St, t: u32) {
    if st.open.get_untracked() != Some(t) {
        st.expanded.set(Vec::new());
        st.plain.set(false);
        st.images.set(false);
        st.compose.set(None);
        st.composing.set(Phase::Closed);
    }
    st.open.set(Some(t));
    if unread_in(st, t) {
        st.store.update(|s| s.mark_read(t, true));
    }
}

fn close_thread(st: St) {
    st.open.set(None);
    st.compose.set(None);
    st.composing.set(Phase::Closed);
}

fn current(st: St) -> Option<u32> {
    st.open.get_untracked().or(st.sel.get_untracked())
}

fn toggle_read(st: St) {
    let Some(t) = current(st) else { return };
    let unread = unread_in(st, t);
    st.store.update(|s| s.mark_read(t, unread));
}

fn toggle_star(st: St) {
    let Some(t) = current(st) else { return };
    let f = st.folder.get_untracked();
    st.store.update(|s| s.toggle_star(t, f));
}

/// Archive fades the row out and closes its gap over 200 ms, then opens the next row.
fn archive(st: St) {
    let f = st.folder.get_untracked();
    let Some(t) = current(st) else { return };
    if f == mail::ARCHIVE || st.leaving.get_untracked().is_some() {
        return;
    }
    let Some(k) = index_of(st, Some(t)) else { return };
    let next = st.rows.with_untracked(|rows| {
        rows.get(k + 1).or_else(|| k.checked_sub(1).and_then(|p| rows.get(p))).map(|r| r.thread)
    });
    st.leaving.set(Some(t));
    spawn_local(async move {
        platform::sleep(200).await;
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

fn newest(st: St, t: u32) -> u32 {
    st.store.with_untracked(|s| *s.thread_msgs(t).last().unwrap_or(&0))
}

fn start_reply(st: St) {
    let Some(t) = st.open.get_untracked() else { return };
    if st.compose.with_untracked(|c| c.is_some()) {
        return;
    }
    let id = newest(st, t);
    let o = st.opened(id);
    let i18n = st.i18n;
    let r = mail::reply(&o, st.lang_untracked(), |date, name| {
        leptos_i18n::td_string!(i18n.get_locale_untracked(), compose_wrote, date = date, name = name).to_string()
    });
    st.compose.set(Some(Draft { orig: id, to: r.to, subject: r.subject, body: r.body }));
    st.composing.set(Phase::Open);
}

fn end_compose(st: St) {
    st.composing.set(Phase::Closing);
    spawn_local(async move {
        platform::sleep(180).await;
        if st.composing.get_untracked() == Phase::Closing {
            st.compose.set(None);
            st.composing.set(Phase::Closed);
        }
    });
}

// ---------------------------------------------------------------- the message pane

#[component]
fn Pane() -> impl IntoView {
    let st = st();
    let i18n = st.i18n;
    let none = move || st.open.with(|o| o.is_none());
    let composing = move || st.compose.with(|c| c.is_some());
    let starred = Memo::new(move |_| {
        let f = st.folder.get();
        st.open.get().is_some_and(|t| {
            st.store.with(|s| {
                s.threads[t as usize].msgs.iter().any(|&m| s.msgs[m as usize].folder == f && s.msgs[m as usize].flagged)
            })
        })
    });
    let has_html = Memo::new(move |_| {
        st.open.get().is_some_and(|t| {
            let id = st.store.with(|s| *s.thread_msgs(t).last().unwrap_or(&0));
            st.opened(id).html.is_some()
        })
    });
    let star_label = move || if starred.get() { tr(t_string!(i18n, action_unstar)) } else { tr(t_string!(i18n, action_star)) };
    let pressed = |on: bool| if on { "true" } else { "false" };
    view! {
        <section class="pane" aria-label=move || tr(t_string!(i18n, message))>
            <div class="toolbar" role="toolbar">
                <button
                    class="tool t-reply"
                    disabled=move || none() || composing()
                    title=move || tr(t_string!(i18n, action_reply))
                    aria-label=move || tr(t_string!(i18n, action_reply))
                    on:click=move |_| start_reply(st)
                >
                    <Icon svg=I_REPLY />
                </button>
                <button
                    class="tool t-archive"
                    disabled=move || none() || st.folder.get() == mail::ARCHIVE
                    title=move || tr(t_string!(i18n, action_archive))
                    aria-label=move || tr(t_string!(i18n, action_archive))
                    on:click=move |_| archive(st)
                >
                    <Icon svg=I_ARCHIVE />
                </button>
                <button
                    class=move || if starred.get() { "tool t-star on" } else { "tool t-star" }
                    disabled=none
                    title=star_label
                    aria-label=star_label
                    aria-pressed=move || pressed(starred.get())
                    on:click=move |_| toggle_star(st)
                >
                    {move || view! { <Icon svg=if starred.get() { I_STAR_ON } else { I_STAR } /> }}
                </button>
                <button
                    class="tool t-unread"
                    disabled=none
                    title=move || tr(t_string!(i18n, action_unread))
                    aria-label=move || tr(t_string!(i18n, action_unread))
                    on:click=move |_| {
                        if let Some(t) = st.open.get_untracked() {
                            st.store.update(|s| s.mark_read(t, false));
                        }
                    }
                >
                    <Icon svg=I_MAIL />
                </button>
                <div class="toggle" role="group">
                    <button
                        disabled=move || none() || !has_html.get()
                        aria-pressed=move || pressed(!st.plain.get())
                        on:click=move |_| st.plain.set(false)
                    >
                        {move || tr(t_string!(i18n, view_html))}
                    </button>
                    <button
                        disabled=move || none() || !has_html.get()
                        aria-pressed=move || pressed(st.plain.get())
                        on:click=move |_| st.plain.set(true)
                    >
                        {move || tr(t_string!(i18n, view_plain))}
                    </button>
                </div>
            </div>
            {move || match st.open.get() {
                Some(t) => view! { <View thread=t /> }.into_any(),
                None => view! { <div class="placeholder">{move || tr(t_string!(i18n, select))}</div> }.into_any(),
            }}
            <Show when=composing>
                <Composer />
            </Show>
        </section>
    }
}

/// One shown message's sanitised document and body text.
#[derive(Clone, PartialEq)]
struct Doc {
    id: u32,
    srcdoc: Arc<str>,
    remote: usize,
    plain: Arc<str>,
}

#[component]
fn View(thread: u32) -> impl IntoView {
    let st = st();
    let ids = Memo::new(move |_| st.store.with(|s| s.thread_msgs(thread)));
    let newest_id = Memo::new(move |_| ids.with(|i| *i.last().unwrap_or(&0)));
    // Every shown message's sanitised document, made again only when Load images is clicked.
    let docs = Memo::new(move |_| {
        let images = st.images.get();
        let mut shown: Vec<u32> = st.expanded.get();
        shown.push(newest_id.get());
        shown
            .into_iter()
            .map(|id| {
                let o = st.opened(id);
                let (srcdoc, remote) = match &o.html {
                    Some(_) => {
                        let s = mail::sanitise(&o, images, platform::REMOTE);
                        (mail::srcdoc(&s, images, platform::image_proxy().as_deref()), s.remote)
                    }
                    None => (String::new(), 0),
                };
                Doc { id, srcdoc: srcdoc.into(), remote, plain: o.text.as_str().into() }
            })
            .collect::<Vec<_>>()
    });
    move || {
        let newest = newest_id.get();
        view! { <Message ids newest docs /> }
    }
}

#[component]
fn Message(ids: Memo<Vec<u32>>, newest: u32, docs: Memo<Vec<Doc>>) -> impl IntoView {
    let st = st();
    let i18n = st.i18n;
    let o = st.opened(newest);
    // Attachment previews as object URLs, made once per message and freed with the view.
    let thumbs: Arc<Vec<Option<Arc<ObjUrl>>>> =
        Arc::new(o.attachments.iter().map(|p| p.is_image().then(|| Arc::new(ObjUrl::new(&p.mime, &p.bytes)))).collect());
    let blocked = Memo::new(move |_| !st.images.get() && !st.plain.get() && docs.with(|d| d.iter().any(|d| d.remote > 0)));
    let strip = !o.attachments.is_empty();
    let body_class = move || {
        let mut c = String::from("body");
        if blocked.get() {
            c += " barred";
        }
        if strip {
            c += " stripped";
        }
        c
    };
    let covered = move || (st.composing.get() == Phase::Open).then_some("true");
    let sender = if o.from.name.is_empty() { o.from.addr.clone() } else { format!("{} <{}>", o.from.name, o.from.addr) };
    let subject = o.subject.clone();
    let date = o.date;
    let (to, cc) = (o.to.clone(), o.cc.clone());
    let to_line = (!to.is_empty()).then(|| {
        view! {
            <div class="hl">
                <span class="k">{move || tr(t_string!(i18n, header_to))} ":"</span>
                <span class="who" dir="auto">{move || names(st, &to)}</span>
            </div>
        }
    });
    let cc_line = (!cc.is_empty()).then(|| {
        view! {
            <div class="hl">
                <span class="k">{move || tr(t_string!(i18n, header_cc))} ":"</span>
                <span class="who" dir="auto">{move || names(st, &cc)}</span>
            </div>
        }
    });
    let earlier = move || ids.get().into_iter().filter(|&id| id != newest).collect::<Vec<_>>();
    let newest_doc = Memo::new(move |_| docs.with(|d| d.iter().find(|d| d.id == newest).cloned()));
    view! {
        <article class="view" aria-label=subject.clone() inert=covered>
            <div class="header">
                <h1 dir="auto" title=subject.clone()>{subject.clone()}</h1>
                <div class="hl">
                    <span class="who" dir="auto">{sender}</span>
                    <span class="when">{move || mail::long_date(date, st.lang())}</span>
                </div>
                {to_line}
                {cc_line}
            </div>
            <Show when=move || blocked.get()>
                <div class="remote-bar" role="status">
                    {move || tr(t_string!(i18n, remote_blocked))}
                    <button on:click=move |_| st.images.set(true)>{move || tr(t_string!(i18n, remote_load))}</button>
                </div>
            </Show>
            <div class=body_class tabindex="-1">
                <For each=earlier key=|id| *id children=move |id| view! { <Earlier id docs /> } />
                <div class="newest">
                    <Body doc=newest_doc />
                </div>
            </div>
            {strip.then(|| view! { <Strip o=o.clone() thumbs=thumbs.clone() /> })}
        </article>
    }
}

/// "Names; past one line, + n more": three names fit the 540 px line, the rest are counted.
fn names(st: St, list: &[mail::Person]) -> String {
    let shown: Vec<&str> = list.iter().take(3).map(|p| p.display()).collect();
    let mut s = shown.join(", ");
    if list.len() > 3 {
        s += &format!(" {}", tr(t_string!(st.i18n, more, n = list.len() - 3)));
    }
    s
}

#[component]
fn Earlier(id: u32, docs: Memo<Vec<Doc>>) -> impl IntoView {
    let st = st();
    let m = st.store.with_untracked(|s| s.msgs[id as usize].clone());
    let doc = Memo::new(move |_| docs.with(|d| d.iter().find(|d| d.id == id).cloned()));
    let open = move || doc.with(|d| d.is_some());
    let date = m.date;
    view! {
        <button
            class="earlier"
            aria-expanded=move || if open() { "true" } else { "false" }
            on:click=move |_| {
                st.expanded.update(|v| {
                    if let Some(i) = v.iter().position(|&x| x == id) {
                        v.remove(i);
                    } else {
                        v.push(id);
                    }
                })
            }
        >
            <span class="who" dir="auto">{m.from.display().to_string()}</span>
            <span class="when">{move || mail::row_date(date, st.lang())}</span>
            <span class="snip" dir="auto">{m.snippet.clone()}</span>
        </button>
        <Show when=open>
            <div class="grown">
                <Body doc />
            </div>
        </Show>
    }
}

/// The sanitised HTML in a sandboxed frame with no scripts (SPEC §4), or the body text as
/// paragraphs. The frame stays while only its document changes (Load images).
#[component]
fn Body(doc: Memo<Option<Doc>>) -> impl IntoView {
    let st = st();
    let html = Memo::new(move |_| !st.plain.get() && doc.with(|d| d.as_ref().is_some_and(|d| !d.srcdoc.is_empty())));
    move || {
        if html.get() {
            let srcdoc = move || doc.with(|d| d.as_ref().map(|d| d.srcdoc.to_string()).unwrap_or_default());
            view! {
                <div class="sheet">
                    <iframe
                        title="HTML"
                        srcdoc=srcdoc
                        sandbox="allow-popups allow-popups-to-escape-sandbox"
                        referrerpolicy="no-referrer"
                    ></iframe>
                </div>
            }
            .into_any()
        } else {
            let text = doc.with_untracked(|d| d.as_ref().map(|d| d.plain.clone()).unwrap_or_else(|| "".into()));
            view! { <div class="plain">{plain_view(&text)}</div> }.into_any()
        }
    }
}

fn plain_view(text: &str) -> impl IntoView + use<> {
    mail::plain_paras(text)
        .into_iter()
        .map(|p| {
            let pieces = p
                .pieces
                .into_iter()
                .map(|(text, link)| {
                    if link {
                        view! { <a href=text.clone() target="_blank" rel="noopener noreferrer">{text.clone()}</a> }.into_any()
                    } else {
                        view! { <span>{text}</span> }.into_any()
                    }
                })
                .collect_view();
            let quoted = p.depth > 0;
            view! {
                <p dir="auto" class=if quoted { "q" } else { "" } style=quoted.then(|| format!("--d: {}", p.depth))>
                    {pieces}
                </p>
            }
        })
        .collect_view()
}

// ---------------------------------------------------------------- attachments

#[component]
fn Strip(o: Arc<Opened>, thumbs: Arc<Vec<Option<Arc<ObjUrl>>>>) -> impl IntoView {
    let st = st();
    let i18n = st.i18n;
    view! {
        <div class="strip" role="list" aria-label=move || tr(t_string!(i18n, attachments))>
            {(0..o.attachments.len())
                .map(|k| view! { <Card o=o.clone() k thumb=thumbs.get(k).cloned().flatten() /> })
                .collect_view()}
        </div>
    }
}

/// A file name elided in the middle, keeping its extension, only past what the card holds.
fn middle(name: &str, max: usize) -> String {
    let c: Vec<char> = name.chars().collect();
    if c.len() <= max {
        return name.to_string();
    }
    let tail = (max / 2).min(c.len());
    let head = max - tail - 1;
    format!("{}…{}", c[..head].iter().collect::<String>(), c[c.len() - tail..].iter().collect::<String>())
}

#[component]
fn Card(o: Arc<Opened>, k: usize, thumb: Option<Arc<ObjUrl>>) -> impl IntoView {
    let st = st();
    let i18n = st.i18n;
    let p = &o.attachments[k];
    let kind = p.mime.split('/').nth(1).unwrap_or("").to_uppercase();
    let meta = format!("{kind} · {}", mail::size(p.bytes.len()));
    let name = p.name.clone();
    let label = format!("{name}, {meta}");
    if let Some(url) = thumb {
        let src = url.0.clone();
        let shown = name.clone();
        return view! {
            <button
                class="card"
                role="listitem"
                aria-label=label
                on:click=move |_| {
                    st.preview.set(Some(Preview { url: url.clone(), name: shown.clone() }));
                    st.previewing.set(Phase::Open);
                }
            >
                <img class="thumb" src=src alt="" />
                <span class="meta">
                    <span class="fname">{middle(&name, 14)}</span>
                    <span class="ftype">{meta}</span>
                </span>
            </button>
        }
        .into_any();
    }
    let (o2, o3) = (o.clone(), o.clone());
    view! {
        <div class="card" role="listitem" aria-label=label>
            <span class="thumb">
                <Icon svg=file_icon(p.icon()) />
            </span>
            <span class="meta">
                <span class="fname" title=name.clone()>{middle(&name, 14)}</span>
                <span class="ftype">{meta}</span>
                <span class="acts">
                    <button on:click=move |_| {
                        let p = &o2.attachments[k];
                        platform::open(&p.mime, &p.bytes)
                    }>{move || tr(t_string!(i18n, attachment_open))}</button>
                    <button on:click=move |_| {
                        let p = &o3.attachments[k];
                        platform::save(&p.name, &p.mime, &p.bytes)
                    }>{move || tr(t_string!(i18n, attachment_save))}</button>
                </span>
            </span>
        </div>
    }
    .into_any()
}

#[component]
fn PreviewOverlay() -> impl IntoView {
    let st = st();
    let Some(p) = st.preview.get_untracked() else { return ().into_any() };
    let shot = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(el) = shot.get() {
            let _ = el.focus();
        }
    });
    view! {
        <div
            class=move || if st.previewing.get() == Phase::Closing { "scrim closing" } else { "scrim" }
            on:click=move |_| close_preview(st)
        >
            <div class="shot" role="dialog" aria-modal="true" aria-label=p.name.clone() tabindex="-1" node_ref=shot>
                <img src=p.url.0.clone() alt=p.name.clone() />
            </div>
        </div>
    }
    .into_any()
}

fn close_preview(st: St) {
    if st.previewing.get_untracked() == Phase::Closing {
        return;
    }
    st.previewing.set(Phase::Closing);
    spawn_local(async move {
        platform::sleep(150).await;
        st.preview.set(None);
        st.previewing.set(Phase::Closed);
    });
}

// ---------------------------------------------------------------- composer

#[component]
fn Composer() -> impl IntoView {
    let st = st();
    let i18n = st.i18n;
    let Some(d) = st.compose.get_untracked() else { return ().into_any() };
    let to = RwSignal::new(d.to.clone());
    let cc = RwSignal::new(String::new());
    let subject = RwSignal::new(d.subject.clone());
    let body = RwSignal::new(d.body.clone());
    // Each rule is checked as the field changes (SPEC §5); the messages follow the locale.
    let to_err = Memo::new(move |_| {
        to.with(|v| mail::check_to(v)).map(|e| match e {
            ToError::Required => tr(t_string!(i18n, err_to_required)),
            ToError::Invalid(entry) => tr(t_string!(i18n, err_to_invalid, entry = entry)),
        })
    });
    let cc_err = Memo::new(move |_| {
        cc.with(|v| match v.trim().is_empty() {
            true => None,
            false => match mail::check_to(v) {
                Some(ToError::Invalid(entry)) => Some(tr(t_string!(i18n, err_to_invalid, entry = entry))),
                _ => None,
            },
        })
    });
    let subject_err = Memo::new(move |_| subject.with(|v| mail::subject_too_long(v)).then(|| tr(t_string!(i18n, err_subject_long))));
    let body_err = Memo::new(move |_| body.with(|v| mail::body_too_long(v)).then(|| tr(t_string!(i18n, err_body_long))));
    let bad = move || to_err.with(Option::is_some) || cc_err.with(Option::is_some) || subject_err.with(Option::is_some) || body_err.with(Option::is_some);
    let invalid = |e: Memo<Option<String>>| move || if e.with(Option::is_some) { "true" } else { "false" };
    let text = |e: Memo<Option<String>>| move || e.get().unwrap_or_default();
    let orig = d.orig;
    let save = move |_| {
        let n = st.drafts.get_untracked() + 1;
        let m = st.store.with_untracked(|s| s.msgs[orig as usize].clone());
        let bytes = to.with_untracked(|to| {
            cc.with_untracked(|cc| subject.with_untracked(|sj| body.with_untracked(|b| mail::draft(&m, n, to, cc, sj, b))))
        });
        // The web keeps a saved draft in memory, in the Drafts folder (SPEC §1).
        st.store.update(|s| {
            s.add(mail::DRAFTS, format!("Drafts/draft-{n}.eml"), bytes, &["seen".to_string()]);
        });
        st.drafts.set(n);
        end_compose(st);
    };
    view! {
        <form
            class=move || if st.composing.get() == Phase::Closing { "composer closing" } else { "composer" }
            aria-label=move || tr(t_string!(i18n, action_reply))
            on:submit=move |e| e.prevent_default()
        >
            <div class=move || if to_err.with(Option::is_some) { "field f-to bad" } else { "field f-to" }>
                <label for="c-to">{move || tr(t_string!(i18n, compose_to))}</label>
                <input
                    id="c-to"
                    prop:value=move || to.get()
                    aria-invalid=invalid(to_err)
                    aria-describedby="c-to-err"
                    on:input=move |e| to.set(event_target_value(&e))
                />
            </div>
            <div id="c-to-err" class="err e-to" role="alert">{text(to_err)}</div>
            <div class=move || if subject_err.with(Option::is_some) { "field f-subject bad" } else { "field f-subject" }>
                <label for="c-subject">{move || tr(t_string!(i18n, compose_subject))}</label>
                <input
                    id="c-subject"
                    dir="auto"
                    prop:value=move || subject.get()
                    aria-invalid=invalid(subject_err)
                    aria-describedby="c-subject-err"
                    on:input=move |e| subject.set(event_target_value(&e))
                />
            </div>
            <div id="c-subject-err" class="err e-subject" role="alert">{text(subject_err)}</div>
            <textarea
                class=move || if body_err.with(Option::is_some) { "f-body bad" } else { "f-body" }
                dir="auto"
                aria-label=move || tr(t_string!(i18n, compose_body))
                aria-invalid=invalid(body_err)
                aria-describedby="c-body-err"
                prop:value=move || body.get()
                on:input=move |e| body.set(event_target_value(&e))
            ></textarea>
            <div id="c-body-err" class="err e-body" role="alert">{text(body_err)}</div>
            <div class=move || if cc_err.with(Option::is_some) { "field f-cc bad" } else { "field f-cc" }>
                <label for="c-cc">{move || tr(t_string!(i18n, compose_cc))}</label>
                <input
                    id="c-cc"
                    prop:value=move || cc.get()
                    aria-invalid=invalid(cc_err)
                    title=text(cc_err)
                    on:input=move |e| cc.set(event_target_value(&e))
                />
            </div>
            <button class="btn b-discard" type="button" on:click=move |_| end_compose(st)>
                {move || tr(t_string!(i18n, discard))}
            </button>
            <button class="btn b-save" type="button" disabled=bad on:click=save>
                {move || tr(t_string!(i18n, save))}
            </button>
        </form>
    }
    .into_any()
}

// ---------------------------------------------------------------- settings

#[component]
fn Settings() -> impl IntoView {
    let st = st();
    let i18n = st.i18n;
    let is_ja = move || i18n.get_locale() == Locale::ja;
    let theme = move || st.theme.get();
    // Focus moves into the dialog, onto the checked language.
    let (en_el, ja_el) = (NodeRef::<html::Input>::new(), NodeRef::<html::Input>::new());
    Effect::new(move |_| {
        let el = if i18n.get_locale_untracked() == Locale::ja { ja_el.get() } else { en_el.get() };
        if let Some(el) = el {
            let _ = el.focus();
        }
    });
    let set_theme = move |t: Theme| move |_| st.theme.set(t);
    view! {
        <div class=move || if st.settings.get() == Phase::Closing { "scrim closing" } else { "scrim" }>
            <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="settings-title" on:click=|e| e.stop_propagation()>
                <h2 id="settings-title">{move || tr(t_string!(i18n, settings))}</h2>
                <div class="lbl l-lang" id="lbl-lang">{move || tr(t_string!(i18n, language))}</div>
                <div role="radiogroup" aria-labelledby="lbl-lang">
                    <label class="radio r-en">
                        <input type="radio" name="lang" node_ref=en_el prop:checked=move || !is_ja() on:change=move |_| i18n.set_locale(Locale::en) />
                        "English"
                    </label>
                    <label class="radio r-ja" lang="ja">
                        <input type="radio" name="lang" node_ref=ja_el prop:checked=is_ja on:change=move |_| i18n.set_locale(Locale::ja) />
                        "日本語"
                    </label>
                </div>
                <div class="lbl l-theme" id="lbl-theme">{move || tr(t_string!(i18n, theme))}</div>
                <div role="radiogroup" aria-labelledby="lbl-theme">
                    <label class="radio r-light">
                        <input type="radio" name="theme" prop:checked=move || theme() == Theme::Light on:change=set_theme(Theme::Light) />
                        {move || tr(t_string!(i18n, light))}
                    </label>
                    <label class="radio r-dark">
                        <input type="radio" name="theme" prop:checked=move || theme() == Theme::Dark on:change=set_theme(Theme::Dark) />
                        {move || tr(t_string!(i18n, dark))}
                    </label>
                    <label class="radio r-system">
                        <input type="radio" name="theme" prop:checked=move || theme() == Theme::System on:change=set_theme(Theme::System) />
                        {move || tr(t_string!(i18n, system))}
                    </label>
                </div>
                <label class="check">
                    <input type="checkbox" prop:checked=move || st.reduce.get() on:change=move |e| st.reduce.set(event_target_checked(&e)) />
                    {move || tr(t_string!(i18n, reduce))}
                </label>
                <button class="b-close" on:click=move |_| close_settings(st)>
                    {move || tr(t_string!(i18n, close))}
                </button>
            </div>
        </div>
    }
}

fn close_settings(st: St) {
    if st.settings.get_untracked() != Phase::Open {
        return;
    }
    st.settings.set(Phase::Closing);
    spawn_local(async move {
        platform::sleep(150).await;
        st.settings.set(Phase::Closed);
        if let Some(el) = st.settings_el.get_untracked() {
            let _ = el.focus();
        }
    });
}
