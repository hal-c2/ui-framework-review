//! The `Mail` singleton of qt/src/mail.h as a CXX-Qt QObject. It is the
//! conversation list model itself (a QAbstractListModel), so the QML's
//! `Mail.conversations` reads `Mail` (see NOTES.md, DECISION). Store, search,
//! MIME, the sanitiser and the composer's rules are the mailstore crate's.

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
    }

    // What CXX-Qt 0.10 does not bind (cpp/glue.cpp).
    unsafe extern "C++" {
        include!("inbox_cxxqt/cpp/glue.h");
        include!("cxx-qt-lib/qqmlapplicationengine.h");
        type QQmlApplicationEngine = cxx_qt_lib::QQmlApplicationEngine;
        fn inbox_glue_init(engine: Pin<&mut QQmlApplicationEngine>);
        fn inbox_load_main(engine: Pin<&mut QQmlApplicationEngine>);
        fn inbox_set_language(language: &str, qm: &[u8]);
        fn inbox_date_text(secs: i64, now: i64, japanese: bool) -> QString;
        fn inbox_header_date(secs: i64, japanese: bool) -> QString;
        fn inbox_format_size(bytes: i64, japanese: bool) -> QString;
        fn inbox_open_url(url: &QString);
        fn inbox_open_file(path: &QString);
    }

    // What the C++ image provider asks Rust for, and what glue.cpp tells it.
    extern "Rust" {
        fn inbox_image_bytes(kind: &str, message: usize, key: &str) -> Vec<u8>;
        fn inbox_icon_svg(name: &str) -> String;
        fn inbox_first_frame();
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[base = QAbstractListModel]
        #[qproperty(i32, folder, READ, WRITE = set_folder, NOTIFY)]
        #[qproperty(QString, query, READ, WRITE = set_query, NOTIFY = query_changed)]
        #[qproperty(bool, searching, READ, NOTIFY = query_changed)]
        #[qproperty(i32, count, READ, NOTIFY = rows_changed)]
        #[qproperty(QVariant, badges, READ, NOTIFY = counts_changed)]
        #[qproperty(i32, selected, READ, NOTIFY = selected_changed)]
        #[qproperty(bool, has_open, cxx_name = "hasOpen", READ, NOTIFY = open_changed)]
        #[qproperty(QVariant, message, READ, NOTIFY = open_changed)]
        #[qproperty(QVariant, earlier, READ, NOTIFY = open_changed)]
        #[qproperty(bool, open_starred, cxx_name = "openStarred", READ, NOTIFY = flags_changed)]
        #[qproperty(bool, can_archive, cxx_name = "canArchive", READ, NOTIFY = flags_changed)]
        #[qproperty(QString, html, READ, NOTIFY = html_changed)]
        #[qproperty(i32, blocked, READ, NOTIFY = html_changed)]
        #[qproperty(QString, language, READ, WRITE = set_language, NOTIFY)]
        type Mail = super::MailRust;
    }

    // The store is read on a thread and handed to `Mail` on the Qt thread.
    impl cxx_qt::Threading for Mail {}
    impl cxx_qt::Initialize for Mail {}

    extern "RustQt" {
        #[qsignal]
        #[cxx_name = "queryChanged"]
        fn query_changed(self: Pin<&mut Mail>);
        #[qsignal]
        #[cxx_name = "rowsChanged"]
        fn rows_changed(self: Pin<&mut Mail>);
        #[qsignal]
        #[cxx_name = "countsChanged"]
        fn counts_changed(self: Pin<&mut Mail>);
        #[qsignal]
        #[cxx_name = "selectedChanged"]
        fn selected_changed(self: Pin<&mut Mail>);
        #[qsignal]
        #[cxx_name = "openChanged"]
        fn open_changed(self: Pin<&mut Mail>);
        #[qsignal]
        #[cxx_name = "flagsChanged"]
        fn flags_changed(self: Pin<&mut Mail>);
        #[qsignal]
        #[cxx_name = "htmlChanged"]
        fn html_changed(self: Pin<&mut Mail>);

        #[cxx_name = "setFolder"]
        fn set_folder(self: Pin<&mut Mail>, folder: i32);
        #[cxx_name = "setQuery"]
        fn set_query(self: Pin<&mut Mail>, query: QString);
        #[cxx_name = "setLanguage"]
        fn set_language(self: Pin<&mut Mail>, language: QString);

        #[qinvokable]
        fn select(self: Pin<&mut Mail>, row: i32);
        #[qinvokable]
        fn open(self: Pin<&mut Mail>, row: i32);
        #[qinvokable]
        #[cxx_name = "toggleStar"]
        fn toggle_star(self: Pin<&mut Mail>);
        #[qinvokable]
        #[cxx_name = "toggleRead"]
        fn toggle_read(self: Pin<&mut Mail>);
        #[qinvokable]
        fn archive(self: Pin<&mut Mail>);
        #[qinvokable]
        #[cxx_name = "loadImages"]
        fn load_images(self: Pin<&mut Mail>);
        /// The body text as paragraphs: {text (escaped, links made links), level (quote depth), plain}.
        #[qinvokable]
        #[cxx_name = "plainBlocks"]
        fn plain_blocks(self: &Mail, message: i32) -> QVariant;
        #[qinvokable]
        #[cxx_name = "replyFields"]
        fn reply_fields(self: &Mail) -> QVariant;
        /// {kind: 0 none, 1 required, 2 invalid; entry}
        #[qinvokable]
        #[cxx_name = "toError"]
        fn to_error(self: &Mail, to: &QString) -> QVariant;
        #[qinvokable]
        #[cxx_name = "saveDraft"]
        fn save_draft(self: Pin<&mut Mail>, to: &QString, cc: &QString, subject: &QString, body: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "saveAttachment"]
        fn save_attachment(self: &Mail, k: i32) -> QString;
        #[qinvokable]
        #[cxx_name = "openAttachment"]
        fn open_attachment(self: &Mail, k: i32);
        #[qinvokable]
        #[cxx_name = "openLink"]
        fn open_link(self: &Mail, url: &QString);
    }

    // The model's side: what QAbstractListModel asks for, and what it offers.
    unsafe extern "RustQt" {
        #[qinvokable]
        #[cxx_override]
        fn data(self: &Mail, index: &QModelIndex, role: i32) -> QVariant;
        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &Mail) -> QHash_i32_QByteArray;
        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &Mail, parent: &QModelIndex) -> i32;

        #[inherit]
        #[cxx_name = "beginRemoveRows"]
        unsafe fn begin_remove_rows(self: Pin<&mut Mail>, parent: &QModelIndex, first: i32, last: i32);
        #[inherit]
        #[cxx_name = "endRemoveRows"]
        unsafe fn end_remove_rows(self: Pin<&mut Mail>);
        #[inherit]
        #[cxx_name = "beginInsertRows"]
        unsafe fn begin_insert_rows(self: Pin<&mut Mail>, parent: &QModelIndex, first: i32, last: i32);
        #[inherit]
        #[cxx_name = "endInsertRows"]
        unsafe fn end_insert_rows(self: Pin<&mut Mail>);
        #[inherit]
        fn index(self: &Mail, row: i32, column: i32, parent: &QModelIndex) -> QModelIndex;
        #[inherit]
        #[qsignal]
        #[cxx_name = "dataChanged"]
        fn data_changed(self: Pin<&mut Mail>, top_left: &QModelIndex, bottom_right: &QModelIndex, roles: &QVector_i32);
    }
}

use crate::fit;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QByteArray, QHash, QHashPair_i32_QByteArray, QList, QMap, QMapPair_QString_QVariant, QModelIndex, QString, QVariant, QVector};
use mailstore::{Row, Store, ToError};
use std::cell::OnceCell;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{LazyLock, Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::thread::JoinHandle;

/// The store: empty until `Mail` takes the one `read_store` read. The image
/// provider reads it from the engine's image threads, so it is shared, not
/// owned by `Mail`.
static STORE: LazyLock<RwLock<Store>> = LazyLock::new(Default::default);

/// The thread reading the store, until `Mail` waits for it.
static READING: Mutex<Option<JoinHandle<Result<Store, String>>>> = Mutex::new(None);

fn store() -> RwLockReadGuard<'static, Store> {
    STORE.read().unwrap_or_else(|e| e.into_inner())
}

fn store_mut() -> RwLockWriteGuard<'static, Store> {
    STORE.write().unwrap_or_else(|e| e.into_inner())
}

/// Starts reading the store on a thread, before the QML loads.
pub fn read_store(dir: PathBuf) {
    let reader = std::thread::spawn(move || Store::open(&dir).map_err(|e| format!("{}: {e}", dir.display())));
    *READING.lock().unwrap_or_else(|e| e.into_inner()) = Some(reader);
}

impl cxx_qt::Initialize for qobject::Mail {
    fn initialize(self: Pin<&mut Self>) {
        let Some(reader) = READING.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let read = reader.join().unwrap_or_else(|_| Err("the store reader panicked".into()));
            // Window first, rows after: a store read before the first frame waits for it.
            after_first_frame(move || {
                // Fails only once Mail is gone, when the app is closing.
                let _ = qt.queue(move |mail| mail.loaded(read));
            });
        });
    }
}

/// Whether the window has swapped its first frame; until it has, what waits for it.
enum FirstFrame {
    Waiting(Option<Box<dyn FnOnce() + Send>>),
    Shown,
}

static FIRST_FRAME: Mutex<FirstFrame> = Mutex::new(FirstFrame::Waiting(None));

/// Runs `then` once the window has swapped its first frame: now, if it has.
fn after_first_frame(then: impl FnOnce() + Send + 'static) {
    let mut frame = FIRST_FRAME.lock().unwrap_or_else(|e| e.into_inner());
    match &mut *frame {
        FirstFrame::Waiting(waiting) => *waiting = Some(Box::new(then)),
        FirstFrame::Shown => {
            drop(frame);
            then();
        }
    }
}

/// glue.cpp, on the Qt thread, once the window has swapped its first frame.
fn inbox_first_frame() {
    let was = std::mem::replace(&mut *FIRST_FRAME.lock().unwrap_or_else(|e| e.into_inner()), FirstFrame::Shown);
    if let FirstFrame::Waiting(Some(then)) = was {
        then();
    }
}

static QM_EN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/inbox_en.qm"));
static QM_JA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/inbox_ja.qm"));

const USER_ROLE: i32 = 0x0100;
const ROLES: [&str; 12] = [
    "sender", "subject", "date", "count", "unread", "starred", "attachment", "snippet", "initials", "hue",
    "subjectMarks", "senderMarks",
];
const DATE_ROLE: i32 = USER_ROLE + 3;

pub struct MailRust {
    folder: i32,
    query: QString,
    searching: bool,
    count: i32,
    badges: QVariant,
    selected: i32,
    has_open: bool,
    message: QVariant,
    earlier: QVariant,
    open_starred: bool,
    can_archive: bool,
    html: QString,
    blocked: i32,
    language: QString,

    rows: Vec<Row>,
    words: Vec<String>,
    /// The selected and the open conversation, by id: the selection follows
    /// the conversation when the list changes (SPEC §3).
    selected_id: Option<String>,
    open_id: Option<String>,
    open_message: Option<usize>,
    load_remote: bool,
    /// Row snippets, made when a row first shows.
    snippets: Vec<OnceCell<String>>,
}

impl Default for MailRust {
    fn default() -> Self {
        let n = store().messages.len();
        let mut m = MailRust {
            folder: mailstore::INBOX as i32,
            query: QString::default(),
            searching: false,
            count: 0,
            badges: QVariant::default(),
            selected: -1,
            has_open: false,
            message: map(&[]),
            earlier: list(Vec::new()),
            open_starred: false,
            can_archive: false,
            html: QString::default(),
            blocked: 0,
            language: QString::from("en"),
            rows: Vec::new(),
            words: Vec::new(),
            selected_id: None,
            open_id: None,
            open_message: None,
            load_remote: false,
            snippets: (0..n).map(|_| OnceCell::new()).collect(),
        };
        let (rows, words) = store().search(mailstore::INBOX, "");
        m.count = rows.len() as i32;
        m.rows = rows;
        m.words = words;
        m.badges = badges();
        m
    }
}

pub fn glue_init(engine: Pin<&mut cxx_qt_lib::QQmlApplicationEngine>) {
    qobject::inbox_glue_init(engine);
}

pub fn load_main(engine: Pin<&mut cxx_qt_lib::QQmlApplicationEngine>) {
    qobject::inbox_load_main(engine);
}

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

fn list(v: Vec<QVariant>) -> QVariant {
    let l: QList<QVariant> = v.into_iter().collect();
    QVariant::from(&l)
}

fn qs(s: &str) -> QVariant {
    QVariant::from(&QString::from(s))
}

fn int(i: i32) -> QVariant {
    QVariant::from(&i)
}

fn boolean(b: bool) -> QVariant {
    QVariant::from(&b)
}

fn badges() -> QVariant {
    let s = store();
    list(
        (0..mailstore::FOLDERS.len())
            .map(|f| int(if f == mailstore::DRAFTS { s.folder_len(f) } else { s.folder_unread(f) } as i32))
            .collect(),
    )
}

fn marks(text: &str, q: &[String]) -> QVariant {
    if q.is_empty() {
        return list(Vec::new());
    }
    list(mailstore::marks_utf16(text, q).into_iter().map(|(s, e)| list(vec![int(s as i32), int(e as i32)])).collect())
}

fn display(a: &mailstore::Addr) -> &str {
    if a.name.is_empty() { &a.addr } else { &a.name }
}

/// qt/src/mail.cpp's fileIcon: the card's icon from the type, else the extension.
fn file_icon(mime: &str, name: &str) -> &'static str {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    if mime.starts_with("image/") {
        "file-image"
    } else if mime == "application/pdf" {
        "file-pdf"
    } else if mime == "text/calendar" || ext == "ics" {
        "file-calendar"
    } else if mime == "text/csv" || ext == "csv" {
        "file-table"
    } else if mime.contains("zip") {
        "file-zip"
    } else if mime.starts_with("text/") {
        "file-text"
    } else {
        "file"
    }
}

/// `(https?://[^\s<>"]+[^\s<>".,;:!?)\]]|mailto:[^\s<>"]+)` made links, the rest escaped.
fn linkify(line: &str) -> String {
    let stop = |c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"');
    let mut out = String::with_capacity(line.len());
    let mut at = 0;
    let mut i = 0;
    while i < line.len() {
        let rest = &line[i..];
        let scheme = ["https://", "http://", "mailto:"].into_iter().find(|s| rest.starts_with(s));
        if let Some(s) = scheme {
            let body_end = rest.find(stop).unwrap_or(rest.len());
            let mut end = body_end;
            if s != "mailto:" {
                // The last character may not be punctuation that usually ends a sentence.
                while end > s.len() {
                    let c = rest[..end].chars().next_back().unwrap_or(' ');
                    if ".,;:!?)]".contains(c) {
                        end -= c.len_utf8();
                    } else {
                        break;
                    }
                }
            }
            // http(s) takes two or more characters after the scheme, mailto: one or more.
            if end >= s.len() + if s == "mailto:" { 1 } else { 2 } {
                out.push_str(&escape(&line[at..i]));
                let u = escape(&rest[..end]);
                out.push_str(&format!("<a href=\"{u}\">{u}</a>"));
                i += end;
                at = i;
                continue;
            }
        }
        i += rest.chars().next().map_or(1, char::len_utf8);
    }
    out.push_str(&escape(&line[at..]));
    out
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Python's `str.splitlines()`, as qt/src/store.cpp's splitLines.
fn split_lines(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let br = matches!(
            c,
            '\n' | '\r' | '\u{0b}' | '\u{0c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        );
        if br {
            out.push(&s[start..i]);
            let mut next = i + c.len_utf8();
            if c == '\r'
                && let Some(&(j, '\n')) = it.peek()
            {
                it.next();
                next = j + 1;
            }
            start = next;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// The image provider's bytes: `att/<msg>/<k>` and `cid/<msg>/<hex cid>`.
fn inbox_image_bytes(kind: &str, message: usize, key: &str) -> Vec<u8> {
    let s = store();
    match kind {
        "att" => key.parse().ok().and_then(|k| s.attachment_bytes(message, k)).unwrap_or_default(),
        "cid" => unhex(key).and_then(|cid| s.part_by_cid(message, &cid)).map(|(_, b)| b).unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Option<String> {
    let b = s.as_bytes();
    if b.len() % 2 != 0 {
        return None;
    }
    let bytes: Option<Vec<u8>> =
        b.chunks(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok()).collect();
    String::from_utf8(bytes?).ok()
}

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        fn inbox_icon_svg(name: &str) -> String {
            match name {
                $($name => include_str!(concat!("../../corpus/icons/", $name, ".svg")).to_string(),)*
                _ => String::new(),
            }
        }
    };
}

icons!(
    "archive", "close", "drafts", "file-calendar", "file-image", "file-pdf", "file", "file-table", "file-text",
    "file-zip", "inbox", "mail", "moon", "paperclip", "reply", "search", "sent", "settings", "star-filled", "star",
    "sun",
);

impl qobject::Mail {
    fn japanese(&self) -> bool {
        self.language == QString::from("ja")
    }

    fn row_index(&self, id: &Option<String>) -> i32 {
        id.as_ref().and_then(|id| self.rows.iter().position(|r| &r.conversation == id)).map_or(-1, |i| i as i32)
    }

    fn emit_selected(mut self: Pin<&mut Self>) {
        let i = self.row_index(&self.selected_id);
        self.as_mut().rust_mut().selected = i;
        self.selected_changed();
    }

    fn emit_counts(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().badges = badges();
        self.counts_changed();
    }

    fn emit_flags(mut self: Pin<&mut Self>) {
        let (starred, archivable) = match &self.open_id {
            None => (false, false),
            Some(id) => {
                let s = store();
                let t = s.row_of(id, mailstore::INBOX).map(|r| r.thread).or_else(|| {
                    (0..mailstore::FOLDERS.len()).find_map(|f| s.row_of(id, f)).map(|r| r.thread)
                });
                let t = t.unwrap_or_default();
                (
                    t.iter().any(|&i| s.messages[i].flagged),
                    t.iter().any(|&i| s.messages[i].folder == mailstore::INBOX),
                )
            }
        };
        let mut r = self.as_mut().rust_mut();
        r.open_starred = starred;
        r.can_archive = archivable;
        self.flags_changed();
    }

    fn changed_row(mut self: Pin<&mut Self>, row: i32) {
        if row >= 0 && (row as usize) < self.rows.len() {
            let i = self.index(row, 0, &QModelIndex::default());
            self.as_mut().data_changed(&i, &i, &QVector::default());
        }
    }

    fn refresh_row(mut self: Pin<&mut Self>, row: usize) {
        let folder = self.folder as usize;
        let id = self.rows[row].conversation.clone();
        if let Some(mut r) = store().row_of(&id, folder) {
            r.score = self.rows[row].score;
            self.as_mut().rust_mut().rows[row] = r;
        }
        self.changed_row(row as i32);
    }

    /// Takes the store `read_store` read: the rows arrive.
    fn loaded(mut self: Pin<&mut Self>, read: Result<Store, String>) {
        let read = match read {
            Ok(read) => read,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        };
        let n = read.messages.len();
        *store_mut() = read;
        self.as_mut().rust_mut().snippets = (0..n).map(|_| OnceCell::new()).collect();
        self.as_mut().requery();
        self.emit_counts();
    }

    fn requery(mut self: Pin<&mut Self>) {
        let q = self.query.to_string();
        let (rows, words) = store().search(self.folder as usize, &q);
        let marks = words != self.words;
        self.as_mut().rust_mut().words = words;
        self.as_mut().replace_rows(rows, marks);
        {
            let mut r = self.as_mut().rust_mut();
            r.count = r.rows.len() as i32;
            r.searching = !r.words.is_empty();
        }
        self.as_mut().rows_changed();
        self.emit_selected();
    }

    /// Puts `rows` in the list with row signals rather than a reset: rows past
    /// the new end are removed, kept rows that changed (or all of them, when the
    /// marks did) are reported changed, and the new ones are inserted. A view
    /// keeps the delegates it has instead of rebuilding every one per key.
    fn replace_rows(mut self: Pin<&mut Self>, mut rows: Vec<Row>, marks: bool) {
        let root = QModelIndex::default();
        let (old, new) = (self.rows.len(), rows.len());
        if new < old {
            unsafe { self.as_mut().begin_remove_rows(&root, new as i32, old as i32 - 1) };
            self.as_mut().rust_mut().rows.truncate(new);
            unsafe { self.as_mut().end_remove_rows() };
        }
        let added = rows.split_off(old.min(new));
        let mut changed: Option<(usize, usize)> = None;
        {
            let mut r = self.as_mut().rust_mut();
            for (i, row) in rows.into_iter().enumerate() {
                let was = &r.rows[i];
                let same = was.conversation == row.conversation
                    && was.newest == row.newest
                    && was.here == row.here
                    && was.thread == row.thread;
                if marks || !same {
                    changed = Some(changed.map_or((i, i), |(first, _)| (first, i)));
                }
                r.rows[i] = row;
            }
        }
        if let Some((first, last)) = changed {
            let (a, b) = (self.index(first as i32, 0, &root), self.index(last as i32, 0, &root));
            self.as_mut().data_changed(&a, &b, &QVector::default());
        }
        if new > old {
            unsafe { self.as_mut().begin_insert_rows(&root, old as i32, new as i32 - 1) };
            self.as_mut().rust_mut().rows.extend(added);
            unsafe { self.as_mut().end_insert_rows() };
        }
    }

    fn set_folder(mut self: Pin<&mut Self>, folder: i32) {
        if folder == self.folder || folder < 0 || folder as usize >= mailstore::FOLDERS.len() {
            return;
        }
        self.as_mut().rust_mut().folder = folder;
        self.as_mut().folder_changed();
        self.requery();
    }

    fn set_query(mut self: Pin<&mut Self>, query: QString) {
        if query == self.query {
            return;
        }
        self.as_mut().rust_mut().query = query;
        self.as_mut().requery();
        self.query_changed();
    }

    fn set_language(mut self: Pin<&mut Self>, language: QString) {
        let l = language.to_string();
        if language == self.language || (l != "en" && l != "ja") {
            return;
        }
        self.as_mut().rust_mut().language = language;
        qobject::inbox_set_language(&l, if l == "ja" { QM_JA } else { QM_EN });
        if !self.rows.is_empty() {
            let root = QModelIndex::default();
            let (a, b) = (self.index(0, 0, &root), self.index(self.rows.len() as i32 - 1, 0, &root));
            let mut roles = QVector::<i32>::default();
            roles.append(DATE_ROLE);
            self.as_mut().data_changed(&a, &b, &roles);
        }
        if self.open_id.is_some() {
            self.as_mut().refresh_open(); // dates and sizes in the new locale
        }
        self.language_changed();
    }

    fn select(mut self: Pin<&mut Self>, row: i32) {
        if row < 0 || row as usize >= self.rows.len() {
            return;
        }
        let id = self.rows[row as usize].conversation.clone();
        self.as_mut().rust_mut().selected_id = Some(id);
        self.emit_selected();
    }

    fn open(mut self: Pin<&mut Self>, row: i32) {
        if row < 0 || row as usize >= self.rows.len() {
            return;
        }
        let r = self.rows[row as usize].clone();
        {
            let mut m = self.as_mut().rust_mut();
            m.selected_id = Some(r.conversation.clone());
            m.open_id = Some(r.conversation.clone());
            m.load_remote = false;
        }
        // Opening marks the conversation read (SPEC §4), every folder's messages.
        {
            let mut s = store_mut();
            for &i in &r.thread {
                s.set_seen(i, true);
            }
        }
        self.as_mut().refresh_open();
        self.as_mut().refresh_row(row as usize);
        self.as_mut().emit_selected();
        self.emit_counts();
    }

    fn refresh_open(mut self: Pin<&mut Self>) {
        let ja = self.japanese();
        let mut open_message = None;
        let (mut message, mut earlier) = (map(&[]), Vec::new());
        if let Some(id) = self.open_id.clone() {
            let s = store();
            let row = (0..mailstore::FOLDERS.len()).find_map(|f| s.row_of(&id, f));
            if let Some(row) = row {
                let t = s.thread_oldest_first(&row);
                let newest = *t.last().expect("a conversation has a message");
                open_message = Some(newest);
                for &k in &t[..t.len() - 1] {
                    let m = &s.messages[k];
                    earlier.push(map(&[
                        ("index", int(k as i32)),
                        ("sender", qs(m.sender())),
                        ("date", QVariant::from(&qobject::inbox_date_text(m.date, mailstore::NOW, ja))),
                        ("snippet", qs(&mailstore::snippet(&m.text))),
                    ]));
                }
                let m = &s.messages[newest];
                let attachments = m
                    .attachments
                    .iter()
                    .enumerate()
                    .map(|(k, a)| {
                        map(&[
                            ("name", qs(&a.name)),
                            ("type", qs(&a.mime)),
                            ("size", QVariant::from(&qobject::inbox_format_size(a.size as i64, ja))),
                            ("icon", qs(file_icon(&a.mime, &a.name))),
                            ("image", boolean(a.mime.starts_with("image/"))),
                            ("url", qs(&format!("image://mail/att/{newest}/{k}"))),
                        ])
                    })
                    .collect();
                let names = |l: &[mailstore::Addr]| list(l.iter().map(|a| qs(display(a))).collect());
                message = map(&[
                    ("index", int(newest as i32)),
                    ("subject", qs(&m.subject)),
                    ("fromName", qs(&m.from.name)),
                    ("fromAddress", qs(&m.from.addr)),
                    ("date", QVariant::from(&qobject::inbox_header_date(m.date, ja))),
                    ("to", names(&m.to)),
                    ("cc", names(&m.cc)),
                    ("hasHtml", boolean(m.has_html)),
                    ("attachments", list(attachments)),
                ]);
            }
        }
        {
            let mut r = self.as_mut().rust_mut();
            r.open_message = open_message;
            r.has_open = open_message.is_some();
            r.message = message;
            r.earlier = list(earlier);
        }
        self.as_mut().update_html();
        self.as_mut().open_changed();
        self.emit_flags();
    }

    fn update_html(mut self: Pin<&mut Self>) {
        let (mut html, mut blocked) = (String::new(), 0);
        if let Some(msg) = self.open_message {
            let s = store();
            if let Some(source) = s.html(msg) {
                let cid_url = |cid: &str| {
                    s.part_by_cid(msg, cid).map(|_| format!("image://mail/cid/{msg}/{}", hex(cid)))
                };
                let blank = |w: u32, h: u32| format!("image://mail/blank/{w}x{h}");
                let clean = mailstore::sanitize_remote(&source, self.load_remote, &cid_url, &blank, &mailstore::remote::data_url);
                html = fit::fit(&clean.html, fit::WIDTH);
                blocked = clean.blocked as i32;
            }
        }
        {
            let mut r = self.as_mut().rust_mut();
            r.html = QString::from(html.as_str());
            r.blocked = blocked;
        }
        self.html_changed();
    }

    fn load_images(mut self: Pin<&mut Self>) {
        if self.load_remote || self.open_message.is_none() {
            return;
        }
        self.as_mut().rust_mut().load_remote = true;
        self.update_html();
    }

    fn newest_here(&self, conversation: &str) -> Option<usize> {
        store().row_of(conversation, self.folder as usize).map(|r| r.newest)
    }

    fn toggle_star(mut self: Pin<&mut Self>) {
        let row = self.selected;
        if row < 0 || row as usize >= self.rows.len() {
            return;
        }
        let r = self.rows[row as usize].clone();
        let newest = self.newest_here(&r.conversation);
        {
            let mut s = store_mut();
            if s.starred(&r) {
                for &i in &r.thread {
                    s.set_flagged(i, false);
                }
            } else if let Some(n) = newest {
                s.set_flagged(n, true);
            }
        }
        self.as_mut().refresh_row(row as usize);
        self.emit_flags();
    }

    fn toggle_read(mut self: Pin<&mut Self>) {
        let row = self.selected;
        if row < 0 || row as usize >= self.rows.len() {
            return;
        }
        let r = self.rows[row as usize].clone();
        let newest = self.newest_here(&r.conversation);
        {
            let mut s = store_mut();
            if s.unread(&r) {
                for &i in &r.here {
                    s.set_seen(i, true);
                }
            } else if let Some(n) = newest {
                s.set_seen(n, false);
            }
        }
        self.as_mut().refresh_row(row as usize);
        self.emit_counts();
    }

    fn archive(mut self: Pin<&mut Self>) {
        let row = self.selected;
        if row < 0 || row as usize >= self.rows.len() {
            return;
        }
        let conversation = self.rows[row as usize].conversation.clone();
        let in_inbox = self.folder as usize == mailstore::INBOX;
        store_mut().archive(&conversation);
        self.as_mut().emit_counts();
        if !in_inbox {
            self.emit_flags();
            return;
        }
        unsafe { self.as_mut().begin_remove_rows(&QModelIndex::default(), row, row) };
        {
            let mut r = self.as_mut().rust_mut();
            r.rows.remove(row as usize);
            r.count = r.rows.len() as i32;
        }
        unsafe { self.as_mut().end_remove_rows() };
        self.as_mut().rows_changed();
        // The selection moves to the next row, and the view follows it (SPEC §4 Toolbar).
        if self.rows.is_empty() {
            {
                let mut r = self.as_mut().rust_mut();
                r.selected_id = None;
                r.open_id = None;
            }
            self.as_mut().refresh_open();
            self.emit_selected();
            return;
        }
        let next = row.min(self.rows.len() as i32 - 1);
        self.open(next);
    }

    fn plain_blocks(&self, message: i32) -> QVariant {
        let s = store();
        let Some(m) = usize::try_from(message).ok().and_then(|i| s.messages.get(i)) else {
            return list(Vec::new());
        };
        let mut lines: Vec<String> = split_lines(&m.text).into_iter().map(String::from).collect();
        if s.flowed(message as usize) {
            // RFC 3676: a line ending in a space continues on the next.
            let mut joined: Vec<String> = Vec::with_capacity(lines.len());
            for l in lines {
                match joined.last_mut() {
                    Some(last) if last.ends_with(' ') && last != "-- " => last.push_str(&l),
                    _ => joined.push(l),
                }
            }
            lines = joined;
        }
        list(
            lines
                .iter()
                .map(|line| {
                    let (mut level, mut i) = (0, 0);
                    let b = line.as_bytes();
                    while i < b.len() && (b[i] == b'>' || (level > 0 && b[i] == b' ')) {
                        if b[i] == b'>' {
                            level += 1;
                        }
                        i += 1;
                    }
                    let text = if level > 0 { &line[i..] } else { line.as_str() };
                    map(&[("text", qs(&linkify(text))), ("level", int(level)), ("plain", qs(text))])
                })
                .collect(),
        )
    }

    fn reply_fields(&self) -> QVariant {
        let Some(i) = self.open_message else { return map(&[]) };
        let s = store();
        let m = &s.messages[i];
        let to = if m.from.name.is_empty() { m.from.addr.clone() } else { format!("{} <{}>", m.from.name, m.from.addr) };
        map(&[
            ("to", qs(&to)),
            ("subject", qs(&format!("Re: {}", mailstore::strip_prefix(&m.subject)))),
            ("date", QVariant::from(&qobject::inbox_header_date(m.date, self.japanese()))),
            ("name", qs(m.sender())),
            ("quoted", qs(&s.quoted(i))),
        ])
    }

    fn to_error(&self, to: &QString) -> QVariant {
        let (kind, entry) = match mailstore::validate_to(&to.to_string()) {
            Ok(()) => (0, String::new()),
            Err(ToError::Required) => (1, String::new()),
            Err(ToError::Invalid(e)) => (2, e),
        };
        map(&[("kind", int(kind)), ("entry", qs(&entry))])
    }

    fn save_draft(mut self: Pin<&mut Self>, to: &QString, cc: &QString, subject: &QString, body: &QString) -> bool {
        let dir = match std::env::var_os("MAIL_DRAFTS_DIR") {
            Some(d) => PathBuf::from(d),
            None => PathBuf::from(std::env::var_os("MAIL_STORE").unwrap_or_default()).join("Drafts"),
        };
        let saved = store_mut().save_draft(
            &dir,
            self.open_message,
            &to.to_string(),
            &cc.to_string(),
            &subject.to_string(),
            &body.to_string(),
        );
        if let Err(e) = saved {
            eprintln!("save draft: {e}");
            return false;
        }
        let n = store().messages.len();
        self.as_mut().rust_mut().snippets.resize_with(n, OnceCell::new);
        self.as_mut().emit_counts();
        if self.folder as usize == mailstore::DRAFTS {
            self.requery();
        }
        true
    }

    fn save_attachment(&self, k: i32) -> QString {
        let (Some(msg), Ok(k)) = (self.open_message, usize::try_from(k)) else { return QString::default() };
        let s = store();
        let Some(a) = s.messages[msg].attachments.get(k) else { return QString::default() };
        let dir = std::env::var_os("MAIL_SAVE_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        // Only the file name: a part named "../x" must not leave the directory.
        let name = std::path::Path::new(&a.name)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "attachment".into());
        let path = dir.join(name);
        let Some(bytes) = s.attachment_bytes(msg, k) else { return QString::default() };
        if std::fs::write(&path, bytes).is_err() {
            return QString::default();
        }
        let path = std::path::absolute(&path).unwrap_or(path);
        QString::from(path.to_string_lossy().as_ref())
    }

    fn open_attachment(&self, k: i32) {
        let path = self.save_attachment(k);
        if !path.is_empty() {
            qobject::inbox_open_file(&path);
        }
    }

    fn open_link(&self, url: &QString) {
        let u = url.to_string();
        let scheme = u.split_once(':').map(|(s, _)| s.to_ascii_lowercase()).unwrap_or_default();
        if matches!(scheme.as_str(), "http" | "https" | "mailto") {
            qobject::inbox_open_url(url);
        }
    }

    fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(r) = usize::try_from(index.row()).ok().and_then(|i| self.rows.get(i)) else {
            return QVariant::default();
        };
        let s = store();
        let m = &s.messages[r.newest];
        match role - USER_ROLE - 1 {
            0 => qs(m.sender()),
            1 => qs(&mailstore::strip_prefix(&m.subject)),
            2 => QVariant::from(&qobject::inbox_date_text(m.date, mailstore::NOW, self.japanese())),
            3 => int(r.thread.len() as i32),
            4 => boolean(s.unread(r)),
            5 => boolean(s.starred(r)),
            6 => boolean(s.attachment(r)),
            7 => match self.snippets.get(r.newest) {
                Some(c) => qs(c.get_or_init(|| mailstore::snippet(&m.text))),
                None => qs(&mailstore::snippet(&m.text)),
            },
            8 => qs(&mailstore::initials(&m.from.name, &m.from.addr)),
            9 => int(mailstore::avatar_hue(&m.from.addr) as i32),
            10 => marks(&mailstore::strip_prefix(&m.subject), &self.words),
            11 => marks(m.sender(), &self.words),
            _ => QVariant::default(),
        }
    }

    fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        let mut h = QHash::<QHashPair_i32_QByteArray>::default();
        for (n, name) in ROLES.iter().enumerate() {
            h.insert(USER_ROLE + 1 + n as i32, QByteArray::from(*name));
        }
        h
    }

    fn row_count(&self, parent: &QModelIndex) -> i32 {
        if parent.is_valid() { 0 } else { self.rows.len() as i32 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links() {
        assert_eq!(linkify("see https://a.b/c."), r#"see <a href="https://a.b/c">https://a.b/c</a>."#);
        assert_eq!(linkify("<x> mailto:a@b.c"), r#"&lt;x&gt; <a href="mailto:a@b.c">mailto:a@b.c</a>"#);
        assert_eq!(linkify("http:// alone"), "http:// alone");
    }

    #[test]
    fn lines() {
        assert_eq!(split_lines("a\r\nb\n\nc"), vec!["a", "b", "", "c"]);
        assert_eq!(split_lines("a\n"), vec!["a"]);
    }

    #[test]
    fn cid_keys() {
        assert_eq!(unhex(&hex("logo@x.example")).as_deref(), Some("logo@x.example"));
    }
}
