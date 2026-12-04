//! `Mail`, the singleton the QML talks to: the qt entry's mail.h, from Rust.
//! It is also the conversation list (a QListModel itself), so the list, the
//! selection and the open conversation live in one object and a slot never
//! has to reach into a second Rust object that QML may be calling at the
//! same time.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread::JoinHandle;

use mail_parser::{MessageParser, MessagePart};
use mailstore::{DRAFTS, FOLDERS, INBOX, Row, Store, ToError};
use qtbridge::{QListModel, QListModelBase, QModelItem, QmlObject, qobject};
use serde_json::{Value, json};

use crate::{fit, images, text};

/// The thread reading the store main() named, and the store's directory, until `Mail::start` waits for it.
static READING: Mutex<Option<(JoinHandle<Result<Store, String>>, PathBuf)>> = Mutex::new(None);

/// Starts reading the store on a thread, before the QML loads.
pub fn read_store(dir: PathBuf) {
    let at = dir.clone();
    let reader = std::thread::spawn(move || {
        Store::open(&at).map_err(|e| format!("could not open the store {}: {e}", at.display()))
    });
    *READING.lock().unwrap() = Some((reader, dir));
}

/// The HTML text's width: the 540 px body less the sheet's 12 px insets (SPEC §2, MessageView.qml).
const HTML_WIDTH: f64 = 516.0;

/// One list row (SPEC §2 "The list row"). The field names are the roles
/// ConversationRow.qml reads.
#[allow(non_snake_case)]
#[derive(QModelItem, Default, Clone)]
pub struct Item {
    sender: String,
    subject: String,
    date: String,
    count: i32,
    unread: bool,
    starred: bool,
    attachment: bool,
    snippet: String,
    initials: String,
    hue: i32,
    /// Flat [start, end, start, end…] UTF-16 spans: a role holds a list of numbers, not of pairs.
    subjectMarks: Vec<i32>,
    senderMarks: Vec<i32>,
}

fn flat(spans: Vec<(usize, usize)>) -> Vec<i32> {
    spans.into_iter().flat_map(|(a, b)| [a as i32, b as i32]).collect()
}

pub struct Mail {
    store: Store,
    dir: PathBuf,
    rows: Vec<Row>,
    /// Each row's roles, made when the view first asks for them.
    items: Vec<OnceCell<Item>>,
    /// The rows a reset installs: QListModelBase::reset calls reset_unnotified between its signals.
    pending: Option<(Vec<Row>, Vec<String>)>,
    /// The rows pushes add, last first: QListModelBase::push calls insert_unnotified between its signals.
    incoming: Vec<Row>,
    words: Vec<String>,
    folder: i32,
    query: String,
    selected: String,
    open: String,
    open_message: Option<usize>,
    open_html: Option<String>,
    message: Value,
    earlier: Value,
    load_remote: bool,
    html: String,
    blocked: i32,
    language: String,
    icons: RefCell<HashMap<(String, String), String>>,
}

impl Default for Mail {
    fn default() -> Self {
        // Empty until the store is read (Mail::start).
        let dir = READING.lock().unwrap().as_ref().map(|(_, dir)| dir.clone()).expect("main() names the store");
        Mail {
            store: Store::default(),
            dir,
            rows: Vec::new(),
            items: Vec::new(),
            pending: None,
            incoming: Vec::new(),
            words: Vec::new(),
            folder: INBOX as i32,
            query: String::new(),
            selected: String::new(),
            open: String::new(),
            open_message: None,
            open_html: None,
            message: json!({}),
            earlier: json!([]),
            load_remote: false,
            html: String::new(),
            blocked: 0,
            language: "en".into(),
            icons: RefCell::new(HashMap::new()),
        }
    }
}

impl QListModel for Mail {
    type Item = Item;
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn get(&self, index: usize) -> Option<&Item> {
        let cell = self.items.get(index)?;
        Some(cell.get_or_init(|| self.item(index)))
    }
    fn set_unnotified(&mut self, index: usize, value: Item) -> bool {
        match self.items.get_mut(index) {
            Some(c) => {
                *c = OnceCell::from(value);
                true
            }
            None => false,
        }
    }
    fn remove_unnotified(&mut self, index: usize) -> Item {
        self.rows.remove(index);
        self.items.remove(index).take().unwrap_or_default()
    }
    fn insert_unnotified(&mut self, index: usize, _value: Item) {
        // The roles are made when the view first asks for them, so the pushed item is a placeholder.
        let row = self.incoming.pop().expect("a row for every push");
        self.rows.insert(index, row);
        self.items.insert(index, OnceCell::new());
    }
    fn reset_unnotified(&mut self) {
        if let Some((rows, words)) = self.pending.take() {
            self.items = rows.iter().map(|_| OnceCell::new()).collect();
            self.rows = rows;
            self.words = words;
        }
    }
}

impl Mail {
    fn ja(&self) -> bool {
        self.language == "ja"
    }

    fn item(&self, index: usize) -> Item {
        let r = &self.rows[index];
        let m = &self.store.messages[r.newest];
        let subject = mailstore::strip_prefix(&m.subject);
        let sender = m.sender().to_string();
        let marks = |t: &str| if self.words.is_empty() { Vec::new() } else { flat(mailstore::marks_utf16(t, &self.words)) };
        Item {
            subjectMarks: marks(&subject),
            senderMarks: marks(&sender),
            date: text::date_text(m.date, self.ja()),
            count: self.thread(&r.conversation).len() as i32,
            unread: self.store.unread(r),
            starred: self.store.starred(r),
            attachment: self.store.attachment(r),
            snippet: mailstore::snippet(&m.text),
            initials: mailstore::initials(&m.from.name, &m.from.addr),
            hue: mailstore::avatar_hue(&m.from.addr) as i32,
            sender,
            subject,
        }
    }

    /// The conversation's messages in every folder, oldest first.
    fn thread(&self, conversation: &str) -> Vec<usize> {
        let r = Row { conversation: conversation.to_string(), newest: 0, here: vec![], thread: vec![], score: None };
        self.store.thread_oldest_first(&r)
    }

    fn row_of(&self, conversation: &str) -> Option<usize> {
        if conversation.is_empty() {
            return None;
        }
        self.rows.iter().position(|r| r.conversation == conversation)
    }

    /// The row's roles are read again.
    fn changed(&mut self, row: usize) {
        if row < self.rows.len() {
            let v = self.item(row);
            self.set(row, v);
        }
    }

    fn requery(&mut self) {
        let (rows, words) = self.store.search(self.folder as usize, &self.query);
        // QListModelBase moves one row per signal, so a list that is mostly new rows (or mostly
        // gone ones) is a reset: there is little to keep, and thousands of single-row signals
        // would cost more than one reset.
        let kept = self.rows.len().min(rows.len());
        if kept == 0 || self.rows.len().abs_diff(rows.len()) > kept {
            self.pending = Some((rows, words));
            self.reset();
        } else {
            self.replace_rows(rows, words);
        }
        self.rows_changed();
        self.selected_changed(); // the selection follows the conversation (SPEC §3)
    }

    /// Puts `rows` in the list with row signals rather than a reset: rows past
    /// the new end are popped, kept rows the view has read are set again when
    /// they changed (or all of them, when the marks did), and the new ones are
    /// pushed. A view keeps the delegates it has instead of rebuilding every one per key.
    fn replace_rows(&mut self, rows: Vec<Row>, words: Vec<String>) {
        let marks = words != self.words;
        self.words = words;
        while self.rows.len() > rows.len() {
            self.pop();
        }
        let mut rows = rows.into_iter();
        for i in 0..self.rows.len() {
            let row = rows.next().expect("at least as many new rows as kept ones");
            let was = &self.rows[i];
            let same = was.conversation == row.conversation
                && was.newest == row.newest
                && was.here == row.here
                && was.thread == row.thread;
            self.rows[i] = row;
            if (marks || !same) && self.items[i].get().is_some() {
                self.changed(i);
            }
        }
        self.incoming = rows.rev().collect();
        while !self.incoming.is_empty() {
            self.push(Item::default());
        }
    }

    /// Takes the store `read_store` read: the rows arrive.
    fn loaded(&mut self, read: Result<Store, String>) {
        match read {
            Ok(store) => self.store = store,
            Err(e) => {
                eprintln!("{e}");
                // Main.qml quits with 1 through the event loop: exiting the process here, with
                // the render thread still drawing, crashes it on the way out.
                self.store_failed();
                return;
            }
        }
        self.requery();
        self.counts_changed();
    }

    fn refresh_open(&mut self) {
        self.message = json!({});
        self.earlier = json!([]);
        self.open_message = None;
        self.open_html = None;
        if !self.open.is_empty() {
            let t = self.thread(&self.open);
            if let Some(&last) = t.last() {
                let ja = self.ja();
                let earlier: Vec<Value> = t[..t.len() - 1]
                    .iter()
                    .map(|&i| {
                        let m = &self.store.messages[i];
                        json!({"index": i, "sender": m.sender(), "date": text::date_text(m.date, ja),
                               "snippet": mailstore::snippet(&m.text)})
                    })
                    .collect();
                let m = &self.store.messages[last];
                let attachments: Vec<Value> = m
                    .attachments
                    .iter()
                    .enumerate()
                    .map(|(k, a)| {
                        let image = a.mime.starts_with("image/");
                        let url = if image {
                            self.store.attachment_bytes(last, k).map(|b| images::data_url(&a.mime, &b)).unwrap_or_default()
                        } else {
                            String::new()
                        };
                        json!({"name": a.name, "type": a.mime, "size": text::format_size(a.size),
                               "icon": text::file_icon(&a.mime, &a.name), "image": image, "url": url})
                    })
                    .collect();
                let names = |l: &[mailstore::Addr]| -> Vec<String> {
                    l.iter().map(|a| if a.name.is_empty() { a.addr.clone() } else { a.name.clone() }).collect()
                };
                self.message = json!({
                    "index": last,
                    "subject": m.subject,
                    "fromName": m.from.name,
                    "fromAddress": m.from.addr,
                    "date": text::header_date(m.date, ja),
                    "to": names(&m.to),
                    "cc": names(&m.cc),
                    "hasHtml": m.has_html,
                    "attachments": attachments,
                });
                self.earlier = Value::Array(earlier);
                self.open_html = if m.has_html { self.store.html(last) } else { None };
                self.open_message = Some(last);
            }
        }
        self.update_html();
        self.open_changed();
        self.flags_changed();
    }

    fn update_html(&mut self) {
        let (html, blocked) = match (self.open_message, &self.open_html) {
            (Some(idx), Some(raw)) => {
                let store = &self.store;
                let cid = |id: &str| store.part_by_cid(idx, id).map(|(mime, bytes)| images::data_url(&mime, &bytes));
                let s = mailstore::sanitize_remote(raw, self.load_remote, &cid, &images::blank, &mailstore::remote::data_url);
                (fit::fit(s.html, HTML_WIDTH), s.blocked as i32)
            }
            _ => (String::new(), 0),
        };
        self.html = html;
        self.blocked = blocked;
        self.html_changed();
    }

    fn selected_row(&self) -> Option<usize> {
        self.row_of(&self.selected)
    }

    /// RFC 3676 format=flowed is a property of the text/plain part's type,
    /// which the store does not keep, so the message is read again for it.
    fn flowed(&self, idx: usize) -> bool {
        fn leaves<'m>(part: MessagePart<'m>, out: &mut Vec<MessagePart<'m>>) {
            if part.is_multipart() {
                for c in part.children() {
                    leaves(c, out);
                }
            } else if let Some(nested) = part.nested() {
                leaves(nested.root_part(), out);
            } else {
                out.push(part);
            }
        }
        let Some(m) = self.store.messages.get(idx) else { return false };
        let Ok(raw) = std::fs::read(&m.path) else { return false };
        let Some(msg) = MessageParser::new().parse(&raw) else { return false };
        let mut parts = Vec::new();
        leaves(msg.root_part(), &mut parts);
        parts
            .iter()
            .find(|p| {
                let attachment = p.content_disposition().is_some_and(|d| d.ctype().eq_ignore_ascii_case("attachment"));
                let plain = p.content_type().is_none_or(|ct| {
                    ct.ctype().eq_ignore_ascii_case("text") && ct.subtype().is_none_or(|s| s.eq_ignore_ascii_case("plain"))
                });
                !attachment && plain
            })
            .and_then(|p| p.content_type())
            .and_then(|ct| ct.attribute("format"))
            .is_some_and(|f| f.eq_ignore_ascii_case("flowed"))
    }

    fn save_dir() -> PathBuf {
        std::env::var_os("MAIL_SAVE_DIR").map(PathBuf::from).unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
    }
}

/// Hands a file or URL to the desktop (QDesktopServices has no binding here).
fn open_externally(target: &str) {
    match std::process::Command::new("xdg-open").arg(target).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
        }
        Err(e) => eprintln!("xdg-open {target}: {e}"),
    }
}

#[qobject(Base = QListModel, Singleton, ConvertToCamelCase)]
impl Mail {
    qproperty!("folder", Read = get_folder, Write = set_folder, Notify = folder_changed);
    qproperty!("query", Read = get_query, Write = set_query, Notify = query_changed);
    qproperty!("searching", Read = get_searching, Notify = query_changed);
    qproperty!("count", Read = get_count, Notify = rows_changed);
    qproperty!("badges", Read = get_badges, Notify = counts_changed);
    qproperty!("selected", Read = get_selected, Notify = selected_changed);
    qproperty!("hasOpen", Read = get_has_open, Notify = open_changed);
    qproperty!("message", Member = message, Notify = open_changed);
    qproperty!("earlier", Member = earlier, Notify = open_changed);
    qproperty!("openStarred", Read = get_open_starred, Notify = flags_changed);
    qproperty!("canArchive", Read = get_can_archive, Notify = flags_changed);
    qproperty!("html", Member = html, Notify = html_changed);
    qproperty!("blocked", Member = blocked, Notify = html_changed);
    qproperty!("language", Read = get_language, Write = set_language, Notify = language_changed);

    #[qsignal]
    fn folder_changed(&mut self);
    #[qsignal]
    fn query_changed(&mut self);
    #[qsignal]
    fn rows_changed(&mut self);
    #[qsignal]
    fn counts_changed(&mut self);
    #[qsignal]
    fn selected_changed(&mut self);
    #[qsignal]
    fn open_changed(&mut self);
    #[qsignal]
    fn flags_changed(&mut self);
    #[qsignal]
    fn html_changed(&mut self);
    #[qsignal]
    fn language_changed(&mut self);
    /// The store could not be read; the reason is on stderr.
    #[qsignal]
    fn store_failed(&mut self);

    fn get_folder(&self) -> i32 {
        self.folder
    }
    fn set_folder(&mut self, folder: i32) {
        if folder == self.folder || folder < 0 || folder as usize >= FOLDERS.len() {
            return;
        }
        self.folder = folder;
        self.folder_changed();
        self.requery();
    }

    fn get_query(&self) -> String {
        self.query.clone()
    }
    fn set_query(&mut self, query: String) {
        if query == self.query {
            return;
        }
        self.query = query;
        self.requery();
        self.query_changed();
    }

    fn get_searching(&self) -> bool {
        !self.words.is_empty()
    }
    fn get_count(&self) -> i32 {
        self.rows.len() as i32
    }
    fn get_badges(&self) -> Value {
        let s = &self.store;
        (0..FOLDERS.len()).map(|f| if f == DRAFTS { s.folder_len(f) } else { s.folder_unread(f) }).collect()
    }
    fn get_selected(&self) -> i32 {
        self.selected_row().map_or(-1, |r| r as i32)
    }
    fn get_has_open(&self) -> bool {
        !self.open.is_empty()
    }
    fn get_open_starred(&self) -> bool {
        !self.open.is_empty() && self.thread(&self.open).iter().any(|&i| self.store.messages[i].flagged)
    }
    fn get_can_archive(&self) -> bool {
        !self.open.is_empty() && self.thread(&self.open).iter().any(|&i| self.store.messages[i].folder == INBOX)
    }
    fn get_language(&self) -> String {
        self.language.clone()
    }
    // The catalogue is the QML engine's: Main.qml sets Qt.uiLanguage on languageChanged.
    fn set_language(&mut self, language: String) {
        if language == self.language || (language != "en" && language != "ja") {
            return;
        }
        self.language = language;
        // Dates in the new locale: only the rows the view has read.
        for row in 0..self.rows.len() {
            if self.items[row].get().is_some() {
                self.changed(row);
            }
        }
        if !self.open.is_empty() {
            self.refresh_open();
        }
        self.language_changed();
    }

    /// Waits for the store main() started reading; Main.qml calls it once the window has
    /// swapped its first frame, so the rows never come before the window.
    /// A thread handle needs the object QML made, so this cannot happen in `default`.
    #[qslot]
    fn start(&mut self) {
        let Some((reader, _)) = READING.lock().unwrap().take() else { return };
        let handle = self.get_thread_handle();
        std::thread::spawn(move || {
            let read = reader.join().unwrap_or_else(|_| Err("the store reader panicked".into()));
            handle.invoke_mut(move |mail| mail.loaded(read));
        });
    }

    #[qslot]
    fn select(&mut self, row: i32) {
        let Some(r) = self.rows.get(row as usize).filter(|_| row >= 0) else { return };
        self.selected = r.conversation.clone();
        self.selected_changed();
    }

    #[qslot]
    fn open(&mut self, row: i32) {
        let Some(r) = self.rows.get(row as usize).filter(|_| row >= 0) else { return };
        let conversation = r.conversation.clone();
        // Opening marks the conversation read (SPEC §4), every folder's messages.
        for i in self.thread(&conversation) {
            self.store.set_seen(i, true);
        }
        self.selected = conversation.clone();
        self.open = conversation;
        self.load_remote = false;
        self.refresh_open();
        self.changed(row as usize);
        self.selected_changed();
        self.counts_changed();
    }

    #[qslot]
    fn toggle_star(&mut self) {
        let Some(row) = self.selected_row() else { return };
        let r = self.rows[row].clone();
        if self.store.starred(&r) {
            for i in self.thread(&r.conversation) {
                self.store.set_flagged(i, false);
            }
        } else {
            self.store.set_flagged(r.newest, true);
        }
        self.changed(row);
        self.flags_changed();
    }

    #[qslot]
    fn toggle_read(&mut self) {
        let Some(row) = self.selected_row() else { return };
        let r = self.rows[row].clone();
        if self.store.unread(&r) {
            for &i in &r.here {
                self.store.set_seen(i, true);
            }
        } else {
            self.store.set_seen(r.newest, false);
        }
        self.changed(row);
        self.counts_changed();
    }

    #[qslot]
    fn archive(&mut self) {
        let Some(row) = self.selected_row() else { return };
        let conversation = self.rows[row].conversation.clone();
        let in_inbox = self.folder as usize == INBOX;
        self.store.archive(&conversation);
        self.counts_changed();
        if !in_inbox {
            self.flags_changed();
            return;
        }
        self.remove(row);
        self.rows_changed();
        // The selection moves to the next row, and the view follows it (SPEC §4 Toolbar).
        if self.rows.is_empty() {
            self.selected.clear();
            self.open.clear();
            self.refresh_open();
            self.selected_changed();
            return;
        }
        let next = row.min(self.rows.len() - 1) as i32;
        self.open(next);
    }

    #[qslot]
    fn load_images(&mut self) {
        if self.load_remote || self.open_message.is_none() {
            return;
        }
        self.load_remote = true;
        self.update_html();
    }

    /// The body text as paragraphs: {text (escaped, links made links), level (quote depth), plain}.
    #[qslot]
    fn plain_blocks(&self, message: i32) -> Value {
        let Some(m) = usize::try_from(message).ok().and_then(|i| self.store.messages.get(i)) else { return json!([]) };
        Value::Array(text::plain_blocks(&m.text, self.flowed(message as usize)))
    }

    #[qslot]
    fn reply_fields(&self) -> Value {
        let Some(idx) = self.open_message else { return json!({}) };
        let m = &self.store.messages[idx];
        let to = if m.from.name.is_empty() { m.from.addr.clone() } else { format!("{} <{}>", m.from.name, m.from.addr) };
        json!({
            "to": to,
            "subject": format!("Re: {}", mailstore::strip_prefix(&m.subject)),
            "date": text::header_date(m.date, self.ja()),
            "name": m.sender(),
            "quoted": self.store.quoted(idx),
        })
    }

    /// {kind: 0 none, 1 required, 2 invalid; entry}
    #[qslot]
    fn to_error(&self, to: String) -> Value {
        match mailstore::validate_to(&to) {
            Ok(()) => json!({"kind": 0, "entry": ""}),
            Err(ToError::Required) => json!({"kind": 1, "entry": ""}),
            Err(ToError::Invalid(entry)) => json!({"kind": 2, "entry": entry}),
        }
    }

    #[qslot]
    fn save_draft(&mut self, to: String, cc: String, subject: String, body: String) -> bool {
        let dir = std::env::var_os("MAIL_DRAFTS_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| self.dir.join(FOLDERS[DRAFTS]));
        if let Err(e) = self.store.save_draft(&dir, self.open_message, &to, &cc, &subject, &body) {
            eprintln!("save draft: {e}");
            return false;
        }
        self.counts_changed();
        if self.folder as usize == DRAFTS {
            self.requery();
        }
        true
    }

    #[qslot]
    fn save_attachment(&self, k: i32) -> String {
        let Some(idx) = self.open_message else { return String::new() };
        let Some(a) = usize::try_from(k).ok().and_then(|k| self.store.messages[idx].attachments.get(k)) else {
            return String::new();
        };
        // Only the file name: a part named "../x" must not leave the directory.
        let name = Path::new(&a.name).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let name = if name.is_empty() { "attachment".to_string() } else { name };
        let path = Self::save_dir().join(name);
        match self.store.attachment_bytes(idx, k as usize).map(|b| std::fs::write(&path, b)) {
            Some(Ok(())) => path.to_string_lossy().into_owned(),
            _ => String::new(),
        }
    }

    #[qslot]
    fn open_attachment(&self, k: i32) {
        let path = self.save_attachment(k);
        if !path.is_empty() {
            open_externally(&path);
        }
    }

    #[qslot]
    fn open_link(&self, url: String) {
        let scheme = url.split_once(':').map(|(s, _)| s.to_ascii_lowercase()).unwrap_or_default();
        if matches!(scheme.as_str(), "http" | "https" | "mailto") {
            open_externally(&url);
        }
    }

    /// A corpus icon in the theme's colour, as a data: URL (there is no image provider).
    #[qslot]
    fn icon(&self, name: String, hex: String) -> String {
        let key = (name, hex);
        if let Some(u) = self.icons.borrow().get(&key) {
            return u.clone();
        }
        let u = images::icon(&key.0, &key.1);
        self.icons.borrow_mut().insert(key, u.clone());
        u
    }
}
