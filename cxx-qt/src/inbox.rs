//! The one object the QML talks to, as a CXX-Qt QObject: the list (it is a
//! QAbstractListModel itself), the filters, the selection, edits and the
//! settings. The logic is in logic.rs; this file turns it into properties,
//! model signals and invokables.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        type QAbstractListModel;

        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qvector.h");
        type QVector_i32 = cxx_qt_lib::QVector<i32>;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
    }

    // What CXX-Qt does not bind: the translator, the locale, the engine's
    // retranslate, the style and the image provider (cpp/glue.cpp).
    unsafe extern "C++" {
        include!("inbox_cxxqt/cpp/glue.h");
        fn inbox_set_language(lang: &str, qm: &[u8]);
        include!("cxx-qt-lib/qqmlapplicationengine.h");
        type QQmlApplicationEngine = cxx_qt_lib::QQmlApplicationEngine;
        fn inbox_glue_init(engine: Pin<&mut QQmlApplicationEngine>, data_dir: &str);
        fn inbox_load_main(engine: Pin<&mut QQmlApplicationEngine>);
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[base = QAbstractListModel]
        #[qproperty(i32, view, READ, NOTIFY = view_changed)]
        #[qproperty(QString, tag, READ, NOTIFY = view_changed)]
        #[qproperty(QString, search, READ, WRITE = set_search, NOTIFY)]
        #[qproperty(i32, sort_key, cxx_name = "sortKey", READ, WRITE = set_sort_key, NOTIFY)]
        #[qproperty(i32, count, READ, NOTIFY)]
        #[qproperty(i32, current_id, cxx_name = "currentId", READ, NOTIFY)]
        #[qproperty(i32, open_id, cxx_name = "openId", READ, NOTIFY)]
        #[qproperty(i32, tab, READ, WRITE, NOTIFY)]
        #[qproperty(i32, revision, READ, NOTIFY)]
        #[qproperty(QStringList, people, READ, CONSTANT)]
        #[qproperty(QStringList, tags, READ, CONSTANT)]
        #[qproperty(i32, theme_mode, cxx_name = "themeMode", READ, WRITE = set_theme_mode, NOTIFY = theme_mode_changed)]
        #[qproperty(bool, system_dark, cxx_name = "systemDark", READ, WRITE = set_system_dark, NOTIFY = theme_mode_changed)]
        #[qproperty(bool, dark, READ, NOTIFY = theme_mode_changed)]
        #[qproperty(QString, language, READ, WRITE = set_language, NOTIFY)]
        #[qproperty(bool, reduce_motion, cxx_name = "reduceMotion", READ, WRITE, NOTIFY)]
        #[qproperty(bool, animate_rows, cxx_name = "animateRows", READ, NOTIFY)]
        #[qproperty(QString, me, READ, CONSTANT)]
        type Inbox = super::InboxRust;
    }

    extern "RustQt" {
        #[qsignal]
        #[cxx_name = "viewChanged"]
        fn view_changed(self: Pin<&mut Inbox>);
        #[qsignal]
        #[cxx_name = "themeModeChanged"]
        fn theme_mode_changed(self: Pin<&mut Inbox>);
        #[qsignal]
        #[cxx_name = "scrollToTop"]
        fn scroll_to_top(self: Pin<&mut Inbox>);
        #[qsignal]
        #[cxx_name = "scrollToRow"]
        fn scroll_to_row(self: Pin<&mut Inbox>, row: i32);

        #[cxx_name = "setSearch"]
        fn set_search(self: Pin<&mut Inbox>, s: QString);
        #[cxx_name = "setSortKey"]
        fn set_sort_key(self: Pin<&mut Inbox>, k: i32);
        #[cxx_name = "setThemeMode"]
        fn set_theme_mode(self: Pin<&mut Inbox>, m: i32);
        #[cxx_name = "setSystemDark"]
        fn set_system_dark(self: Pin<&mut Inbox>, d: bool);
        #[cxx_name = "setLanguage"]
        fn set_language(self: Pin<&mut Inbox>, l: QString);

        #[qinvokable]
        #[cxx_name = "showView"]
        fn show_view(self: Pin<&mut Inbox>, view: i32, tag: &QString);
        #[qinvokable]
        fn select(self: Pin<&mut Inbox>, id: i32, open: bool);
        #[qinvokable]
        fn step(self: Pin<&mut Inbox>, delta: i32) -> i32;
        #[qinvokable]
        #[cxx_name = "stepTo"]
        fn step_to(self: Pin<&mut Inbox>, end: bool) -> i32;
        #[qinvokable]
        #[cxx_name = "openCurrent"]
        fn open_current(self: Pin<&mut Inbox>);
        // `revision` is unused: passing it makes a binding depend on it.
        #[qinvokable]
        fn issue(self: &Inbox, id: i32, revision: i32) -> QVariant;
        #[qinvokable]
        fn save(self: Pin<&mut Inbox>, id: i32, title: &QString, tags: &QString, priority: i32, assignee: &QString, body: &QString);
        #[qinvokable]
        #[cxx_name = "toggleClosed"]
        fn toggle_closed(self: Pin<&mut Inbox>, id: i32);
        #[qinvokable]
        #[cxx_name = "newIssue"]
        fn new_issue(self: Pin<&mut Inbox>);
        #[qinvokable]
        fn chart(self: &Inbox, revision: i32) -> QVariant;
        #[qinvokable]
        fn stats(self: &Inbox, revision: i32) -> QVariant;
    }

    // The model's side: what QAbstractListModel asks for, and what it offers.
    unsafe extern "RustQt" {
        #[qinvokable]
        #[cxx_override]
        fn data(self: &Inbox, index: &QModelIndex, role: i32) -> QVariant;
        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &Inbox) -> QHash_i32_QByteArray;
        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &Inbox, parent: &QModelIndex) -> i32;

        #[inherit]
        #[cxx_name = "beginInsertRows"]
        unsafe fn begin_insert_rows(self: Pin<&mut Inbox>, parent: &QModelIndex, first: i32, last: i32);
        #[inherit]
        #[cxx_name = "endInsertRows"]
        unsafe fn end_insert_rows(self: Pin<&mut Inbox>);
        #[inherit]
        #[cxx_name = "beginRemoveRows"]
        unsafe fn begin_remove_rows(self: Pin<&mut Inbox>, parent: &QModelIndex, first: i32, last: i32);
        #[inherit]
        #[cxx_name = "endRemoveRows"]
        unsafe fn end_remove_rows(self: Pin<&mut Inbox>);
        #[inherit]
        #[cxx_name = "beginMoveRows"]
        unsafe fn begin_move_rows(self: Pin<&mut Inbox>, src: &QModelIndex, first: i32, last: i32, dst: &QModelIndex, child: i32) -> bool;
        #[inherit]
        #[cxx_name = "endMoveRows"]
        unsafe fn end_move_rows(self: Pin<&mut Inbox>);
        #[inherit]
        #[cxx_name = "beginResetModel"]
        unsafe fn begin_reset_model(self: Pin<&mut Inbox>);
        #[inherit]
        #[cxx_name = "endResetModel"]
        unsafe fn end_reset_model(self: Pin<&mut Inbox>);
        #[inherit]
        fn index(self: &Inbox, row: i32, column: i32, parent: &QModelIndex) -> QModelIndex;
        #[inherit]
        #[qsignal]
        #[cxx_name = "dataChanged"]
        fn data_changed(self: Pin<&mut Inbox>, top_left: &QModelIndex, bottom_right: &QModelIndex, roles: &QVector_i32);
    }
}

use crate::logic::{self, Change};
use std::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QByteArray, QHash, QHashPair_i32_QByteArray, QList, QMap, QMapPair_QString_QVariant, QModelIndex, QString, QStringList, QVariant, QVector};
use std::sync::Mutex;

/// The records main() loaded, handed to the singleton when QML makes it.
pub static LOADED: Mutex<Option<logic::Inbox>> = Mutex::new(None);

static QM_EN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/inbox_en.qm"));
static QM_JA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/inbox_ja.qm"));

const ROLES: [&str; 14] = [
    "issueId", "key", "title", "author", "assignee", "avatar", "closed", "priority", "tags", "starred", "comments", "created", "updated", "body",
];
const USER_ROLE: i32 = 0x0100;

pub struct InboxRust {
    core: logic::Inbox,
    view: i32,
    tag: QString,
    search: QString,
    sort_key: i32,
    count: i32,
    current_id: i32,
    open_id: i32,
    tab: i32,
    revision: i32,
    people: QStringList,
    tags: QStringList,
    theme_mode: i32,
    system_dark: bool,
    dark: bool,
    language: QString,
    reduce_motion: bool,
    animate_rows: bool,
    me: QString,
}

fn string_list(v: &[String]) -> QStringList {
    v.iter().map(|s| QString::from(s.as_str())).collect()
}

impl Default for InboxRust {
    fn default() -> Self {
        let core = LOADED.lock().unwrap().take().expect("issues loaded before the QML");
        InboxRust {
            count: core.count(),
            people: string_list(&core.people),
            tags: string_list(&core.tags),
            core,
            view: 0,
            tag: QString::default(),
            search: QString::default(),
            sort_key: 0,
            current_id: 0,
            open_id: 0,
            tab: 0,
            revision: 0,
            theme_mode: 2,
            system_dark: false,
            dark: false,
            language: QString::from("en"),
            // Qt has no query for the desktop's reduced-motion setting, so the
            // system's value is the environment's (INBOX_REDUCE_MOTION=1).
            reduce_motion: std::env::var("INBOX_REDUCE_MOTION").is_ok_and(|v| v.parse::<i32>().unwrap_or(0) != 0),
            animate_rows: false,
            me: QString::from(logic::ME),
        }
    }
}

/// The style, the avatar provider, and exit(1) if the QML fails to load.
pub fn glue_init(engine: Pin<&mut cxx_qt_lib::QQmlApplicationEngine>, dir: &str) {
    qobject::inbox_glue_init(engine, dir);
}

/// `loadFromModule("Inbox", "Main")`, which cxx-qt-lib does not bind.
pub fn load_main(engine: Pin<&mut cxx_qt_lib::QQmlApplicationEngine>) {
    qobject::inbox_load_main(engine);
}

/// Before the QML loads: English has its own catalogue too, for the plural forms.
pub fn start_language() {
    qobject::inbox_set_language("en", QM_EN);
}

fn map(entries: &[(&str, QVariant)]) -> QVariant {
    let mut m = QMap::<QMapPair_QString_QVariant>::default();
    for (k, v) in entries {
        m.insert(QString::from(*k), v.clone());
    }
    QVariant::from(&m)
}

fn ints(v: impl IntoIterator<Item = i32>) -> QVariant {
    let l: QList<QVariant> = v.into_iter().map(|x| QVariant::from(&x)).collect();
    QVariant::from(&l)
}

fn qs(s: &str) -> QVariant {
    QVariant::from(&QString::from(s))
}

impl qobject::Inbox {
    fn set_current(mut self: Pin<&mut Self>, id: i32) {
        if id != self.current_id {
            self.as_mut().rust_mut().current_id = id;
            self.current_id_changed();
        }
    }
    fn set_open(mut self: Pin<&mut Self>, id: i32) {
        if id != self.open_id {
            self.as_mut().rust_mut().open_id = id;
            self.open_id_changed();
        }
    }
    fn set_animate(mut self: Pin<&mut Self>, on: bool) {
        if on != self.animate_rows {
            self.as_mut().rust_mut().animate_rows = on;
            self.animate_rows_changed();
        }
    }
    /// The list's count and every binding that passes `revision` see a change.
    fn bump(mut self: Pin<&mut Self>) {
        let n = self.core.count();
        if n != self.count {
            self.as_mut().rust_mut().count = n;
            self.as_mut().count_changed();
        }
        let r = self.revision + 1;
        self.as_mut().rust_mut().revision = r;
        self.revision_changed();
    }
    /// A change the list should not animate: the whole list resets.
    fn quietly(mut self: Pin<&mut Self>, change: impl FnOnce(&mut logic::Inbox)) {
        self.as_mut().set_animate(false);
        unsafe { self.as_mut().begin_reset_model() };
        change(&mut self.as_mut().rust_mut().get_mut().core);
        unsafe { self.as_mut().end_reset_model() };
        self.bump();
    }
    /// Announce one row's change the way a sorted, filtered proxy would.
    fn apply(mut self: Pin<&mut Self>, src: usize) {
        let (change, rows) = self.core.plan(src);
        let root = QModelIndex::default();
        unsafe {
            match change {
                Change::Removed(r) => {
                    self.as_mut().begin_remove_rows(&root, r as i32, r as i32);
                    self.as_mut().rust_mut().get_mut().core.commit(rows);
                    self.as_mut().end_remove_rows();
                }
                Change::Inserted(r) => {
                    self.as_mut().begin_insert_rows(&root, r as i32, r as i32);
                    self.as_mut().rust_mut().get_mut().core.commit(rows);
                    self.as_mut().end_insert_rows();
                }
                Change::Moved { from, to } => {
                    let dst = if to > from { to + 1 } else { to } as i32;
                    let _ = self.as_mut().begin_move_rows(&root, from as i32, from as i32, &root, dst);
                    self.as_mut().rust_mut().get_mut().core.commit(rows);
                    self.as_mut().end_move_rows();
                    let i = self.index(to as i32, 0, &root);
                    self.as_mut().data_changed(&i, &i, &QVector::default());
                }
                Change::Updated(r) => {
                    self.as_mut().rust_mut().get_mut().core.commit(rows);
                    let i = self.index(r as i32, 0, &root);
                    self.as_mut().data_changed(&i, &i, &QVector::default());
                }
                Change::None => self.as_mut().rust_mut().get_mut().core.commit(rows),
            }
        }
        self.bump();
    }

    pub fn set_search(mut self: Pin<&mut Self>, s: QString) {
        if s == self.search {
            return;
        }
        let text = s.to_string();
        self.as_mut().rust_mut().search = s;
        self.as_mut().quietly(|c| c.set_search(&text));
        self.as_mut().search_changed();
        self.scroll_to_top();
    }

    pub fn set_sort_key(mut self: Pin<&mut Self>, k: i32) {
        self.as_mut().rust_mut().sort_key = k;
        self.as_mut().quietly(|c| c.set_sort(k));
        self.as_mut().sort_key_changed();
        self.scroll_to_top();
    }

    fn update_dark(mut self: Pin<&mut Self>) {
        let dark = if self.theme_mode == 2 { self.system_dark } else { self.theme_mode == 1 };
        self.as_mut().rust_mut().dark = dark;
        self.theme_mode_changed();
    }
    pub fn set_theme_mode(mut self: Pin<&mut Self>, m: i32) {
        if m != self.theme_mode {
            self.as_mut().rust_mut().theme_mode = m;
            self.update_dark();
        }
    }
    pub fn set_system_dark(mut self: Pin<&mut Self>, d: bool) {
        if d != self.system_dark {
            self.as_mut().rust_mut().system_dark = d;
            self.update_dark();
        }
    }

    pub fn set_language(mut self: Pin<&mut Self>, l: QString) {
        if l == self.language {
            return;
        }
        let lang = l.to_string();
        self.as_mut().rust_mut().language = l;
        qobject::inbox_set_language(&lang, if lang == "ja" { QM_JA } else { QM_EN });
        self.language_changed();
    }

    pub fn show_view(mut self: Pin<&mut Self>, view: i32, tag: &QString) {
        self.as_mut().rust_mut().view = view;
        self.as_mut().rust_mut().tag = tag.clone();
        let t = tag.to_string();
        self.as_mut().quietly(|c| c.set_view(view, &t));
        self.as_mut().view_changed();
        self.scroll_to_top();
    }

    pub fn select(mut self: Pin<&mut Self>, id: i32, open: bool) {
        self.as_mut().set_current(id);
        if open {
            self.set_open(id);
        }
    }

    pub fn step(self: Pin<&mut Self>, delta: i32) -> i32 {
        let Some(row) = self.core.step(self.current_id, delta) else { return -1 };
        let id = self.core.id_at_row(row as i64);
        self.set_current(id);
        row as i32
    }

    pub fn step_to(self: Pin<&mut Self>, end: bool) -> i32 {
        let n = self.core.count();
        self.step(if end { n } else { -n })
    }

    pub fn open_current(self: Pin<&mut Self>) {
        let id = self.current_id;
        if id != 0 {
            self.set_open(id);
        }
    }

    pub fn issue(&self, id: i32, _revision: i32) -> QVariant {
        let Some(i) = self.core.by_id(id) else { return map(&[]) };
        let body: QStringList = i.body.split("\n\n").map(QString::from).collect();
        map(&[
            ("id", QVariant::from(&i.id)),
            ("key", qs(&i.key)),
            ("title", qs(&i.title)),
            ("author", qs(&i.author)),
            ("assignee", qs(&i.assignee)),
            ("avatar", qs(&i.avatar_nn())),
            ("closed", QVariant::from(&i.closed)),
            ("priority", QVariant::from(&i.priority)),
            ("tags", QVariant::from(&string_list(&i.tags))),
            ("starred", QVariant::from(&i.starred)),
            ("comments", QVariant::from(&i.comments)),
            ("created", QVariant::from(&i.created)),
            ("updated", QVariant::from(&i.updated)),
            ("body", QVariant::from(&body)),
            ("bodyText", qs(&i.body)),
        ])
    }

    pub fn save(mut self: Pin<&mut Self>, id: i32, title: &QString, tags: &QString, priority: i32, assignee: &QString, body: &QString) {
        if self.core.row_of_id(id).is_none() {
            return;
        }
        let (t, g, a, b) = (title.to_string(), tags.to_string(), assignee.to_string(), body.to_string());
        self.as_mut().quietly(|c| {
            c.save(id, &t, &g, priority, &a, &b);
        });
        self.as_mut().set_tab(0);
        self.scroll_to_top();
    }

    pub fn toggle_closed(mut self: Pin<&mut Self>, id: i32) {
        // The selection moves to the row after the one that leaves, before it leaves.
        let Some((leaves, next)) = self.core.leaving(id) else { return };
        self.as_mut().set_animate(true);
        let Some(src) = self.as_mut().rust_mut().get_mut().core.flip_closed(id) else { return };
        self.as_mut().apply(src);
        if leaves {
            self.as_mut().set_current(next);
            self.set_open(next);
        }
    }

    pub fn new_issue(mut self: Pin<&mut Self>) {
        // A new row has to be visible to be inserted: leave a search or view that hides it.
        if self.view != 0 && self.view != 1 {
            self.as_mut().show_view(0, &QString::default());
        }
        if !self.search.is_empty() {
            self.as_mut().rust_mut().search = QString::default();
            self.as_mut().quietly(|c| c.set_search(""));
            self.as_mut().search_changed();
        }
        self.as_mut().set_animate(true);
        let (id, src) = self.as_mut().rust_mut().get_mut().core.add_new();
        self.as_mut().apply(src);
        self.as_mut().set_current(id);
        self.as_mut().set_open(id);
        self.as_mut().set_tab(1);
        self.scroll_to_top();
    }

    pub fn chart(&self, _revision: i32) -> QVariant {
        let (counts, dates, max) = self.core.chart();
        map(&[
            ("values", ints(counts)),
            ("months", ints(dates.iter().map(|d| d.0 as i32))),
            ("days", ints(dates.iter().map(|d| d.1 as i32))),
            ("max", QVariant::from(&max)),
        ])
    }

    pub fn stats(&self, _revision: i32) -> QVariant {
        let (open, closed, p) = self.core.stats();
        map(&[
            ("open", QVariant::from(&open)),
            ("closed", QVariant::from(&closed)),
            ("p0", QVariant::from(&p[0])),
            ("p1", QVariant::from(&p[1])),
            ("p2", QVariant::from(&p[2])),
            ("p3", QVariant::from(&p[3])),
        ])
    }

    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(i) = self.core.at_row(index.row() as usize) else { return QVariant::default() };
        match role - USER_ROLE - 1 {
            0 => QVariant::from(&i.id),
            1 => qs(&i.key),
            2 => qs(&i.title),
            3 => qs(&i.author),
            4 => qs(&i.assignee),
            5 => qs(&i.avatar_nn()),
            6 => QVariant::from(&i.closed),
            7 => QVariant::from(&i.priority),
            8 => QVariant::from(&string_list(&i.tags)),
            9 => QVariant::from(&i.starred),
            10 => QVariant::from(&i.comments),
            11 => QVariant::from(&i.created),
            12 => QVariant::from(&i.updated),
            13 => qs(&i.body),
            _ if role == 0 => qs(&i.title), // Qt::DisplayRole
            _ => QVariant::default(),
        }
    }

    pub fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        let mut roles = QHash::<QHashPair_i32_QByteArray>::default();
        for (n, name) in ROLES.iter().enumerate() {
            roles.insert(USER_ROLE + 1 + n as i32, QByteArray::from(*name));
        }
        roles
    }

    pub fn row_count(&self, parent: &QModelIndex) -> i32 {
        if parent.is_valid() { 0 } else { self.core.count() }
    }
}
