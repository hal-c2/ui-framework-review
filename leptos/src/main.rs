mod model;

use gloo_timers::future::TimeoutFuture;
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use model::*;
use std::collections::HashMap;
use std::sync::Arc;
use wasm_bindgen::JsCast;

leptos_i18n::load_locales!();
use i18n::*;
use leptos_i18n::{t, t_string};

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

type Ctx = leptos_i18n::I18nContext<Locale>;

/// Application state: one bundle of signals, shared through context.
#[derive(Clone, Copy)]
struct St {
    issues: RwSignal<Vec<Arc<Issue>>>,
    filter: RwSignal<Filter>,
    sort: RwSignal<Sort>,
    query: RwSignal<String>,
    cursor: RwSignal<Option<u32>>,
    open: RwSignal<Option<u32>>,
    tab: RwSignal<Tab>,
    from: RwSignal<i32>,
    theme: RwSignal<Theme>,
    reduce: RwSignal<bool>,
    scroll: RwSignal<f64>,
    view: Memo<Vec<u32>>,
    pos: Memo<HashMap<u32, usize>>,
    entering: RwSignal<Option<u32>>,
    ghost: RwSignal<Option<(Arc<Issue>, usize)>>,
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

fn is_ja(i18n: Ctx) -> bool {
    i18n.get_locale() == Locale::ja
}

fn sort_name(i18n: Ctx, s: Sort) -> &'static str {
    match s {
        Sort::Updated => t_string!(i18n, sort_updated),
        Sort::Created => t_string!(i18n, sort_created),
        Sort::Priority => t_string!(i18n, sort_priority),
        Sort::Title => t_string!(i18n, sort_title),
    }
}

fn priority_name(i18n: Ctx, p: u8) -> &'static str {
    match p {
        0 => t_string!(i18n, priority_0),
        1 => t_string!(i18n, priority_1),
        2 => t_string!(i18n, priority_2),
        _ => t_string!(i18n, priority_3),
    }
}

/// Interpolated messages are views here: leptos_i18n's string form needs a
/// build-script option that `load_locales!` does not expose.
fn rel_text(i18n: Ctx, ts: i64) -> AnyView {
    match relative(ts) {
        Rel::Now => t!(i18n, ago_now).into_any(),
        Rel::Hours(n) => t!(i18n, ago_hours, count = move || n as i32).into_any(),
        Rel::Days(n) => t!(i18n, ago_days, count = move || n as i32).into_any(),
    }
}

fn main() {
    console_error_panic_hook_setup();
    leptos::mount::mount_to_body(App);
}

fn console_error_panic_hook_setup() {}

#[component]
fn App() -> impl IntoView {
    let issues = RwSignal::new(Vec::<Arc<Issue>>::new());
    let filter = RwSignal::new(Filter::Inbox);
    let sort = RwSignal::new(Sort::Updated);
    let query = RwSignal::new(String::new());
    let view = Memo::new(move |_| issues.with(|i| compute_view(i, filter.get(), sort.get(), &query.read())));
    let st = St {
        issues,
        filter,
        sort,
        query,
        cursor: RwSignal::new(None),
        open: RwSignal::new(None),
        tab: RwSignal::new(Tab::Conversation),
        from: RwSignal::new(24),
        theme: RwSignal::new(Theme::System),
        reduce: RwSignal::new(media("(prefers-reduced-motion: reduce)")),
        scroll: RwSignal::new(0.0),
        view,
        pos: Memo::new(move |_| view.with(|v| v.iter().enumerate().map(|(k, id)| (*id, k)).collect())),
        entering: RwSignal::new(None),
        ghost: RwSignal::new(None),
    };
    provide_context(st);
    let labels = Memo::new(move |_| issues.with(|i| all_tags(i)));
    provide_context(labels);

    let loaded = RwSignal::new(false);
    spawn_local(async move {
        let Ok(resp) = gloo_net::http::Request::get("data/issues.json").send().await else { return };
        let Ok(text) = resp.text().await else { return };
        if let Ok(parsed) = parse_issues(&text) {
            issues.set(parsed);
            loaded.set(true);
        }
    });

    view! {
        <I18nContextProvider>
            <Shell loaded />
        </I18nContextProvider>
    }
}

#[component]
fn Shell(loaded: RwSignal<bool>) -> impl IntoView {
    let st = expect_context::<St>();
    let i18n = use_i18n();
    // Theme, motion and language are attributes of the root element, which the CSS keys on.
    Effect::new(move |_| {
        let root = doc().document_element().unwrap();
        let theme = match st.theme.get() {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::System => "system",
        };
        let _ = root.set_attribute("data-theme", theme);
        let _ = root.set_attribute("data-motion", if st.reduce.get() { "reduce" } else { "full" });
        let _ = root.set_attribute("lang", if is_ja(i18n) { "ja" } else { "en" });
    });
    view! {
        <div class="app">
            <div class="brand">{t!(i18n, app_title)}</div>
            <TopBar />
            <Sidebar />
            <Show when=move || loaded.get()>
                <ListPane />
                <Detail />
            </Show>
            <SettingsDialog />
        </div>
    }
}

fn effective_dark(st: St) -> bool {
    match st.theme.get() {
        Theme::Light => false,
        Theme::Dark => true,
        Theme::System => media("(prefers-color-scheme: dark)"),
    }
}

#[component]
fn TopBar() -> impl IntoView {
    let st = expect_context::<St>();
    let i18n = use_i18n();
    view! {
        <div class="topbar">
            <input class="search" type="search" id="search"
                placeholder=move || t_string!(i18n, search_placeholder)
                aria-label=move || t_string!(i18n, search_placeholder)
                prop:value=move || st.query.get()
                on:input=move |e| st.query.set(event_target_value(&e))
                on:keydown=move |e: KeyboardEvent| match e.key().as_str() {
                    "Escape" => st.query.set(String::new()),
                    "ArrowDown" => {
                        e.prevent_default();
                        step_cursor(st, 1, true);
                        if let Some(el) = by_id("listbox") { let _ = el.focus(); }
                    }
                    _ => {}
                } />
            <select class="sort" aria-label=move || t_string!(i18n, sort_updated)
                on:change=move |e| st.sort.set(Sort::from_code(&event_target_value(&e)))>
                {Sort::ALL.into_iter().map(|s| view! {
                    <option value=s.code() selected=move || st.sort.get() == s>{move || sort_name(i18n, s)}</option>
                }).collect_view()}
            </select>
            <button class="newbtn" on:click=move |_| new_issue(st)>"+ "{t!(i18n, new)}</button>
            <button class="theme" aria-label=move || t_string!(i18n, toggle_theme)
                on:click=move |_| st.theme.set(if effective_dark(st) { Theme::Light } else { Theme::Dark })>
                {move || if effective_dark(st) { "☀" } else { "☾" }}
            </button>
        </div>
    }
}

#[component]
fn Sidebar() -> impl IntoView {
    let st = expect_context::<St>();
    let i18n = use_i18n();
    let labels = expect_context::<Memo<Vec<&'static str>>>();
    let nav = move |f: Filter, label: Box<dyn Fn() -> &'static str + Send + Sync>| {
        view! {
            <button class="navrow" aria-current=move || (st.filter.get() == f).to_string()
                on:click=move |_| st.filter.set(f)>{move || label()}</button>
        }
    };
    view! {
        <nav class="side" aria-label=move || t_string!(i18n, app_title)>
            <div class="nav">
                {nav(Filter::Inbox, Box::new(move || t_string!(i18n, nav_inbox)))}
                {nav(Filter::Assigned, Box::new(move || t_string!(i18n, nav_assigned)))}
                {nav(Filter::Starred, Box::new(move || t_string!(i18n, nav_starred)))}
                {nav(Filter::Closed, Box::new(move || t_string!(i18n, nav_closed)))}
            </div>
            <h2 class="labels-h">{t!(i18n, nav_labels)}</h2>
            <div class="labels">
                <For each=move || labels.get() key=|t| *t children=move |tag| view! {
                    <button class="navrow" aria-current=move || (st.filter.get() == Filter::Tag(tag)).to_string()
                        on:click=move |_| st.filter.set(Filter::Tag(tag))>{tag}</button>
                } />
            </div>
            <button class="settingsbtn" id="settingsbtn" on:click=move |_| {
                if let Some(d) = by_id("settings").and_then(|e| e.dyn_into::<web_sys::HtmlDialogElement>().ok()) {
                    let _ = d.show_modal();
                }
            }>"⚙ "{t!(i18n, settings)}</button>
        </nav>
    }
}

/// The list: only the rows near the viewport exist. leptos-use has no list
/// virtualiser, so this is the windowed list the community writes: a sizer of
/// the full height, rows absolutely placed from `scrollTop`, rendered by `<For>`.
#[component]
fn ListPane() -> impl IntoView {
    let st = expect_context::<St>();
    let i18n = use_i18n();
    let first = Memo::new(move |_| ((st.scroll.get() / ROW_H) as usize).saturating_sub(OVERSCAN));
    let window = Memo::new(move |_| {
        let f = first.get();
        st.view.with(|v| {
            let start = f.min(v.len());
            v[start..(f + 13 + 2 * OVERSCAN).min(v.len())].to_vec()
        })
    });
    let total = Memo::new(move |_| st.view.with(|v| v.len()));
    view! {
        <div class="listpane">
            <div class="listhead">
                <span>{move || {
                    let n = total.get();
                    // Reading the locale makes this closure rerun on a language change.
                    let _ = i18n.get_locale();
                    t!(i18n, count, count = move || n as i32, s = fmt_num(n as i64))
                }}</span>
                <span>{move || sort_name(i18n, st.sort.get())}</span>
            </div>
            <div class="listbox" id="listbox" role="listbox" tabindex="0"
                aria-label=move || t_string!(i18n, app_title)
                on:scroll=move |e| {
                    let el = event_target::<web_sys::HtmlElement>(&e);
                    st.scroll.set(el.scroll_top() as f64);
                }
                on:keydown=move |e| list_key(st, e)>
                <Show when=move || total.get() == 0>
                    <div class="empty">{t!(i18n, empty)}</div>
                </Show>
                <div class="sizer" style:height=move || format!("{}px", total.get() as f64 * ROW_H)>
                    <For each=move || window.get() key=|id| *id children=move |id| view! { <Row id /> } />
                    {move || st.ghost.get().map(|(issue, pos)| view! {
                        <div class=format!("row ghost p{}", issue.raw.priority)
                            style=format!("transform: translateY({}px)", pos as f64 * ROW_H) aria-hidden="true">
                            <span class="t">{issue.raw.title.clone()}</span>
                        </div>
                    })}
                </div>
            </div>
        </div>
    }
}

#[component]
fn Row(id: u32) -> impl IntoView {
    let st = expect_context::<St>();
    let i18n = use_i18n();
    let issue = Memo::new(move |_| st.issues.with(|v| v[id as usize - 1].clone()));
    let index = move || st.pos.with(|p| p.get(&id).copied().unwrap_or(0));
    view! {
        <div
            class=move || format!("row p{}{}", issue.get().raw.priority, if st.entering.get() == Some(id) { " enter" } else { "" })
            style:transform=move || format!("translateY({}px)", index() as f64 * ROW_H)
            role="option"
            aria-selected=move || (st.cursor.get() == Some(id)).to_string()
            aria-posinset=move || (index() + 1).to_string()
            aria-setsize=move || st.view.with(|v| v.len()).to_string()
            aria-label=move || issue.get().raw.title.clone()
            on:click=move |_| {
                st.cursor.set(Some(id));
                st.open.set(Some(id));
                if let Some(el) = by_id("listbox") { let _ = el.focus(); }
            }>
            {move || {
                let it = issue.get();
                let i = &it.raw;
                view! {
                    <img class="av" src=format!("data/{}", i.avatar) alt="" loading="lazy" />
                    <span class="t">{i.title.clone()}</span>
                    <div class="m">
                        <span>{format!("{} · {} · ", i.key, i.author)}{rel_text(i18n, it.updated_ts)}</span>
                        {i.tags.iter().take(3).map(|t| view! { <span class="chip">{t.clone()}</span> }).collect_view()}
                    </div>
                    {i.starred.then(|| view! { <span class="star" aria-hidden="true">"★"</span> })}
                    <span class="cnt">{i.comments}</span>
                }
            }}
        </div>
    }
}

/// Moves the cursor `delta` rows (or to an end) and keeps it in view.
fn step_cursor(st: St, delta: i64, from_search: bool) {
    st.view.with_untracked(|view| {
        if view.is_empty() {
            return;
        }
        let pos = st.cursor.get_untracked().and_then(|id| view.iter().position(|v| *v == id));
        let next = match pos {
            Some(p) => (p as i64 + delta).clamp(0, view.len() as i64 - 1) as usize,
            None if from_search => 0,
            None => if delta < 0 { view.len() - 1 } else { 0 },
        };
        st.cursor.set(Some(view[next]));
        if let Some(el) = by_id("listbox") {
            let top = el.scroll_top() as f64;
            let h = el.client_height() as f64;
            let y = next as f64 * ROW_H;
            let want = if y < top { Some(y) } else if y + ROW_H > top + h { Some(y + ROW_H - h) } else { None };
            if let Some(w) = want {
                el.set_scroll_top(w as i32);
                st.scroll.set(w);
            }
        }
    });
}

fn list_key(st: St, e: KeyboardEvent) {
    let len = st.view.with_untracked(|v| v.len()) as i64;
    let go = |d: i64| {
        e.prevent_default();
        step_cursor(st, d, false)
    };
    match e.key().as_str() {
        "ArrowDown" => go(1),
        "ArrowUp" => go(-1),
        "PageDown" => go(10),
        "PageUp" => go(-10),
        "Home" => go(-len),
        "End" => go(len),
        "Enter" => {
            e.prevent_default();
            if let Some(id) = st.cursor.get_untracked() {
                st.open.set(Some(id));
            }
        }
        _ => {}
    }
}

fn set_tab(st: St, tab: Tab) {
    let idx = |t: Tab| match t { Tab::Conversation => 0, Tab::Edit => 1, Tab::Insights => 2 };
    st.from.set(if idx(tab) >= idx(st.tab.get_untracked()) { 24 } else { -24 });
    st.tab.set(tab);
}

fn forget<T: Send + Sync + 'static>(sig: RwSignal<Option<T>>, ms: u32) {
    spawn_local(async move {
        TimeoutFuture::new(ms).await;
        sig.set(None);
    });
}

fn new_issue(st: St) {
    let id = st.issues.with_untracked(|v| v.len()) as u32 + 1;
    let raw = Raw {
        id, key: format!("INB-{id}"), title: "Untitled issue".into(), author: ME.into(), assignee: String::new(),
        avatar: "avatars/00.png".into(), status: "open".into(), priority: 2, tags: vec![], starred: false, comments: 0,
        created: iso_now(), updated: iso_now(), body: String::new(),
    };
    // A new issue must be visible to be inserted: the view goes back to the inbox, unsearched.
    st.filter.set(Filter::Inbox);
    st.query.set(String::new());
    st.issues.update(|v| v.push(Issue::new(raw)));
    st.cursor.set(Some(id));
    st.open.set(Some(id));
    st.entering.set(Some(id));
    forget(st.entering, 300);
    set_tab(st, Tab::Edit);
    if let Some(el) = by_id("listbox") { el.set_scroll_top(0); }
    st.scroll.set(0.0);
}

/// Applies `change` to a record. A record that leaves the view is animated out
/// and the cursor moves to its neighbour.
fn change_issue(st: St, id: u32, change: impl FnOnce(&mut Raw)) {
    let old = st.view.get_untracked();
    let old_issue = st.issues.with_untracked(|v| v[id as usize - 1].clone());
    let mut raw = old_issue.raw.clone();
    change(&mut raw);
    st.issues.update(|v| v[id as usize - 1] = Issue::new(raw));
    let gone = !st.view.with_untracked(|v| v.contains(&id));
    if gone {
        if let Some(pos) = old.iter().position(|v| *v == id) {
            st.ghost.set(Some((old_issue, pos)));
            forget(st.ghost, 220);
            let next = old.get(pos + 1).or(pos.checked_sub(1).and_then(|p| old.get(p))).copied();
            st.cursor.set(next);
            st.open.set(next);
        }
    }
}

#[component]
fn Detail() -> impl IntoView {
    let st = expect_context::<St>();
    let i18n = use_i18n();
    // The panel is rebuilt (and so fades or slides in) when the tab or the opened record changes.
    let key = Memo::new(move |_| (st.tab.get(), st.open.get()));
    let tabs = move |tb: Tab, label: Box<dyn Fn() -> &'static str + Send + Sync>| view! {
        <button class="tab" role="tab" aria-selected=move || (st.tab.get() == tb).to_string()
            on:click=move |_| set_tab(st, tb)>{move || label()}</button>
    };
    view! {
        <section class="detail" aria-label=move || t_string!(i18n, tab_conversation)>
            <div class="tabs" role="tablist">
                {tabs(Tab::Conversation, Box::new(move || t_string!(i18n, tab_conversation)))}
                {tabs(Tab::Edit, Box::new(move || t_string!(i18n, tab_edit)))}
                {tabs(Tab::Insights, Box::new(move || t_string!(i18n, tab_insights)))}
            </div>
            {move || {
                let (tab, open) = key.get();
                let from = st.from.get_untracked();
                let style = format!("--from: {from}px");
                match (tab, open) {
                    (Tab::Insights, _) => view! { <div class="panel" style=style><Insights /></div> }.into_any(),
                    (Tab::Conversation, Some(id)) => view! { <div class="panel" style=style><Conversation id /></div> }.into_any(),
                    (Tab::Edit, Some(id)) => view! { <div class="panel" style=style><EditForm id /></div> }.into_any(),
                    (_, None) => view! { <div class="select-hint">{t!(i18n, select)}</div> }.into_any(),
                }
            }}
        </section>
    }
}

#[component]
fn Conversation(id: u32) -> impl IntoView {
    let st = expect_context::<St>();
    let i18n = use_i18n();
    let issue = Memo::new(move |_| st.issues.with(|v| v[id as usize - 1].clone()));
    view! {
        <div class="conv fade">
            {move || {
                let it = issue.get();
                let (c_ts, open) = (it.created_ts, it.open);
                let i = &it.raw;
                view! {
                    <h2>{i.title.clone()}</h2>
                    <button class="closebtn" on:click=move |_| change_issue(st, id, |r| {
                        r.status = if r.status == "open" { "closed".into() } else { "open".into() }
                    })>
                        {move || if open { t_string!(i18n, action_close) } else { t_string!(i18n, action_reopen) }}
                    </button>
                    <div class="who">
                        <img src=format!("data/{}", i.avatar) alt="" />
                        <div>
                            <div class="n">{i.author.clone()}</div>
                            <div class="d">{move || format!("{} · ", fmt_date(c_ts, is_ja(i18n)))}{rel_text(i18n, c_ts)}</div>
                        </div>
                    </div>
                    <div class="meta">
                        <span class=if open { "pill" } else { "pill closed" }>
                            {move || if open { t_string!(i18n, status_open) } else { t_string!(i18n, status_closed) }}
                        </span>
                        <span>{if i.assignee.is_empty() { None } else { Some(i.assignee.clone()) }}
                            {i.assignee.is_empty().then(|| view! { {t!(i18n, nobody)} })}</span>
                        {i.tags.iter().map(|t| view! { <span class="chip">{t.clone()}</span> }).collect_view()}
                    </div>
                    <div class="body">
                        {i.body.split("\n\n").map(|p| view! { <p>{p.to_string()}</p> }).collect_view()}
                    </div>
                }
            }}
        </div>
    }
}

fn err_text(i18n: Ctx, e: FieldErr) -> &'static str {
    match e {
        FieldErr::TitleRequired => t_string!(i18n, err_title_required),
        FieldErr::TitleLong => t_string!(i18n, err_title_long),
        FieldErr::Tags => t_string!(i18n, err_tags),
        FieldErr::TagsMany => t_string!(i18n, err_tags_many),
        FieldErr::BodyLong => t_string!(i18n, err_body_long),
    }
}

#[component]
fn EditForm(id: u32) -> impl IntoView {
    let st = expect_context::<St>();
    let i18n = use_i18n();
    let issue = st.issues.with_untracked(|v| v[id as usize - 1].clone());
    let title = RwSignal::new(issue.raw.title.clone());
    let tags = RwSignal::new(issue.raw.tags.join(" "));
    let body = RwSignal::new(issue.raw.body.clone());
    let prio = RwSignal::new(issue.raw.priority);
    let assignee = RwSignal::new(issue.raw.assignee.clone());
    let people = st.issues.with_untracked(|v| people(v));
    let te = move || title_err(&title.read());
    let ge = move || tags_err(&tags.read());
    let be = move || body_err(&body.read());
    let valid = move || te().is_none() && ge().is_none() && be().is_none();
    let tlen = move || title.read().chars().count();
    view! {
        <div class="form fade">
            <label class="l" for="f-title" style="top: 12px">{t!(i18n, field_title)}</label>
            <input class="f" id="f-title" style="top: 40px; height: 40px" prop:value=move || title.get()
                aria-invalid=move || te().is_some().to_string() aria-describedby="e-title"
                on:input=move |e| title.set(event_target_value(&e)) />
            <div class="err" id="e-title" style="top: 84px">
                <span>{move || te().map(|e| err_text(i18n, e))}</span>
                {move || (tlen() > 100).then(|| view! { <span class="counter">{format!("{}/120", tlen())}</span> })}
            </div>
            <label class="l" for="f-tags" style="top: 108px">{t!(i18n, field_tags)}</label>
            <input class="f" id="f-tags" style="top: 130px; height: 40px" prop:value=move || tags.get()
                aria-invalid=move || ge().is_some().to_string() aria-describedby="e-tags"
                on:input=move |e| tags.set(event_target_value(&e)) />
            <div class="err" id="e-tags" style="top: 174px">{move || ge().map(|e| err_text(i18n, e))}</div>
            <textarea class="f" id="f-body" style="top: 200px; height: 320px" prop:value=move || body.get()
                aria-label=move || t_string!(i18n, field_body) placeholder=move || t_string!(i18n, field_body)
                aria-invalid=move || be().is_some().to_string() aria-describedby="e-body"
                on:input=move |e| body.set(event_target_value(&e)) />
            <div class="err" id="e-body" style="top: 522px">{move || be().map(|e| err_text(i18n, e))}</div>
            <select class="f" style="top: 544px; left: 20px" aria-label=move || t_string!(i18n, field_priority)
                on:change=move |e| prio.set(event_target_value(&e).parse().unwrap_or(2))>
                {(0..4u8).map(|p| view! {
                    <option value=p.to_string() selected=move || prio.get() == p>{move || priority_name(i18n, p)}</option>
                }).collect_view()}
            </select>
            <select class="f" style="top: 544px; left: 160px; width: 170px" aria-label=move || t_string!(i18n, field_assignee)
                on:change=move |e| assignee.set(event_target_value(&e))>
                <option value="" selected=move || assignee.read().is_empty()>{t!(i18n, nobody)}</option>
                {people.into_iter().map(|p| {
                    let (q, v) = (p.clone(), p.clone());
                    view! { <option value=v selected=move || *assignee.read() == q>{p}</option> }
                }).collect_view()}
            </select>
            <button class="btn" style="top: 544px; left: 340px" on:click=move |_| set_tab(st, Tab::Conversation)>{t!(i18n, cancel)}</button>
            <button class="btn primary" style="top: 544px; left: 446px" disabled=move || !valid()
                on:click=move |_| {
                    let (t, g, b, p, a) = (title.get_untracked().trim().to_string(), tags.get_untracked(), body.get_untracked(), prio.get_untracked(), assignee.get_untracked());
                    change_issue(st, id, move |r| {
                        r.title = t; r.tags = g.split_whitespace().map(str::to_string).collect(); r.body = b;
                        r.priority = p; r.assignee = a; r.updated = iso_now();
                    });
                    set_tab(st, Tab::Conversation);
                    if let Some(el) = by_id("listbox") { el.set_scroll_top(0); }
                    st.scroll.set(0.0);
                }>{t!(i18n, save)}</button>
        </div>
    }
}

#[component]
fn Insights() -> impl IntoView {
    let st = expect_context::<St>();
    let i18n = use_i18n();
    let (x0, base, topy, slot) = (48.0_f64, 262.0_f64, 36.0_f64, 40.0_f64);
    view! {
        <div class="insights fade">
            <h2>{t!(i18n, chart_title)}</h2>
            {move || {
                let ja = is_ja(i18n);
                let (cw, days, c) = st.issues.with(|iss| st.view.with(|v| {
                    let (cw, days) = weekly(iss, v);
                    (cw, days, counts(iss, v))
                }));
                let max = nice_max(*cw.iter().max().unwrap_or(&1));
                let bars = (0..12usize).map(|k| {
                    let h = (base - topy) * cw[k] as f64 / max as f64;
                    let cx = x0 + slot * k as f64 + slot / 2.0 + 4.0;
                    view! {
                        <g>
                            <rect class="bar" x=cx - 14.0 y=base - h width="28" height=h rx="3" />
                            <text x=cx y=base - h - 6.0 text-anchor="middle">{fmt_num(cw[k] as i64)}</text>
                            <text class="ax" x=cx y=base + 16.0 text-anchor="middle">{fmt_week(days[k], ja)}</text>
                        </g>
                    }
                }).collect_view();
                view! {
                    <svg width="540" height="290" viewBox="0 0 540 290" role="img" aria-label=t_string!(i18n, chart_title)>
                        <line x1=x0 x2="538" y1=topy y2=topy stroke="var(--line)" />
                        <text class="ax" x=x0 - 6.0 y=topy + 4.0 text-anchor="end">{fmt_num(max as i64)}</text>
                        <line x1=x0 x2="538" y1=base y2=base stroke="var(--muted)" />
                        {bars}
                    </svg>
                    <p>{t!(i18n, sum_status, open = fmt_num(c.open as i64), closed = fmt_num(c.closed as i64))}</p>
                    <p>{t!(i18n, sum_priority, p0 = fmt_num(c.priority[0] as i64), p1 = fmt_num(c.priority[1] as i64),
                        p2 = fmt_num(c.priority[2] as i64), p3 = fmt_num(c.priority[3] as i64))}</p>
                }
            }}
        </div>
    }
}

#[component]
fn SettingsDialog() -> impl IntoView {
    let st = expect_context::<St>();
    let i18n = use_i18n();
    let theme_opt = move |th: Theme, label: Box<dyn Fn() -> &'static str + Send + Sync>| view! {
        <label>
            <input type="radio" name="theme" prop:checked=move || st.theme.get() == th on:change=move |_| st.theme.set(th) />
            {move || label()}
        </label>
    };
    view! {
        <dialog id="settings" aria-labelledby="settings-h">
            <h1 id="settings-h">{t!(i18n, settings)}</h1>
            <div class="grp" style="top: 64px">
                <div class="h">{t!(i18n, language)}</div>
                <div class="opts" role="radiogroup" aria-label=move || t_string!(i18n, language)>
                    <label><input type="radio" name="lang" prop:checked=move || !is_ja(i18n)
                        on:change=move |_| i18n.set_locale(Locale::en) />"English"</label>
                    <label><input type="radio" name="lang" prop:checked=move || is_ja(i18n)
                        on:change=move |_| i18n.set_locale(Locale::ja) />"日本語"</label>
                </div>
            </div>
            <div class="grp" style="top: 136px">
                <div class="h">{t!(i18n, theme)}</div>
                <div class="opts" role="radiogroup" aria-label=move || t_string!(i18n, theme)>
                    {theme_opt(Theme::Light, Box::new(move || t_string!(i18n, light)))}
                    {theme_opt(Theme::Dark, Box::new(move || t_string!(i18n, dark)))}
                    {theme_opt(Theme::System, Box::new(move || t_string!(i18n, system)))}
                </div>
            </div>
            <div class="grp" style="top: 208px">
                <div class="h">{t!(i18n, motion)}</div>
                <div class="opts">
                    <label style="width: 200px">
                        <input type="checkbox" prop:checked=move || st.reduce.get()
                            on:change=move |e| st.reduce.set(event_target_checked(&e)) />
                        {t!(i18n, reduce)}
                    </label>
                </div>
            </div>
            <button class="btn" style="left: 370px; top: 312px" on:click=move |_| {
                if let Some(d) = by_id("settings").and_then(|e| e.dyn_into::<web_sys::HtmlDialogElement>().ok()) { d.close(); }
            }>{t!(i18n, close)}</button>
        </dialog>
    }
}
