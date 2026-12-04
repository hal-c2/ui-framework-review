//! The mail reader (SPEC.md) in Dioxus: one codebase for the web, desktop (WebView) and native
//! (Blitz) renderers. The mail itself (MIME, threads, search, sanitising, formats) is the
//! framework-free `mail-core` crate in `mail/`.

mod platform;

use dioxus::html::geometry::PixelsVector2D;
use dioxus::prelude::*;
use dioxus_i18n::{prelude::*, t as fluent};
use mail_core::{self as mail, Lang, Opened, Row, Store, ToError};
use platform::ObjUrl;
use std::collections::HashMap;
use std::rc::Rc;
use unic_langid::langid;

/// Fluent wraps every interpolated value in Unicode bidi isolates (U+2068/2069) and
/// dioxus-i18n gives no way to switch that off, so the text is cleaned to read as SPEC writes it.
macro_rules! t {
    ($($a:tt)*) => {
        fluent!($($a)*).replace(['\u{2068}', '\u{2069}'], "")
    };
}

/// `Signal::set` takes `&mut self`; the state bundle is `Copy`, so a copy is set.
macro_rules! set {
    ($sig:expr, $v:expr) => {{
        let mut s = $sig;
        s.set($v)
    }};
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

/// The shared stylesheet, compiled in for every renderer: dx resolves `asset!` URLs from the site
/// root, which breaks a build served from a sub-path, and desktop and native have no asset server.
const STYLE: &str = include_str!("../assets/mail.css");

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
    url: Rc<ObjUrl>,
    name: String,
}

/// The app's state: one bundle of signals, shared through context.
#[derive(Clone, Copy)]
struct St {
    store: Signal<Store>,
    loaded: Signal<Option<Result<(), String>>>,
    folder: Signal<u8>,
    typed: Signal<String>,
    query: Signal<String>,
    typing: CopyValue<u64>,
    rows: Memo<Vec<Row>>,
    sel: Signal<Option<u32>>,
    open: Signal<Option<u32>>,
    expanded: Signal<Vec<u32>>,
    plain: Signal<bool>,
    images: Signal<bool>,
    scroll: Signal<f64>,
    list_h: Signal<f64>,
    leaving: Signal<Option<u32>>,
    lang: Signal<Lang>,
    theme: Signal<Theme>,
    reduce: Signal<bool>,
    settings: Signal<Phase>,
    compose: Signal<Option<Draft>>,
    composing: Signal<Phase>,
    preview: Signal<Option<Preview>>,
    previewing: Signal<Phase>,
    drafts: Signal<usize>,
    cache: CopyValue<HashMap<u32, Rc<Opened>>>,
    list_el: Signal<Option<Rc<MountedData>>>,
    settings_el: Signal<Option<Rc<MountedData>>>,
}

impl St {
    /// A message parsed for showing, once: the list needs only what the store indexed.
    fn opened(self, id: u32) -> Rc<Opened> {
        if let Some(o) = self.cache.peek().get(&id) {
            return o.clone();
        }
        let raw = self.store.peek().msgs[id as usize].raw.clone();
        let o = Rc::new(mail::open(&raw).unwrap_or_else(|| empty_opened()));
        let mut cache = self.cache;
        cache.write().insert(id, o.clone());
        o
    }

    fn dark(self) -> bool {
        match *self.theme.peek() {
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

fn main() {
    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
        // DECISION: undecorated, as in round 2: GTK draws its own title bar on Wayland, which
        // would put the page 30 px lower than every other entry's.
        let window = WindowBuilder::new()
            .with_title("Mail")
            .with_inner_size(LogicalSize::new(1280.0, 800.0))
            .with_min_inner_size(LogicalSize::new(924.0, 480.0))
            .with_decorations(false);
        dioxus::LaunchBuilder::desktop()
            .with_cfg(Config::new().with_window(window).with_menu(None).with_disable_context_menu(true))
            .launch(App);
    }
    #[cfg(feature = "native")]
    {
        use dioxus::native::{Config, LogicalSize, WindowAttributes};
        let window = WindowAttributes::default()
            .with_title("Mail")
            .with_inner_size(LogicalSize::new(1280.0, 800.0))
            .with_min_inner_size(LogicalSize::new(924.0, 480.0));
        // `new` picks the native renderer; 0.7.10's deprecation note on it forgets `native`.
        #[allow(deprecated)]
        dioxus::LaunchBuilder::new().with_cfg(Config::new().with_window_attributes(window)).launch(App);
    }
    #[cfg(not(any(feature = "desktop", feature = "native")))]
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut i18n = use_init_i18n(|| {
        I18nConfig::new(langid!("en-US"))
            .with_locale((langid!("en-US"), include_str!("../locales/en-US.ftl")))
            .with_locale((langid!("ja-JP"), include_str!("../locales/ja-JP.ftl")))
    });
    let store = use_signal(Store::default);
    let folder = use_signal(|| mail::INBOX);
    let query = use_signal(String::new);
    let rows = use_memo(move || {
        let q = query.read();
        let s = store.read();
        if q.trim().is_empty() { s.rows(folder()) } else { s.search(folder(), &q) }
    });
    let st = use_context_provider(|| St {
        store,
        loaded: Signal::new(None),
        folder,
        typed: Signal::new(String::new()),
        query,
        typing: CopyValue::new(0),
        rows,
        sel: Signal::new(None),
        open: Signal::new(None),
        expanded: Signal::new(Vec::new()),
        plain: Signal::new(false),
        images: Signal::new(false),
        scroll: Signal::new(0.0),
        list_h: Signal::new(712.0),
        leaving: Signal::new(None),
        lang: Signal::new(Lang::En),
        theme: Signal::new(Theme::Light),
        reduce: Signal::new(platform::system_reduce()),
        settings: Signal::new(Phase::Closed),
        compose: Signal::new(None),
        composing: Signal::new(Phase::Closed),
        preview: Signal::new(None),
        previewing: Signal::new(Phase::Closed),
        drafts: Signal::new(0),
        cache: CopyValue::new(HashMap::new()),
        list_el: Signal::new(None),
        settings_el: Signal::new(None),
    });
    use_future(move || async move {
        let r = platform::load().await.map(|s| set!(st.store, s));
        let ok = r.is_ok();
        set!(st.loaded, Some(r));
        // The search index is built after the list shows, a few dozen messages between frames
        // (a few milliseconds each in wasm); `peek` because the index changes nothing on screen.
        while ok && st.store.peek().index_some(40) {
            platform::sleep(0).await;
        }
    });
    use_effect(move || {
        i18n.set_language(match (st.lang)() {
            Lang::En => langid!("en-US"),
            Lang::Ja => langid!("ja-JP"),
        })
    });
    let theme = match (st.theme)() {
        Theme::Light => "light",
        Theme::Dark => "dark",
        Theme::System => "system",
    };
    let motion = if (st.reduce)() { "reduce" } else { "full" };
    let lang = if (st.lang)() == Lang::Ja { "ja" } else { "en" };
    // An overlay that is closing no longer holds the window: its fade out is only a picture, and the
    // next click (Reply, 80 ms after Escape in the session) belongs to what is under it.
    let modal = (st.settings)() == Phase::Open || ((st.preview).read().is_some() && (st.previewing)() != Phase::Closing);
    rsx! {
        style { {STYLE} }
        document::Title { {t!("app-title")} }
        div {
            class: "app",
            "data-theme": theme,
            "data-motion": motion,
            lang,
            onkeydown: move |e| app_key(st, e),
            div { class: "main", "inert": modal.then_some("true"), "aria-hidden": modal.then_some("true"),
                TopBar {}
                Sidebar {}
                ListHead {}
                List {}
                Pane {}
                button {
                    class: "settings-btn",
                    onmounted: move |e| set!(st.settings_el, Some(e.data())),
                    onclick: move |_| set!(st.settings, Phase::Open),
                    Icon { svg: I_SETTINGS }
                    {t!("settings")}
                }
            }
            if (st.settings)() != Phase::Closed { Settings {} }
            if (st.preview).read().is_some() { PreviewOverlay {} }
        }
    }
}

/// Escape closes the topmost overlay, else returns focus from the message to the list.
fn app_key(st: St, e: KeyboardEvent) {
    if e.key() != Key::Escape {
        return;
    }
    if st.preview.peek().is_some() {
        close_preview(st);
    } else if *st.settings.peek() == Phase::Open {
        close_settings(st);
    } else if let Some(el) = st.list_el.peek().clone() {
        spawn(async move {
            let _ = el.set_focus(true).await;
        });
    }
}

#[component]
fn Icon(svg: &'static str) -> Element {
    rsx! { span { class: "icon", "aria-hidden": "true", dangerous_inner_html: svg } }
}

// ---------------------------------------------------------------- top bar and search

#[component]
fn TopBar() -> Element {
    let st = use_context::<St>();
    let dark = (st.theme)() == Theme::Dark || ((st.theme)() == Theme::System && platform::system_dark());
    let mut clears = use_signal(|| 0u32);
    rsx! {
        div { class: "top",
            label { class: "search",
                Icon { svg: I_SEARCH }
                // Uncontrolled: in the desktop renderer a `value` patched back from state lands after
                // keys typed meanwhile and eats them. Escape clears by remounting the field (a new key).
                for round in std::iter::once(clears()) {
                    input {
                        key: "{round}",
                        r#type: "search",
                        placeholder: t!("search-placeholder"),
                        "aria-label": t!("search-placeholder"),
                        initial_value: st.typed.peek().clone(),
                        onmounted: move |e: MountedEvent| async move {
                            if round > 0 {
                                let _ = e.set_focus(true).await;
                            }
                        },
                        oninput: move |e| {
                            set!(st.typed, e.value());
                            debounce(st);
                        },
                        onkeydown: move |e| {
                            if e.key() == Key::Escape {
                                clears += 1;
                            }
                            search_key(st, e)
                        },
                    }
                }
            }
            button {
                class: "theme-btn",
                "aria-label": if dark { t!("to-light") } else { t!("to-dark") },
                title: if dark { t!("to-light") } else { t!("to-dark") },
                onclick: move |_| set!(st.theme, if st.dark() { Theme::Light } else { Theme::Dark }),
                Icon { svg: if dark { I_SUN } else { I_MOON } }
            }
        }
    }
}

/// Results follow the field after 150 ms without a key (DECISION, inside SPEC §3's allowance).
fn debounce(st: St) {
    let mut typing = st.typing;
    let n = *typing.peek() + 1;
    typing.set(n);
    spawn(async move {
        platform::sleep(DEBOUNCE_MS).await;
        if *st.typing.peek() == n {
            let q = st.typed.peek().clone();
            if *st.query.peek() != q {
                set!(st.query, q);
                scroll_to(st, 0.0);
            }
        }
    });
}

fn search_key(st: St, e: KeyboardEvent) {
    match e.key() {
        Key::Escape => {
            e.prevent_default();
            e.stop_propagation();
            let mut typing = st.typing;
            let n = *typing.peek() + 1;
            typing.set(n);
            set!(st.typed, String::new());
            set!(st.query, String::new());
            keep_in_view(st);
        }
        Key::ArrowDown => {
            e.prevent_default();
            // A pending search applies first, so Down lands on its first result.
            let q = st.typed.peek().clone();
            if *st.query.peek() != q {
                set!(st.query, q);
            }
            if !st.rows.read().is_empty() {
                select(st, 0);
            }
            focus_list(st);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- folders

#[component]
fn Sidebar() -> Element {
    let st = use_context::<St>();
    let store = st.store.read();
    let names = [t!("folder-inbox"), t!("folder-sent"), t!("folder-archive"), t!("folder-drafts")];
    let icons = [I_INBOX, I_SENT, I_ARCHIVE, I_DRAFTS];
    rsx! {
        nav { class: "side", "aria-label": t!("folders"),
            div { class: "brand", {t!("app-title")} }
            ul { class: "folders",
                for (f, name) in names.into_iter().enumerate() {
                    li { key: "{f}",
                        button {
                            class: if (st.folder)() == f as u8 { "folder active" } else { "folder" },
                            "aria-current": ((st.folder)() == f as u8).then_some("true"),
                            onclick: move |_| open_folder(st, f as u8),
                            Icon { svg: icons[f] }
                            span { class: "name", {name} }
                            span { class: "n",
                                {
                                    let n = if f as u8 == mail::DRAFTS { store.total(f as u8) } else { store.unread(f as u8) };
                                    if n > 0 { mail::number(n) } else { String::new() }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn open_folder(st: St, f: u8) {
    if *st.folder.peek() == f {
        return;
    }
    set!(st.folder, f);
    set!(st.sel, None);
    close_thread(st);
    scroll_to(st, 0.0);
}

// ---------------------------------------------------------------- the list

#[component]
fn ListHead() -> Element {
    let st = use_context::<St>();
    let n = st.rows.read().len();
    let searching = !st.query.read().trim().is_empty();
    rsx! {
        div { class: "list-head",
            span { {t!("count", n: n, num: mail::number(n))} }
            span { if searching { {t!("order-relevance")} } else { {t!("order-newest")} } }
        }
    }
}

/// The virtualised list: a sizer of the full height, and only the rows in view (plus 4 above and
/// below) placed in it with `translateY`, keyed by conversation.
#[component]
fn List() -> Element {
    let st = use_context::<St>();
    let rows = st.rows.read();
    let n = rows.len();
    let top = (st.scroll)();
    let h = (st.list_h)();
    let first = ((top / ROW_H) as usize).saturating_sub(OVERSCAN).min(n);
    let last = (((top + h) / ROW_H).ceil() as usize + OVERSCAN).min(n);
    let leaving = (st.leaving)().and_then(|t| rows.iter().position(|r| r.thread == t));
    let slide = !(st.reduce)();
    let sel = (st.sel)();
    let active = sel.filter(|t| rows.iter().any(|r| r.thread == *t)).map(|t| format!("row-{t}"));
    let ready = matches!(*st.loaded.read(), Some(Ok(())));
    rsx! {
        div {
            class: if leaving.is_some() { "list archiving" } else { "list" },
            role: "listbox",
            tabindex: "0",
            "aria-label": t!("list"),
            "aria-activedescendant": active,
            onmounted: move |e| set!(st.list_el, Some(e.data())),
            onscroll: move |e| {
                let d = e.data();
                set!(st.scroll, d.scroll_top());
                let ch = d.client_height() as f64;
                if ch > 0.0 && ch != *st.list_h.peek() {
                    set!(st.list_h, ch);
                }
            },
            // The window's height is the list's: a taller window shows more rows before any scroll.
            // Web and desktop report it through a ResizeObserver; Blitz sends no resize event.
            onresize: move |e| {
                if let Ok(s) = e.data().get_content_box_size() {
                    if s.height > 0.0 && s.height != *st.list_h.peek() {
                        set!(st.list_h, s.height);
                    }
                }
            },
            onkeydown: move |e| list_key(st, e),
            if let Some(Err(e)) = &*st.loaded.read() {
                div { class: "empty-list", "{e}" }
            } else if ready && n == 0 {
                div { class: "empty-list", {t!("empty")} }
            }
            div { class: "sizer", style: "height: {n as f64 * ROW_H}px",
                for k in first..last {
                    RowView {
                        key: "{rows[k].thread}",
                        row: rows[k],
                        pos: k,
                        y: if slide && leaving.is_some_and(|l| k > l) { (k - 1) as f64 * ROW_H } else { k as f64 * ROW_H },
                        size: n,
                        selected: sel == Some(rows[k].thread),
                        leaving: leaving == Some(k),
                    }
                }
            }
        }
    }
}

#[component]
fn RowView(row: Row, pos: usize, y: f64, size: usize, selected: bool, leaving: bool) -> Element {
    let st = use_context::<St>();
    let store = st.store.read();
    let m = &store.msgs[row.newest as usize];
    let q = mail::words(&st.query.read());
    let from = m.from.display().to_string();
    let subject = mail::clean_subject(&m.subject).to_string();
    let from_runs = mail::runs(&from, &mail::marks(&from, &q));
    let subject_runs = mail::runs(&subject, &mail::marks(&subject, &q));
    let date = mail::row_date(m.date, (st.lang)());
    let mut name = format!("{from}, {subject}");
    if row.unread {
        name += &format!(", {}", t!("unread"));
    }
    if row.starred {
        name += &format!(", {}", t!("starred"));
    }
    let mut class = String::from("row");
    if row.unread {
        class += " unread";
    }
    if selected {
        class += " selected";
    }
    if leaving {
        class += " leaving";
    }
    let thread = row.thread;
    rsx! {
        div {
            id: "row-{thread}",
            class,
            role: "option",
            "aria-selected": if selected { "true" } else { "false" },
            "aria-posinset": pos + 1,
            "aria-setsize": size,
            "aria-label": name,
            style: "transform: translateY({y}px)",
            onclick: move |_| {
                set!(st.sel, Some(thread));
                open_thread(st, thread);
            },
            div { class: "avatar", style: "background: {mail::avatar_color(&m.from)}", "aria-hidden": "true", {mail::initials(&m.from)} }
            div { class: "lines",
                div { class: "line",
                    span { class: "grow from", dir: "auto", Marked { runs: from_runs } }
                    if row.count > 1 { span { class: "fix count", "({row.count})" } }
                    span { class: "fill" }
                    span { class: "fix date", {date} }
                }
                div { class: "line",
                    span { class: "grow subject", dir: "auto", Marked { runs: subject_runs } }
                    span { class: "fill" }
                    if row.attachment { span { class: "fix", Icon { svg: I_CLIP } } }
                    if row.starred { span { class: "fix star", Icon { svg: I_STAR_ON } } }
                }
                span { class: "snippet", dir: "auto", "{m.snippet}" }
            }
        }
    }
}

#[component]
fn Marked(runs: Vec<(String, bool)>) -> Element {
    rsx! {
        for (i, (text, hit)) in runs.into_iter().enumerate() {
            if hit { mark { key: "{i}", "{text}" } } else { span { key: "{i}", "{text}" } }
        }
    }
}

fn index_of(st: St, thread: Option<u32>) -> Option<usize> {
    let t = thread?;
    st.rows.read().iter().position(|r| r.thread == t)
}

fn list_key(st: St, e: KeyboardEvent) {
    let n = st.rows.read().len();
    if n == 0 {
        return;
    }
    let cur = index_of(st, *st.sel.peek());
    let step = |d: isize| match cur {
        Some(c) => (c as isize + d).clamp(0, n as isize - 1) as usize,
        None => 0,
    };
    let to = match e.key() {
        Key::ArrowDown => Some(step(1)),
        Key::ArrowUp => Some(step(-1)),
        Key::PageDown => Some(step(10)),
        Key::PageUp => Some(step(-10)),
        Key::Home => Some(0),
        Key::End => Some(n - 1),
        Key::Enter => {
            e.prevent_default();
            if let Some(t) = *st.sel.peek() {
                open_thread(st, t);
            }
            None
        }
        Key::Character(c) if !e.modifiers().ctrl() && !e.modifiers().meta() && !e.modifiers().alt() => {
            match c.as_str() {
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
    let t = st.rows.read().get(k).map(|r| r.thread);
    set!(st.sel, t);
    keep_in_view(st);
}

/// Scrolls the list so the selected row shows, and no further.
fn keep_in_view(st: St) {
    let Some(k) = index_of(st, *st.sel.peek()) else { return };
    let (top, h) = (*st.scroll.peek(), *st.list_h.peek());
    let y = k as f64 * ROW_H;
    if y < top {
        scroll_to(st, y);
    } else if y + ROW_H > top + h {
        scroll_to(st, y + ROW_H - h);
    }
}

fn scroll_to(st: St, y: f64) {
    set!(st.scroll, y);
    if let Some(el) = st.list_el.peek().clone() {
        let _ = el.scroll(PixelsVector2D::new(0.0, y), ScrollBehavior::Instant);
    }
}

fn focus_list(st: St) {
    if let Some(el) = st.list_el.peek().clone() {
        spawn(async move {
            let _ = el.set_focus(true).await;
        });
    }
}

// ---------------------------------------------------------------- actions

fn open_thread(st: St, t: u32) {
    if *st.open.peek() != Some(t) {
        set!(st.expanded, Vec::new());
        set!(st.plain, false);
        set!(st.images, false);
        set!(st.compose, None);
        set!(st.composing, Phase::Closed);
    }
    set!(st.open, Some(t));
    let unread = {
        let s = st.store.peek();
        s.threads[t as usize].msgs.iter().any(|&m| !s.msgs[m as usize].seen)
    };
    if unread {
        let mut store = st.store;
        store.write().mark_read(t, true);
    }
}

fn close_thread(st: St) {
    set!(st.open, None);
    set!(st.compose, None);
    set!(st.composing, Phase::Closed);
}

fn current(st: St) -> Option<u32> {
    (*st.open.peek()).or(*st.sel.peek())
}

fn toggle_read(st: St) {
    let Some(t) = current(st) else { return };
    let mut store = st.store;
    let unread = {
        let s = store.peek();
        s.threads[t as usize].msgs.iter().any(|&m| !s.msgs[m as usize].seen)
    };
    store.write().mark_read(t, unread);
}

fn toggle_star(st: St) {
    let Some(t) = current(st) else { return };
    let f = *st.folder.peek();
    let mut store = st.store;
    store.write().toggle_star(t, f);
}

/// Archive fades the row out and closes its gap over 200 ms, then opens the next row.
fn archive(st: St) {
    let f = *st.folder.peek();
    let Some(t) = current(st) else { return };
    if f == mail::ARCHIVE || st.leaving.peek().is_some() {
        return;
    }
    let Some(k) = index_of(st, Some(t)) else { return };
    let next = {
        let rows = st.rows.read();
        rows.get(k + 1).or_else(|| k.checked_sub(1).and_then(|p| rows.get(p))).map(|r| r.thread)
    };
    set!(st.leaving, Some(t));
    spawn(async move {
        platform::sleep(200).await;
        let mut store = st.store;
        store.write().archive(t, f);
        set!(st.leaving, None);
        match next {
            Some(n) => {
                set!(st.sel, Some(n));
                open_thread(st, n);
                keep_in_view(st);
            }
            None => {
                set!(st.sel, None);
                close_thread(st);
            }
        }
    });
}

fn newest(st: St, t: u32) -> u32 {
    *st.store.peek().thread_msgs(t).last().unwrap_or(&0)
}

fn start_reply(st: St) {
    let Some(t) = *st.open.peek() else { return };
    if st.compose.peek().is_some() {
        return;
    }
    let id = newest(st, t);
    let o = st.opened(id);
    let r = mail::reply(&o, *st.lang.peek(), |date, name| t!("compose-wrote", date: date, name: name));
    set!(st.compose, Some(Draft { orig: id, to: r.to, subject: r.subject, body: r.body }));
    set!(st.composing, Phase::Open);
}

fn end_compose(st: St) {
    set!(st.composing, Phase::Closing);
    spawn(async move {
        platform::sleep(180).await;
        if *st.composing.peek() == Phase::Closing {
            set!(st.compose, None);
            set!(st.composing, Phase::Closed);
        }
    });
}

// ---------------------------------------------------------------- the message pane

#[component]
fn Pane() -> Element {
    let st = use_context::<St>();
    let open = (st.open)();
    let composing = st.compose.read().is_some();
    let starred = open.is_some_and(|t| {
        let s = st.store.read();
        let f = (st.folder)();
        s.threads[t as usize].msgs.iter().any(|&m| s.msgs[m as usize].folder == f && s.msgs[m as usize].flagged)
    });
    let has_html = open.is_some_and(|t| st.opened(newest(st, t)).html.is_some());
    let none = open.is_none();
    let plain = (st.plain)();
    rsx! {
        section { class: "pane", "aria-label": t!("message"),
            div { class: "toolbar", role: "toolbar",
                button { class: "tool t-reply", disabled: none || composing, title: t!("action-reply"), "aria-label": t!("action-reply"),
                    onclick: move |_| start_reply(st), Icon { svg: I_REPLY } }
                button { class: "tool t-archive", disabled: none || (st.folder)() == mail::ARCHIVE, title: t!("action-archive"), "aria-label": t!("action-archive"),
                    onclick: move |_| archive(st), Icon { svg: I_ARCHIVE } }
                button { class: if starred { "tool t-star on" } else { "tool t-star" }, disabled: none,
                    title: if starred { t!("action-unstar") } else { t!("action-star") },
                    "aria-label": if starred { t!("action-unstar") } else { t!("action-star") },
                    "aria-pressed": if starred { "true" } else { "false" },
                    onclick: move |_| toggle_star(st), Icon { svg: if starred { I_STAR_ON } else { I_STAR } } }
                button { class: "tool t-unread", disabled: none, title: t!("action-unread"), "aria-label": t!("action-unread"),
                    onclick: move |_| {
                        if let Some(t) = *st.open.peek() {
                            let mut store = st.store;
                            store.write().mark_read(t, false);
                        }
                    },
                    Icon { svg: I_MAIL } }
                div { class: "toggle", role: "group",
                    button { disabled: none || !has_html, "aria-pressed": if !plain { "true" } else { "false" },
                        onclick: move |_| set!(st.plain, false), {t!("view-html")} }
                    button { disabled: none || !has_html, "aria-pressed": if plain { "true" } else { "false" },
                        onclick: move |_| set!(st.plain, true), {t!("view-plain")} }
                }
            }
            if let Some(t) = open {
                View { key: "{t}", thread: t }
            } else {
                div { class: "placeholder", {t!("select")} }
            }
            if composing {
                Composer {}
            }
        }
    }
}

#[derive(Clone, PartialEq)]
struct Doc {
    id: u32,
    srcdoc: Rc<str>,
    remote: usize,
    plain: Rc<str>,
}

#[component]
fn View(thread: u32) -> Element {
    let st = use_context::<St>();
    let ids = use_memo(move || st.store.read().thread_msgs(thread));
    let newest_id = use_memo(move || *ids.read().last().unwrap_or(&0));
    // Every shown message's sanitised document, made again only when Load images is clicked.
    let docs = use_memo(move || {
        let images = (st.images)();
        let mut shown: Vec<u32> = st.expanded.read().clone();
        shown.push(newest_id());
        shown
            .into_iter()
            .map(|id| {
                let o = st.opened(id);
                let (srcdoc, remote) = match &o.html {
                    Some(_) => {
                        let s = mail::sanitise(&o, images, platform::REMOTE);
                        (shown_html(&s, images), s.remote)
                    }
                    None => (String::new(), 0),
                };
                Doc { id, srcdoc: srcdoc.into(), remote, plain: o.text.as_str().into() }
            })
            .collect::<Vec<_>>()
    });
    // Attachment previews as object URLs, made once per message and freed with the view.
    let thumbs = use_memo(move || {
        let o = st.opened(newest_id());
        Rc::new(o.attachments.iter().map(|p| p.is_image().then(|| Rc::new(ObjUrl::new(&p.mime, &p.bytes)))).collect::<Vec<_>>())
    });
    let o = st.opened(newest_id());
    let lang = (st.lang)();
    let plain = (st.plain)();
    let blocked = !(st.images)() && !plain && docs.read().iter().any(|d| d.remote > 0);
    let strip = !o.attachments.is_empty();
    let mut body_class = String::from("body");
    if blocked {
        body_class += " barred";
    }
    if strip {
        body_class += " stripped";
    }
    let covered = (st.composing)() == Phase::Open;
    let ids_now = ids.read().clone();
    let newest = newest_id();
    let docs_now = docs.read().clone();
    let sender = if o.from.name.is_empty() { o.from.addr.clone() } else { format!("{} <{}>", o.from.name, o.from.addr) };
    let subject = o.subject.clone();
    let doc_of = move |id: u32| docs_now.iter().find(|d| d.id == id).cloned();
    rsx! {
        article {
            class: "view",
            "aria-label": subject.clone(),
            "inert": covered.then_some("true"),
            div { class: "header",
                h1 { dir: "auto", title: subject.clone(), {subject.clone()} }
                div { class: "hl",
                    span { class: "who", dir: "auto", {sender} }
                    span { class: "when", {mail::long_date(o.date, lang)} }
                }
                if !o.to.is_empty() {
                    div { class: "hl", span { class: "k", {t!("header-to")} ":" } span { class: "who", dir: "auto", {names(&o.to)} } }
                }
                if !o.cc.is_empty() {
                    div { class: "hl", span { class: "k", {t!("header-cc")} ":" } span { class: "who", dir: "auto", {names(&o.cc)} } }
                }
            }
            if blocked {
                div { class: "remote-bar", role: "status",
                    {t!("remote-blocked")}
                    button { onclick: move |_| set!(st.images, true), {t!("remote-load")} }
                }
            }
            div { class: body_class, tabindex: "-1",
                for id in ids_now.iter().copied().filter(|&id| id != newest) {
                    Earlier { key: "{id}", id, doc: doc_of(id) }
                }
                div { class: "newest",
                    if let Some(d) = doc_of(newest) { Body { doc: d, plain } }
                }
            }
            if strip {
                Strip { id: newest, thumbs: thumbs() }
            }
        }
    }
}

/// The web and desktop renderers show HTML in a sandboxed frame; Blitz has none, so native shows
/// the sanitised markup in its own DOM (see NOTES.md).
#[cfg(not(feature = "native"))]
fn shown_html(s: &mail::Sanitised, images: bool) -> String {
    mail::srcdoc(s, images, platform::image_proxy().as_deref())
}

#[cfg(feature = "native")]
fn shown_html(s: &mail::Sanitised, _images: bool) -> String {
    s.html.clone()
}

/// "Names; past one line, + n more": three names fit the 540 px line, the rest are counted.
fn names(list: &[mail::Person]) -> String {
    let shown: Vec<&str> = list.iter().take(3).map(|p| p.display()).collect();
    let mut s = shown.join(", ");
    if list.len() > 3 {
        s += &format!(" {}", t!("more", n: list.len() - 3));
    }
    s
}

#[component]
fn Earlier(id: u32, doc: Option<Doc>) -> Element {
    let st = use_context::<St>();
    let store = st.store.read();
    let m = &store.msgs[id as usize];
    let open = doc.is_some();
    rsx! {
        button {
            class: "earlier",
            "aria-expanded": if open { "true" } else { "false" },
            onclick: move |_| {
                let mut ex = st.expanded;
                let mut v = ex.peek().clone();
                if let Some(i) = v.iter().position(|&x| x == id) { v.remove(i); } else { v.push(id); }
                ex.set(v);
            },
            span { class: "who", dir: "auto", "{m.from.display()}" }
            span { class: "when", {mail::row_date(m.date, (st.lang)())} }
            span { class: "snip", dir: "auto", "{m.snippet}" }
        }
        if let Some(d) = doc {
            div { class: "grown", Body { doc: d, plain: (st.plain)() } }
        }
    }
}

#[component]
fn Body(doc: Doc, plain: bool) -> Element {
    if doc.srcdoc.is_empty() || plain {
        let paras = mail::plain_paras(&doc.plain);
        return rsx! {
            div { class: "plain",
                for (i, p) in paras.into_iter().enumerate() {
                    p {
                        key: "{i}",
                        dir: "auto",
                        class: if p.depth > 0 { "q" } else { "" },
                        style: if p.depth > 0 { format!("--d: {}", p.depth) } else { String::new() },
                        for (j, (text, link)) in p.pieces.into_iter().enumerate() {
                            if link {
                                a { key: "{j}", href: "{text}", target: "_blank", rel: "noopener noreferrer", "{text}" }
                            } else {
                                span { key: "{j}", "{text}" }
                            }
                        }
                    }
                }
            }
        };
    }
    #[cfg(not(feature = "native"))]
    return rsx! {
        div { class: "sheet",
            iframe {
                title: "HTML",
                srcdoc: "{doc.srcdoc}",
                "sandbox": "allow-popups allow-popups-to-escape-sandbox",
                "referrerpolicy": "no-referrer",
            }
        }
    };
    #[cfg(feature = "native")]
    return rsx! { div { class: "sheet native", dangerous_inner_html: "{doc.srcdoc}" } };
}

// ---------------------------------------------------------------- attachments

#[component]
fn Strip(id: u32, thumbs: Rc<Vec<Option<Rc<ObjUrl>>>>) -> Element {
    let st = use_context::<St>();
    let o = st.opened(id);
    rsx! {
        div { class: "strip", role: "list", "aria-label": t!("attachments"),
            for k in 0..o.attachments.len() {
                Card { key: "{k}", id, k, thumb: thumbs.get(k).cloned().flatten() }
            }
        }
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
fn Card(id: u32, k: usize, thumb: Option<Rc<ObjUrl>>) -> Element {
    let st = use_context::<St>();
    let o = st.opened(id);
    let p = &o.attachments[k];
    let kind = p.mime.split('/').nth(1).unwrap_or("").to_uppercase();
    let meta = format!("{kind} · {}", mail::size(p.bytes.len()));
    let name = p.name.clone();
    let label = format!("{name}, {meta}");
    let o2 = o.clone();
    let o3 = o.clone();
    if let Some(url) = thumb {
        let shown = name.clone();
        let src = url.0.clone();
        return rsx! {
            button {
                class: "card",
                role: "listitem",
                "aria-label": label,
                onclick: move |_| {
                    set!(st.preview, Some(Preview { url: url.clone(), name: shown.clone() }));
                    set!(st.previewing, Phase::Open);
                },
                img { class: "thumb", src: "{src}", alt: "" }
                span { class: "meta",
                    span { class: "fname", {middle(&name, 14)} }
                    span { class: "ftype", {meta} }
                }
            }
        };
    }
    rsx! {
        div { class: "card", role: "listitem", "aria-label": label,
            span { class: "thumb", Icon { svg: file_icon(p.icon()) } }
            span { class: "meta",
                span { class: "fname", title: "{name}", {middle(&name, 14)} }
                span { class: "ftype", {meta} }
                span { class: "acts",
                    button { onclick: move |_| { let p = &o2.attachments[k]; platform::open(&p.name, &p.mime, &p.bytes) }, {t!("attachment-open")} }
                    button { onclick: move |_| { let p = &o3.attachments[k]; platform::save(&p.name, &p.mime, &p.bytes) }, {t!("attachment-save")} }
                }
            }
        }
    }
}

#[component]
fn PreviewOverlay() -> Element {
    let st = use_context::<St>();
    let Some(p) = st.preview.read().clone() else { return rsx! {} };
    let closing = (st.previewing)() == Phase::Closing;
    rsx! {
        div {
            class: if closing { "scrim closing" } else { "scrim" },
            onclick: move |_| close_preview(st),
            div {
                class: "shot",
                role: "dialog",
                "aria-modal": "true",
                "aria-label": "{p.name}",
                tabindex: "-1",
                onmounted: move |e| {
                    let el = e.data();
                    spawn(async move {
                        let _ = el.set_focus(true).await;
                    });
                },
                img { src: "{p.url.0}", alt: "{p.name}" }
            }
        }
    }
}

fn close_preview(st: St) {
    if *st.previewing.peek() == Phase::Closing {
        return;
    }
    set!(st.previewing, Phase::Closing);
    spawn(async move {
        platform::sleep(150).await;
        set!(st.preview, None);
        set!(st.previewing, Phase::Closed);
    });
}

// ---------------------------------------------------------------- composer

#[component]
fn Composer() -> Element {
    let st = use_context::<St>();
    let Some(d) = st.compose.read().clone() else { return rsx! {} };
    let mut to = use_signal(|| d.to.clone());
    let mut cc = use_signal(String::new);
    let mut subject = use_signal(|| d.subject.clone());
    let mut body = use_signal(|| d.body.clone());
    let to_err = mail::check_to(&to.read()).map(|e| match e {
        ToError::Required => t!("err-to-required"),
        ToError::Invalid(entry) => t!("err-to-invalid", entry: entry),
    });
    let cc_err = if cc.read().trim().is_empty() {
        None
    } else {
        match mail::check_to(&cc.read()) {
            Some(ToError::Invalid(entry)) => Some(t!("err-to-invalid", entry: entry)),
            _ => None,
        }
    };
    let subject_err = mail::subject_too_long(&subject.read()).then(|| t!("err-subject-long"));
    let body_err = mail::body_too_long(&body.read()).then(|| t!("err-body-long"));
    let bad = to_err.is_some() || cc_err.is_some() || subject_err.is_some() || body_err.is_some();
    let closing = (st.composing)() == Phase::Closing;
    let orig = d.orig;
    rsx! {
        form {
            class: if closing { "composer closing" } else { "composer" },
            "aria-label": t!("action-reply"),
            onsubmit: move |e| e.prevent_default(),
            div { class: if to_err.is_some() { "field f-to bad" } else { "field f-to" },
                label { r#for: "c-to", {t!("compose-to")} }
                input { id: "c-to", initial_value: d.to.clone(), "aria-invalid": if to_err.is_some() { "true" } else { "false" },
                    "aria-describedby": "c-to-err", oninput: move |e| to.set(e.value()) }
            }
            div { id: "c-to-err", class: "err e-to", role: "alert", {to_err.clone().unwrap_or_default()} }
            div { class: if subject_err.is_some() { "field f-subject bad" } else { "field f-subject" },
                label { r#for: "c-subject", {t!("compose-subject")} }
                input { id: "c-subject", dir: "auto", initial_value: d.subject.clone(), "aria-invalid": if subject_err.is_some() { "true" } else { "false" },
                    "aria-describedby": "c-subject-err", oninput: move |e| subject.set(e.value()) }
            }
            div { id: "c-subject-err", class: "err e-subject", role: "alert", {subject_err.clone().unwrap_or_default()} }
            textarea {
                class: if body_err.is_some() { "f-body bad" } else { "f-body" },
                dir: "auto",
                "aria-label": t!("compose-body"),
                "aria-invalid": if body_err.is_some() { "true" } else { "false" },
                "aria-describedby": "c-body-err",
                initial_value: d.body.clone(),
                oninput: move |e| body.set(e.value()),
            }
            div { id: "c-body-err", class: "err e-body", role: "alert", {body_err.clone().unwrap_or_default()} }
            div { class: if cc_err.is_some() { "field f-cc bad" } else { "field f-cc" },
                label { r#for: "c-cc", {t!("compose-cc")} }
                input { id: "c-cc", "aria-invalid": if cc_err.is_some() { "true" } else { "false" },
                    title: cc_err.clone().unwrap_or_default(), oninput: move |e| cc.set(e.value()) }
            }
            button { class: "btn b-discard", r#type: "button", onclick: move |_| end_compose(st), {t!("discard")} }
            button {
                class: "btn b-save",
                r#type: "button",
                disabled: bad,
                onclick: move |_| {
                    let n = *st.drafts.peek() + 1;
                    let m = st.store.peek().msgs[orig as usize].clone();
                    let bytes = mail::draft(&m, n, &to.peek(), &cc.peek(), &subject.peek(), &body.peek());
                    let file = platform::save_draft(n, &bytes);
                    let mut store = st.store;
                    store.write().add(mail::DRAFTS, file, bytes, &["seen".to_string()]);
                    set!(st.drafts, n);
                    end_compose(st);
                },
                {t!("save")}
            }
        }
    }
}

// ---------------------------------------------------------------- settings

#[component]
fn Settings() -> Element {
    let st = use_context::<St>();
    let lang = (st.lang)();
    let theme = (st.theme)();
    let closing = (st.settings)() == Phase::Closing;
    rsx! {
        div { class: if closing { "scrim closing" } else { "scrim" },
            div {
                class: "dialog",
                role: "dialog",
                "aria-modal": "true",
                "aria-labelledby": "settings-title",
                onclick: move |e| e.stop_propagation(),
                h2 { id: "settings-title", {t!("settings")} }
                div { class: "lbl l-lang", id: "lbl-lang", {t!("language")} }
                div { role: "radiogroup", "aria-labelledby": "lbl-lang",
                    label { class: "radio r-en",
                        input { r#type: "radio", name: "lang", checked: lang == Lang::En,
                            onmounted: move |e| {
                                if *st.lang.peek() == Lang::En {
                                    let el = e.data();
                                    spawn(async move { let _ = el.set_focus(true).await; });
                                }
                            },
                            onchange: move |_| set!(st.lang, Lang::En) }
                        "English"
                    }
                    label { class: "radio r-ja", lang: "ja",
                        input { r#type: "radio", name: "lang", checked: lang == Lang::Ja,
                            onmounted: move |e| {
                                if *st.lang.peek() == Lang::Ja {
                                    let el = e.data();
                                    spawn(async move { let _ = el.set_focus(true).await; });
                                }
                            },
                            onchange: move |_| set!(st.lang, Lang::Ja) }
                        "日本語"
                    }
                }
                div { class: "lbl l-theme", id: "lbl-theme", {t!("theme")} }
                div { role: "radiogroup", "aria-labelledby": "lbl-theme",
                    label { class: "radio r-light",
                        input { r#type: "radio", name: "theme", checked: theme == Theme::Light, onchange: move |_| set!(st.theme, Theme::Light) }
                        {t!("light")}
                    }
                    label { class: "radio r-dark",
                        input { r#type: "radio", name: "theme", checked: theme == Theme::Dark, onchange: move |_| set!(st.theme, Theme::Dark) }
                        {t!("dark")}
                    }
                    label { class: "radio r-system",
                        input { r#type: "radio", name: "theme", checked: theme == Theme::System, onchange: move |_| set!(st.theme, Theme::System) }
                        {t!("system")}
                    }
                }
                label { class: "check",
                    input { r#type: "checkbox", checked: (st.reduce)(), onchange: move |e| set!(st.reduce, e.checked()) }
                    {t!("reduce")}
                }
                button { class: "b-close", onclick: move |_| close_settings(st), {t!("close")} }
            }
        }
    }
}

fn close_settings(st: St) {
    if *st.settings.peek() != Phase::Open {
        return;
    }
    set!(st.settings, Phase::Closing);
    spawn(async move {
        platform::sleep(150).await;
        set!(st.settings, Phase::Closed);
        if let Some(el) = st.settings_el.peek().clone() {
            let _ = el.set_focus(true).await;
        }
    });
}
