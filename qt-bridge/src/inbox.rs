//! The one object the QML talks to, as a Qt Bridge #[qobject]: the list (it
//! is a QListModel itself), the filters, the selection, edits and the
//! settings. The logic is in logic.rs; this file turns it into properties,
//! model rows, signals and slots.

use crate::logic::{self, Change};
use qtbridge::{QListModel, QListModelBase, QModelItem, qobject};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

/// The records and the avatar directory main() loaded, handed to the singleton when QML makes it.
pub static LOADED: Mutex<Option<(logic::Inbox, PathBuf)>> = Mutex::new(None);

/// One visible row. The field names are the roles the delegate reads.
#[allow(non_snake_case)]
#[derive(QModelItem, Default, Clone)]
pub struct Row {
    issueId: i32,
    key: String,
    title: String,
    author: String,
    assignee: String,
    avatar: String,
    closed: bool,
    priority: i32,
    tags: Vec<String>,
    starred: bool,
    comments: i32,
    created: i64,
    updated: i64,
    body: String,
}

impl Row {
    fn of(i: &logic::Issue) -> Row {
        Row {
            issueId: i.id,
            key: i.key.clone(),
            title: i.title.clone(),
            author: i.author.clone(),
            assignee: i.assignee.clone(),
            avatar: i.avatar_nn(),
            closed: i.closed,
            priority: i.priority,
            tags: i.tags.clone(),
            starred: i.starred,
            comments: i.comments,
            created: i.created,
            updated: i.updated,
            body: i.body.clone(),
        }
    }
}

pub struct Inbox {
    core: logic::Inbox,
    /// The rows the view sees; the model signals keep them in step with `core`.
    rows: Vec<Row>,
    avatars: PathBuf,
    avatar_cache: HashMap<(String, i32), String>,
    view: i32,
    tag: String,
    search: String,
    sort_key: i32,
    count: i32,
    current_id: i32,
    open_id: i32,
    tab: i32,
    revision: i32,
    people: Vec<String>,
    tag_names: Vec<String>,
    theme_mode: i32,
    system_dark: bool,
    dark: bool,
    language: String,
    reduce_motion: bool,
    animate_rows: bool,
    me: String,
}

impl Default for Inbox {
    fn default() -> Self {
        let (core, avatars) = LOADED.lock().unwrap().take().expect("issues loaded before the QML");
        let rows = (0..core.count() as usize).filter_map(|r| core.at_row(r)).map(Row::of).collect();
        Inbox {
            rows,
            avatars,
            avatar_cache: HashMap::new(),
            count: core.count(),
            people: core.people.clone(),
            tag_names: core.tags.clone(),
            core,
            view: 0,
            tag: String::new(),
            search: String::new(),
            sort_key: 0,
            current_id: 0,
            open_id: 0,
            tab: 0,
            revision: 0,
            theme_mode: 2,
            system_dark: false,
            dark: false,
            language: "en".into(),
            // Qt has no query for the desktop's reduced-motion setting, so the
            // system's value is the environment's (INBOX_REDUCE_MOTION=1).
            reduce_motion: std::env::var("INBOX_REDUCE_MOTION").is_ok_and(|v| v.parse::<i32>().unwrap_or(0) != 0),
            animate_rows: false,
            me: logic::ME.into(),
        }
    }
}

impl QListModel for Inbox {
    type Item = Row;
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn get(&self, index: usize) -> Option<&Row> {
        self.rows.get(index)
    }
    fn set_unnotified(&mut self, index: usize, value: Row) -> bool {
        match self.rows.get_mut(index) {
            Some(r) => {
                *r = value;
                true
            }
            None => false,
        }
    }
    fn insert_unnotified(&mut self, index: usize, value: Row) {
        self.rows.insert(index, value);
    }
    fn remove_unnotified(&mut self, index: usize) -> Row {
        self.rows.remove(index)
    }
    /// A reset re-reads every visible row from the core.
    fn reset_unnotified(&mut self) {
        let core = &self.core;
        self.rows = (0..core.count() as usize).filter_map(|r| core.at_row(r)).map(Row::of).collect();
    }
}

#[qobject(Base = QListModel, Singleton, ConvertToCamelCase)]
impl Inbox {
    qproperty!("view", Member = view, Notify = view_changed);
    qproperty!("tag", Member = tag, Notify = view_changed);
    qproperty!("search", Read = get_search, Write = set_search, Notify = search_changed);
    qproperty!("sortKey", Read = get_sort_key, Write = set_sort_key, Notify = sort_key_changed);
    qproperty!("count", Member = count, Notify = count_changed);
    qproperty!("currentId", Member = current_id, Notify = current_id_changed);
    qproperty!("openId", Member = open_id, Notify = open_id_changed);
    qproperty!("tab", Member = tab, Notify = tab_changed);
    qproperty!("revision", Member = revision, Notify = revision_changed);
    qproperty!("people", Member = people, Constant);
    qproperty!("tags", Member = tag_names, Constant);
    qproperty!("themeMode", Read = get_theme_mode, Write = set_theme_mode, Notify = theme_mode_changed);
    qproperty!("systemDark", Read = get_system_dark, Write = set_system_dark, Notify = theme_mode_changed);
    qproperty!("dark", Member = dark, Notify = theme_mode_changed);
    qproperty!("language", Read = get_language, Write = set_language, Notify = language_changed);
    qproperty!("reduceMotion", Member = reduce_motion, Notify = reduce_motion_changed);
    qproperty!("animateRows", Member = animate_rows, Notify = animate_rows_changed);
    qproperty!("me", Member = me, Constant);

    #[qsignal]
    fn view_changed(&mut self);
    #[qsignal]
    fn search_changed(&mut self);
    #[qsignal]
    fn sort_key_changed(&mut self);
    #[qsignal]
    fn count_changed(&mut self);
    #[qsignal]
    fn current_id_changed(&mut self);
    #[qsignal]
    fn open_id_changed(&mut self);
    #[qsignal]
    fn tab_changed(&mut self);
    #[qsignal]
    fn revision_changed(&mut self);
    #[qsignal]
    fn theme_mode_changed(&mut self);
    #[qsignal]
    fn language_changed(&mut self);
    #[qsignal]
    fn reduce_motion_changed(&mut self);
    #[qsignal]
    fn animate_rows_changed(&mut self);
    #[qsignal]
    fn scroll_to_top(&mut self);

    fn get_search(&self) -> String {
        self.search.clone()
    }
    fn set_search(&mut self, s: String) {
        if s == self.search {
            return;
        }
        self.core.set_search(&s);
        self.search = s;
        self.quietly();
        self.search_changed();
        self.scroll_to_top();
    }

    fn get_sort_key(&self) -> i32 {
        self.sort_key
    }
    fn set_sort_key(&mut self, k: i32) {
        self.sort_key = k;
        self.core.set_sort(k);
        self.quietly();
        self.sort_key_changed();
        self.scroll_to_top();
    }

    fn get_theme_mode(&self) -> i32 {
        self.theme_mode
    }
    fn set_theme_mode(&mut self, m: i32) {
        if m != self.theme_mode {
            self.theme_mode = m;
            self.update_dark();
        }
    }
    fn get_system_dark(&self) -> bool {
        self.system_dark
    }
    fn set_system_dark(&mut self, d: bool) {
        if d != self.system_dark {
            self.system_dark = d;
            self.update_dark();
        }
    }
    fn update_dark(&mut self) {
        self.dark = if self.theme_mode == 2 { self.system_dark } else { self.theme_mode == 1 };
        self.theme_mode_changed();
    }

    fn get_language(&self) -> String {
        self.language.clone()
    }
    // The catalogue is loaded by the QML engine when Main.qml sets Qt.uiLanguage.
    fn set_language(&mut self, l: String) {
        if l != self.language {
            self.language = l;
            self.language_changed();
        }
    }

    fn set_current(&mut self, id: i32) {
        if id != self.current_id {
            self.current_id = id;
            self.current_id_changed();
        }
    }
    fn set_open(&mut self, id: i32) {
        if id != self.open_id {
            self.open_id = id;
            self.open_id_changed();
        }
    }
    fn set_tab(&mut self, t: i32) {
        if t != self.tab {
            self.tab = t;
            self.tab_changed();
        }
    }
    fn set_animate(&mut self, on: bool) {
        if on != self.animate_rows {
            self.animate_rows = on;
            self.animate_rows_changed();
        }
    }
    /// The list's count and every binding that passes `revision` see a change.
    fn bump(&mut self) {
        let n = self.core.count();
        if n != self.count {
            self.count = n;
            self.count_changed();
        }
        self.revision += 1;
        self.revision_changed();
    }
    /// A change the list should not animate: the whole list resets.
    fn quietly(&mut self) {
        self.set_animate(false);
        self.reset();
        self.bump();
    }
    /// Announce one row's change the way a sorted, filtered proxy would.
    /// QListModelBase has no move, so a moved row leaves and comes back.
    fn apply(&mut self, src: usize) {
        let (change, rows) = self.core.plan(src);
        self.core.commit(rows);
        let row = |core: &logic::Inbox, r: usize| core.at_row(r).map(Row::of).unwrap_or_default();
        match change {
            Change::Removed(r) => {
                self.remove(r);
            }
            Change::Inserted(r) => {
                let v = row(&self.core, r);
                self.insert(r, v);
            }
            Change::Moved { from, to } => {
                self.remove(from);
                let v = row(&self.core, to);
                self.insert(to, v);
            }
            Change::Updated(r) => {
                let v = row(&self.core, r);
                self.set(r, v);
            }
            Change::None => {}
        }
        self.bump();
    }

    #[qslot]
    fn show_view(&mut self, view: i32, tag: String) {
        self.core.set_view(view, &tag);
        self.view = view;
        self.tag = tag;
        self.quietly();
        self.view_changed();
        self.scroll_to_top();
    }

    #[qslot]
    fn select(&mut self, id: i32, open: bool) {
        self.set_current(id);
        if open {
            self.set_open(id);
        }
    }

    #[qslot]
    fn step(&mut self, delta: i32) -> i32 {
        let Some(row) = self.core.step(self.current_id, delta) else { return -1 };
        let id = self.core.id_at_row(row as i64);
        self.set_current(id);
        row as i32
    }

    #[qslot]
    fn step_to(&mut self, end: bool) -> i32 {
        let n = self.core.count();
        self.step(if end { n } else { -n })
    }

    #[qslot]
    fn open_current(&mut self) {
        let id = self.current_id;
        if id != 0 {
            self.set_open(id);
        }
    }

    // `revision` is unused: passing it makes a binding depend on it.
    #[qslot]
    fn issue(&self, id: i32, _revision: i32) -> Value {
        let Some(i) = self.core.by_id(id) else { return json!({}) };
        json!({
            "id": i.id, "key": i.key, "title": i.title, "author": i.author,
            "assignee": i.assignee, "avatar": i.avatar_nn(), "closed": i.closed,
            "priority": i.priority, "tags": i.tags, "starred": i.starred,
            "comments": i.comments, "created": i.created, "updated": i.updated,
            "body": i.body.split("\n\n").collect::<Vec<_>>(), "bodyText": i.body,
        })
    }

    #[qslot]
    fn save(&mut self, id: i32, title: String, tags: String, priority: i32, assignee: String, body: String) {
        if self.core.row_of_id(id).is_none() {
            return;
        }
        self.core.save(id, &title, &tags, priority, &assignee, &body);
        self.quietly();
        self.set_tab(0);
        self.scroll_to_top();
    }

    #[qslot]
    fn toggle_closed(&mut self, id: i32) {
        // The selection moves to the row after the one that leaves, before it leaves.
        let Some((leaves, next)) = self.core.leaving(id) else { return };
        self.set_animate(true);
        let Some(src) = self.core.flip_closed(id) else { return };
        self.apply(src);
        if leaves {
            self.set_current(next);
            self.set_open(next);
        }
    }

    #[qslot]
    fn new_issue(&mut self) {
        // A new row has to be visible to be inserted: leave a search or view that hides it.
        if self.view != 0 && self.view != 1 {
            self.show_view(0, String::new());
        }
        if !self.search.is_empty() {
            self.search.clear();
            self.core.set_search("");
            self.quietly();
            self.search_changed();
        }
        self.set_animate(true);
        let (id, src) = self.core.add_new();
        self.apply(src);
        self.set_current(id);
        self.set_open(id);
        self.set_tab(1);
        self.scroll_to_top();
    }

    #[qslot]
    fn chart(&self, _revision: i32) -> Value {
        let (counts, dates, max) = self.core.chart();
        json!({
            "values": counts,
            "months": dates.iter().map(|d| d.0).collect::<Vec<_>>(),
            "days": dates.iter().map(|d| d.1).collect::<Vec<_>>(),
            "max": max,
        })
    }

    #[qslot]
    fn stats(&self, _revision: i32) -> Value {
        let (open, closed, p) = self.core.stats();
        json!({ "open": open, "closed": closed, "p0": p[0], "p1": p[1], "p2": p[2], "p3": p[3] })
    }

    /// "image://avatar/NN/px" in the Qt entry; a data: URL here (see avatar.rs).
    #[qslot]
    fn avatar(&mut self, nn: String, px: i32) -> String {
        let key = (nn, px);
        if let Some(url) = self.avatar_cache.get(&key) {
            return url.clone();
        }
        let url = crate::avatar::round(&self.avatars.join(format!("{}.png", key.0)), px.max(1) as usize).unwrap_or_default();
        self.avatar_cache.insert(key, url.clone());
        url
    }
}
