//! The whole app state, as one `use_reducer` store: every change is an `Action`.
use crate::i18n::Lang;
use crate::model::*;
use std::rc::Rc;
use yew::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Conversation,
    Edit,
    Insights,
}

impl Tab {
    pub const ALL: [Tab; 3] = [Tab::Conversation, Tab::Edit, Tab::Insights];
    pub fn index(self) -> i8 {
        self as i8
    }
    pub fn key(self) -> &'static str {
        match self {
            Tab::Conversation => "tab-conversation",
            Tab::Edit => "tab-edit",
            Tab::Insights => "tab-insights",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemePref {
    Light,
    Dark,
    System,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Move {
    By(i32),
    Home,
    End,
    Open,
}

/// A row that is leaving: kept for the length of its fade-out.
#[derive(Clone, PartialEq)]
pub struct Ghost {
    pub issue: Rc<Issue>,
    pub index: usize,
}

#[derive(Clone, PartialEq)]
pub struct State {
    pub loaded: bool,
    pub issues: Rc<Vec<Rc<Issue>>>,
    pub people: Rc<Vec<String>>,
    pub tags: Rc<Vec<String>>,
    pub view: Rc<Vec<usize>>,
    pub filter: Filter,
    pub query: String,
    pub sort: Sort,
    pub selected: Option<u32>,
    pub tab: Tab,
    pub tab_dir: i8,
    pub lang: Lang,
    pub theme: ThemePref,
    pub reduced: bool,
    pub settings_open: bool,
    pub entering: Option<u32>,
    pub ghost: Option<Ghost>,
}

pub enum Action {
    Loaded(Vec<Issue>),
    SetFilter(Filter),
    SetQuery(String),
    SetSort(Sort),
    Select(u32),
    Move(Move),
    SetTab(Tab),
    Save { id: u32, title: String, tags: Vec<String>, priority: u8, assignee: String, body: String },
    ToggleClosed,
    NewIssue,
    OpenSettings,
    CloseSettings,
    SetLang(Lang),
    SetTheme(ThemePref),
    SetReduced(bool),
    /// The top-bar toggle: the argument is whether the screen is dark right now.
    ToggleTheme(bool),
    MotionDone,
}

impl State {
    pub fn new(reduced: bool) -> Self {
        State {
            loaded: false,
            issues: Rc::default(),
            people: Rc::default(),
            tags: Rc::default(),
            view: Rc::default(),
            filter: Filter::Inbox,
            query: String::new(),
            sort: Sort::Updated,
            selected: None,
            tab: Tab::Conversation,
            tab_dir: 1,
            lang: Lang::En,
            theme: ThemePref::System,
            reduced,
            settings_open: false,
            entering: None,
            ghost: None,
        }
    }

    fn rebuild(&mut self) {
        self.view = Rc::new(build_view(&self.issues, &self.filter, &self.query, self.sort, self.lang.tag()));
    }

    pub fn position(&self, id: u32) -> Option<usize> {
        self.view.iter().position(|&k| self.issues[k].id == id)
    }

    /// The selected record's place in the current view; the selection follows the record.
    pub fn selected_pos(&self) -> Option<usize> {
        self.selected.and_then(|id| self.position(id))
    }

    pub fn selected_issue(&self) -> Option<Rc<Issue>> {
        self.selected_pos().map(|p| self.issues[self.view[p]].clone())
    }

    fn set_tab(&mut self, tab: Tab) {
        self.tab_dir = if tab.index() >= self.tab.index() { 1 } else { -1 };
        self.tab = tab;
    }

    fn replace(&mut self, issue: Issue) {
        let k = (issue.id - 1) as usize;
        Rc::make_mut(&mut self.issues)[k] = Rc::new(issue);
    }
}

impl Reducible for State {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut s = (*self).clone();
        match action {
            Action::Loaded(list) => {
                let list: Vec<Rc<Issue>> = list
                    .into_iter()
                    .map(|mut i| {
                        i.prepare();
                        Rc::new(i)
                    })
                    .collect();
                s.people = Rc::new(people(&list));
                s.tags = Rc::new(all_tags(&list));
                s.issues = Rc::new(list);
                s.loaded = true;
                s.rebuild();
            }
            Action::SetFilter(f) => {
                if s.filter == f {
                    return self;
                }
                s.filter = f;
                s.rebuild();
            }
            Action::SetQuery(q) => {
                s.query = q;
                s.rebuild();
            }
            Action::SetSort(o) => {
                s.sort = o;
                s.rebuild();
            }
            Action::Select(id) => {
                if s.selected == Some(id) {
                    return self;
                }
                s.selected = Some(id);
            }
            Action::Move(m) => {
                let len = s.view.len();
                if len == 0 {
                    return self;
                }
                let target = match (m, s.selected_pos()) {
                    (Move::Open, Some(_)) => return self,
                    (Move::Open, None) => 0,
                    (Move::Home, _) => 0,
                    (Move::End, _) => len - 1,
                    (Move::By(d), Some(p)) => (p as i64 + d as i64).clamp(0, len as i64 - 1) as usize,
                    (Move::By(_), None) => 0,
                };
                let id = s.issues[s.view[target]].id;
                if s.selected == Some(id) {
                    return self;
                }
                s.selected = Some(id);
            }
            Action::SetTab(t) => {
                if s.tab == t {
                    return self;
                }
                s.set_tab(t);
            }
            Action::Save { id, title, tags, priority, assignee, body } => {
                let mut i = (*s.issues[(id - 1) as usize]).clone();
                i.title = title.trim().to_string();
                i.tags = tags;
                i.priority = priority;
                i.assignee = assignee;
                i.body = body;
                i.updated_ts = now();
                i.updated = iso(i.updated_ts);
                i.refresh_hay();
                s.replace(i);
                s.set_tab(Tab::Conversation);
                s.rebuild();
            }
            Action::ToggleClosed => {
                let (Some(pos), Some(old)) = (s.selected_pos(), s.selected_issue()) else {
                    return self;
                };
                let mut i = (*old).clone();
                i.status = if i.open() { "closed".into() } else { "open".into() };
                s.replace(i);
                s.rebuild();
                if s.position(old.id).is_none() {
                    // The row leaves the view: it fades out in place and the selection moves to the next row.
                    s.ghost = Some(Ghost { issue: old, index: pos });
                    s.entering = None;
                    s.selected = s.view.get(pos).or(s.view.last()).map(|&k| s.issues[k].id);
                }
            }
            Action::NewIssue => {
                let id = s.issues.len() as u32 + 1;
                let ts = now();
                let avatar = s.issues.iter().find(|i| i.author == ME).map(|i| i.avatar.clone()).unwrap_or_else(|| "avatars/00.png".into());
                let mut i = Issue {
                    id,
                    key: format!("INB-{id}"),
                    title: "Untitled issue".into(),
                    author: ME.into(),
                    assignee: String::new(),
                    avatar,
                    status: "open".into(),
                    priority: 2,
                    tags: vec![],
                    starred: false,
                    comments: 0,
                    created: iso(ts),
                    updated: iso(ts),
                    body: String::new(),
                    created_ts: ts,
                    updated_ts: ts,
                    hay: String::new(),
                };
                i.refresh_hay();
                Rc::make_mut(&mut s.issues).push(Rc::new(i));
                // A new issue is shown: the inbox, no search, so its row can appear.
                s.filter = Filter::Inbox;
                s.query.clear();
                s.rebuild();
                s.selected = Some(id);
                s.set_tab(Tab::Edit);
                s.entering = Some(id);
                s.ghost = None;
            }
            Action::OpenSettings => s.settings_open = true,
            Action::CloseSettings => {
                if !s.settings_open {
                    return self;
                }
                s.settings_open = false;
            }
            Action::SetLang(l) => {
                s.lang = l;
                if s.sort == Sort::Title {
                    s.rebuild();
                }
            }
            Action::SetTheme(t) => s.theme = t,
            Action::SetReduced(r) => s.reduced = r,
            Action::ToggleTheme(dark_now) => s.theme = if dark_now { ThemePref::Light } else { ThemePref::Dark },
            Action::MotionDone => {
                if s.entering.is_none() && s.ghost.is_none() {
                    return self;
                }
                s.entering = None;
                s.ghost = None;
            }
        }
        Rc::new(s)
    }
}
