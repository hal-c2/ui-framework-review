mod model;

use dioxus::prelude::*;
use dioxus_i18n::{prelude::*, t as fluent};
use gloo_timers::future::TimeoutFuture;
use model::*;
use std::sync::Arc;
use unic_langid::langid;
use wasm_bindgen::JsCast;

/// Fluent wraps every interpolated value in Unicode bidi isolates (U+2068/2069);
/// dioxus-i18n builds its bundle without a way to switch that off, so the text
/// is cleaned here to read the same as the SPEC's strings.
macro_rules! t {
    ($($a:tt)*) => {
        fluent!($($a)*).replace(['\u{2068}', '\u{2069}'], "")
    };
}

const MAIN_CSS: Asset = asset!("/assets/main.css");
const OVERSCAN: usize = 4;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Conversation,
    Edit,
    Insights,
}

#[derive(Clone, Copy, PartialEq)]
enum Theme {
    Light,
    Dark,
    System,
}

/// Application state: one bundle of signals, shared through context.
#[derive(Clone, Copy)]
struct St {
    issues: Signal<Vec<Arc<Issue>>>,
    filter: Signal<Filter>,
    sort: Signal<Sort>,
    query: Signal<String>,
    cursor: Signal<Option<u32>>,
    open: Signal<Option<u32>>,
    tab: Signal<Tab>,
    from: Signal<i32>,
    ja: Signal<bool>,
    theme: Signal<Theme>,
    reduce: Signal<bool>,
    scroll: Signal<f64>,
    view: Memo<Vec<u32>>,
    entering: Signal<Option<u32>>,
    ghost: Signal<Option<(Arc<Issue>, usize)>>,
}

fn doc() -> web_sys::Document {
    web_sys::window().unwrap().document().unwrap()
}

fn by_id(id: &str) -> Option<web_sys::HtmlElement> {
    doc().get_element_by_id(id).and_then(|e| e.dyn_into().ok())
}

fn media(q: &str) -> bool {
    web_sys::window().unwrap().match_media(q).ok().flatten().map(|m| m.matches()).unwrap_or(false)
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut i18n = use_init_i18n(|| {
        I18nConfig::new(langid!("en-US"))
            .with_locale((langid!("en-US"), include_str!("../locales/en-US.ftl")))
            .with_locale((langid!("ja-JP"), include_str!("../locales/ja-JP.ftl")))
    });
    let mut issues = use_signal(Vec::<Arc<Issue>>::new);
    let filter = use_signal(|| Filter::Inbox);
    let sort = use_signal(|| Sort::Updated);
    let query = use_signal(String::new);
    let st = St {
        issues,
        filter,
        sort,
        query,
        cursor: use_signal(|| None),
        open: use_signal(|| None),
        tab: use_signal(|| Tab::Conversation),
        from: use_signal(|| 24),
        ja: use_signal(|| false),
        theme: use_signal(|| Theme::System),
        reduce: use_signal(|| media("(prefers-reduced-motion: reduce)")),
        scroll: use_signal(|| 0.0),
        view: use_memo(move || compute_view(&issues.read(), filter(), sort(), &query.read())),
        entering: use_signal(|| None),
        ghost: use_signal(|| None),
    };
    use_context_provider(|| st);
    let labels = use_memo(move || all_tags(&issues.read()));
    use_context_provider(|| labels);

    // The data is a static file next to the page.
    let loaded = use_resource(move || async move {
        let text = gloo_net::http::Request::get("data/issues.json").send().await.ok()?.text().await.ok()?;
        let parsed = parse_issues(&text).ok()?;
        issues.set(parsed);
        Some(())
    });

    // Theme and motion are attributes of the root element, which the CSS keys on.
    use_effect(move || {
        let root = doc().document_element().unwrap();
        let theme = match (st.theme)() {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::System => "system",
        };
        let _ = root.set_attribute("data-theme", theme);
        let _ = root.set_attribute("data-motion", if (st.reduce)() { "reduce" } else { "full" });
        let _ = root.set_attribute("lang", if (st.ja)() { "ja" } else { "en" });
    });
    use_effect(move || {
        let ja = (st.ja)();
        i18n.set_language(if ja { langid!("ja-JP") } else { langid!("en-US") });
    });

    let ready = loaded.read().is_some();
    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        document::Title { "Inbox" }
        div { class: "app",
            div { class: "brand", {t!("app-title")} }
            TopBar {}
            Sidebar {}
            if ready {
                ListPane {}
                Detail {}
            }
            SettingsDialog {}
        }
    }
}

fn effective_dark(st: St) -> bool {
    match (st.theme)() {
        Theme::Light => false,
        Theme::Dark => true,
        Theme::System => media("(prefers-color-scheme: dark)"),
    }
}

#[component]
fn TopBar() -> Element {
    let st = use_context::<St>();
    let mut query = st.query;
    let mut sort = st.sort;
    rsx! {
        div { class: "topbar",
            input {
                class: "search", r#type: "search", id: "search",
                placeholder: t!("search-placeholder"), "aria-label": t!("search-placeholder"),
                value: "{query}",
                oninput: move |e| query.set(e.value()),
                onkeydown: move |e| match e.key() {
                    Key::Escape => query.set(String::new()),
                    Key::ArrowDown => {
                        e.prevent_default();
                        step_cursor(st, 1, true);
                        if let Some(el) = by_id("listbox") { let _ = el.focus(); }
                    }
                    _ => {}
                },
            }
            select {
                class: "sort", "aria-label": t!("sort-updated"),
                value: "{sort().code()}",
                onchange: move |e| sort.set(Sort::from_code(&e.value())),
                for s in Sort::ALL {
                    option { value: s.code(), selected: sort() == s, {t!(&format!("sort-{}", s.code()))} }
                }
            }
            button { class: "newbtn", onclick: move |_| new_issue(st), "+ ", {t!("new")} }
            button {
                class: "theme", "aria-label": t!("toggle-theme"),
                onclick: move |_| {
                    let mut theme = st.theme;
                    theme.set(if effective_dark(st) { Theme::Light } else { Theme::Dark });
                },
                if effective_dark(st) { "☀" } else { "☾" }
            }
        }
    }
}

#[component]
fn Sidebar() -> Element {
    let st = use_context::<St>();
    let labels = use_context::<Memo<Vec<&'static str>>>();
    let mut filter = st.filter;
    let nav = [
        (Filter::Inbox, "nav-inbox"),
        (Filter::Assigned, "nav-assigned"),
        (Filter::Starred, "nav-starred"),
        (Filter::Closed, "nav-closed"),
    ];
    rsx! {
        nav { class: "side", "aria-label": t!("app-title"),
            div { class: "nav",
                for (f, key) in nav {
                    button {
                        key: "{key}", class: "navrow", "aria-current": "{filter() == f}",
                        onclick: move |_| filter.set(f),
                        {t!(key)}
                    }
                }
            }
            h2 { class: "labels-h", {t!("nav-labels")} }
            div { class: "labels",
                for tag in labels.read().iter().copied() {
                    button {
                        key: "{tag}", class: "navrow", "aria-current": "{filter() == Filter::Tag(tag)}",
                        onclick: move |_| filter.set(Filter::Tag(tag)),
                        "{tag}"
                    }
                }
            }
            button {
                class: "settingsbtn", id: "settingsbtn",
                onclick: move |_| {
                    if let Some(d) = by_id("settings").and_then(|e| e.dyn_into::<web_sys::HtmlDialogElement>().ok()) {
                        let _ = d.show_modal();
                    }
                },
                "⚙ ", {t!("settings")}
            }
        }
    }
}

fn count_text(n: usize) -> String {
    t!("count", n: n as i64, s: fmt_num(n as i64))
}

/// The list: only the rows near the viewport exist. Dioxus has no list
/// virtualiser of its own, so this is the windowed list the community writes:
/// a sizer of the full height, rows absolutely placed from `scrollTop`.
#[component]
fn ListPane() -> Element {
    let st = use_context::<St>();
    let view = st.view;
    let issues = st.issues;
    let mut scroll = st.scroll;
    let total = view.read().len();
    let top = scroll();
    let first = ((top / ROW_H) as usize).saturating_sub(OVERSCAN);
    let last = (((top + 760.0) / ROW_H) as usize + 1 + OVERSCAN).min(total);
    let ids: Vec<(usize, u32)> = view.read()[first.min(total)..last].iter().copied().enumerate().map(|(k, id)| (first + k, id)).collect();
    let cursor = (st.cursor)();
    let ghost = st.ghost.read().clone();
    rsx! {
        div { class: "listpane",
            div { class: "listhead", span { {count_text(total)} } span { {t!(&format!("sort-{}", (st.sort)().code()))} } }
            div {
                class: "listbox", id: "listbox", role: "listbox", tabindex: "0",
                "aria-label": t!("app-title"),
                onscroll: move |e| scroll.set(e.data().scroll_top()),
                onkeydown: move |e| list_key(st, e),
                if total == 0 {
                    div { class: "empty", {t!("empty")} }
                }
                div { class: "sizer", style: "height: {total as f64 * ROW_H}px",
                    for (k, id) in ids {
                        Row { key: "{id}", issue: issues.read()[id as usize - 1].clone(), index: k, total, selected: cursor == Some(id) }
                    }
                    if let Some((issue, pos)) = ghost {
                        div { class: "row ghost p{issue.raw.priority}", style: "transform: translateY({pos as f64 * ROW_H}px)", "aria-hidden": "true",
                            span { class: "t", "{issue.raw.title}" }
                        }
                    }
                }
            }
        }
    }
}

fn rel_text(ts: i64) -> String {
    match relative(ts) {
        Rel::Now => t!("ago-now"),
        Rel::Hours(n) => t!("ago-hours", n: n),
        Rel::Days(n) => t!("ago-days", n: n),
    }
}

#[derive(Props, Clone, PartialEq)]
struct RowProps {
    issue: Arc<Issue>,
    index: usize,
    total: usize,
    selected: bool,
}

#[component]
fn Row(props: RowProps) -> Element {
    let st = use_context::<St>();
    let i = &props.issue.raw;
    let id = i.id;
    let enter = (st.entering)() == Some(id);
    let tags: Vec<String> = i.tags.iter().take(3).cloned().collect();
    rsx! {
        div {
            class: if enter { "row enter p{i.priority}" } else { "row p{i.priority}" },
            style: "transform: translateY({props.index as f64 * ROW_H}px)",
            role: "option", "aria-selected": "{props.selected}",
            "aria-posinset": "{props.index + 1}", "aria-setsize": "{props.total}",
            "aria-label": "{i.title}",
            onclick: move |_| {
                let mut cursor = st.cursor;
                cursor.set(Some(id));
                open_issue(st, id);
                if let Some(el) = by_id("listbox") { let _ = el.focus(); }
            },
            img { class: "av", src: "data/{i.avatar}", alt: "", loading: "lazy" }
            span { class: "t", "{i.title}" }
            div { class: "m",
                span { "{i.key} · {i.author} · {rel_text(props.issue.updated_ts)}" }
                for tag in tags { span { key: "{tag}", class: "chip", "{tag}" } }
            }
            if i.starred { span { class: "star", "aria-hidden": "true", "★" } }
            span { class: "cnt", "{i.comments}" }
        }
    }
}

fn open_issue(st: St, id: u32) {
    let mut open = st.open;
    open.set(Some(id));
}

/// Moves the cursor `delta` rows (or to an end) and keeps it in view.
fn step_cursor(st: St, delta: i64, from_search: bool) {
    let view = st.view.read();
    if view.is_empty() {
        return;
    }
    let pos = (st.cursor)().and_then(|id| view.iter().position(|v| *v == id));
    let next = match pos {
        Some(p) => (p as i64 + delta).clamp(0, view.len() as i64 - 1) as usize,
        None if from_search => 0,
        None => if delta < 0 { view.len() - 1 } else { 0 },
    };
    set_cursor_pos(st, &view, next);
}

fn set_cursor_pos(st: St, view: &[u32], pos: usize) {
    let mut cursor = st.cursor;
    cursor.set(Some(view[pos]));
    if let Some(el) = by_id("listbox") {
        let top = el.scroll_top() as f64;
        let h = el.client_height() as f64;
        let y = pos as f64 * ROW_H;
        let want = if y < top { Some(y) } else if y + ROW_H > top + h { Some(y + ROW_H - h) } else { None };
        if let Some(w) = want {
            el.set_scroll_top(w as i32);
            let mut scroll = st.scroll;
            scroll.set(w);
        }
    }
}

fn list_key(st: St, e: KeyboardEvent) {
    let len = st.view.read().len() as i64;
    match e.key() {
        Key::ArrowDown => { e.prevent_default(); step_cursor(st, 1, false) }
        Key::ArrowUp => { e.prevent_default(); step_cursor(st, -1, false) }
        Key::PageDown => { e.prevent_default(); step_cursor(st, 10, false) }
        Key::PageUp => { e.prevent_default(); step_cursor(st, -10, false) }
        Key::Home => { e.prevent_default(); step_cursor(st, -len, false) }
        Key::End => { e.prevent_default(); step_cursor(st, len, false) }
        Key::Enter => {
            e.prevent_default();
            if let Some(id) = (st.cursor)() { open_issue(st, id) }
        }
        _ => {}
    }
}

fn set_tab(st: St, tab: Tab) {
    let idx = |t: Tab| match t { Tab::Conversation => 0, Tab::Edit => 1, Tab::Insights => 2 };
    let mut from = st.from;
    from.set(if idx(tab) >= idx((st.tab)()) { 24 } else { -24 });
    let mut t = st.tab;
    t.set(tab);
}

fn flash<T: 'static + Clone>(mut sig: Signal<Option<T>>, ms: u32) {
    spawn(async move {
        TimeoutFuture::new(ms).await;
        sig.set(None);
    });
}

fn new_issue(st: St) {
    let mut issues = st.issues;
    let id = issues.read().len() as u32 + 1;
    let raw = Raw {
        id, key: format!("INB-{id}"), title: "Untitled issue".into(), author: ME.into(), assignee: String::new(),
        avatar: "avatars/00.png".into(), status: "open".into(), priority: 2, tags: vec![], starred: false, comments: 0,
        created: iso_now(), updated: iso_now(), body: String::new(),
    };
    // A new issue must be visible to be inserted: the view goes back to the inbox, unsearched.
    let (mut filter, mut query) = (st.filter, st.query);
    filter.set(Filter::Inbox);
    query.set(String::new());
    issues.write().push(Issue::new(raw));
    let (mut cursor, mut entering) = (st.cursor, st.entering);
    cursor.set(Some(id));
    open_issue(st, id);
    entering.set(Some(id));
    flash(entering, 300);
    set_tab(st, Tab::Edit);
    if let Some(el) = by_id("listbox") { el.set_scroll_top(0); }
    let mut scroll = st.scroll;
    scroll.set(0.0);
}

/// Applies `change` to a record. A record that leaves the view is animated out
/// and the cursor moves to its neighbour.
fn change_issue(st: St, id: u32, change: impl FnOnce(&mut Raw)) {
    let old = st.view.peek().clone();
    let mut issues = st.issues;
    let mut raw = issues.read()[id as usize - 1].raw.clone();
    change(&mut raw);
    let old_issue = issues.read()[id as usize - 1].clone();
    issues.write()[id as usize - 1] = Issue::new(raw);
    let new = compute_view(&issues.read(), (st.filter)(), (st.sort)(), &st.query.read());
    if !new.contains(&id) {
        if let Some(pos) = old.iter().position(|v| *v == id) {
            let mut ghost = st.ghost;
            ghost.set(Some((old_issue, pos)));
            let mut g = st.ghost;
            spawn(async move {
                TimeoutFuture::new(220).await;
                g.set(None);
            });
            let next = old.get(pos + 1).or(pos.checked_sub(1).and_then(|p| old.get(p))).copied();
            let (mut cursor, mut open) = (st.cursor, st.open);
            cursor.set(next);
            open.set(next);
        }
    }
}

#[component]
fn Detail() -> Element {
    let st = use_context::<St>();
    let tab = (st.tab)();
    let open = (st.open)();
    rsx! {
        section { class: "detail", "aria-label": t!("tab-conversation"),
            div { class: "tabs", role: "tablist",
                for (tb, key) in [(Tab::Conversation, "tab-conversation"), (Tab::Edit, "tab-edit"), (Tab::Insights, "tab-insights")] {
                    button { key: "{key}", class: "tab", role: "tab", "aria-selected": "{tab == tb}", onclick: move |_| set_tab(st, tb), {t!(key)} }
                }
            }
            if tab == Tab::Insights {
                div { key: "ins-{open.unwrap_or(0)}", class: "panel", style: "--from: {(st.from)()}px", Insights {} }
            } else if let Some(id) = open {
                if tab == Tab::Conversation {
                    div { key: "conv-{id}", class: "panel", style: "--from: {(st.from)()}px", Conversation { id } }
                } else {
                    div { key: "edit-{id}", class: "panel", style: "--from: {(st.from)()}px", EditForm { id } }
                }
            } else {
                div { class: "select-hint", {t!("select")} }
            }
        }
    }
}

#[component]
fn Conversation(id: u32) -> Element {
    let st = use_context::<St>();
    let issue = st.issues.read()[id as usize - 1].clone();
    let i = &issue.raw;
    let ja = (st.ja)();
    let open = issue.open;
    let paras: Vec<String> = i.body.split("\n\n").map(str::to_string).collect();
    rsx! {
        div { class: "conv fade",
            h2 { "{i.title}" }
            button {
                class: "closebtn",
                onclick: move |_| change_issue(st, id, |r| r.status = if r.status == "open" { "closed".into() } else { "open".into() }),
                if open { {t!("action-close")} } else { {t!("action-reopen")} }
            }
            div { class: "who",
                img { src: "data/{i.avatar}", alt: "" }
                div {
                    div { class: "n", "{i.author}" }
                    div { class: "d", "{fmt_date(issue.created_ts, ja)} · {rel_text(issue.created_ts)}" }
                }
            }
            div { class: "meta",
                span { class: if open { "pill" } else { "pill closed" }, if open { {t!("status-open")} } else { {t!("status-closed")} } }
                span { if i.assignee.is_empty() { {t!("nobody")} } else { "{i.assignee}" } }
                for tag in i.tags.iter() { span { key: "{tag}", class: "chip", "{tag}" } }
            }
            div { class: "body",
                for (n, p) in paras.into_iter().enumerate() { p { key: "{n}", "{p}" } }
            }
        }
    }
}

fn err_text(e: FieldErr) -> String {
    match e {
        FieldErr::TitleRequired => t!("err-title-required"),
        FieldErr::TitleLong => t!("err-title-long"),
        FieldErr::Tags => t!("err-tags"),
        FieldErr::TagsMany => t!("err-tags-many"),
        FieldErr::BodyLong => t!("err-body-long"),
    }
}

#[component]
fn EditForm(id: u32) -> Element {
    let st = use_context::<St>();
    let issue = st.issues.read()[id as usize - 1].clone();
    let mut title = use_signal(|| issue.raw.title.clone());
    let mut tags = use_signal(|| issue.raw.tags.join(" "));
    let mut body = use_signal(|| issue.raw.body.clone());
    let mut prio = use_signal(|| issue.raw.priority);
    let mut assignee = use_signal(|| issue.raw.assignee.clone());
    let people = people(&st.issues.read());
    let (te, ge, be) = (title_err(&title.read()), tags_err(&tags.read()), body_err(&body.read()));
    let valid = te.is_none() && ge.is_none() && be.is_none();
    let tlen = title.read().chars().count();
    rsx! {
        div { class: "form fade",
            label { class: "l", r#for: "f-title", style: "top: 12px", {t!("field-title")} }
            input { class: "f", id: "f-title", style: "top: 40px; height: 40px", value: "{title}",
                "aria-invalid": "{te.is_some()}", "aria-describedby": "e-title",
                oninput: move |e| title.set(e.value()) }
            div { class: "err", id: "e-title", style: "top: 84px",
                span { if let Some(e) = te { {err_text(e)} } else if tlen > 120 { {err_text(FieldErr::TitleLong)} } }
                if tlen > 100 { span { class: "counter", "{tlen}/120" } }
            }
            label { class: "l", r#for: "f-tags", style: "top: 108px", {t!("field-tags")} }
            input { class: "f", id: "f-tags", style: "top: 130px; height: 40px", value: "{tags}",
                "aria-invalid": "{ge.is_some()}", "aria-describedby": "e-tags",
                oninput: move |e| tags.set(e.value()) }
            div { class: "err", id: "e-tags", style: "top: 174px", if let Some(e) = ge { {err_text(e)} } }
            textarea { class: "f", id: "f-body", style: "top: 200px; height: 320px", value: "{body}",
                "aria-label": t!("field-body"), placeholder: t!("field-body"),
                "aria-invalid": "{be.is_some()}", "aria-describedby": "e-body",
                oninput: move |e| body.set(e.value()) }
            div { class: "err", id: "e-body", style: "top: 522px", if let Some(e) = be { {err_text(e)} } }
            select { class: "f", style: "top: 544px; left: 20px", "aria-label": t!("field-priority"),
                value: "{prio}", onchange: move |e| prio.set(e.value().parse().unwrap_or(2)),
                for p in 0..4u8 { option { key: "{p}", value: "{p}", selected: prio() == p, {t!(&format!("priority-{p}"))} } }
            }
            select { class: "f", style: "top: 544px; left: 160px; width: 170px", "aria-label": t!("field-assignee"),
                value: "{assignee}", onchange: move |e| assignee.set(e.value()),
                option { value: "", selected: assignee.read().is_empty(), {t!("nobody")} }
                for p in people { option { key: "{p}", value: "{p}", selected: *assignee.read() == p, "{p}" } }
            }
            button { class: "btn", style: "top: 544px; left: 340px", onclick: move |_| set_tab(st, Tab::Conversation), {t!("cancel")} }
            button { class: "btn primary", style: "top: 544px; left: 446px", disabled: !valid,
                onclick: move |_| {
                    let (t, g, b, p, a) = (title.read().trim().to_string(), tags.read().clone(), body.read().clone(), prio(), assignee.read().clone());
                    change_issue(st, id, move |r| {
                        r.title = t; r.tags = g.split_whitespace().map(str::to_string).collect(); r.body = b;
                        r.priority = p; r.assignee = a; r.updated = iso_now();
                    });
                    set_tab(st, Tab::Conversation);
                    if let Some(el) = by_id("listbox") { el.set_scroll_top(0); }
                    let mut scroll = st.scroll;
                    scroll.set(0.0);
                },
                {t!("save")} }
        }
    }
}

#[component]
fn Insights() -> Element {
    let st = use_context::<St>();
    let ja = (st.ja)();
    let (counts_w, days) = weekly(&st.issues.read(), &st.view.read());
    let c = counts(&st.issues.read(), &st.view.read());
    let max = nice_max(*counts_w.iter().max().unwrap_or(&1));
    let (x0, base, topy, slot) = (48.0, 262.0, 36.0, 40.0);
    rsx! {
        div { class: "insights fade",
            h2 { {t!("chart-title")} }
            svg { width: "540", height: "290", view_box: "0 0 540 290", role: "img", "aria-label": t!("chart-title"),
                line { x1: "{x0}", x2: "538", y1: "{topy}", y2: "{topy}", stroke: "var(--line)" }
                text { class: "ax", x: "{x0 - 6.0}", y: "{topy + 4.0}", "text-anchor": "end", "{fmt_num(max as i64)}" }
                line { x1: "{x0}", x2: "538", y1: "{base}", y2: "{base}", stroke: "var(--muted)" }
                for k in 0..12usize {
                    {
                        let v = counts_w[k];
                        let h = (base - topy) * v as f64 / max as f64;
                        let cx = x0 + slot * k as f64 + slot / 2.0 + 4.0;
                        rsx! {
                            g { key: "{k}",
                                rect { class: "bar", x: "{cx - 14.0}", y: "{base - h}", width: "28", height: "{h}", rx: "3" }
                                text { x: "{cx}", y: "{base - h - 6.0}", "text-anchor": "middle", "{fmt_num(v as i64)}" }
                                text { class: "ax", x: "{cx}", y: "{base + 16.0}", "text-anchor": "middle", "{fmt_week(days[k], ja)}" }
                            }
                        }
                    }
                }
            }
            p { {t!("sum-status", open: fmt_num(c.open as i64), closed: fmt_num(c.closed as i64))} }
            p { {t!("sum-priority", p0: fmt_num(c.priority[0] as i64), p1: fmt_num(c.priority[1] as i64), p2: fmt_num(c.priority[2] as i64), p3: fmt_num(c.priority[3] as i64))} }
        }
    }
}

#[component]
fn SettingsDialog() -> Element {
    let st = use_context::<St>();
    let (mut ja, mut theme, mut reduce) = (st.ja, st.theme, st.reduce);
    rsx! {
        dialog { id: "settings", "aria-labelledby": "settings-h",
            h1 { id: "settings-h", {t!("settings")} }
            div { class: "grp", style: "top: 64px",
                div { class: "h", {t!("language")} }
                div { class: "opts", role: "radiogroup", "aria-label": t!("language"),
                    label { input { r#type: "radio", name: "lang", checked: !ja(), onchange: move |_| ja.set(false) } "English" }
                    label { style: "margin-left: 0", input { r#type: "radio", name: "lang", checked: ja(), onchange: move |_| ja.set(true) } "日本語" }
                }
            }
            div { class: "grp", style: "top: 136px",
                div { class: "h", {t!("theme")} }
                div { class: "opts", role: "radiogroup", "aria-label": t!("theme"),
                    for (th, key) in [(Theme::Light, "light"), (Theme::Dark, "dark"), (Theme::System, "system")] {
                        label { key: "{key}", input { r#type: "radio", name: "theme", checked: theme() == th, onchange: move |_| theme.set(th) } {t!(key)} }
                    }
                }
            }
            div { class: "grp", style: "top: 208px",
                div { class: "h", {t!("motion")} }
                div { class: "opts",
                    label { style: "width: 200px", input { r#type: "checkbox", checked: reduce(), onchange: move |e| reduce.set(e.checked()) } {t!("reduce")} }
                }
            }
            button { class: "btn", style: "left: 370px; top: 312px",
                onclick: move |_| {
                    if let Some(d) = by_id("settings").and_then(|e| e.dyn_into::<web_sys::HtmlDialogElement>().ok()) { d.close(); }
                },
                {t!("close")} }
        }
    }
}
