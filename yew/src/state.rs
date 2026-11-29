//! The app's state: one `use_reducer` store, shared through a context. The mail itself (MIME,
//! threads, search, sanitising, formats) is the framework-free `mail-core` crate in
//! `dioxus/mail/`, shared by the lane's Rust entries.

use crate::i18n::{t, targs};
use crate::platform::ObjUrl;
use mail_core::{self as mail, Lang, Opened, Row, Store};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Deref;
use std::rc::Rc;
use yew::prelude::*;

pub const ROW_H: f64 = 72.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Light,
    Dark,
    System,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Closed,
    Open,
    Closing,
}

#[derive(Clone, PartialEq)]
pub struct Draft {
    pub orig: u32,
    pub to: String,
    pub subject: String,
    pub body: String,
}

#[derive(Clone, PartialEq)]
pub struct Preview {
    pub url: Rc<ObjUrl>,
    pub name: String,
}

#[derive(Clone)]
pub struct Mail {
    /// Shared by every snapshot: the reducer changes it in place and bumps `rev`.
    pub store: Rc<RefCell<Store>>,
    pub rev: u64,
    /// Bumped by every action that changes anything, so the context knows a new snapshot.
    ver: u64,
    pub loaded: Option<Result<(), String>>,
    pub folder: u8,
    pub typed: String,
    pub query: String,
    pub typing: u64,
    pub rows: Rc<Vec<Row>>,
    pub sel: Option<u32>,
    pub open: Option<u32>,
    pub expanded: Vec<u32>,
    pub plain: bool,
    pub images: bool,
    pub scroll: f64,
    pub list_h: f64,
    /// A scroll the list applies to its element (a sequence number, the offset).
    pub scroll_req: (u64, f64),
    pub leaving: Option<u32>,
    pub lang: Lang,
    pub theme: Theme,
    pub reduce: bool,
    pub settings: Phase,
    pub compose: Option<Draft>,
    pub composing: Phase,
    pub preview: Option<Preview>,
    pub previewing: Phase,
    pub drafts: usize,
    cache: Rc<RefCell<HashMap<u32, Rc<Opened>>>>,
}

impl Mail {
    pub fn new(reduce: bool) -> Mail {
        Mail {
            store: Rc::default(),
            rev: 0,
            ver: 0,
            loaded: None,
            folder: mail::INBOX,
            typed: String::new(),
            query: String::new(),
            typing: 0,
            rows: Rc::default(),
            sel: None,
            open: None,
            expanded: Vec::new(),
            plain: false,
            images: false,
            scroll: 0.0,
            list_h: 712.0,
            scroll_req: (0, 0.0),
            leaving: None,
            lang: Lang::En,
            theme: Theme::Light,
            reduce,
            settings: Phase::Closed,
            compose: None,
            composing: Phase::Closed,
            preview: None,
            previewing: Phase::Closed,
            drafts: 0,
            cache: Rc::default(),
        }
    }

    pub fn t(&self, key: &str) -> String {
        t(self.lang, key)
    }

    /// A message parsed for showing, once: the list needs only what the store indexed.
    pub fn opened(&self, id: u32) -> Rc<Opened> {
        if let Some(o) = self.cache.borrow().get(&id) {
            return o.clone();
        }
        let raw = self.store.borrow().msgs[id as usize].raw.clone();
        let o = Rc::new(mail::open(&raw).unwrap_or_else(empty_opened));
        self.cache.borrow_mut().insert(id, o.clone());
        o
    }

    pub fn dark(&self) -> bool {
        match self.theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::System => crate::platform::system_dark(),
        }
    }

    pub fn newest(&self, t: u32) -> u32 {
        *self.store.borrow().thread_msgs(t).last().unwrap_or(&0)
    }

    pub fn index_of(&self, thread: Option<u32>) -> Option<usize> {
        let t = thread?;
        self.rows.iter().position(|r| r.thread == t)
    }

    pub fn current(&self) -> Option<u32> {
        self.open.or(self.sel)
    }

    fn refresh(&mut self) {
        let s = self.store.borrow();
        let rows = if self.query.trim().is_empty() {
            s.rows(self.folder)
        } else {
            s.search(self.folder, &self.query)
        };
        drop(s);
        self.rows = Rc::new(rows);
    }

    fn changed(&mut self) {
        self.rev += 1;
        self.refresh();
    }

    fn scroll_to(&mut self, y: f64) {
        self.scroll = y;
        self.scroll_req = (self.scroll_req.0 + 1, y);
    }

    /// Scrolls the list so the selected row shows, and no further.
    fn keep_in_view(&mut self) {
        let Some(k) = self.index_of(self.sel) else {
            return;
        };
        let y = k as f64 * ROW_H;
        if y < self.scroll {
            self.scroll_to(y);
        } else if y + ROW_H > self.scroll + self.list_h {
            self.scroll_to(y + ROW_H - self.list_h);
        }
    }

    fn select(&mut self, k: usize) {
        self.sel = self.rows.get(k).map(|r| r.thread);
        self.keep_in_view();
    }

    fn open_thread(&mut self, t: u32) {
        if self.open != Some(t) {
            self.expanded.clear();
            self.plain = false;
            self.images = false;
            self.compose = None;
            self.composing = Phase::Closed;
        }
        self.open = Some(t);
        let unread = {
            let s = self.store.borrow();
            s.threads[t as usize]
                .msgs
                .iter()
                .any(|&m| !s.msgs[m as usize].seen)
        };
        if unread {
            self.store.borrow_mut().mark_read(t, true);
            self.changed();
        }
    }

    fn close_thread(&mut self) {
        self.open = None;
        self.compose = None;
        self.composing = Phase::Closed;
    }
}

fn empty_opened() -> Opened {
    Opened {
        subject: String::new(),
        from: mail::Person {
            name: String::new(),
            addr: String::new(),
        },
        to: Vec::new(),
        cc: Vec::new(),
        date: 0,
        text: String::new(),
        html: None,
        attachments: Vec::new(),
        inline: HashMap::new(),
    }
}

pub enum Action {
    Loaded(Result<(), String>),
    Typed(String),
    /// The debounce's timer: applies the typed query if no key came since.
    Debounced(u64),
    SearchEscape,
    SearchDown,
    Folder(u8),
    Scrolled(f64, f64),
    Select(usize),
    Click(u32),
    Open(u32),
    ToggleRead,
    ToggleStar,
    MarkUnread,
    Leaving(u32),
    Archived(u32, u8),
    Reply,
    SaveDraft {
        to: String,
        cc: String,
        subject: String,
        body: String,
    },
    Composing(Phase),
    Plain(bool),
    Images,
    Expand(u32),
    Theme(Theme),
    Lang(Lang),
    Reduce(bool),
    Settings(Phase),
    Preview(Option<Preview>),
    Previewing(Phase),
}

impl Reducible for Mail {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut m = (*self).clone();
        match action {
            Action::Loaded(r) => {
                m.loaded = Some(r);
                m.changed();
            }
            Action::Typed(s) => {
                m.typed = s;
                m.typing += 1;
            }
            Action::Debounced(n) => {
                if m.typing != n || m.query == m.typed {
                    return self;
                }
                m.query = m.typed.clone();
                m.refresh();
                m.scroll_to(0.0);
            }
            Action::SearchEscape => {
                m.typing += 1;
                m.typed.clear();
                m.query.clear();
                m.refresh();
                m.keep_in_view();
            }
            Action::SearchDown => {
                // A pending search applies first, so Down lands on its first result.
                if m.query != m.typed {
                    m.query = m.typed.clone();
                    m.refresh();
                }
                if !m.rows.is_empty() {
                    m.select(0);
                }
            }
            Action::Folder(f) => {
                if m.folder == f {
                    return self;
                }
                m.folder = f;
                m.sel = None;
                m.close_thread();
                m.refresh();
                m.scroll_to(0.0);
            }
            Action::Scrolled(top, h) => {
                if m.scroll == top && (h <= 0.0 || m.list_h == h) {
                    return self;
                }
                m.scroll = top;
                if h > 0.0 {
                    m.list_h = h;
                }
            }
            Action::Select(k) => m.select(k),
            Action::Click(t) => {
                m.sel = Some(t);
                m.open_thread(t);
            }
            Action::Open(t) => m.open_thread(t),
            Action::ToggleRead => {
                let Some(t) = m.current() else { return self };
                let unread = {
                    let s = m.store.borrow();
                    s.threads[t as usize]
                        .msgs
                        .iter()
                        .any(|&i| !s.msgs[i as usize].seen)
                };
                m.store.borrow_mut().mark_read(t, unread);
                m.changed();
            }
            Action::ToggleStar => {
                let Some(t) = m.current() else { return self };
                m.store.borrow_mut().toggle_star(t, m.folder);
                m.changed();
            }
            Action::MarkUnread => {
                let Some(t) = m.open else { return self };
                m.store.borrow_mut().mark_read(t, false);
                m.changed();
            }
            Action::Leaving(t) => m.leaving = Some(t),
            Action::Archived(t, f) => {
                let next = m.index_of(Some(t)).and_then(|k| {
                    m.rows
                        .get(k + 1)
                        .or_else(|| k.checked_sub(1).and_then(|p| m.rows.get(p)))
                        .map(|r| r.thread)
                });
                m.store.borrow_mut().archive(t, f);
                m.leaving = None;
                m.changed();
                match next {
                    Some(n) => {
                        m.sel = Some(n);
                        m.open_thread(n);
                        m.keep_in_view();
                    }
                    None => {
                        m.sel = None;
                        m.close_thread();
                    }
                }
            }
            Action::Reply => {
                let Some(t) = m.open else { return self };
                if m.compose.is_some() {
                    return self;
                }
                let id = m.newest(t);
                let o = m.opened(id);
                let lang = m.lang;
                let r = mail::reply(&o, lang, |date, name| {
                    targs(
                        lang,
                        "compose-wrote",
                        &[("date", date.into()), ("name", name.into())],
                    )
                });
                m.compose = Some(Draft {
                    orig: id,
                    to: r.to,
                    subject: r.subject,
                    body: r.body,
                });
                m.composing = Phase::Open;
            }
            Action::SaveDraft {
                to,
                cc,
                subject,
                body,
            } => {
                let Some(id) = m.compose.as_ref().map(|d| d.orig) else {
                    return self;
                };
                let n = m.drafts + 1;
                let orig = m.store.borrow().msgs[id as usize].clone();
                let bytes = mail::draft(&orig, n, &to, &cc, &subject, &body);
                // The web keeps a draft in memory, in the Drafts folder (SPEC §1).
                m.store.borrow_mut().add(
                    mail::DRAFTS,
                    format!("Drafts/draft-{n}.eml"),
                    bytes,
                    &["seen".to_string()],
                );
                m.drafts = n;
                m.composing = Phase::Closing;
                m.changed();
            }
            Action::Composing(p) => {
                if p == Phase::Closed {
                    if m.composing != Phase::Closing {
                        return self;
                    }
                    m.compose = None;
                }
                m.composing = p;
            }
            Action::Plain(p) => m.plain = p,
            Action::Images => m.images = true,
            Action::Expand(id) => match m.expanded.iter().position(|&x| x == id) {
                Some(i) => {
                    m.expanded.remove(i);
                }
                None => m.expanded.push(id),
            },
            Action::Theme(t) => m.theme = t,
            Action::Lang(l) => m.lang = l,
            Action::Reduce(r) => m.reduce = r,
            Action::Settings(p) => m.settings = p,
            Action::Preview(p) => m.preview = p,
            Action::Previewing(p) => m.previewing = p,
        }
        m.ver += 1;
        Rc::new(m)
    }
}

/// The context every component reads: the reducer's handle (which reads the newest state) and
/// the version it was made at, so consumers render again on every new state.
#[derive(Clone)]
pub struct St(UseReducerHandle<Mail>, u64);

impl St {
    pub fn new(h: UseReducerHandle<Mail>) -> St {
        let v = h.ver;
        St(h, v)
    }
}

impl PartialEq for St {
    fn eq(&self, o: &Self) -> bool {
        self.1 == o.1
    }
}

impl Deref for St {
    type Target = Mail;
    fn deref(&self) -> &Mail {
        &self.0
    }
}

impl St {
    pub fn go(&self, a: Action) {
        self.0.dispatch(a)
    }
}

#[hook]
pub fn use_st() -> St {
    use_context::<St>().expect("the app provides its state")
}

/// The elements other components move focus to or scroll.
#[derive(Clone, PartialEq, Default)]
pub struct Refs {
    pub list: NodeRef,
    pub settings: NodeRef,
}

#[hook]
pub fn use_refs() -> Refs {
    use_context::<Refs>().expect("the app provides its refs")
}
