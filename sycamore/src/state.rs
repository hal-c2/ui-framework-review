//! The whole app state as signals. A `Store` is `Copy`: every field is a handle into the reactive
//! runtime, so event handlers just capture it. Derived data (the view, the selection) are memos.
use crate::i18n::Lang;
use crate::model::*;
use std::rc::Rc;
use sycamore::prelude::*;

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

pub type Issues = Rc<Vec<Rc<Issue>>>;

#[derive(Clone, Copy)]
pub struct Store {
    pub loaded: Signal<bool>,
    pub issues: Signal<Issues>,
    pub filter: Signal<Filter>,
    pub query: Signal<String>,
    pub sort: Signal<Sort>,
    pub selected: Signal<Option<u32>>,
    pub tab: Signal<Tab>,
    pub tab_dir: Signal<i8>,
    pub lang: Signal<Lang>,
    pub theme: Signal<ThemePref>,
    pub reduced: Signal<bool>,
    pub settings_open: Signal<bool>,
    pub entering: Signal<Option<u32>>,
    pub ghost: Signal<Option<Ghost>>,
    pub view: ReadSignal<Rc<Vec<usize>>>,
    pub people: ReadSignal<Rc<Vec<String>>>,
    pub tags: ReadSignal<Rc<Vec<String>>>,
    pub selected_pos: ReadSignal<Option<usize>>,
    pub shown: ReadSignal<Option<Rc<Issue>>>,
}

impl Store {
    pub fn new(reduced: bool) -> Store {
        let issues = create_signal(Issues::default());
        let filter = create_signal(Filter::Inbox);
        let query = create_signal(String::new());
        let sort = create_signal(Sort::Updated);
        let lang = create_signal(Lang::En);
        let selected = create_signal(None::<u32>);
        let view = create_memo(move || {
            // Memos are read through clones, never inside another signal's `with`: that would hold
            // the runtime's borrow while a dirty memo tries to recompute.
            let (is, q, f, o, l) = (issues.get_clone(), query.get_clone(), filter.get_clone(), sort.get(), lang.get());
            Rc::new(build_view(&is, &f, &q, o, l.tag()))
        });
        let people = create_memo(move || Rc::new(issues.with(|is| people(is))));
        let tags = create_memo(move || Rc::new(issues.with(|is| all_tags(is))));
        // The selection follows the record: it is shown only while it is in the view.
        let selected_pos = create_memo(move || {
            let id = selected.get()?;
            let (is, v) = (issues.get_clone(), view.get_clone());
            v.iter().position(|&k| is[k].id == id)
        });
        let shown = create_memo(move || selected_pos.get().map(|p| {
            let (is, v) = (issues.get_clone(), view.get_clone());
            is[v[p]].clone()
        }));
        Store {
            loaded: create_signal(false),
            issues,
            filter,
            query,
            sort,
            selected,
            tab: create_signal(Tab::Conversation),
            tab_dir: create_signal(1),
            lang,
            theme: create_signal(ThemePref::System),
            reduced: create_signal(reduced),
            settings_open: create_signal(false),
            entering: create_signal(None),
            ghost: create_signal(None),
            view,
            people,
            tags,
            selected_pos,
            shown,
        }
    }

    pub fn load(self, list: Vec<Issue>) {
        let list: Vec<Rc<Issue>> = list
            .into_iter()
            .map(|mut i| {
                i.prepare();
                Rc::new(i)
            })
            .collect();
        batch(|| {
            self.issues.set(Rc::new(list));
            self.loaded.set(true);
        });
    }

    pub fn set_tab(self, tab: Tab) {
        if self.tab.get_untracked() == tab {
            return;
        }
        batch(|| {
            self.tab_dir.set(if tab.index() >= self.tab.get_untracked().index() { 1 } else { -1 });
            self.tab.set(tab);
        });
    }

    pub fn do_move(self, m: Move) {
        let v = self.view.get_clone_untracked();
        let len = v.len();
        if len == 0 {
            return;
        }
        let target = match (m, self.selected_pos.get_untracked()) {
            (Move::Open, Some(_)) => return,
            (Move::Open, None) => 0,
            (Move::Home, _) => 0,
            (Move::End, _) => len - 1,
            (Move::By(d), Some(p)) => (p as i64 + d as i64).clamp(0, len as i64 - 1) as usize,
            (Move::By(_), None) => 0,
        };
        let id = self.issues.with_untracked(|is| is[v[target]].id);
        if self.selected.get_untracked() != Some(id) {
            self.selected.set(Some(id));
        }
    }

    fn replace(self, issue: Issue) {
        let k = (issue.id - 1) as usize;
        let mut all = (*self.issues.get_clone_untracked()).clone();
        all[k] = Rc::new(issue);
        self.issues.set(Rc::new(all));
    }

    pub fn save(self, id: u32, title: String, tags: Vec<String>, priority: u8, assignee: String, body: String) {
        let mut i = (*self.issues.with_untracked(|is| is[(id - 1) as usize].clone())).clone();
        i.title = title.trim().to_string();
        i.tags = tags;
        i.priority = priority;
        i.assignee = assignee;
        i.body = body;
        i.updated_ts = now();
        i.updated = iso(i.updated_ts);
        i.refresh_hay();
        batch(|| {
            self.replace(i);
            self.set_tab(Tab::Conversation);
        });
    }

    pub fn toggle_closed(self) {
        let (Some(pos), Some(old)) = (self.selected_pos.get_untracked(), self.shown.get_clone_untracked()) else {
            return;
        };
        let mut i = (*old).clone();
        i.status = if i.open() { "closed".into() } else { "open".into() };
        let leaves = !matches_filter(&i, &self.filter.get_clone_untracked());
        if leaves {
            // The row leaves the view: it fades out in place and the selection moves to the next row.
            self.ghost.set(Some(Ghost { issue: old, index: pos }));
            self.entering.set(None);
        }
        self.replace(i);
        if leaves {
            let (v, is) = (self.view.get_clone_untracked(), self.issues.get_clone_untracked());
            let next = v.get(pos).or(v.last()).map(|&k| is[k].id);
            self.selected.set(next);
        }
    }

    pub fn new_issue(self) {
        let id = self.issues.with_untracked(|is| is.len()) as u32 + 1;
        let ts = now();
        let avatar = self
            .issues
            .with_untracked(|is| is.iter().find(|i| i.author == ME).map(|i| i.avatar.clone()))
            .unwrap_or_else(|| "avatars/00.png".into());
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
        batch(|| {
            let mut all = (*self.issues.get_clone_untracked()).clone();
            all.push(Rc::new(i));
            self.issues.set(Rc::new(all));
            // A new issue is shown: the inbox, no search, so its row can appear.
            self.filter.set(Filter::Inbox);
            self.query.set(String::new());
            self.selected.set(Some(id));
            self.set_tab(Tab::Edit);
            self.entering.set(Some(id));
            self.ghost.set(None);
        });
    }
}
