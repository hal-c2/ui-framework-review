//! Inbox in Iced 0.14: Elm architecture (State / Message / update / view).
mod data;
mod ui;

rust_i18n::i18n!("locales", fallback = "en");

use data::{Issue, NOW};
use iced::event;
use iced::keyboard::{self, key::Named};
use iced::widget::{image, operation, scrollable, text_editor};
use iced::{Element, Event, Size, Subscription, Task, Theme, window};
use rust_i18n::t;
use std::time::{Duration, Instant};

pub const ROW_H: f32 = 64.0;
pub const LIST_H: f32 = 712.0;
pub const ME: &str = "Ada Okafor";
pub const LIST_ID: &str = "list";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filter {
    Inbox,
    Assigned,
    Starred,
    Closed,
    Tag(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Updated,
    Created,
    Priority,
    Title,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Conversation,
    Edit,
    Insights,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemePref {
    Light,
    Dark,
    System,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ja,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnimKind {
    Insert,
    Remove,
}

pub struct RowAnim {
    pub kind: AnimKind,
    pub pos: usize,
    /// For a removal: the issue that already left the view but is still drawn shrinking.
    pub ghost: Option<usize>,
    pub t0: Instant,
}

pub struct Edit {
    pub id: u32,
    pub title: String,
    pub tags: String,
    pub body: text_editor::Content,
    pub priority: u8,
    pub assignee: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyCmd {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
    Enter,
    Escape,
}

#[derive(Clone, Debug)]
pub enum Message {
    Search(String),
    SearchFocus,
    SearchSubmit,
    SortPicked(Sort),
    FilterPicked(Filter),
    NewIssue,
    ToggleTheme,
    OpenSettings,
    CloseSettings,
    SetLang(Lang),
    SetTheme(ThemePref),
    SetReduce(bool),
    TabPicked(Tab),
    Select(u32),
    Title(String),
    Tags(String),
    Body(text_editor::Action),
    Priority(u8),
    Assignee(String),
    Save,
    Cancel,
    CloseIssue,
    Scrolled(f32),
    Key(KeyCmd),
    Frame(Instant),
    SystemTheme(iced::theme::Mode),
}

pub struct App {
    pub issues: Vec<Issue>,
    pub view: Vec<usize>,
    pub tags: Vec<String>,
    pub people: Vec<String>,
    pub filter: Filter,
    pub sort: Sort,
    pub search: String,
    pub search_focus: bool,
    pub selected: Option<u32>,
    pub tab: Tab,
    pub tab_from: Tab,
    pub tab_t0: Option<Instant>,
    pub sel_t0: Option<Instant>,
    pub edit: Option<Edit>,
    pub lang: Lang,
    pub pref: ThemePref,
    pub system_dark: bool,
    pub toggle_dark: Option<bool>,
    pub reduce: bool,
    pub dlg_open: bool,
    pub dlg_t0: Option<Instant>,
    pub scroll_y: f32,
    pub anim: Option<RowAnim>,
    pub now: Instant,
    pub avatars: Vec<image::Handle>,
    pub chart: [u32; 12],
    pub open_n: usize,
    pub closed_n: usize,
    pub prio_n: [usize; 4],
}

pub fn dark_of(app: &App) -> bool {
    match app.toggle_dark {
        Some(d) => d,
        None => match app.pref {
            ThemePref::Light => false,
            ThemePref::Dark => true,
            ThemePref::System => app.system_dark,
        },
    }
}

pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn progress(t0: Option<Instant>, now: Instant, ms: u64) -> f32 {
    match t0 {
        None => 1.0,
        Some(t0) => ease(now.saturating_duration_since(t0).as_secs_f32() / (ms as f32 / 1000.0)),
    }
}

impl App {
    fn boot() -> (App, Task<Message>) {
        let dir = data::data_dir();
        let issues = data::load(&dir.join("issues.json"));
        let avatars = (0..24).map(|n| image::Handle::from_path(dir.join(format!("avatars/{n:02}.png")))).collect();
        let mut tags: Vec<String> = issues.iter().flat_map(|i| i.tags.iter().cloned()).collect();
        tags.sort();
        tags.dedup();
        let mut people: Vec<String> =
            issues.iter().flat_map(|i| [i.author.clone(), i.assignee.clone()]).filter(|s| !s.is_empty()).collect();
        people.sort_by_key(|s| s.to_lowercase());
        people.dedup();
        rust_i18n::set_locale("en");
        let mut app = App {
            issues,
            view: vec![],
            tags,
            people,
            filter: Filter::Inbox,
            sort: Sort::Updated,
            search: String::new(),
            search_focus: false,
            selected: None,
            tab: Tab::Conversation,
            tab_from: Tab::Conversation,
            tab_t0: None,
            sel_t0: None,
            edit: None,
            lang: Lang::En,
            pref: ThemePref::System,
            system_dark: true,
            toggle_dark: None,
            reduce: false,
            dlg_open: false,
            dlg_t0: None,
            scroll_y: 0.0,
            anim: None,
            now: Instant::now(),
            avatars,
            chart: [0; 12],
            open_n: 0,
            closed_n: 0,
            prio_n: [0; 4],
        };
        app.refresh_view();
        (app, iced::system::theme().map(Message::SystemTheme))
    }

    pub fn pos_of(&self, id: u32) -> Option<usize> {
        self.view.iter().position(|&k| self.issues[k].id == id)
    }

    pub fn issue(&self, id: u32) -> Option<&Issue> {
        self.issues.get(id as usize - 1)
    }

    fn refresh_view(&mut self) {
        let words: Vec<String> = self.search.to_lowercase().split_whitespace().map(str::to_string).collect();
        let tag = match self.filter {
            Filter::Tag(k) => self.tags.get(k).cloned(),
            _ => None,
        };
        let mut v: Vec<usize> = (0..self.issues.len())
            .filter(|&k| {
                let i = &self.issues[k];
                let f = match self.filter {
                    Filter::Inbox => !i.closed,
                    Filter::Assigned => !i.closed && i.assignee == ME,
                    Filter::Starred => i.starred,
                    Filter::Closed => i.closed,
                    Filter::Tag(_) => !i.closed && tag.as_ref().is_some_and(|t| i.tags.contains(t)),
                };
                f && words.iter().all(|w| i_hay(i).contains(w.as_str()))
            })
            .collect();
        let iss = &self.issues;
        match self.sort {
            Sort::Updated => v.sort_by(|&a, &b| iss[b].updated_ts.cmp(&iss[a].updated_ts).then(iss[b].id.cmp(&iss[a].id))),
            Sort::Created => v.sort_by(|&a, &b| iss[b].created_ts.cmp(&iss[a].created_ts).then(iss[b].id.cmp(&iss[a].id))),
            Sort::Priority => v.sort_by(|&a, &b| {
                iss[a].priority.cmp(&iss[b].priority).then(iss[b].updated_ts.cmp(&iss[a].updated_ts)).then(iss[b].id.cmp(&iss[a].id))
            }),
            Sort::Title => v.sort_by(|&a, &b| iss[a].title_lc.cmp(&iss[b].title_lc).then(iss[b].id.cmp(&iss[a].id))),
        }
        // Chart and counts for exactly this view.
        let first = data::first_week_start();
        let mut chart = [0u32; 12];
        let (mut o, mut c, mut p) = (0, 0, [0usize; 4]);
        for &k in &v {
            let i = &iss[k];
            let w = (i.created_ts - first).div_euclid(7 * 86400);
            if (0..12).contains(&w) {
                chart[w as usize] += 1;
            }
            if i.closed { c += 1 } else { o += 1 }
            p[i.priority.min(3) as usize] += 1;
        }
        self.chart = chart;
        self.open_n = o;
        self.closed_n = c;
        self.prio_n = p;
        self.view = v;
    }

    /// Where, in pixels from the top of the scrolled content, item `i` starts, and how tall it is.
    pub fn geometry(&self, i: usize) -> (f32, f32) {
        match &self.anim {
            Some(a) if a.pos < i => (ROW_H * i as f32 + (self.anim_h(a) - ROW_H), ROW_H),
            Some(a) if a.pos == i => (ROW_H * i as f32, self.anim_h(a)),
            _ => (ROW_H * i as f32, ROW_H),
        }
    }

    pub fn display_len(&self) -> usize {
        self.view.len() + matches!(self.anim, Some(RowAnim { kind: AnimKind::Remove, .. })) as usize
    }

    pub fn anim_p(&self, a: &RowAnim) -> f32 {
        progress(Some(a.t0), self.now, 200)
    }

    pub fn anim_h(&self, a: &RowAnim) -> f32 {
        let p = self.anim_p(a);
        let full = self.anim_p(a) >= 1.0;
        match (a.kind, self.reduce) {
            (AnimKind::Insert, false) => ROW_H * p,
            (AnimKind::Insert, true) => ROW_H,
            (AnimKind::Remove, false) => ROW_H * (1.0 - p),
            // Reduced motion: the row fades at full height, then the gap closes at once.
            (AnimKind::Remove, true) => if full { 0.0 } else { ROW_H },
        }
    }

    pub fn animating(&self) -> bool {
        self.anim.is_some()
            || self.tab_t0.is_some()
            || self.sel_t0.is_some()
            || self.dlg_t0.is_some()
    }

    /// The issue (index into `issues`) shown as display item `i`, and whether it is the animated one.
    pub fn item(&self, i: usize) -> (usize, bool) {
        match &self.anim {
            Some(RowAnim { kind: AnimKind::Remove, pos, ghost: Some(g), .. }) => {
                if i < *pos {
                    (self.view[i], false)
                } else if i == *pos {
                    (*g, true)
                } else {
                    (self.view[i - 1], false)
                }
            }
            Some(a) => (self.view[i], a.pos == i),
            None => (self.view[i], false),
        }
    }

    fn total_h(&self) -> f32 {
        let n = self.display_len() as f32;
        match &self.anim {
            Some(a) => n * ROW_H + (self.anim_h(a) - ROW_H),
            None => n * ROW_H,
        }
    }

    /// First display item that is at least partly below the scroll offset.
    pub fn first_visible(&self, off: f32) -> usize {
        let n = self.display_len();
        let mut k = ((off / ROW_H) as usize).saturating_sub(1).min(n.saturating_sub(1));
        while k > 0 && self.geometry(k).0 > off {
            k -= 1;
        }
        while k + 1 < n {
            let (top, h) = self.geometry(k);
            if top + h <= off {
                k += 1;
            } else {
                break;
            }
        }
        k
    }

    pub fn content_h(&self) -> f32 {
        self.total_h()
    }

    fn scroll_to(&mut self, y: f32) -> Task<Message> {
        let max = (self.total_h() - LIST_H).max(0.0);
        let y = y.clamp(0.0, max);
        self.scroll_y = y;
        operation::scroll_to(iced::widget::Id::new(LIST_ID), scrollable::AbsoluteOffset { x: Some(0.0), y: Some(y) })
    }

    fn scroll_row_into_view(&mut self, pos: usize) -> Task<Message> {
        let top = ROW_H * pos as f32;
        if top < self.scroll_y {
            self.scroll_to(top)
        } else if top + ROW_H > self.scroll_y + LIST_H {
            self.scroll_to(top + ROW_H - LIST_H)
        } else {
            Task::none()
        }
    }

    fn move_selection(&mut self, delta: i64) -> Task<Message> {
        if self.view.is_empty() {
            return Task::none();
        }
        let last = self.view.len() as i64 - 1;
        let cur = match self.selected.and_then(|id| self.pos_of(id)) {
            Some(c) => c as i64,
            None if delta < 0 => last + 1,
            None => -1,
        };
        let next = (cur + delta).clamp(0, last) as usize;
        self.selected = Some(self.issues[self.view[next]].id);
        self.scroll_row_into_view(next)
    }

    fn set_opened(&mut self, id: u32) {
        let changed = self.selected != Some(id) || self.edit.as_ref().is_some_and(|e| e.id != id);
        self.selected = Some(id);
        if changed || self.sel_t0.is_none() {
            self.sel_t0 = Some(Instant::now());
        }
        if self.tab == Tab::Edit {
            self.start_edit(id);
        }
    }

    fn start_edit(&mut self, id: u32) {
        let Some(i) = self.issue(id) else { return };
        self.edit = Some(Edit {
            id,
            title: i.title.clone(),
            tags: i.tags.join(" "),
            body: text_editor::Content::with_text(&i.body),
            priority: i.priority,
            assignee: i.assignee.clone(),
        });
    }

    fn set_tab(&mut self, tab: Tab) {
        if tab == self.tab {
            return;
        }
        self.tab_from = self.tab;
        self.tab = tab;
        self.tab_t0 = Some(Instant::now());
        if tab == Tab::Edit {
            if let Some(id) = self.selected {
                self.start_edit(id);
            }
        } else {
            self.edit = None;
        }
    }

    pub fn errors(&self) -> (Option<String>, Option<String>, Option<String>) {
        let Some(e) = &self.edit else { return (None, None, None) };
        let tlen = e.title.chars().count();
        let title = if e.title.trim().is_empty() {
            Some(t!("err.title.required").to_string())
        } else if tlen > 120 {
            Some(t!("err.title.long").to_string())
        } else {
            None
        };
        let words: Vec<&str> = e.tags.split_whitespace().collect();
        let tags = if words.iter().any(|w| !w.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')) {
            Some(t!("err.tags").to_string())
        } else if words.len() > 6 {
            Some(t!("err.tags.many").to_string())
        } else {
            None
        };
        let body = if e.body.text().chars().count() > 10_000 { Some(t!("err.body.long").to_string()) } else { None };
        (title, tags, body)
    }

    fn save_edit(&mut self) -> Task<Message> {
        let Some(e) = self.edit.take() else { return Task::none() };
        {
            let i = &mut self.issues[e.id as usize - 1];
            i.title = e.title.trim().to_string();
            i.tags = e.tags.split_whitespace().map(str::to_string).collect();
            i.body = e.body.text().trim_end_matches('\n').to_string();
            i.priority = e.priority;
            i.assignee = e.assignee;
            i.updated_ts = NOW;
            i.reindex();
        }
        self.tab_from = Tab::Edit;
        self.tab = Tab::Conversation;
        self.tab_t0 = Some(Instant::now());
        self.refresh_view();
        match self.pos_of(e.id) {
            Some(p) => self.scroll_row_into_view(p),
            None => Task::none(),
        }
    }

    fn new_issue(&mut self) -> Task<Message> {
        let id = self.issues.len() as u32 + 1;
        self.issues.push(Issue::new_blank(id, ME));
        if self.filter != Filter::Inbox {
            self.filter = Filter::Inbox;
        }
        self.search.clear();
        self.refresh_view();
        self.selected = Some(id);
        self.sel_t0 = Some(Instant::now());
        self.tab_from = self.tab;
        self.tab = Tab::Edit;
        self.tab_t0 = Some(Instant::now());
        self.start_edit(id);
        let pos = self.pos_of(id).unwrap_or(0);
        self.anim = Some(RowAnim { kind: AnimKind::Insert, pos, ghost: None, t0: Instant::now() });
        self.scroll_row_into_view(pos)
    }

    fn toggle_closed(&mut self) {
        let Some(id) = self.selected else { return };
        let Some(pos) = self.pos_of(id) else { return };
        let k = (id - 1) as usize;
        self.issues[k].closed = !self.issues[k].closed;
        self.issues[k].updated_ts = NOW;
        self.refresh_view();
        if self.pos_of(id).is_none() {
            // The row left this view: keep drawing it while it shrinks, and select the next one.
            self.anim = Some(RowAnim { kind: AnimKind::Remove, pos, ghost: Some(k), t0: Instant::now() });
            let next = pos.min(self.view.len().saturating_sub(1));
            self.selected = self.view.get(next).map(|&j| self.issues[j].id);
            self.sel_t0 = Some(Instant::now());
        }
    }

    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::Search(s) => {
                self.search = s;
                self.refresh_view();
                self.scroll_to(0.0)
            }
            Message::SearchFocus => {
                self.search_focus = true;
                operation::focus(iced::widget::Id::new("search"))
            }
            Message::SearchSubmit => {
                if let Some(id) = self.selected {
                    self.set_opened(id);
                }
                Task::none()
            }
            Message::SortPicked(s) => {
                self.sort = s;
                self.refresh_view();
                match self.selected.and_then(|id| self.pos_of(id)) {
                    Some(p) => self.scroll_row_into_view(p),
                    None => self.scroll_to(0.0),
                }
            }
            Message::FilterPicked(f) => {
                self.search_focus = false;
                self.filter = f;
                self.refresh_view();
                self.scroll_to(0.0)
            }
            Message::NewIssue => {
                self.search_focus = false;
                self.new_issue()
            }
            Message::ToggleTheme => {
                let d = dark_of(self);
                self.toggle_dark = Some(!d);
                self.pref = if d { ThemePref::Light } else { ThemePref::Dark };
                Task::none()
            }
            Message::OpenSettings => {
                self.dlg_open = true;
                self.dlg_t0 = Some(Instant::now());
                Task::none()
            }
            Message::CloseSettings => {
                if self.dlg_open {
                    self.dlg_open = false;
                    self.dlg_t0 = Some(Instant::now());
                }
                Task::none()
            }
            Message::SetLang(l) => {
                self.lang = l;
                rust_i18n::set_locale(if l == Lang::Ja { "ja" } else { "en" });
                Task::none()
            }
            Message::SetTheme(p) => {
                self.pref = p;
                self.toggle_dark = None;
                Task::none()
            }
            Message::SetReduce(r) => {
                self.reduce = r;
                Task::none()
            }
            Message::TabPicked(t) => {
                self.search_focus = false;
                self.set_tab(t);
                Task::none()
            }
            Message::Select(id) => {
                self.search_focus = false;
                self.set_opened(id);
                Task::none()
            }
            Message::Title(s) => {
                if let Some(e) = &mut self.edit {
                    e.title = s;
                }
                Task::none()
            }
            Message::Tags(s) => {
                if let Some(e) = &mut self.edit {
                    e.tags = s;
                }
                Task::none()
            }
            Message::Body(a) => {
                if let Some(e) = &mut self.edit {
                    e.body.perform(a);
                }
                Task::none()
            }
            Message::Priority(p) => {
                if let Some(e) = &mut self.edit {
                    e.priority = p;
                }
                Task::none()
            }
            Message::Assignee(a) => {
                if let Some(e) = &mut self.edit {
                    e.assignee = a;
                }
                Task::none()
            }
            Message::Save => {
                let (a, b, c) = self.errors();
                if a.is_some() || b.is_some() || c.is_some() {
                    return Task::none();
                }
                self.save_edit()
            }
            Message::Cancel => {
                self.tab_from = Tab::Edit;
                self.tab = Tab::Conversation;
                self.tab_t0 = Some(Instant::now());
                self.edit = None;
                Task::none()
            }
            Message::CloseIssue => {
                self.toggle_closed();
                Task::none()
            }
            Message::Scrolled(y) => {
                self.scroll_y = y;
                Task::none()
            }
            Message::Key(k) => self.on_key(k),
            Message::Frame(now) => {
                self.now = now;
                let done = |t0: Option<Instant>, ms: u64| t0.is_none_or(|t| now.saturating_duration_since(t) >= Duration::from_millis(ms));
                if done(self.tab_t0, 180) {
                    self.tab_t0 = None;
                }
                if done(self.sel_t0, 120) {
                    self.sel_t0 = None;
                }
                if done(self.dlg_t0, 150) {
                    self.dlg_t0 = None;
                }
                if self.anim.as_ref().is_some_and(|a| now.saturating_duration_since(a.t0) >= Duration::from_millis(200)) {
                    self.anim = None;
                }
                Task::none()
            }
            Message::SystemTheme(m) => {
                self.system_dark = m != iced::theme::Mode::Light;
                Task::none()
            }
        }
    }

    fn on_key(&mut self, k: KeyCmd) -> Task<Message> {
        match k {
            KeyCmd::Escape => {
                if self.dlg_open {
                    self.dlg_open = false;
                    self.dlg_t0 = Some(Instant::now());
                } else if !self.search.is_empty() {
                    self.search.clear();
                    self.refresh_view();
                    return self.scroll_to(0.0);
                }
                Task::none()
            }
            _ if self.dlg_open || self.edit.is_some() => Task::none(),
            KeyCmd::Enter => {
                if let Some(id) = self.selected {
                    self.set_opened(id);
                }
                Task::none()
            }
            k => {
                let big = self.view.len() as i64;
                let d = match k {
                    KeyCmd::Up => -1,
                    KeyCmd::Down => 1,
                    KeyCmd::PageUp => -10,
                    KeyCmd::PageDown => 10,
                    KeyCmd::Home => -big,
                    _ => big,
                };
                if self.search_focus && k == KeyCmd::Down {
                    // Down from the field lands on the first result, whatever was selected.
                    self.selected = None;
                    self.search_focus = false;
                }
                self.move_selection(d)
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        ui::view(self)
    }

    fn theme(&self) -> Theme {
        ui::theme(dark_of(self))
    }

    fn subscription(&self) -> Subscription<Message> {
        let keys = event::listen_with(|event, status, _| match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key: keyboard::Key::Named(n), .. }) => {
                let cmd = match n {
                    Named::Escape => KeyCmd::Escape,
                    _ if status == event::Status::Captured => return None,
                    Named::ArrowUp => KeyCmd::Up,
                    Named::ArrowDown => KeyCmd::Down,
                    Named::PageUp => KeyCmd::PageUp,
                    Named::PageDown => KeyCmd::PageDown,
                    Named::Home => KeyCmd::Home,
                    Named::End => KeyCmd::End,
                    Named::Enter => KeyCmd::Enter,
                    _ => return None,
                };
                Some(Message::Key(cmd))
            }
            _ => None,
        });
        // Frames are asked for only while something moves: an idle window costs nothing.
        let frames = if self.animating() { window::frames().map(Message::Frame) } else { Subscription::none() };
        Subscription::batch([keys, frames])
    }
}

fn i_hay(i: &Issue) -> &str {
    &i.hay
}

fn main() -> iced::Result {
    iced::application(App::boot, App::update, App::view)
        .title(|_: &App| t!("app.title").to_string())
        .theme(App::theme)
        .subscription(App::subscription)
        .window(window::Settings { size: Size::new(1280.0, 800.0), ..Default::default() })
        .antialiasing(true)
        .run()
}
