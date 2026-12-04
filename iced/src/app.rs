//! The app's state and what each message does to it (The Elm Architecture: `update` here, `view`
//! in `view.rs`). Iced keeps no focus for buttons, so keyboard focus outside the text fields is
//! this app's own `Focus`, drawn as a ring by the view.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::time::Instant;
use iced::widget::{image, operation, text_editor};
use iced::{Subscription, Task};

use crate::mail::{self, ARCHIVE, Body, DRAFTS, INBOX, Query, Row, Store};
use crate::{platform, rich};

pub const ROW_H: f32 = 72.0;
pub const LIST: &str = "list";
pub const SEARCH: &str = "search";
pub const TO: &str = "to";
/// The list's viewport: 88 to 800.
pub const LIST_H: f32 = 712.0;

/// How long each motion runs, in milliseconds (SPEC §7).
pub const OPEN_MS: f32 = 120.0;
pub const ROW_MS: f32 = 200.0;
pub const EXPAND_MS: f32 = 180.0;
pub const COMPOSE_MS: f32 = 180.0;
pub const OVERLAY_MS: f32 = 150.0;

pub fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}

/// The store crosses from the loader thread in a message, which must be `Clone`.
#[derive(Clone)]
pub struct Shared(pub Arc<Mutex<Option<Store>>>);

impl std::fmt::Debug for Shared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Store")
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ThemePref {
    Light,
    Dark,
    System,
}

/// Where the keyboard is, outside Iced's own text fields.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Focus {
    None,
    Search,
    Theme,
    Folder(usize),
    Settings,
    List,
    /// Reply, Archive, Star, Unread, HTML, Plain.
    Tool(usize),
    Message,
    Attach(usize),
    /// English, 日本語, Light, Dark, System, Reduce motion, Close.
    Dialog(usize),
}

#[derive(Debug, Clone)]
pub enum Message {
    Loaded(Shared),
    SystemTheme(iced::theme::Mode),
    Frame(Instant),
    Key(Key, Modifiers, bool),
    Press,
    SearchFocused(bool),
    Search(String),
    Folder(usize),
    Open(usize),
    Scrolled(f32),
    Archive,
    Star,
    Unread,
    Reply,
    Plain(bool),
    LoadImages,
    Expand(usize),
    Measured(usize, f32),
    Preview(usize),
    ClosePreview,
    SaveFile(usize),
    OpenFile(usize),
    To(String),
    Cc(String),
    Subject(String),
    Body(text_editor::Action),
    SaveDraft,
    Discard,
    Settings,
    CloseSettings,
    Lang(bool),
    ThemeSet(ThemePref),
    Reduce(bool),
    ToggleTheme,
    OpenUrl(String),
    Remote(String, Option<Vec<u8>>),
}

/// A decoded image and its pixel size.
#[derive(Clone)]
pub struct Img {
    pub handle: image::Handle,
    pub w: f32,
    pub h: f32,
}

pub fn img(data: &[u8]) -> Option<Img> {
    let reader = ::image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format().ok()?;
    let (w, h) = reader.into_dimensions().ok()?;
    Some(Img { handle: image::Handle::from_bytes(data.to_vec()), w: w as f32, h: h as f32 })
}

/// An opened message: its parsed body and what the view draws from it.
pub struct View {
    pub body: Body,
    pub html: Vec<rich::Line>,
    /// Plain text, line by line: quote depth, text, right to left.
    pub plain: Vec<(usize, String, bool)>,
    /// The remote images' URLs, in order.
    pub remote: Vec<String>,
    pub cid: HashMap<String, Img>,
    /// Each attachment's image, `None` when it is not one.
    pub att: Vec<Option<Img>>,
}

pub struct Opened {
    pub conv: usize,
    /// The whole conversation, oldest first; the last one is shown expanded.
    pub thread: Vec<usize>,
    /// Each expanded earlier message and when it began to expand.
    pub expanded: HashMap<usize, Instant>,
    pub views: HashMap<usize, View>,
    /// Height of each earlier message's body, measured the first time it is laid out.
    pub heights: HashMap<usize, f32>,
    pub plain: bool,
    pub load_images: bool,
    pub at: Instant,
}

impl Opened {
    pub fn newest(&self) -> usize {
        *self.thread.last().unwrap()
    }
}

pub struct Composer {
    pub to: String,
    pub cc: String,
    pub subject: String,
    pub body: text_editor::Content,
    pub in_reply_to: String,
    pub references: Vec<String>,
}

/// The archived row while it leaves the list (SPEC §7).
pub struct RowAnim {
    pub at: usize,
    pub ghost: Row,
    pub start: Instant,
}

/// An overlay (the settings dialog, the image preview) fading in or out.
#[derive(Clone, Copy)]
pub struct Overlay {
    pub open: bool,
    pub at: Instant,
}

pub struct App {
    pub store: Option<Store>,
    /// The loader answered without a store: the list says the mail could not be read.
    pub load_failed: bool,
    pub folder: usize,
    pub search: String,
    pub query: Query,
    pub rows: Vec<Row>,
    pub counts: [usize; 4],
    pub selected: Option<usize>,
    pub opened: Option<Opened>,
    pub composer: Option<Composer>,
    /// The last composer open or close, for its slide and the view's cross-fade.
    pub comp_at: Option<Instant>,
    pub ja: bool,
    pub pref: ThemePref,
    pub system_dark: bool,
    pub reduce: bool,
    pub settings: Option<Overlay>,
    pub preview: Option<(usize, Overlay)>,
    pub focus: Focus,
    pub search_focused: bool,
    pub scroll_y: f32,
    pub anim: Option<RowAnim>,
    pub remote: HashMap<String, Img>,
    pub now: Instant,
}

fn ms(now: Instant, at: Instant) -> f32 {
    now.saturating_duration_since(at).as_secs_f32() * 1000.0
}

impl App {
    pub fn boot() -> (App, Task<Message>) {
        let now = Instant::now();
        let app = App {
            store: None,
            load_failed: false,
            folder: INBOX,
            search: String::new(),
            query: Query::default(),
            rows: Vec::new(),
            counts: [0; 4],
            selected: None,
            opened: None,
            composer: None,
            comp_at: None,
            ja: false,
            pref: ThemePref::System,
            system_dark: false,
            reduce: platform::reduce_motion(),
            settings: None,
            preview: None,
            focus: Focus::None,
            search_focused: false,
            scroll_y: 0.0,
            anim: None,
            remote: HashMap::new(),
            now,
        };
        // iced's way to run asynchronous work: the store arrives as a message. On native builds,
        // platform::load reads it on a worker thread; on the web it fetches on iced's Wasm executor.
        let load = Task::perform(platform::load(), |s| Message::Loaded(Shared(Arc::new(Mutex::new(s)))));
        (app, Task::batch([load, iced::system::theme().map(Message::SystemTheme)]))
    }

    pub fn dark(&self) -> bool {
        match self.pref {
            ThemePref::Light => false,
            ThemePref::Dark => true,
            ThemePref::System => self.system_dark,
        }
    }

    /// Progress 0–1 of a motion that began at `at` and runs `dur` ms.
    pub fn t(&self, at: Instant, dur: f32) -> f32 {
        (ms(self.now, at) / dur).clamp(0.0, 1.0)
    }

    /// Whether anything moves, so frames are asked for only then (0 % CPU when idle).
    fn animating(&self) -> bool {
        let live = |at: Instant, dur: f32| ms(self.now, at) < dur;
        self.opened.as_ref().is_some_and(|o| live(o.at, OPEN_MS) || o.expanded.values().any(|&a| live(a, EXPAND_MS)))
            || self.comp_at.is_some_and(|a| live(a, COMPOSE_MS))
            || self.anim.as_ref().is_some_and(|a| live(a.start, ROW_MS))
            || self.settings.is_some_and(|o| live(o.at, OVERLAY_MS))
            || self.preview.is_some_and(|(_, o)| live(o.at, OVERLAY_MS))
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            iced::event::listen_with(|event, status, _| match event {
                iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                    Some(Message::Key(key, modifiers, status == iced::event::Status::Captured))
                }
                iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)) => Some(Message::Press),
                _ => None,
            }),
            iced::system::theme_changes().map(Message::SystemTheme),
        ];
        if self.animating() {
            subs.push(iced::window::frames().map(Message::Frame));
        }
        Subscription::batch(subs)
    }

    fn refresh(&mut self) {
        let Some(s) = &self.store else { return };
        self.rows = s.rows(self.folder, &self.query);
        self.counts = s.counts();
    }

    fn set_search(&mut self, text: String) -> Task<Message> {
        if let Some(s) = &self.store {
            self.query = s.query(&text);
        }
        self.search = text;
        self.refresh();
        self.scroll(0.0)
    }

    fn scroll(&mut self, y: f32) -> Task<Message> {
        self.scroll_y = y;
        operation::scroll_to(LIST, operation::AbsoluteOffset { x: None, y: Some(y) })
    }

    pub fn pos_of(&self, conv: usize) -> Option<usize> {
        self.rows.iter().position(|r| r.conv == conv)
    }

    fn scroll_into_view(&mut self, pos: usize) -> Task<Message> {
        let top = pos as f32 * ROW_H;
        if top < self.scroll_y {
            self.scroll(top)
        } else if top + ROW_H > self.scroll_y + LIST_H {
            self.scroll(top + ROW_H - LIST_H)
        } else {
            Task::none()
        }
    }

    fn move_selection(&mut self, delta: i64) -> Task<Message> {
        if self.rows.is_empty() {
            return Task::none();
        }
        let last = self.rows.len() as i64 - 1;
        // No selection yet: Down starts at the first row, Up at the last.
        let cur = match self.selected.and_then(|c| self.pos_of(c)) {
            Some(c) => c as i64,
            None if delta < 0 => last + 1,
            None => -1,
        };
        let next = (cur + delta).clamp(0, last) as usize;
        self.selected = Some(self.rows[next].conv);
        self.scroll_into_view(next)
    }

    /// Moves the app's focus; leaving the search field unfocuses it, entering it focuses it.
    fn focus_to(&mut self, f: Focus) -> Task<Message> {
        let was = self.focus;
        self.focus = f;
        if f == Focus::Search {
            self.search_focused = true;
            operation::focus(SEARCH)
        } else if was == Focus::Search || self.search_focused {
            self.search_focused = false;
            iced::advanced::widget::operate(iced::advanced::widget::operation::focusable::unfocus())
        } else {
            Task::none()
        }
    }

    /// The toolbar buttons that can be used now, by index.
    pub fn tool_enabled(&self, k: usize) -> bool {
        let Some(o) = &self.opened else { return false };
        let html = o.views.get(&o.newest()).is_some_and(|v| !v.html.is_empty());
        match k {
            1 => self.has_inbox(),
            4 | 5 => html,
            _ => true,
        }
    }

    /// Tab order (SPEC §3): search, theme, folders, settings, list, toolbar, message, attachments.
    fn tab_order(&self) -> Vec<Focus> {
        let mut v = vec![Focus::Search, Focus::Theme];
        v.extend((0..4).map(Focus::Folder));
        v.push(Focus::Settings);
        v.push(Focus::List);
        if let Some(o) = &self.opened {
            v.extend((0..6).filter(|&k| self.tool_enabled(k)).map(Focus::Tool));
            v.push(Focus::Message);
            let n = o.views.get(&o.newest()).map_or(0, |v| v.body.attachments.len());
            v.extend((0..n).map(Focus::Attach));
        }
        v
    }

    fn activate(&mut self, f: Focus) -> Task<Message> {
        let m = match f {
            Focus::Theme => Message::ToggleTheme,
            Focus::Folder(k) => Message::Folder(k),
            Focus::Settings => Message::Settings,
            Focus::List => match self.selected {
                Some(c) => Message::Open(c),
                None => return Task::none(),
            },
            Focus::Tool(0) => Message::Reply,
            Focus::Tool(1) => Message::Archive,
            Focus::Tool(2) => Message::Star,
            Focus::Tool(3) => Message::Unread,
            Focus::Tool(4) => Message::Plain(false),
            Focus::Tool(5) => Message::Plain(true),
            Focus::Attach(k) => {
                let image = self.opened.as_ref().and_then(|o| o.views.get(&o.newest())).is_some_and(|v| v.att.get(k).is_some_and(Option::is_some));
                if image { Message::Preview(k) } else { Message::OpenFile(k) }
            }
            Focus::Dialog(0) => Message::Lang(false),
            Focus::Dialog(1) => Message::Lang(true),
            Focus::Dialog(2) => Message::ThemeSet(ThemePref::Light),
            Focus::Dialog(3) => Message::ThemeSet(ThemePref::Dark),
            Focus::Dialog(4) => Message::ThemeSet(ThemePref::System),
            Focus::Dialog(5) => Message::Reduce(!self.reduce),
            Focus::Dialog(_) => Message::CloseSettings,
            _ => return Task::none(),
        };
        self.update(m)
    }

    fn key(&mut self, key: Key, mods: Modifiers, captured: bool) -> Task<Message> {
        let named = match &key {
            Key::Named(n) => Some(*n),
            _ => None,
        };
        // Iced's fields select all on Ctrl and a lowercase `a` only; Caps Lock, or a driver that
        // sends the `A` keysym (wtype, which the bench uses), gives an uppercase one.
        if mods.command() && matches!(&key, Key::Character(c) if c.as_str() == "A") {
            if self.search_focused {
                return operation::select_all(SEARCH);
            }
            if self.composer.is_some() {
                return Task::batch([TO, "cc", "subject"].map(operation::select_all));
            }
        }
        if captured {
            // The search field takes Escape (and unfocuses itself); Escape there clears the
            // search and keeps the selection.
            if named == Some(Named::Escape) && self.search_focused {
                let t = self.set_search(String::new());
                self.focus = Focus::Search;
                return Task::batch([t, operation::focus(SEARCH)]);
            }
            return Task::none();
        }
        if let Some((_, o)) = self.preview
            && o.open
        {
            return if named == Some(Named::Escape) { self.update(Message::ClosePreview) } else { Task::none() };
        }
        if self.settings.is_some_and(|o| o.open) {
            let Focus::Dialog(k) = self.focus else {
                self.focus = Focus::Dialog(6);
                return Task::none();
            };
            return match named {
                Some(Named::Escape) => self.update(Message::CloseSettings),
                Some(Named::Tab) => {
                    self.focus = Focus::Dialog(if mods.shift() { (k + 6) % 7 } else { (k + 1) % 7 });
                    Task::none()
                }
                Some(Named::ArrowLeft | Named::ArrowUp) if k < 5 => {
                    let (lo, hi) = if k < 2 { (0, 1) } else { (2, 4) };
                    self.focus = Focus::Dialog(if k == lo { hi } else { k - 1 });
                    self.activate(self.focus)
                }
                Some(Named::ArrowRight | Named::ArrowDown) if k < 5 => {
                    let (lo, hi) = if k < 2 { (0, 1) } else { (2, 4) };
                    self.focus = Focus::Dialog(if k == hi { lo } else { k + 1 });
                    self.activate(self.focus)
                }
                Some(Named::Enter | Named::Space) => self.activate(self.focus),
                _ => Task::none(),
            };
        }
        if named == Some(Named::Tab) {
            if self.composer.is_some() {
                return if mods.shift() { operation::focus_previous() } else { operation::focus_next() };
            }
            let order = self.tab_order();
            let at = order.iter().position(|&f| f == self.focus);
            let next = match at {
                Some(i) if mods.shift() => order[(i + order.len() - 1) % order.len()],
                Some(i) => order[(i + 1) % order.len()],
                None if mods.shift() => *order.last().unwrap(),
                None => order[0],
            };
            return self.focus_to(next);
        }
        if self.search_focused {
            if named == Some(Named::ArrowDown) && !self.rows.is_empty() {
                self.selected = Some(self.rows[0].conv);
                let t = self.scroll(0.0);
                return Task::batch([t, self.focus_to(Focus::List)]);
            }
            return Task::none();
        }
        if self.composer.is_some() {
            return Task::none();
        }
        let ch = match &key {
            Key::Character(c) if !mods.control() && !mods.alt() && !mods.logo() => Some(c.as_str()),
            _ => None,
        };
        match self.focus {
            Focus::List | Focus::None => match (named, ch) {
                (Some(Named::ArrowDown), _) => self.move_selection(1),
                (Some(Named::ArrowUp), _) => self.move_selection(-1),
                (Some(Named::PageDown), _) => self.move_selection(10),
                (Some(Named::PageUp), _) => self.move_selection(-10),
                (Some(Named::Home), _) => self.move_selection(-(self.rows.len() as i64)),
                (Some(Named::End), _) => self.move_selection(self.rows.len() as i64),
                (Some(Named::Enter), _) => self.activate(Focus::List),
                (_, Some("u")) => self.update(Message::Unread),
                (_, Some("s")) => self.update(Message::Star),
                (_, Some("e")) => self.update(Message::Archive),
                (_, Some("r")) => {
                    let open = self.selected.map_or(Task::none(), |c| self.update(Message::Open(c)));
                    Task::batch([open, self.update(Message::Reply)])
                }
                _ => Task::none(),
            },
            Focus::Message | Focus::Attach(_) if named == Some(Named::Escape) => self.focus_to(Focus::List),
            f if matches!(named, Some(Named::Enter | Named::Space)) => self.activate(f),
            _ => Task::none(),
        }
    }

    pub fn update(&mut self, m: Message) -> Task<Message> {
        match m {
            Message::Loaded(shared) => {
                let taken = shared.0.lock().unwrap().take();
                // With no store the app still runs on an empty one, so drafts and settings work.
                self.load_failed = taken.is_none();
                self.store = Some(taken.unwrap_or_else(|| Store::open_mbox(&Default::default(), &Default::default())));
                self.refresh();
            }
            Message::SystemTheme(mode) => self.system_dark = mode == iced::theme::Mode::Dark,
            Message::Frame(at) => self.now = at,
            Message::Key(k, mods, captured) => return self.key(k, mods, captured),
            // A press may have moved Iced's text focus: ask where it is now.
            Message::Press => return operation::is_focused(SEARCH).map(Message::SearchFocused),
            Message::SearchFocused(f) => {
                self.search_focused = f;
                if f {
                    self.focus = Focus::Search;
                } else if self.focus == Focus::Search {
                    self.focus = Focus::None;
                }
            }
            Message::Search(text) => return self.set_search(text),
            Message::Folder(f) => {
                if f != self.folder {
                    self.folder = f;
                    self.refresh();
                    return self.scroll(0.0);
                }
            }
            Message::Open(conv) => {
                self.open(conv);
                return self.focus_to(Focus::List);
            }
            Message::Scrolled(y) => self.scroll_y = y,
            Message::Archive => return self.archive(),
            Message::Star => self.star(),
            Message::Unread => self.unread(),
            Message::Reply => {
                self.reply();
                self.focus = Focus::None;
                self.search_focused = false;
                return operation::focus(TO);
            }
            Message::Plain(p) => {
                if let Some(o) = &mut self.opened {
                    o.plain = p;
                }
            }
            Message::LoadImages => return self.load_images(),
            Message::Remote(url, bytes) => {
                if let Some(i) = bytes.as_deref().and_then(img) {
                    self.remote.insert(url, i);
                }
            }
            Message::Expand(m) => return self.expand(m),
            Message::Measured(m, h) => {
                if let Some(o) = &mut self.opened {
                    o.heights.entry(m).or_insert(h);
                }
            }
            Message::Preview(k) => {
                self.now = Instant::now();
                self.preview = Some((k, Overlay { open: true, at: self.now }));
            }
            Message::ClosePreview => {
                if let Some((k, o)) = self.preview
                    && o.open
                {
                    self.now = Instant::now();
                    self.preview = Some((k, Overlay { open: false, at: self.now }));
                }
            }
            Message::SaveFile(k) | Message::OpenFile(k) => {
                let open = matches!(m, Message::OpenFile(_));
                if let Some(at) = self.opened.as_ref().and_then(|o| o.views.get(&o.newest())).and_then(|v| v.body.attachments.get(k)) {
                    platform::save_file(&at.name, &at.data(), open);
                }
            }
            Message::To(v) => {
                if let Some(c) = &mut self.composer {
                    c.to = v;
                }
            }
            Message::Cc(v) => {
                if let Some(c) = &mut self.composer {
                    c.cc = v;
                }
            }
            Message::Subject(v) => {
                if let Some(c) = &mut self.composer {
                    c.subject = v;
                }
            }
            Message::Body(a) => {
                if let Some(c) = &mut self.composer {
                    c.body.perform(a);
                }
            }
            Message::SaveDraft => self.save_draft(),
            Message::Discard => self.close_composer(),
            Message::Settings => {
                self.now = Instant::now();
                self.settings = Some(Overlay { open: true, at: self.now });
                // The dialog opens with Close focused.
                let t = self.focus_to(Focus::None);
                self.focus = Focus::Dialog(6);
                return t;
            }
            Message::CloseSettings => {
                self.now = Instant::now();
                self.settings = Some(Overlay { open: false, at: self.now });
                self.focus = Focus::Settings;
            }
            Message::Lang(ja) => {
                self.ja = ja;
                rust_i18n::set_locale(if ja { "ja" } else { "en" });
            }
            Message::ThemeSet(t) => self.pref = t,
            Message::Reduce(r) => self.reduce = r,
            Message::ToggleTheme => self.pref = if self.dark() { ThemePref::Light } else { ThemePref::Dark },
            Message::OpenUrl(u) => platform::open_url(&u),
        }
        Task::none()
    }

    fn open(&mut self, conv: usize) {
        self.selected = Some(conv);
        if self.opened.as_ref().is_some_and(|o| o.conv == conv) && self.composer.is_none() {
            return;
        }
        self.composer = None;
        self.comp_at = None;
        self.preview = None;
        let Some(s) = &mut self.store else { return };
        let thread = s.thread_of(conv);
        for &m in &thread {
            s.msgs[m].seen = true;
        }
        let newest = *thread.last().unwrap();
        let mut views = HashMap::new();
        views.insert(newest, view(&s.msgs[newest].raw.bytes()));
        self.now = Instant::now();
        self.opened = Some(Opened {
            conv,
            thread,
            expanded: HashMap::new(),
            views,
            heights: HashMap::new(),
            plain: false,
            load_images: false,
            at: self.now,
        });
        self.counts = s.counts();
    }

    fn load_images(&mut self) -> Task<Message> {
        let Some(o) = &mut self.opened else { return Task::none() };
        o.load_images = true;
        let mut tasks = Vec::new();
        for v in o.views.values() {
            for url in &v.remote {
                if !self.remote.contains_key(url) {
                    let u = url.clone();
                    tasks.push(Task::future(platform::fetch(platform::remote_url(url))).map(move |b| Message::Remote(u.clone(), b)));
                }
            }
        }
        Task::batch(tasks)
    }

    fn expand(&mut self, m: usize) -> Task<Message> {
        let Some(o) = &mut self.opened else { return Task::none() };
        if o.expanded.remove(&m).is_some() {
            return Task::none();
        }
        self.now = Instant::now();
        o.expanded.insert(m, self.now);
        if !o.views.contains_key(&m)
            && let Some(s) = &self.store
        {
            o.views.insert(m, view(&s.msgs[m].raw.bytes()));
        }
        // A message expanded after Load images loads its images too.
        if o.load_images { self.load_images() } else { Task::none() }
    }

    fn archive(&mut self) -> Task<Message> {
        let (Some(conv), Some(s)) = (self.selected, &mut self.store) else { return Task::none() };
        let msgs = s.convs[conv].msgs.clone();
        if !msgs.iter().any(|&m| s.msgs[m].folder == INBOX) {
            return Task::none();
        }
        for m in msgs {
            if s.msgs[m].folder == INBOX {
                s.msgs[m].folder = ARCHIVE;
            }
        }
        let at = self.pos_of(conv);
        let ghost = at.map(|a| self.rows[a].clone());
        self.refresh();
        if let (Some(at), Some(ghost)) = (at, ghost)
            && self.pos_of(conv).is_none()
        {
            self.now = Instant::now();
            self.anim = Some(RowAnim { at, ghost, start: self.now });
            // The selection moves to the next row, which opens.
            match self.rows.get(at).or(self.rows.last()).map(|r| r.conv) {
                Some(next) => self.open(next),
                None => {
                    self.selected = None;
                    self.opened = None;
                }
            }
        }
        Task::none()
    }

    fn star(&mut self) {
        let (Some(conv), Some(s)) = (self.selected, &mut self.store) else { return };
        let folder = self.folder;
        let msgs: Vec<usize> = s.convs[conv].msgs.iter().copied().filter(|&m| s.msgs[m].folder == folder).collect();
        if msgs.iter().any(|&m| s.msgs[m].flagged) {
            for m in msgs {
                s.msgs[m].flagged = false;
            }
        } else if let Some(&m) = msgs.iter().max_by_key(|&&m| (s.msgs[m].date, s.msgs[m].mid.clone())) {
            s.msgs[m].flagged = true;
        }
    }

    fn unread(&mut self) {
        let (Some(conv), Some(s)) = (self.selected, &mut self.store) else { return };
        // `u` and Mark unread toggle: a conversation with anything unread becomes read.
        let msgs: Vec<usize> = s.convs[conv].msgs.iter().copied().filter(|&m| s.msgs[m].folder == self.folder).collect();
        let seen = msgs.iter().any(|&m| !s.msgs[m].seen);
        for m in msgs {
            s.msgs[m].seen = seen;
        }
        self.counts = s.counts();
    }

    pub fn starred(&self) -> bool {
        let (Some(conv), Some(s)) = (self.selected, &self.store) else { return false };
        s.convs[conv].msgs.iter().any(|&m| s.msgs[m].folder == self.folder && s.msgs[m].flagged)
    }

    pub fn has_inbox(&self) -> bool {
        let (Some(o), Some(s)) = (&self.opened, &self.store) else { return false };
        o.thread.iter().any(|&m| s.msgs[m].folder == INBOX)
    }

    fn reply(&mut self) {
        let (Some(o), Some(s)) = (&self.opened, &self.store) else { return };
        let m = &s.msgs[o.newest()];
        let text = o.views.get(&o.newest()).map(|v| v.plain.iter().map(quote).collect::<Vec<_>>()).unwrap_or_default();
        let wrote = rust_i18n::t!("compose.wrote", date = mail::long_date(m.date, self.ja), name = m.from.shown());
        let mut body = format!("\n{wrote}\n");
        for l in text {
            body.push_str(&l);
            body.push('\n');
        }
        let to = if m.from.name.is_empty() { m.from.addr.clone() } else { format!("{} <{}>", m.from.name, m.from.addr) };
        let mut references = m.refs.clone();
        references.push(m.mid.clone());
        self.composer = Some(Composer {
            to,
            cc: String::new(),
            subject: format!("Re: {}", mail::strip_prefix(&m.subject)),
            body: text_editor::Content::with_text(&body),
            in_reply_to: m.mid.clone(),
            references,
        });
        self.preview = None;
        self.now = Instant::now();
        self.comp_at = Some(self.now);
    }

    fn close_composer(&mut self) {
        self.composer = None;
        self.now = Instant::now();
        self.comp_at = Some(self.now);
        self.focus = Focus::Message;
    }

    fn save_draft(&mut self) {
        let (Some(c), Some(s)) = (&self.composer, &mut self.store) else { return };
        let draft = mail::Draft {
            to: c.to.clone(),
            cc: c.cc.clone(),
            subject: c.subject.clone(),
            body: c.body.text(),
            in_reply_to: c.in_reply_to.clone(),
            references: c.references.clone(),
        };
        if mail::check_to(&draft.to).is_err()
            || (!draft.cc.trim().is_empty() && matches!(mail::check_to(&draft.cc), Err(mail::ToError::Invalid(_))))
            || !mail::check_subject(&draft.subject)
            || !mail::check_body(&draft.body)
        {
            return;
        }
        // The next free number in Drafts: past every draft the store has.
        let n = s
            .msgs
            .iter()
            .filter(|m| m.folder == DRAFTS)
            .filter_map(|m| m.file.rsplit('/').next()?.strip_suffix(".eml")?.parse::<usize>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        let bytes: Arc<[u8]> = mail::draft_bytes(&draft, n).into();
        let (file, raw) = platform::write_draft(n, &bytes);
        s.add(DRAFTS, file, bytes, raw);
        self.refresh();
        self.close_composer();
    }
}

/// One line of the original, quoted for the reply.
fn quote(l: &(usize, String, bool)) -> String {
    let (depth, text, _) = l;
    format!("{}{}{}", ">".repeat(depth + 1), if text.is_empty() { "" } else { " " }, text)
}

/// Parses an opened message once: its body, the HTML as styled lines, the plain text as lines,
/// and its inline images and attachments decoded for Iced.
pub fn view(bytes: &[u8]) -> View {
    let body = mail::open(bytes);
    let cid = body.cid.iter().filter_map(|(id, data)| Some((id.clone(), img(data)?))).collect();
    let att = body.attachments.iter().map(|a| if a.is_image() { img(&a.data()) } else { None }).collect();
    let html = body.html.as_deref().map(|h| rich::lines(&mail::sanitize(h))).unwrap_or_default();
    let remote = html
        .iter()
        .filter_map(|l| match l {
            rich::Line::Image { src, .. } if src.starts_with("http://") || src.starts_with("https://") => Some(src.clone()),
            _ => None,
        })
        .collect();
    let text = if body.flowed { mail::unflow(&body.text) } else { body.text.clone() };
    let mut plain = Vec::new();
    let mut rtl = None;
    let mut last_depth = 0;
    for line in text.lines() {
        let (depth, rest) = mail::quote_depth(line);
        // A blank line or a change of quote depth starts a paragraph: a quote begins right under
        // its "wrote:" line, and the attribution's direction is not the quote's.
        if rest.trim().is_empty() || depth != last_depth {
            rtl = None;
        }
        last_depth = depth;
        if rtl.is_none() && !rest.trim().is_empty() {
            // A paragraph's first strong character decides its direction.
            rtl = Some(mail::is_rtl(rest));
        }
        plain.push((depth, rest.to_string(), rtl.unwrap_or(false)));
    }
    View { body, html, plain, remote, cid, att }
}
