mod model;

use gpui_kit::component::{
    self,
    button::{Button, ButtonVariants as _},
    chart::BarChart,
    checkbox::Checkbox,
    h_flex,
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    radio::Radio,
    select::{Select, SelectEvent, SelectState},
    v_flex, v_virtual_list, ActiveTheme as _, IconName, IndexPath, Sizable as _, StyledExt as _,
    Theme, ThemeMode, VirtualListScrollHandle, WindowExt as _,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::component::Disableable as _;
use gpui_kit::*;
use model::*;
use rust_i18n::t;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

rust_i18n::i18n!("locales", fallback = "en");

const ROW_H: f32 = 64.0;
const LIST_W: f32 = 480.0;
const ANIM_MS: f32 = 200.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Conversation,
    Edit,
    Insights,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    En,
    Ja,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThemePref {
    Light,
    Dark,
    System,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RowKind {
    Insert,
    Remove,
}

/// A row that is growing in or shrinking out, with the clock that drives it.
#[derive(Clone, Copy)]
struct RowAnim {
    id: u32,
    kind: RowKind,
    start: Instant,
}

/// A fade/slide that restarts when `start` is reset.
#[derive(Clone, Copy)]
struct Clock {
    start: Instant,
    ms: f32,
}

impl Clock {
    fn new(ms: f32) -> Self {
        Self { start: Instant::now(), ms }
    }
    fn progress(&self) -> f32 {
        (self.start.elapsed().as_secs_f32() * 1000.0 / self.ms).clamp(0.0, 1.0)
    }
    fn running(&self) -> bool {
        self.progress() < 1.0
    }
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t)
}

struct Inbox {
    issues: Vec<Issue>,
    tags: Vec<String>,
    people: Vec<String>,
    order: Vec<u32>,
    view: Vec<u32>,
    sizes: Rc<Vec<Size<Pixels>>>,
    filter: Filter,
    sort: Sort,
    words: Vec<String>,
    selected: Option<u32>,
    tab: Tab,
    lang: Lang,
    theme_pref: ThemePref,
    reduce_motion: bool,
    row_anim: Option<RowAnim>,
    detail_clock: Clock,
    tab_clock: Clock,
    tab_dx: f32,

    search: Entity<InputState>,
    sort_sel: Entity<SelectState<Vec<SharedString>>>,
    title_in: Entity<InputState>,
    tags_in: Entity<InputState>,
    body_in: Entity<TextareaState>,
    prio_sel: Entity<SelectState<Vec<SharedString>>>,
    assignee_sel: Entity<SelectState<Vec<SharedString>>>,
    form_for: Option<u32>,

    scroll: VirtualListScrollHandle,
    list_focus: FocusHandle,
    settings_focus: FocusHandle,
    _subs: Vec<Subscription>,
}

fn load_issues(dir: &std::path::Path) -> anyhow::Result<Vec<Issue>> {
    let bytes = std::fs::read(dir.join("issues.json"))?;
    let raw: Vec<Raw> = serde_json::from_slice(&bytes)?;
    Ok(raw.into_iter().map(|r| Issue::from_raw(r, dir)).collect())
}

fn sort_titles() -> Vec<SharedString> {
    vec![
        t!("sort.updated").to_string().into(),
        t!("sort.created").to_string().into(),
        t!("sort.priority").to_string().into(),
        t!("sort.title").to_string().into(),
    ]
}

fn prio_titles() -> Vec<SharedString> {
    ["priority.0", "priority.1", "priority.2", "priority.3"]
        .iter()
        .map(|k| SharedString::from(rust_i18n::t!(*k).to_string()))
        .collect()
}

impl Inbox {
    fn new(issues: Vec<Issue>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tags = tag_list(&issues);
        let people = people(&issues);
        let order = sort_order(&issues, Sort::Updated);
        let search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("search.placeholder").to_string())
                .clean_on_escape()
        });
        let sort_sel = cx.new(|cx| SelectState::new(sort_titles(), Some(IndexPath::default()), window, cx));
        let title_in = cx.new(|cx| InputState::new(window, cx));
        let tags_in = cx.new(|cx| InputState::new(window, cx));
        let body_in = cx.new(|cx| TextareaState::new(window, cx).auto_grow(1, 1).placeholder(""));
        let prio_sel = cx.new(|cx| SelectState::new(prio_titles(), Some(IndexPath::default().row(2)), window, cx));
        let mut names: Vec<SharedString> = vec![t!("nobody").to_string().into()];
        names.extend(people.iter().cloned().map(SharedString::from));
        let assignee_sel = cx.new(|cx| SelectState::new(names, Some(IndexPath::default()), window, cx));

        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(&search, window, |this, state, ev: &InputEvent, _w, cx| {
            if matches!(ev, InputEvent::Change) {
                this.words = query_words(&state.read(cx).value());
                this.rebuild_view(None);
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&sort_sel, window, |this, state, _ev: &SelectEvent<Vec<SharedString>>, _w, cx| {
            let ix = state.read(cx).selected_index(cx).map(|i| i.row).unwrap_or(0);
            this.sort = SORTS[ix.min(3)];
            this.order = sort_order(&this.issues, this.sort);
            this.rebuild_view(None);
            this.reveal_selected();
            cx.notify();
        }));
        subs.push(cx.subscribe_in(&title_in, window, |_, _, ev: &InputEvent, _w, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&tags_in, window, |_, _, ev: &InputEvent, _w, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&body_in, window, |_, _, ev: &InputEvent, _w, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));

        let reduce_motion = cx.reduce_motion();
        // GPUI's own reduced-motion flag snaps every animation, which SPEC §7
        // forbids ("never snaps everything"); the app keeps its own flag and
        // leaves GPUI's off.
        cx.set_reduce_motion(false);

        let mut me = Self {
            issues,
            tags,
            people,
            order,
            view: Vec::new(),
            sizes: Rc::new(Vec::new()),
            filter: Filter::Inbox,
            sort: Sort::Updated,
            words: Vec::new(),
            selected: None,
            tab: Tab::Conversation,
            lang: Lang::En,
            theme_pref: ThemePref::System,
            reduce_motion,
            row_anim: None,
            detail_clock: Clock::new(120.0),
            tab_clock: Clock::new(180.0),
            tab_dx: 0.0,
            search,
            sort_sel,
            title_in,
            tags_in,
            body_in,
            prio_sel,
            assignee_sel,
            form_for: None,
            scroll: VirtualListScrollHandle::new(),
            list_focus: cx.focus_handle().tab_stop(true),
            settings_focus: cx.focus_handle(),
            _subs: subs,
        };
        me.detail_clock.start -= Duration::from_secs(5);
        me.tab_clock.start -= Duration::from_secs(5);
        me.rebuild_view(None);
        me
    }

    // ---- model ---------------------------------------------------------

    fn issue(&self, id: u32) -> &Issue {
        &self.issues[id as usize - 1]
    }

    /// Filter + search over the sorted order. `keep` is a row that no longer
    /// matches but is still animating out.
    fn rebuild_view(&mut self, keep: Option<u32>) {
        let keep = keep.or(match self.row_anim {
            Some(a) if a.kind == RowKind::Remove => Some(a.id),
            _ => None,
        });
        let (filter, tags, words) = (self.filter, &self.tags, &self.words);
        self.view = self
            .order
            .iter()
            .copied()
            .filter(|&ix| {
                let i = &self.issues[ix as usize];
                Some(i.id) == keep || (matches_filter(i, filter, tags) && matches_query(i, words))
            })
            .collect();
        self.rebuild_sizes();
    }

    fn rebuild_sizes(&mut self) {
        let anim = self.row_anim;
        let p = anim.map(|a| ease_out((a.start.elapsed().as_secs_f32() * 1000.0 / ANIM_MS).min(1.0)));
        let reduce = self.reduce_motion;
        let sizes: Vec<Size<Pixels>> = self
            .view
            .iter()
            .map(|&ix| {
                let mut h = ROW_H;
                if let (Some(a), Some(p)) = (anim, p) {
                    if self.issues[ix as usize].id == a.id && !reduce {
                        h = match a.kind {
                            RowKind::Insert => ROW_H * p,
                            RowKind::Remove => ROW_H * (1.0 - p),
                        };
                    }
                }
                size(px(LIST_W), px(h))
            })
            .collect();
        self.sizes = Rc::new(sizes);
    }

    fn view_pos(&self, id: u32) -> Option<usize> {
        self.view.iter().position(|&ix| ix + 1 == id)
    }

    fn reveal_selected(&self) {
        if let Some(p) = self.selected.and_then(|id| self.view_pos(id)) {
            self.scroll.scroll_to_item(p, ScrollStrategy::Nearest);
        }
    }

    fn select(&mut self, id: Option<u32>, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected != id {
            self.selected = id;
            self.detail_clock = Clock::new(120.0);
            if self.tab == Tab::Edit {
                self.load_form(window, cx);
            }
        }
        self.reveal_selected();
        cx.notify();
    }

    fn move_selection(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        if self.view.is_empty() {
            return;
        }
        let cur = self.selected.and_then(|id| self.view_pos(id));
        let next = match cur {
            Some(p) => (p as isize + delta).clamp(0, self.view.len() as isize - 1) as usize,
            None if delta < 0 => self.view.len() - 1,
            None => 0,
        };
        let id = self.view[next] + 1;
        self.select(Some(id), window, cx);
    }

    fn count_text(&self) -> String {
        let n = self.view.len();
        if n == 1 {
            t!("count.one").to_string()
        } else {
            t!("count.other", n = group_thousands(n as i64)).to_string()
        }
    }

    fn set_filter(&mut self, f: Filter, cx: &mut Context<Self>) {
        self.filter = f;
        self.rebuild_view(None);
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn set_tab(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab == tab {
            return;
        }
        let rank = |t: Tab| match t {
            Tab::Conversation => 0,
            Tab::Edit => 1,
            Tab::Insights => 2,
        };
        // The new panel comes in from the side of its tab.
        self.tab_dx = if rank(tab) > rank(self.tab) { 24.0 } else { -24.0 };
        self.tab_clock = Clock::new(180.0);
        self.tab = tab;
        if tab == Tab::Edit {
            self.load_form(window, cx);
        }
        cx.notify();
    }

    fn load_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected else { return };
        let i = self.issue(id).clone();
        self.title_in.update(cx, |s, cx| s.set_value(i.title.clone(), window, cx));
        self.tags_in.update(cx, |s, cx| s.set_value(i.tags.join(" "), window, cx));
        self.body_in.update(cx, |s, cx| s.set_value(i.body.clone(), window, cx));
        self.prio_sel.update(cx, |s, cx| {
            s.set_selected_index(Some(IndexPath::default().row(i.priority as usize)), window, cx)
        });
        let row = self.people.iter().position(|p| *p == i.assignee).map(|p| p + 1).unwrap_or(0);
        self.assignee_sel
            .update(cx, |s, cx| s.set_selected_index(Some(IndexPath::default().row(row)), window, cx));
        self.form_for = Some(id);
    }

    fn form_errors(&self, cx: &App) -> (Option<String>, Option<String>, Option<String>, usize) {
        let title = self.title_in.read(cx).value();
        let n = title.chars().count();
        let e_title = if title.trim().is_empty() {
            Some(t!("err.title.required").to_string())
        } else if n > 120 {
            Some(t!("err.title.long").to_string())
        } else {
            None
        };
        let tags_text = self.tags_in.read(cx).value();
        let words: Vec<&str> = tags_text.split_whitespace().collect();
        let e_tags = if words
            .iter()
            .any(|w| w.is_empty() || !w.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
        {
            Some(t!("err.tags").to_string())
        } else if words.len() > 6 {
            Some(t!("err.tags.many").to_string())
        } else {
            None
        };
        let e_body = if self.body_in.read(cx).value().chars().count() > 10_000 {
            Some(t!("err.body.long").to_string())
        } else {
            None
        };
        (e_title, e_tags, e_body, n)
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.form_for.or(self.selected) else { return };
        let title = self.title_in.read(cx).value().trim().to_string();
        let tags: Vec<String> = self.tags_in.read(cx).value().split_whitespace().map(String::from).collect();
        let body = self.body_in.read(cx).value().to_string();
        let prio = self.prio_sel.read(cx).selected_index(cx).map(|i| i.row).unwrap_or(2) as u8;
        let arow = self.assignee_sel.read(cx).selected_index(cx).map(|i| i.row).unwrap_or(0);
        let assignee = if arow == 0 { String::new() } else { self.people[arow - 1].clone() };
        let i = &mut self.issues[id as usize - 1];
        i.title = title;
        i.tags = tags;
        i.body = body;
        i.priority = prio;
        i.assignee = assignee;
        i.updated = NOW;
        i.reindex();
        self.order = sort_order(&self.issues, self.sort);
        self.rebuild_view(None);
        self.tab = Tab::Conversation;
        self.tab_dx = -24.0;
        self.tab_clock = Clock::new(180.0);
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        self.reveal_selected();
        cx.notify();
        let _ = window;
    }

    fn toggle_status(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected else { return };
        let was_visible = self.view_pos(id);
        let i = &mut self.issues[id as usize - 1];
        i.open = !i.open;
        // The row leaves the view when it no longer matches: animate that.
        let still = matches_filter(&self.issues[id as usize - 1], self.filter, &self.tags);
        if !still {
            let next = was_visible
                .and_then(|p| self.view.get(p + 1).or_else(|| p.checked_sub(1).and_then(|q| self.view.get(q))))
                .map(|ix| ix + 1);
            self.row_anim = Some(RowAnim { id, kind: RowKind::Remove, start: Instant::now() });
            self.rebuild_view(Some(id));
            self.selected = next;
            self.detail_clock = Clock::new(120.0);
        } else {
            self.rebuild_view(None);
        }
        let _ = window;
        cx.notify();
    }

    fn new_issue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.issues.len() as u32 + 1;
        let mut i = Issue {
            id,
            key: format!("INB-{id}"),
            title: "Untitled issue".into(),
            author: ME.into(),
            avatar: self.issues.iter().find(|x| x.author == ME).map(|x| x.avatar.clone()).unwrap_or_default(),
            assignee: String::new(),
            open: true,
            priority: 2,
            tags: vec![],
            starred: false,
            comments: 0,
            created: NOW,
            updated: NOW,
            body: String::new(),
            hay: String::new(),
            sort_key: String::new(),
        };
        i.reindex();
        self.issues.push(i);
        // DECISION: a new record clears the search and the filter, so the row
        // it animates in as is on screen.
        self.words.clear();
        self.search.update(cx, |s, cx| s.set_value("", window, cx));
        self.filter = Filter::Inbox;
        self.order = sort_order(&self.issues, self.sort);
        self.row_anim = Some(RowAnim { id, kind: RowKind::Insert, start: Instant::now() });
        self.rebuild_view(None);
        self.selected = Some(id);
        self.detail_clock = Clock::new(120.0);
        self.tab = Tab::Edit;
        self.tab_dx = 24.0;
        self.tab_clock = Clock::new(180.0);
        self.load_form(window, cx);
        self.scroll.scroll_to_item(self.view_pos(id).unwrap_or(0), ScrollStrategy::Nearest);
        cx.notify();
    }

    fn set_lang(&mut self, lang: Lang, window: &mut Window, cx: &mut Context<Self>) {
        self.lang = lang;
        component::set_locale(if lang == Lang::Ja { "ja" } else { "en" });
        let (sel, prio, who) = (self.sort_sel.clone(), self.prio_sel.clone(), self.assignee_sel.clone());
        sel.update(cx, |s, cx| s.set_items(sort_titles(), window, cx));
        prio.update(cx, |s, cx| s.set_items(prio_titles(), window, cx));
        let mut names: Vec<SharedString> = vec![t!("nobody").to_string().into()];
        names.extend(self.people.iter().cloned().map(SharedString::from));
        who.update(cx, |s, cx| s.set_items(names, window, cx));
        let ix = SORTS.iter().position(|s| *s == self.sort).unwrap_or(0);
        sel.update(cx, |s, cx| s.set_selected_index(Some(IndexPath::default().row(ix)), window, cx));
        self.load_form_if_open(window, cx);
        self.search.update(cx, |s, cx| s.set_placeholder(t!("search.placeholder").to_string(), window, cx));
        cx.refresh_windows();
        cx.notify();
    }

    fn load_form_if_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab == Tab::Edit {
            self.load_form(window, cx);
        }
    }

    fn set_theme(&mut self, pref: ThemePref, window: &mut Window, cx: &mut Context<Self>) {
        self.theme_pref = pref;
        match pref {
            ThemePref::Light => Theme::change(ThemeMode::Light, Some(window), cx),
            ThemePref::Dark => Theme::change(ThemeMode::Dark, Some(window), cx),
            ThemePref::System => Theme::sync_system_appearance(Some(window), cx),
        }
        cx.refresh_windows();
        cx.notify();
    }

    // ---- formatting ----------------------------------------------------

    fn date_text(&self, ts: i64) -> String {
        let (y, m, d) = civil_from_days(ts.div_euclid(86_400));
        match self.lang {
            Lang::Ja => format!("{y}年{m}月{d}日"),
            Lang::En => {
                const M: [&str; 12] =
                    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
                format!("{} {d}, {y}", M[(m - 1) as usize])
            }
        }
    }

    fn ago_text(&self, ts: i64) -> String {
        let s = (NOW - ts).max(0);
        let (h, d) = (s / 3600, s / 86_400);
        if d >= 2 {
            t!("ago.days", n = d).to_string()
        } else if d == 1 {
            t!("ago.day").to_string()
        } else if h >= 2 {
            t!("ago.hours", n = h).to_string()
        } else if h == 1 {
            t!("ago.hour").to_string()
        } else {
            t!("ago.now").to_string()
        }
    }

    // ---- views ---------------------------------------------------------

    fn nav_row(&self, id: &'static str, label: String, f: Filter, cx: &mut Context<Self>) -> impl IntoElement {
        let active = self.filter == f;
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(label.clone())
            .aria_selected(active)
            .h(px(40.))
            .w_full()
            .px_4()
            .flex()
            .items_center()
            .cursor_pointer()
            .text_sm()
            .when(active, |d| {
                d.bg(cx.theme().sidebar_accent)
                    .text_color(cx.theme().sidebar_accent_foreground)
                    .font_semibold()
            })
            .hover(|d| d.bg(cx.theme().sidebar_accent))
            .child(label)
            .on_click(cx.listener(move |this, _, _, cx| this.set_filter(f, cx)))
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut tag_rows = Vec::new();
        for (k, tag) in self.tags.iter().enumerate() {
            tag_rows.push(
                self.nav_row(Box::leak(format!("tag-{k}").into_boxed_str()), tag.clone(), Filter::Tag(k), cx)
                    .into_any_element(),
            );
        }
        v_flex()
            .absolute()
            .left_0()
            .top_0()
            .w(px(220.))
            .h(px(800.))
            .bg(cx.theme().sidebar)
            .text_color(cx.theme().sidebar_foreground)
            .border_r_1()
            .border_color(cx.theme().sidebar_border)
            .child(
                div()
                    .id("app-title")
                    .role(Role::Heading)
                    .aria_level(1)
                    .aria_label(t!("app.title").to_string())
                    .h(px(56.))
                    .px_4()
                    .flex()
                    .items_center()
                    .text_xl()
                    .font_semibold()
                    .child(t!("app.title").to_string()),
            )
            .child(self.nav_row("nav-inbox", t!("nav.inbox").to_string(), Filter::Inbox, cx))
            .child(self.nav_row("nav-assigned", t!("nav.assigned").to_string(), Filter::Assigned, cx))
            .child(self.nav_row("nav-starred", t!("nav.starred").to_string(), Filter::Starred, cx))
            .child(self.nav_row("nav-closed", t!("nav.closed").to_string(), Filter::Closed, cx))
            .child(
                div()
                    .px_4()
                    .h(px(32.))
                    .flex()
                    .items_center()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(t!("nav.labels").to_string()),
            )
            .child(
                div()
                    .id("tags-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(tag_rows),
            )
            .child(
                div()
                    .h(px(56.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Button::new("settings")
                            .ghost()
                            .icon(IconName::Settings)
                            .label(t!("settings").to_string())
                            .track_focus(&self.settings_focus)
                            .on_click(cx.listener(|this, _, window, cx| this.open_settings(window, cx))),
                    ),
            )
    }

    fn topbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        div()
            .absolute()
            .left(px(220.))
            .top_0()
            .w(px(1060.))
            .h(px(56.))
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                div()
                    .absolute()
                    .left(px(16.))
                    .top(px(12.))
                    .w(px(400.))
                    .h(px(32.))
                    .child(Input::new(&self.search).cleanable(true).aria_label(t!("search.placeholder").to_string())),
            )
            .child(
                div().absolute().left(px(452.)).top(px(12.)).w(px(120.)).h(px(32.)).child(
                    Select::new(&self.sort_sel).accessibility_label(t!("sort.label").to_string()).small(),
                ),
            )
            .child(
                div().absolute().left(px(608.)).top(px(12.)).w(px(120.)).h(px(32.)).child(
                    Button::new("new")
                        .primary()
                        .small()
                        .w_full()
                        .label(t!("new").to_string())
                        .on_click(cx.listener(|this, _, window, cx| this.new_issue(window, cx))),
                ),
            )
            .child(
                div().absolute().left(px(1006.)).top(px(12.)).w(px(32.)).h(px(32.)).child(
                    Button::new("theme")
                        .ghost()
                        .icon(if dark { IconName::Sun } else { IconName::Moon })
                        .accessibility_label(t!("theme").to_string())
                        .on_click(cx.listener(|this, _, window, cx| {
                            let dark = cx.theme().is_dark();
                            this.set_theme(if dark { ThemePref::Light } else { ThemePref::Dark }, window, cx)
                        })),
                ),
            )
    }

    fn row(&self, pos: usize, cx: &mut Context<Self>) -> AnyElement {
        let ix = self.view[pos] as usize;
        let i = &self.issues[ix];
        let id = i.id;
        let selected = self.selected == Some(id);
        let (h, alpha) = match self.row_anim {
            Some(a) if a.id == id => {
                let p = ease_out((a.start.elapsed().as_secs_f32() * 1000.0 / ANIM_MS).min(1.0));
                let alpha = if a.kind == RowKind::Insert { p } else { 1.0 - p };
                let h = if self.reduce_motion { ROW_H } else { self.sizes[pos].height.as_f32() };
                (h, alpha)
            }
            _ => (ROW_H, 1.0),
        };
        let prio_color = match i.priority {
            0 => cx.theme().danger,
            1 => cx.theme().warning,
            2 => cx.theme().info,
            _ => cx.theme().muted_foreground,
        };
        let chips = i.tags.iter().take(3).map(|t| {
            div()
                .px_1p5()
                .rounded(px(4.))
                .bg(cx.theme().muted)
                .text_color(cx.theme().muted_foreground)
                .text_size(px(11.))
                .child(t.clone())
        });
        let row = h_flex()
            .id(("row", id as usize))
            .role(Role::ListItem)
            .aria_label(format!("{}, {} {}", i.title, i.author, self.ago_text(i.created)))
            .aria_selected(selected)
            .aria_position_in_set(pos + 1)
            .aria_size_of_set(self.view.len())
            .h(px(h))
            .w(px(LIST_W))
            .overflow_hidden()
            .items_start()
            .child(
                h_flex()
                    .h(px(ROW_H))
                    .w_full()
                    .flex_none()
                    .px_3()
                    .gap_3()
                    .items_center()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .when(selected, |d| d.bg(cx.theme().list_active))
                    .hover(|d| d.bg(cx.theme().list_hover))
                    .cursor_pointer()
                    .child(
                        div()
                            .size(px(32.))
                            .flex_none()
                            .rounded_full()
                            .overflow_hidden()
                            .child(img(i.avatar.clone()).size(px(32.)).object_fit(ObjectFit::Cover)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_medium()
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(i.title.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(format!("{} · {} · {}", i.key, i.author, self.ago_text(i.created))),
                            ),
                    )
                    .child(
                        v_flex()
                            .flex_none()
                            .items_end()
                            .gap_1()
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .items_center()
                                    .child(div().size(px(8.)).rounded_full().bg(prio_color))
                                    .when(i.starred, |d| {
                                        d.child(
                                            component::Icon::new(IconName::Star)
                                                .size_3()
                                                .text_color(cx.theme().warning),
                                        )
                                    })
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(format!("{}", i.comments)),
                                    ),
                            )
                            .child(h_flex().gap_1().children(chips)),
                    ),
            )
            .opacity(alpha)
            .on_click(cx.listener(move |this, _, window, cx| {
                window.focus(&this.list_focus, cx);
                this.select(Some(id), window, cx);
            }));
        row.into_any_element()
    }

    fn list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let body = if self.view.is_empty() {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(cx.theme().muted_foreground)
                .child(t!("empty").to_string())
                .into_any_element()
        } else {
            v_virtual_list(cx.entity().clone(), "issues", self.sizes.clone(), |this, range, _window, cx| {
                range.map(|pos| this.row(pos, cx)).collect()
            })
            .track_scroll(&self.scroll)
            .into_any_element()
        };
        v_flex()
            .id("list")
            .role(Role::List)
            .aria_label(self.count_text())
            .absolute()
            .left(px(220.))
            .top(px(56.))
            .w(px(LIST_W))
            .h(px(744.))
            .border_r_1()
            .border_color(cx.theme().border)
            .track_focus(&self.list_focus)
            .key_context("IssueList")
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                let k = ev.keystroke.key.as_str();
                let d: Option<isize> = match k {
                    "down" => Some(1),
                    "up" => Some(-1),
                    "pagedown" => Some(10),
                    "pageup" => Some(-10),
                    "home" => Some(-(this.view.len() as isize)),
                    "end" => Some(this.view.len() as isize),
                    _ => None,
                };
                if let Some(d) = d {
                    this.move_selection(d, window, cx);
                    cx.stop_propagation();
                } else if k == "enter" {
                    this.reveal_selected();
                }
            }))
            .child(
                div()
                    .h(px(32.))
                    .flex_none()
                    .px_4()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(self.count_text())
                    .child(match self.sort {
                        Sort::Updated => t!("sort.updated").to_string(),
                        Sort::Created => t!("sort.created").to_string(),
                        Sort::Priority => t!("sort.priority").to_string(),
                        Sort::Title => t!("sort.title").to_string(),
                    }),
            )
            .child(div().flex_1().min_h_0().child(body))
    }

    fn tab_button(&self, id: &'static str, tab: Tab, label: String, cx: &mut Context<Self>) -> impl IntoElement {
        let active = self.tab == tab;
        div()
            .id(id)
            .role(Role::Tab)
            .aria_label(label.clone())
            .aria_selected(active)
            .w(px(160.))
            .h(px(44.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_sm()
            .border_b_2()
            .border_color(if active { cx.theme().primary } else { gpui_kit::transparent_black() })
            .text_color(if active { cx.theme().foreground } else { cx.theme().muted_foreground })
            .when(active, |d| d.font_semibold())
            .hover(|d| d.bg(cx.theme().muted))
            .child(label)
            .on_click(cx.listener(move |this, _, window, cx| this.set_tab(tab, window, cx)))
    }

    fn detail(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut root = div()
            .absolute()
            .left(px(700.))
            .top(px(56.))
            .w(px(580.))
            .h(px(744.))
            .child(
                h_flex()
                    .h(px(44.))
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(self.tab_button("tab-conv", Tab::Conversation, t!("tab.conversation").to_string(), cx))
                    .child(self.tab_button("tab-edit", Tab::Edit, t!("tab.edit").to_string(), cx))
                    .child(self.tab_button("tab-ins", Tab::Insights, t!("tab.insights").to_string(), cx)),
            );
        if self.selected.is_none() {
            return root.child(
                div()
                    .absolute()
                    .top(px(44.))
                    .left_0()
                    .w_full()
                    .h(px(700.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(cx.theme().muted_foreground)
                    .child(t!("select").to_string()),
            );
        }
        // Tab panel: slide 24 px and fade in; under reduced motion, only the fade.
        let tp = ease_out(self.tab_clock.progress());
        let dx = if self.reduce_motion { 0.0 } else { self.tab_dx * (1.0 - tp) };
        let dp = self.detail_clock.progress();
        if self.tab_clock.running() || self.detail_clock.running() {
            window.request_animation_frame();
        }
        let panel = match self.tab {
            Tab::Conversation => self.conversation(cx).into_any_element(),
            Tab::Edit => self.edit_form(cx).into_any_element(),
            Tab::Insights => self.insights(cx).into_any_element(),
        };
        root = root.child(
            div()
                .absolute()
                .top(px(44.))
                .left(px(dx))
                .w_full()
                .h(px(700.))
                .opacity(tp.min(1.0) * dp.max(0.0).min(1.0).max(if self.detail_clock.running() { 0.0 } else { 1.0 }))
                .child(panel),
        );
        root
    }

    fn conversation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let i = self.issue(self.selected.unwrap());
        let paragraphs = i.body.split("\n\n").map(|p| {
            div()
                .max_w(px(680.))
                .text_sm()
                .line_height(relative(1.4))
                .child(p.to_string())
        });
        let pill_bg = if i.open { cx.theme().success } else { cx.theme().muted };
        let pill_fg = if i.open { cx.theme().success_foreground } else { cx.theme().muted_foreground };
        div()
            .size_full()
            .child(
                div()
                    .id("issue-title")
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(i.title.clone())
                    .absolute()
                    .left(px(20.))
                    .top(px(8.))
                    .w(px(400.))
                    .text_size(px(20.))
                    .font_semibold()
                    .child(i.title.clone()),
            )
            .child(
                div().absolute().right(px(20.)).top(px(16.)).w(px(132.)).child(
                    Button::new("toggle-status")
                        .w_full()
                        .outline()
                        .label(if i.open { t!("action.close").to_string() } else { t!("action.reopen").to_string() })
                        .on_click(cx.listener(|this, _, window, cx| this.toggle_status(window, cx))),
                ),
            )
            .child(
                v_flex()
                    .id("conv-scroll")
                    .absolute()
                    .left(px(20.))
                    .right(px(20.))
                    .top(px(104.))
                    .bottom(px(8.))
                    .overflow_y_scroll()
                    .gap_3()
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(
                                div()
                                    .size(px(48.))
                                    .flex_none()
                                    .rounded_full()
                                    .overflow_hidden()
                                    .child(img(i.avatar.clone()).size(px(48.)).object_fit(ObjectFit::Cover)),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(div().text_sm().font_medium().child(i.author.clone()))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(format!("{} · {}", self.date_text(i.created), self.ago_text(i.created))),
                                    ),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_full()
                                    .bg(pill_bg)
                                    .text_color(pill_fg)
                                    .text_xs()
                                    .child(if i.open { t!("status.open").to_string() } else { t!("status.closed").to_string() }),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(div().text_xs().text_color(cx.theme().muted_foreground).child(format!(
                                "{}: {}",
                                t!("field.assignee"),
                                if i.assignee.is_empty() { t!("nobody").to_string() } else { i.assignee.clone() }
                            )))
                            .children(i.tags.iter().map(|tg| {
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded(px(4.))
                                    .bg(cx.theme().muted)
                                    .text_color(cx.theme().muted_foreground)
                                    .text_xs()
                                    .child(tg.clone())
                            })),
                    )
                    .child(v_flex().gap_3().children(paragraphs)),
            )
    }

    fn edit_form(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (e_title, e_tags, e_body, n) = self.form_errors(cx);
        let valid = e_title.is_none() && e_tags.is_none() && e_body.is_none();
        let err = |msg: Option<String>, cx: &App| {
            div()
                .h(px(20.))
                .text_xs()
                .text_color(cx.theme().danger)
                .child(msg.unwrap_or_default())
        };
        let label = |s: String, cx: &App| div().text_xs().text_color(cx.theme().muted_foreground).child(s);
        div()
            .size_full()
            // Title (centre y 160 on the window = 104 in this panel)
            .child(
                div().absolute().left(px(20.)).top(px(40.)).w(px(540.)).h(px(40.)).child(
                    Input::new(&self.title_in).aria_label(t!("field.title").to_string()),
                ),
            )
            .child(
                div()
                    .absolute()
                    .left(px(20.))
                    .top(px(84.))
                    .w(px(540.))
                    .child(err(e_title, cx))
                    .when(n > 100, |d| {
                        d.child(
                            div()
                                .absolute()
                                .right_0()
                                .top_0()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(format!("{n}/120")),
                        )
                    }),
            )
            .child(div().absolute().left(px(20.)).top(px(10.)).child(label(t!("field.title").to_string(), cx)))
            .child(div().absolute().left(px(20.)).top(px(108.)).child(label(t!("field.tags").to_string(), cx)))
            .child(
                div().absolute().left(px(20.)).top(px(130.)).w(px(540.)).h(px(40.)).child(
                    Input::new(&self.tags_in).aria_label(t!("field.tags").to_string()),
                ),
            )
            .child(div().absolute().left(px(20.)).top(px(174.)).w(px(540.)).child(err(e_tags, cx)))
            .child(
                div().absolute().left(px(20.)).top(px(200.)).w(px(540.)).h(px(320.)).child(
                    Textarea::new(&self.body_in)
                        .h(px(320.))
                        .aria_label(t!("field.body").to_string()),
                ),
            )
            .child(div().absolute().left(px(20.)).top(px(522.)).w(px(540.)).child(err(e_body, cx)))
            .child(div().absolute().left(px(20.)).top(px(524.)).child(label(t!("field.priority").to_string(), cx)))
            .child(div().absolute().left(px(190.)).top(px(524.)).child(label(t!("field.assignee").to_string(), cx)))
            .child(
                div().absolute().left(px(20.)).top(px(542.)).w(px(160.)).child(
                    Select::new(&self.prio_sel).accessibility_label(t!("field.priority").to_string()),
                ),
            )
            .child(
                div().absolute().left(px(190.)).top(px(542.)).w(px(200.)).child(
                    Select::new(&self.assignee_sel).accessibility_label(t!("field.assignee").to_string()),
                ),
            )
            .child(
                div().absolute().left(px(390.)).top(px(542.)).w(px(100.)).child(
                    Button::new("cancel")
                        .w_full()
                        .label(t!("cancel").to_string())
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.load_form(window, cx);
                            this.tab = Tab::Conversation;
                            this.tab_dx = -24.0;
                            this.tab_clock = Clock::new(180.0);
                            cx.notify();
                        })),
                ),
            )
            .child(
                div().absolute().left(px(496.)).top(px(542.)).w(px(64.)).child(
                    Button::new("save")
                        .primary()
                        .w_full()
                        .disabled(!valid)
                        .label(t!("save").to_string())
                        .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
                ),
            )
    }

    fn insights(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let rows: Vec<&Issue> = self
            .order
            .iter()
            .map(|&ix| &self.issues[ix as usize])
            .filter(|i| matches_filter(i, self.filter, &self.tags) && matches_query(i, &self.words))
            .collect();
        let weeks = weekly(rows.iter().copied());
        let data: Vec<Bar> = weeks
            .iter()
            .map(|&(day, n)| {
                let (_, m, d) = civil_from_days(day);
                Bar {
                    label: if self.lang == Lang::Ja { format!("{m}月{d}日") } else { format!("{m}/{d}") },
                    count: n as f64,
                }
            })
            .collect();
        let open = rows.iter().filter(|i| i.open).count();
        let closed = rows.len() - open;
        let pc = |p: u8| rows.iter().filter(|i| i.priority == p).count();
        v_flex()
            .size_full()
            .p_5()
            .gap_3()
            .child(div().text_sm().font_semibold().child(t!("chart.title").to_string()))
            .child(
                div().h(px(380.)).w_full().child(
                    BarChart::new(data)
                        .band(|d| d.label.clone())
                        .value(|d| d.count)
                        .label(|d| format!("{}", d.count as u32))
                        .fill(|_, _, _, _| Hsla::from(rgb(0x2f6df6)))
                        .appear(false),
                ),
            )
            .child(
                div()
                    .text_sm()
                    .child(t!("chart.status", open = group_thousands(open as i64), closed = group_thousands(closed as i64)).to_string()),
            )
            .child(div().text_sm().child(
                t!(
                    "chart.priority",
                    a = group_thousands(pc(0) as i64),
                    b = group_thousands(pc(1) as i64),
                    c = group_thousands(pc(2) as i64),
                    d = group_thousands(pc(3) as i64)
                )
                .to_string(),
            ))
            .text_color(cx.theme().foreground)
    }

    fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        window.open_dialog(cx, move |dialog, _window, cx| {
            let (lang, theme_pref, reduce) = {
                let t = this.read(cx);
                (t.lang, t.theme_pref, t.reduce_motion)
            };
            let en = this.clone();
            let ja = this.clone();
            let lt = this.clone();
            let dk = this.clone();
            let sy = this.clone();
            let rm = this.clone();
            dialog
                .title(t!("settings").to_string())
                .w(px(480.))
                .h(px(360.))
                .centered()
                .child(
                    v_flex()
                        .gap_2()
                        .child(div().text_sm().text_color(cx.theme().muted_foreground).child(t!("language").to_string()))
                        .child(
                            h_flex()
                                .gap_0()
                                // SPEC §2 pins the radios' centres; the dialog's own
                                // padding puts them 35 px left and 11 px high.
                                .ml(px(35.))
                                .mt(px(11.))
                                .child(
                                    Radio::new("lang-en")
                                        .label("English")
                                        .w(px(100.))
                                        .checked(lang == Lang::En)
                                        .on_change(move |_, window, cx| {
                                            en.update(cx, |t, cx| t.set_lang(Lang::En, window, cx));
                                            window.refresh();
                                        }),
                                )
                                .child(
                                    Radio::new("lang-ja")
                                        .label("日本語")
                                        .w(px(100.))
                                        .checked(lang == Lang::Ja)
                                        .on_change(move |_, window, cx| {
                                            ja.update(cx, |t, cx| t.set_lang(Lang::Ja, window, cx));
                                            window.refresh();
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .mt_3()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child(t!("theme").to_string()),
                        )
                        .child(
                            h_flex()
                                .child(
                                    Radio::new("th-light")
                                        .label(t!("light").to_string())
                                        .w(px(100.))
                                        .checked(theme_pref == ThemePref::Light)
                                        .on_change(move |_, window, cx| {
                                            lt.update(cx, |t, cx| t.set_theme(ThemePref::Light, window, cx));
                                            window.refresh();
                                        }),
                                )
                                .child(
                                    Radio::new("th-dark")
                                        .label(t!("dark").to_string())
                                        .w(px(100.))
                                        .checked(theme_pref == ThemePref::Dark)
                                        .on_change(move |_, window, cx| {
                                            dk.update(cx, |t, cx| t.set_theme(ThemePref::Dark, window, cx));
                                            window.refresh();
                                        }),
                                )
                                .child(
                                    Radio::new("th-system")
                                        .label(t!("system").to_string())
                                        .w(px(100.))
                                        .checked(theme_pref == ThemePref::System)
                                        .on_change(move |_, window, cx| {
                                            sy.update(cx, |t, cx| t.set_theme(ThemePref::System, window, cx));
                                            window.refresh();
                                        }),
                                ),
                        )
                        .child(
                            div().mt(px(37.)).ml(px(45.)).child(
                                Checkbox::new("reduce")
                                    .label(t!("reduce").to_string())
                                    .checked(reduce)
                                    .on_change(move |checked, window, cx| {
                                        let v = *checked;
                                        rm.update(cx, |t, cx| {
                                            t.reduce_motion = v;
                                            cx.notify();
                                        });
                                        window.refresh();
                                    }),
                            ),
                        ),
                )
                .footer(
                    Button::new("close")
                        .label(t!("close").to_string())
                        .on_click(|_, window, cx| window.close_dialog(cx)),
                )
        });
    }
}

#[derive(Clone)]
struct Bar {
    label: String,
    count: f64,
}

impl Render for Inbox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Row animation: tick while it runs, then settle the list.
        if let Some(a) = self.row_anim {
            if a.start.elapsed().as_secs_f32() * 1000.0 >= ANIM_MS {
                self.row_anim = None;
                self.rebuild_view(None);
            } else {
                self.rebuild_sizes();
                window.request_animation_frame();
            }
        }
        div()
            .size(px(1280.))
            .relative()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(self.sidebar(cx))
            .child(self.topbar(cx))
            .child(self.list(cx))
            .child(self.detail(window, cx))
    }
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/data")));
    let issues = load_issues(&dir).expect("issues.json");
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        // SPEC §10: nothing moves when idle. GPUI blinks a focused caret for ever
        // (a full repaint every 500 ms); let it rest, visible, after 3 s.
        Theme::update(cx, |t| {
            t.cursor_blink = gpui_kit::base::input::CursorBlink::default()
                .with_idle_timeout(Duration::from_secs(3));
        });
        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            ..Default::default()
        };
        gpui_kit::open_window(opts, cx, move |window, cx| {
            let view = cx.new(|cx| Inbox::new(issues, window, cx));
            window.focus(&view.read(cx).list_focus.clone(), cx);
            view
        })
        .expect("window");
        cx.activate(true);
    });
}
