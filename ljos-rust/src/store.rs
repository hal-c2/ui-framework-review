//! `Store`: what the mail store holds and what the window is showing, and
//! the changes the views ask for. The views bind to its properties and
//! call its methods; it is the list's model too. The messages live in one
//! `mailstore::Store`, loaded on a thread of its own and handed over
//! through the application's `UiHandle`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use ljos::prelude::*;

use crate::format;
use crate::model::{self, Model, RowData, Rows};
use crate::records::RecordsRef;
use crate::shown::{self, Header};
use crate::{Msg, handle};

/// What changes behind the properties: the messages, the rows the list
/// shows, the open conversation's HTML and its loaded images.
#[derive(Default)]
pub struct State {
    mail: Option<mailstore::Store>,
    rows: Rows,
    signals: Option<ModelSignals>,
    /// The open conversation's messages, oldest first.
    thread: Vec<usize>,
    /// The newest one's HTML, as the mail has it, and its remote images.
    html_source: Option<String>,
    remote: Vec<String>,
    /// Remote images loaded for the open message: url → data: URL.
    images: HashMap<String, String>,
    /// The image load whose answer is still wanted; opening or closing a
    /// message moves it on, so an answer for an earlier one is dropped.
    image_request: u64,
    /// The message the open draft replies to.
    reply_to: Option<usize>,
    drafts_dir: Option<PathBuf>,
    save_dir: Option<PathBuf>,
    /// The open message's attachment cards, and the messages before it.
    cards: Option<RecordsRef>,
    earlier: Option<RecordsRef>,
}

/// The state, shared with the list model and the message handler.
#[derive(Clone, Default)]
pub struct Inner(pub Rc<RefCell<State>>);

impl std::fmt::Debug for Inner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Inner")
    }
}

#[derive(Debug, LjosObject)]
#[ljos(module = "Inbox", name = "Store")]
pub struct Store {
    // What the views write.
    #[ljos(notify)]
    pub query: String,
    /// "light", "dark" or "system".
    #[ljos(notify)]
    pub look: String,
    #[ljos(notify)]
    pub system_dark: bool,
    #[ljos(notify)]
    pub reduced: bool,
    #[ljos(notify)]
    pub lang: String,
    #[ljos(notify)]
    pub plain: bool,
    #[ljos(notify)]
    pub previewing: bool,
    /// The image the preview shows: its name and its `data:` URL.
    #[ljos(notify)]
    pub preview_name: String,
    #[ljos(notify)]
    pub preview_url: String,
    /// `r` in the list on a conversation not yet open: reply once it is.
    #[ljos(notify)]
    pub reply_when_open: bool,

    // What the store says.
    #[ljos(notify, readonly)]
    pub ready: bool,
    #[ljos(notify, readonly)]
    pub total: i32,
    #[ljos(notify, readonly)]
    pub progress: i32,
    #[ljos(notify, readonly)]
    pub note: String,
    #[ljos(notify, readonly)]
    pub folder: String,
    #[ljos(notify, readonly)]
    pub selected_id: String,
    #[ljos(notify, readonly)]
    pub open_id: String,
    #[ljos(notify, readonly)]
    pub selected_index: i32,
    #[ljos(notify, readonly)]
    pub row_count: i32,
    #[ljos(notify, readonly)]
    pub searching: bool,
    #[ljos(notify, readonly)]
    pub has_open: bool,
    #[ljos(notify, readonly)]
    pub open_starred: bool,
    /// The open conversation's newest message: its header, its text.
    #[ljos(notify, readonly)]
    pub shown_file: String,
    #[ljos(notify, readonly)]
    pub shown_subject: String,
    #[ljos(notify, readonly)]
    pub shown_name: String,
    #[ljos(notify, readonly)]
    pub shown_addr: String,
    #[ljos(notify, readonly)]
    pub shown_to: String,
    #[ljos(notify, readonly)]
    pub shown_to_more: i32,
    #[ljos(notify, readonly)]
    pub shown_cc: String,
    #[ljos(notify, readonly)]
    pub shown_cc_more: i32,
    #[ljos(notify, readonly)]
    pub shown_date: f64,
    #[ljos(notify, readonly)]
    pub shown_text: String,
    #[ljos(notify, readonly)]
    pub shown_has_html: bool,
    /// Its attachments (roles `shown::CARD_ROLES`) and the messages before
    /// it, oldest first (`shown::EARLIER_ROLES`), as list models.
    #[ljos(notify, readonly, object = "Records")]
    pub cards: Option<ObjectId>,
    #[ljos(notify, readonly, object = "Records")]
    pub earlier: Option<ObjectId>,
    #[ljos(notify, readonly)]
    pub thread_length: i32,
    /// The newest message's HTML, sanitised, and how many of its remote
    /// images are still blocked.
    #[ljos(notify, readonly)]
    pub html: String,
    #[ljos(notify, readonly)]
    pub blocked: i32,
    #[ljos(notify, readonly)]
    pub images_loading: i32,
    #[ljos(notify, readonly)]
    pub composing: bool,
    /// What a new draft starts with.
    #[ljos(notify, readonly)]
    pub draft_to: String,
    #[ljos(notify, readonly)]
    pub draft_cc: String,
    #[ljos(notify, readonly)]
    pub draft_subject: String,
    #[ljos(notify, readonly)]
    pub draft_body: String,
    #[ljos(notify, readonly)]
    pub dark: bool,
    /// The search highlight: light yellow, dark amber.
    #[ljos(notify, readonly)]
    pub highlight: String,
    /// Goes up with every change of the messages, for bindings that call
    /// `count` to run again.
    #[ljos(notify, readonly)]
    pub rev: i32,

    #[ljos(skip)]
    pub inner: Inner,
}

impl Default for Store {
    fn default() -> Self {
        Store {
            query: String::new(),
            look: "system".into(),
            system_dark: false,
            reduced: false,
            lang: "en".into(),
            plain: false,
            previewing: false,
            preview_name: String::new(),
            preview_url: String::new(),
            reply_when_open: false,
            ready: false,
            total: 0,
            progress: 0,
            note: String::new(),
            folder: "Inbox".into(),
            selected_id: String::new(),
            open_id: String::new(),
            selected_index: -1,
            row_count: 0,
            searching: false,
            has_open: false,
            open_starred: false,
            shown_file: String::new(),
            shown_subject: String::new(),
            shown_name: String::new(),
            shown_addr: String::new(),
            shown_to: String::new(),
            shown_to_more: 0,
            shown_cc: String::new(),
            shown_cc_more: 0,
            shown_date: 0.0,
            shown_text: String::new(),
            shown_has_html: false,
            cards: None,
            earlier: None,
            thread_length: 0,
            html: String::new(),
            blocked: 0,
            images_loading: 0,
            composing: false,
            draft_to: String::new(),
            draft_cc: String::new(),
            draft_subject: String::new(),
            draft_body: String::new(),
            dark: false,
            highlight: "#fff0a0".into(),
            rev: 0,
            inner: Inner::default(),
        }
    }
}

type R<T = ()> = Result<T, EngineError>;

fn state(cx: &Cx) -> R<Rc<RefCell<State>>> {
    cx.with::<Store, _>(|s| s.inner.0.clone())
}

fn folder_index(name: &str) -> usize {
    mailstore::FOLDERS.iter().position(|f| *f == name).unwrap_or(mailstore::INBOX)
}

fn set_draft(cx: &Cx, to: String, cc: String, subject: String, body: String) -> R {
    cx.set(Store::DRAFT_TO, to)?;
    cx.set(Store::DRAFT_CC, cc)?;
    cx.set(Store::DRAFT_SUBJECT, subject)?;
    cx.set(Store::DRAFT_BODY, body)
}

fn set_shown(cx: &Cx, h: Header) -> R {
    cx.set(Store::SHOWN_FILE, h.file)?;
    cx.set(Store::SHOWN_SUBJECT, h.subject)?;
    cx.set(Store::SHOWN_NAME, h.name)?;
    cx.set(Store::SHOWN_ADDR, h.addr)?;
    cx.set(Store::SHOWN_TO, h.to)?;
    cx.set(Store::SHOWN_TO_MORE, h.to_more)?;
    cx.set(Store::SHOWN_CC, h.cc)?;
    cx.set(Store::SHOWN_CC_MORE, h.cc_more)?;
    cx.set(Store::SHOWN_DATE, h.date)?;
    cx.set(Store::SHOWN_TEXT, h.text)?;
    cx.set(Store::SHOWN_HAS_HTML, h.has_html)
}

/// The open message's cards and earlier rows.
fn set_lists(cx: &Cx, cards: Vec<Vec<Value>>, earlier: Vec<Vec<Value>>) -> R {
    let (c, e) = {
        let inner = state(cx)?;
        let st = inner.borrow();
        (st.cards.clone(), st.earlier.clone())
    };
    if let Some(c) = c {
        c.reset(cx.engine, cards)?;
    }
    if let Some(e) = e {
        e.reset(cx.engine, earlier)?;
    }
    Ok(())
}

fn env_dir(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// How many `.eml` files the store has, for "Loading mail… n of m".
fn count_files(dir: &Path) -> usize {
    mailstore::FOLDERS
        .iter()
        .filter_map(|f| std::fs::read_dir(dir.join(f)).ok())
        .flat_map(|d| d.filter_map(Result::ok))
        .filter(|e| e.path().extension().is_some_and(|x| x == "eml"))
        .count()
}

#[ljos_impl]
impl Store {
    #[ljos(signal)]
    fn opened();

    #[ljos(on_complete)]
    fn completed(cx: &Cx) -> Result<(), EngineError> {
        let inner = state(cx)?;
        let rows = inner.borrow().rows.clone();
        let signals = cx.engine.set_list_model(cx.this, Rc::new(Model(rows)))?;
        let cards = RecordsRef::create(cx.engine, cx.this, shown::CARD_ROLES)?;
        let earlier = RecordsRef::create(cx.engine, cx.this, shown::EARLIER_ROLES)?;
        cx.set(Store::CARDS, Some(cards.obj))?;
        cx.set(Store::EARLIER, Some(earlier.obj))?;
        {
            let mut st = inner.borrow_mut();
            st.signals = Some(signals);
            st.cards = Some(cards);
            st.earlier = Some(earlier);
            st.drafts_dir = env_dir("MAIL_DRAFTS_DIR");
            st.save_dir = env_dir("MAIL_SAVE_DIR");
        }
        crate::set_store(cx.this);
        let this = cx.this;
        for name in ["queryChanged", "lookChanged", "systemDarkChanged"] {
            cx.engine.connect_by_name(this, name, move |engine, _| {
                let cx = Cx::new(engine, this);
                if let Err(e) = changed(&cx) {
                    engine.warn(format!("Store: {e}"));
                }
            })?;
        }
        update_dark(cx)?;
        let Some(dir) = env_dir("MAIL_STORE") else {
            cx.set(Store::NOTE, "MAIL_STORE is not set".to_string())?;
            return Ok(());
        };
        match handle() {
            Some(h) => {
                std::thread::spawn(move || {
                    let _ = h.send(Msg::Counted(count_files(&dir)));
                    let _ = h.send(Msg::Loaded(mailstore::Store::open(&dir).map_err(|e| e.to_string())));
                });
            }
            None => {
                cx.set(Store::TOTAL, count_files(&dir) as i32)?;
                loaded(cx, mailstore::Store::open(&dir).map_err(|e| e.to_string()))?;
            }
        }
        Ok(())
    }

    /// The folder's unread count (Drafts: every draft); `rev` is passed so
    /// a binding that shows it runs again when the messages change.
    #[ljos(invokable)]
    fn count(cx: &Cx, folder: String, _rev: i32) -> Result<i32, EngineError> {
        let inner = state(cx)?;
        let st = inner.borrow();
        let Some(mail) = &st.mail else { return Ok(0) };
        let f = folder_index(&folder);
        Ok(if f == mailstore::DRAFTS { mail.folder_len(f) } else { mail.folder_unread(f) } as i32)
    }

    #[ljos(invokable)]
    fn set_folder(cx: &Cx, name: String) -> Result<(), EngineError> {
        if cx.get(Store::FOLDER)? == name {
            return Ok(());
        }
        cx.set(Store::FOLDER, name)?;
        cx.set(Store::SELECTED_ID, String::new())?;
        close(cx)?;
        refresh(cx)
    }

    #[ljos(invokable)]
    fn close(cx: &Cx) -> Result<(), EngineError> {
        close(cx)
    }

    #[ljos(invokable)]
    fn select_at(cx: &Cx, i: i32) -> Result<(), EngineError> {
        let inner = state(cx)?;
        let id = {
            let st = inner.borrow();
            let rows = st.rows.borrow();
            if rows.is_empty() {
                return Ok(());
            }
            let k = i.clamp(0, rows.len() as i32 - 1) as usize;
            rows[k].conversation.clone()
        };
        cx.set(Store::SELECTED_ID, id)?;
        update_selection(cx)
    }

    /// Shows a conversation: marked read, its messages oldest first, the
    /// newest expanded.
    #[ljos(invokable)]
    fn open(cx: &Cx, id: String) -> Result<(), EngineError> {
        open(cx, &id)
    }

    /// Expands earlier message `row` of the open conversation in place,
    /// or collapses it.
    #[ljos(invokable)]
    fn toggle_expanded(cx: &Cx, row: i32) -> Result<(), EngineError> {
        let Some(e) = state(cx)?.borrow().earlier.clone() else { return Ok(()) };
        if row < 0 || row as usize >= e.table.len() {
            return Ok(());
        }
        let on = e.table.get(row as usize, "expanded").to_boolean();
        e.set(cx.engine, row as usize, "expanded", Value::from(!on));
        Ok(())
    }

    #[ljos(invokable)]
    fn toggle_read(cx: &Cx, id: String) -> Result<(), EngineError> {
        let unread = with_row(cx, &id, |mail, r| mail.unread(r))?.unwrap_or(false);
        mark_read(cx, &id, unread)
    }

    #[ljos(invokable)]
    fn mark_unread(cx: &Cx, id: String) -> Result<(), EngineError> {
        mark_read(cx, &id, false)
    }

    /// Stars every message of the conversation here, or unstars them all
    /// when any is starred.
    #[ljos(invokable)]
    fn toggle_star(cx: &Cx, id: String) -> Result<(), EngineError> {
        let inner = state(cx)?;
        let folder = folder_index(&cx.get(Store::FOLDER)?);
        {
            let mut st = inner.borrow_mut();
            let Some(mail) = st.mail.as_mut() else { return Ok(()) };
            let Some(r) = mail.row_of(&id, folder) else { return Ok(()) };
            let on = !mail.starred(&r);
            for &i in &r.here {
                mail.set_flagged(i, on);
            }
        }
        changed_messages(cx)
    }

    /// Moves the conversation's Inbox messages to Archive (in this run's
    /// memory, as SPEC §1 keeps every edit but drafts and saves); the list's
    /// row leaves with its animation and the next row is opened.
    #[ljos(invokable)]
    fn archive(cx: &Cx, id: String) -> Result<(), EngineError> {
        if id.is_empty() || cx.get(Store::FOLDER)? != "Inbox" {
            return Ok(());
        }
        let inner = state(cx)?;
        let at = index_of(&inner.borrow(), &id);
        {
            let mut st = inner.borrow_mut();
            let Some(mail) = st.mail.as_mut() else { return Ok(()) };
            mail.archive(&id);
        }
        changed_messages(cx)?;
        let next = {
            let st = inner.borrow();
            let rows = st.rows.borrow();
            match at {
                Some(at) if !rows.is_empty() => Some(rows[at.min(rows.len() - 1)].conversation.clone()),
                _ => None,
            }
        };
        match next {
            Some(next) => open(cx, &next),
            None => {
                cx.set(Store::SELECTED_ID, String::new())?;
                close(cx)?;
                update_selection(cx)
            }
        }
    }

    #[ljos(invokable)]
    fn reply(cx: &Cx) -> Result<(), EngineError> {
        reply(cx)
    }

    /// Replies to conversation `id`: at once when it is the one open,
    /// else as soon as it has opened.
    #[ljos(invokable)]
    fn reply_to(cx: &Cx, id: String) -> Result<(), EngineError> {
        if cx.get(Store::OPEN_ID)? == id && cx.get(Store::HAS_OPEN)? {
            return reply(cx);
        }
        cx.set(Store::REPLY_WHEN_OPEN, true)?;
        open(cx, &id)
    }

    /// Writes the draft as a new file in MAIL_DRAFTS_DIR, never over one
    /// that is there, and adds it to Drafts.
    #[ljos(invokable)]
    fn save_draft(cx: &Cx, to: String, cc: String, subject: String, body: String) -> Result<(), EngineError> {
        let inner = state(cx)?;
        let result = {
            let mut st = inner.borrow_mut();
            let reply_to = st.reply_to;
            match (st.drafts_dir.clone(), st.mail.as_mut()) {
                (None, _) => Err("no drafts directory".to_string()),
                (_, None) => Err("the store is not loaded".to_string()),
                (Some(dir), Some(mail)) => mail
                    .save_draft(&dir, reply_to, &to, &cc, &subject, &body)
                    .map_err(|e| e.to_string()),
            }
        };
        match result {
            Ok(path) => {
                cx.engine.log(LogLevel::Info, "inbox", format!("draft written: {}", path.display()));
                cx.set(Store::COMPOSING, false)?;
                changed_messages(cx)
            }
            Err(why) => {
                // DECISION: the composer stays open, so nothing typed is lost.
                let note = format!("draft not written ({why})");
                cx.engine.warn(note.clone());
                cx.set(Store::NOTE, note)
            }
        }
    }

    /// Writes the open message's attachment `part` as a new file in
    /// MAIL_SAVE_DIR (else MAIL_DRAFTS_DIR), named after it, and gives its
    /// URL, or "" when nothing was written.
    #[ljos(invokable)]
    fn save_attachment(cx: &Cx, part: i32) -> Result<String, EngineError> {
        let inner = state(cx)?;
        let got = {
            let st = inner.borrow();
            let idx = st.thread.last().copied();
            match (st.mail.as_ref(), idx) {
                (Some(mail), Some(idx)) => {
                    let a = mail.messages[idx].attachments.get(part as usize).cloned();
                    let bytes = mail.attachment_bytes(idx, part as usize);
                    let dir = st.save_dir.clone().or_else(|| st.drafts_dir.clone());
                    match (a, bytes, dir) {
                        (Some(a), Some(b), Some(d)) => Ok((format::file_name(&a.name), b, d)),
                        (_, _, None) => Err(("attachment".to_string(), "no save directory".to_string())),
                        (a, _, _) => Err((
                            a.map_or("attachment".into(), |a| a.name),
                            "could not read it again".to_string(),
                        )),
                    }
                }
                _ => Err(("attachment".to_string(), "no message is open".to_string())),
            }
        };
        let (name, result) = match got {
            Ok((name, bytes, dir)) => {
                let r = crate::save::create(&dir, &name, &bytes);
                (name, r.map_err(|e| e.to_string()))
            }
            Err((name, why)) => (name, Err(why)),
        };
        match result {
            Ok(path) => {
                cx.set(Store::NOTE, format!("saved {name}"))?;
                cx.engine.log(LogLevel::Info, "inbox", format!("saved {name}: {}", path.display()));
                Ok(file_url(&path))
            }
            Err(why) => {
                let note = format!("{name} not saved ({why})");
                cx.engine.warn(note.clone());
                cx.set(Store::NOTE, note)?;
                Ok(String::new())
            }
        }
    }

    #[ljos(invokable)]
    fn discard(cx: &Cx) -> Result<(), EngineError> {
        cx.set(Store::COMPOSING, false)
    }

    /// Load images: each blocked image of the open message, fetched on a
    /// thread and made a data: URL, since the rich text reads no network
    /// address. The document is laid out again once, when all are in.
    #[ljos(invokable)]
    fn load_images(cx: &Cx) -> Result<(), EngineError> {
        let inner = state(cx)?;
        let (request, wanted) = {
            let mut st = inner.borrow_mut();
            if st.thread.is_empty() {
                return Ok(());
            }
            let wanted: Vec<String> = st.remote.iter().filter(|u| !st.images.contains_key(*u)).cloned().collect();
            if wanted.is_empty() {
                return Ok(());
            }
            st.image_request += 1;
            (st.image_request, wanted)
        };
        cx.set(Store::IMAGES_LOADING, wanted.len() as i32)?;
        let fetch = move |wanted: Vec<String>| -> Vec<(String, String)> {
            wanted
                .into_iter()
                .filter_map(|u| {
                    let got = mailstore::remote::data_url(&u);
                    if got.is_none() {
                        eprintln!("image {u}: failed");
                    }
                    got.map(|d| (u, d))
                })
                .collect()
        };
        match handle() {
            Some(h) => {
                std::thread::spawn(move || {
                    let got = fetch(wanted);
                    let _ = h.send(Msg::Images { request, got });
                });
                Ok(())
            }
            None => images(cx, request, fetch(wanted)),
        }
    }
}

fn file_url(path: &Path) -> String {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    encoded_url(&ljos::prelude::file_url(&abs))
}

/// A message from a thread, on the UI thread.
pub fn message(engine: &Engine, this: ObjectId, msg: Msg) -> R {
    let cx = Cx::new(engine, this);
    match msg {
        Msg::Counted(n) => cx.set(Store::TOTAL, n as i32),
        Msg::Loaded(got) => loaded(&cx, got),
        Msg::Images { request, got } => images(&cx, request, got),
    }
}

fn loaded(cx: &Cx, got: Result<mailstore::Store, String>) -> R {
    match got {
        Ok(mail) => {
            let n = mail.messages.len() as i32;
            state(cx)?.borrow_mut().mail = Some(mail);
            cx.set(Store::PROGRESS, n)?;
            cx.set(Store::TOTAL, n)?;
            cx.set(Store::READY, true)?;
            changed_messages(cx)
        }
        Err(why) => {
            cx.engine.warn(why.clone());
            cx.set(Store::NOTE, why)
        }
    }
}

fn images(cx: &Cx, request: u64, got: Vec<(String, String)>) -> R {
    let inner = state(cx)?;
    {
        let mut st = inner.borrow_mut();
        if st.image_request != request {
            return Ok(());
        }
        st.images.extend(got);
    }
    cx.set(Store::IMAGES_LOADING, 0)?;
    render(cx)
}

/// Drops the answer of any image load in flight: the message it was for
/// is no longer the one shown. The caller then sets `imagesLoading` to 0,
/// once the state is no longer borrowed.
fn forget_image_load(st: &mut State) {
    st.image_request += 1;
}

/// A property the views write changed.
fn changed(cx: &Cx) -> R {
    let was = cx.get(Store::HIGHLIGHT)?;
    update_dark(cx)?;
    if cx.get(Store::HIGHLIGHT)? != was || cx.get(Store::SEARCHING)? || !cx.get(Store::QUERY)?.is_empty() {
        refresh(cx)?;
    }
    Ok(())
}

fn update_dark(cx: &Cx) -> R {
    let look = cx.get(Store::LOOK)?;
    let dark = look == "dark" || (look == "system" && cx.get(Store::SYSTEM_DARK)?);
    cx.set(Store::DARK, dark)?;
    cx.set(Store::HIGHLIGHT, if dark { "#6b4f00" } else { "#fff0a0" }.to_string())
}

/// The messages changed: the list again, and `rev` on.
fn changed_messages(cx: &Cx) -> R {
    refresh(cx)?;
    let rev = cx.get(Store::REV)?;
    cx.set(Store::REV, rev + 1)
}

fn row_data(mail: &mailstore::Store, r: &mailstore::Row, query: &str, searching: bool, bg: &str) -> RowData {
    let m = &mail.messages[r.newest];
    let sender = m.sender().to_string();
    let subject = mailstore::strip_prefix(&m.subject);
    let (subject_marked, sender_marked) = if searching {
        (format::highlight(&subject, query, bg), format::highlight(&sender, query, bg))
    } else {
        (String::new(), String::new())
    };
    RowData {
        conversation: r.conversation.clone(),
        addr: m.from.addr.clone(),
        date: (m.date * 1000) as f64,
        count: r.thread.len() as i32,
        unread: mail.unread(r),
        starred: mail.starred(r),
        attachment: mail.attachment(r),
        snippet: mailstore::snippet(&m.text),
        sender,
        subject,
        subject_marked,
        sender_marked,
    }
}

/// The list's rows for the folder and the query, and what follows them.
fn refresh(cx: &Cx) -> R {
    let inner = state(cx)?;
    let query = cx.get(Store::QUERY)?;
    let folder = folder_index(&cx.get(Store::FOLDER)?);
    let bg = cx.get(Store::HIGHLIGHT)?;
    let searching = !mailstore::words(&query).is_empty();
    let (new, rows, signals) = {
        let st = inner.borrow();
        let new = match &st.mail {
            Some(mail) => {
                let (found, _) = mail.search(folder, &query);
                found.iter().map(|r| row_data(mail, r, &query, searching, &bg)).collect()
            }
            None => Vec::new(),
        };
        (new, st.rows.clone(), st.signals.clone())
    };
    let n = new.len() as i32;
    model::replace(cx.engine, &rows, signals.as_ref(), new);
    cx.set(Store::ROW_COUNT, n)?;
    cx.set(Store::SEARCHING, searching)?;
    update_selection(cx)?;
    let open = cx.get(Store::OPEN_ID)?;
    let starred = with_row(cx, &open, |mail, r| mail.starred(r))?.unwrap_or(false);
    cx.set(Store::OPEN_STARRED, starred)
}

fn index_of(st: &State, id: &str) -> Option<usize> {
    if id.is_empty() {
        return None;
    }
    st.rows.borrow().iter().position(|r| r.conversation == id)
}

fn update_selection(cx: &Cx) -> R {
    let id = cx.get(Store::SELECTED_ID)?;
    let at = index_of(&state(cx)?.borrow(), &id).map_or(-1, |i| i as i32);
    cx.set(Store::SELECTED_INDEX, at)
}

fn with_row<T>(cx: &Cx, id: &str, f: impl FnOnce(&mailstore::Store, &mailstore::Row) -> T) -> R<Option<T>> {
    let inner = state(cx)?;
    let folder = folder_index(&cx.get(Store::FOLDER)?);
    let st = inner.borrow();
    let Some(mail) = &st.mail else { return Ok(None) };
    Ok(mail.row_of(id, folder).map(|r| f(mail, &r)))
}

/// Read: every message of the conversation here. Unread: only its newest.
fn mark_read(cx: &Cx, id: &str, seen: bool) -> R {
    let inner = state(cx)?;
    let folder = folder_index(&cx.get(Store::FOLDER)?);
    {
        let mut st = inner.borrow_mut();
        let Some(mail) = st.mail.as_mut() else { return Ok(()) };
        let Some(r) = mail.row_of(id, folder) else { return Ok(()) };
        if seen {
            for &i in &r.here {
                mail.set_seen(i, true);
            }
        } else {
            mail.set_seen(r.newest, false);
        }
    }
    changed_messages(cx)
}

fn close(cx: &Cx) -> R {
    {
        let inner = state(cx)?;
        let mut st = inner.borrow_mut();
        st.thread.clear();
        st.html_source = None;
        st.remote.clear();
        st.images.clear();
        forget_image_load(&mut st);
    }
    cx.set(Store::IMAGES_LOADING, 0)?;
    cx.set(Store::OPEN_ID, String::new())?;
    cx.set(Store::HAS_OPEN, false)?;
    cx.set(Store::OPEN_STARRED, false)?;
    set_shown(cx, Header::default())?;
    set_lists(cx, Vec::new(), Vec::new())?;
    cx.set(Store::THREAD_LENGTH, 0)?;
    cx.set(Store::HTML, String::new())?;
    cx.set(Store::BLOCKED, 0)?;
    cx.set(Store::COMPOSING, false)?;
    cx.set(Store::PREVIEWING, false)
}

fn open(cx: &Cx, id: &str) -> R {
    if id.is_empty() {
        return Ok(());
    }
    cx.set(Store::SELECTED_ID, id.to_string())?;
    cx.set(Store::OPEN_ID, id.to_string())?;
    cx.set(Store::COMPOSING, false)?;
    cx.set(Store::PREVIEWING, false)?;
    cx.set(Store::PLAIN, false)?;
    mark_read(cx, id, true)?;
    let inner = state(cx)?;
    let folder = folder_index(&cx.get(Store::FOLDER)?);
    let (header, cards, earlier, n) = {
        let mut st = inner.borrow_mut();
        let Some(mail) = &st.mail else { return Ok(()) };
        let Some(r) = mail.row_of(id, folder) else { return Ok(()) };
        let thread = mail.thread_oldest_first(&r);
        let newest = *thread.last().unwrap_or(&r.newest);
        let header = shown::header(mail, newest);
        let cards = shown::cards(mail, newest);
        let earlier: Vec<Vec<Value>> =
            thread[..thread.len().saturating_sub(1)].iter().map(|&i| shown::earlier(mail, i)).collect();
        let html = mail.html(newest);
        let remote = html.as_deref().map(shown::remote_urls).unwrap_or_default();
        let n = thread.len();
        st.thread = thread;
        st.html_source = html;
        st.remote = remote;
        st.images.clear();
        forget_image_load(&mut st);
        (header, cards, earlier, n)
    };
    cx.set(Store::IMAGES_LOADING, 0)?;
    set_shown(cx, header)?;
    set_lists(cx, cards, earlier)?;
    cx.set(Store::THREAD_LENGTH, n as i32)?;
    cx.set(Store::HAS_OPEN, n > 0)?;
    render(cx)?;
    refresh(cx)?;
    Store::emit_opened(cx)?;
    if cx.get(Store::REPLY_WHEN_OPEN)? {
        cx.set(Store::REPLY_WHEN_OPEN, false)?;
        reply(cx)?;
    }
    Ok(())
}

/// The newest message's HTML as the pane shows it: sanitised, `cid:`
/// images from its parts, remote ones loaded or boxes their size.
fn render(cx: &Cx) -> R {
    let inner = state(cx)?;
    let (html, blocked) = {
        let st = inner.borrow();
        match (&st.mail, st.thread.last(), &st.html_source) {
            (Some(mail), Some(&idx), Some(src)) => shown::render(mail, idx, src, &st.images, &st.remote),
            _ => (String::new(), 0),
        }
    };
    cx.set(Store::HTML, html)?;
    cx.set(Store::BLOCKED, blocked as i32)
}

fn reply(cx: &Cx) -> R {
    if !cx.get(Store::HAS_OPEN)? {
        return Ok(());
    }
    let lang = cx.get(Store::LANG)?;
    let inner = state(cx)?;
    let (d, idx) = {
        let st = inner.borrow();
        let (Some(mail), Some(&idx)) = (&st.mail, st.thread.last()) else { return Ok(()) };
        let m = &mail.messages[idx];
        let date = format::quote_date(m.date * 1000, &lang);
        let name = m.sender().to_string();
        let key = "On {date}, {name} wrote:";
        let intro = cx.engine.message(
            "",
            key,
            key,
            &["date", "name"],
            &[ljos_i18n::Value::text(date), ljos_i18n::Value::text(name)],
        );
        (shown::reply_fields(m, &intro), idx)
    };
    inner.borrow_mut().reply_to = Some(idx);
    let (to, subject, body) = d;
    set_draft(cx, to, String::new(), subject, body)?;
    cx.set(Store::PREVIEWING, false)?;
    cx.set(Store::COMPOSING, true)
}
