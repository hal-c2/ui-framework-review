//! The app's state and what each action does to it; `view.rs` draws it. GPUI focuses its text
//! fields itself; keyboard focus everywhere else (folders, list, toolbar, dialog) is this app's
//! own `Focus`, read by a keystroke interceptor that runs before any field sees the key.
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::{Theme, ThemeMode, VirtualListScrollHandle};
use gpui_kit::*;
use rust_i18n::t;

use crate::mail::{self, ARCHIVE, Body, DRAFTS, INBOX, Query, Row, Store};
use crate::{platform, rich};

pub const ROW_H: f32 = 72.0;

/// How long each motion runs, in milliseconds (SPEC §7).
pub const OPEN_MS: f32 = 120.0;
pub const ROW_MS: f32 = 200.0;
pub const EXPAND_MS: f32 = 180.0;
pub const COMPOSE_MS: f32 = 180.0;
pub const OVERLAY_MS: f32 = 150.0;

pub fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ThemePref {
    Light,
    Dark,
    System,
}

/// Where the keyboard is, outside GPUI's own text fields.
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

/// A decoded image and its pixel size.
#[derive(Clone)]
pub struct Img {
    pub image: Arc<Image>,
    pub w: f32,
    pub h: f32,
}

pub fn img(data: &[u8]) -> Option<Img> {
    let format = match ::image::guess_format(data).ok()? {
        ::image::ImageFormat::Png => ImageFormat::Png,
        ::image::ImageFormat::Jpeg => ImageFormat::Jpeg,
        ::image::ImageFormat::Gif => ImageFormat::Gif,
        ::image::ImageFormat::WebP => ImageFormat::Webp,
        ::image::ImageFormat::Bmp => ImageFormat::Bmp,
        _ => return None,
    };
    let reader = ::image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format().ok()?;
    let (w, h) = reader.into_dimensions().ok()?;
    Some(Img { image: Arc::new(Image::from_bytes(format, data.to_vec())), w: w as f32, h: h as f32 })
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
    pub cc: Entity<InputState>,
    pub to: Entity<InputState>,
    pub subject: Entity<InputState>,
    pub body: Entity<TextareaState>,
    pub in_reply_to: String,
    pub references: Vec<String>,
}

/// What the composer holds now, and what is wrong with it.
pub struct Check {
    pub to: Option<String>,
    pub cc: Option<String>,
    pub subject: bool,
    pub body: bool,
}

impl Check {
    pub fn ok(&self) -> bool {
        self.to.is_none() && self.cc.is_none() && self.subject && self.body
    }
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
    pub focus: FocusHandle,
    pub search_input: Entity<InputState>,
    pub list: VirtualListScrollHandle,
    pub store: Option<Store>,
    pub folder: usize,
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
    /// The mode gpui-component's own widgets were last given.
    pub applied_dark: Option<bool>,
    pub reduce: bool,
    pub settings: Option<Overlay>,
    pub preview: Option<(usize, Overlay)>,
    pub app_focus: Focus,
    pub anim: Option<RowAnim>,
    pub remote: HashMap<String, Img>,
    pub now: Instant,
    /// The list's row heights for the virtual list, kept while the row count stands still.
    pub sizes: Option<(usize, std::rc::Rc<Vec<Size<Pixels>>>)>,
    /// The window's size at the last frame: every pane's geometry follows it.
    pub win: (f32, f32),
    _subs: Vec<Subscription>,
}

fn ms(now: Instant, at: Instant) -> f32 {
    now.saturating_duration_since(at).as_secs_f32() * 1000.0
}

fn dark_appearance(a: WindowAppearance) -> bool {
    matches!(a, WindowAppearance::Dark | WindowAppearance::VibrantDark)
}

impl App {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder(t!("search.placeholder").to_string()));
        let mut subs = vec![cx.subscribe_in(&search_input, window, |this: &mut Self, state, ev: &InputEvent, _w, cx| {
            match ev {
                InputEvent::Change => {
                    let text = state.read(cx).value().to_string();
                    this.set_search(&text);
                }
                InputEvent::Focus => this.app_focus = Focus::Search,
                InputEvent::Blur if this.app_focus == Focus::Search => this.app_focus = Focus::None,
                _ => {}
            }
            cx.notify();
        })];
        subs.push(cx.observe_window_appearance(window, |this, window, cx| {
            this.system_dark = dark_appearance(window.appearance());
            cx.notify();
        }));
        let weak = cx.entity().downgrade();
        subs.push(cx.intercept_keystrokes(move |ev, window, cx| {
            if weak.update(cx, |this, cx| this.key(&ev.keystroke, window, cx)).unwrap_or(false) {
                cx.stop_propagation();
            }
        }));
        // The store is read on the background executor and handed back here.
        cx.spawn(async move |this, cx| {
            let store = cx.background_executor().spawn(async { platform::load() }).await;
            let _ = this.update(cx, |this, cx| {
                this.store = Some(store);
                this.refresh();
                cx.notify();
            });
        })
        .detach();
        let now = Instant::now();
        App {
            focus: cx.focus_handle(),
            search_input,
            list: VirtualListScrollHandle::new(),
            store: None,
            folder: INBOX,
            query: Query::default(),
            rows: Vec::new(),
            counts: [0; 4],
            selected: None,
            opened: None,
            composer: None,
            comp_at: None,
            ja: false,
            pref: ThemePref::System,
            system_dark: dark_appearance(window.appearance()),
            applied_dark: None,
            reduce: false,
            settings: None,
            preview: None,
            app_focus: Focus::None,
            anim: None,
            remote: HashMap::new(),
            now,
            sizes: None,
            win: (1280.0, 800.0),
            _subs: subs,
        }
    }

    pub fn dark(&self) -> bool {
        match self.pref {
            ThemePref::Light => false,
            ThemePref::Dark => true,
            ThemePref::System => self.system_dark,
        }
    }

    /// Keeps gpui-component's widgets (the text fields, scrollbars) in the app's mode.
    pub fn sync_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = self.dark();
        if self.applied_dark != Some(dark) {
            self.applied_dark = Some(dark);
            Theme::change(if dark { ThemeMode::Dark } else { ThemeMode::Light }, Some(window), cx);
        }
    }

    /// Progress 0–1 of a motion that began at `at` and runs `dur` ms.
    pub fn t(&self, at: Instant, dur: f32) -> f32 {
        (ms(self.now, at) / dur).clamp(0.0, 1.0)
    }

    /// Whether anything moves, so frames are asked for only then (0 % CPU when idle).
    pub fn animating(&self) -> bool {
        let live = |at: Instant, dur: f32| ms(self.now, at) < dur;
        self.opened.as_ref().is_some_and(|o| live(o.at, OPEN_MS) || o.expanded.values().any(|&a| live(a, EXPAND_MS)))
            || self.comp_at.is_some_and(|a| live(a, COMPOSE_MS))
            || self.anim.as_ref().is_some_and(|a| live(a.start, ROW_MS))
            || self.settings.is_some_and(|o| live(o.at, OVERLAY_MS))
            || self.preview.is_some_and(|(_, o)| live(o.at, OVERLAY_MS))
    }

    fn refresh(&mut self) {
        let Some(s) = &self.store else { return };
        self.rows = s.rows(self.folder, &self.query);
        self.counts = s.counts();
    }

    fn set_search(&mut self, text: &str) {
        if let Some(s) = &self.store {
            self.query = s.query(text);
        }
        self.refresh();
        self.list.scroll_to_item(0, ScrollStrategy::Top);
    }

    pub fn pos_of(&self, conv: usize) -> Option<usize> {
        self.rows.iter().position(|r| r.conv == conv)
    }

    fn move_selection(&mut self, delta: i64) {
        if self.rows.is_empty() {
            return;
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
        self.list.scroll_to_item(next, ScrollStrategy::Nearest);
    }

    pub fn search_focused(&self, window: &Window, cx: &App2) -> bool {
        self.search_input.read(cx).focus_handle(cx).is_focused(window)
    }

    /// Moves the app's focus; entering Search focuses its field, leaving it gives the keyboard
    /// back to the app.
    fn focus_to(&mut self, f: Focus, window: &mut Window, cx: &mut Context<Self>) {
        self.app_focus = f;
        if f == Focus::Search {
            self.search_input.update(cx, |s, cx| s.focus(window, cx));
        } else if !self.focus.is_focused(window) {
            window.focus(&self.focus, cx);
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

    pub fn activate(&mut self, f: Focus, window: &mut Window, cx: &mut Context<Self>) {
        match f {
            Focus::Theme => self.toggle_theme(),
            Focus::Folder(k) => self.set_folder(k),
            Focus::Settings => self.open_settings(window, cx),
            Focus::List => {
                if let Some(c) = self.selected {
                    self.open(c, window, cx);
                }
            }
            Focus::Tool(0) => self.reply(window, cx),
            Focus::Tool(1) => self.archive(window, cx),
            Focus::Tool(2) => self.star(),
            Focus::Tool(3) => self.unread(),
            Focus::Tool(4) => self.set_plain(false),
            Focus::Tool(5) => self.set_plain(true),
            Focus::Attach(k) => {
                let image = self.opened.as_ref().and_then(|o| o.views.get(&o.newest())).is_some_and(|v| v.att.get(k).is_some_and(Option::is_some));
                if image { self.open_preview(k) } else { self.save_file(k, true) }
            }
            Focus::Dialog(0) => self.set_lang(false, window, cx),
            Focus::Dialog(1) => self.set_lang(true, window, cx),
            Focus::Dialog(2) => self.pref = ThemePref::Light,
            Focus::Dialog(3) => self.pref = ThemePref::Dark,
            Focus::Dialog(4) => self.pref = ThemePref::System,
            Focus::Dialog(5) => self.reduce = !self.reduce,
            Focus::Dialog(_) => self.close_settings(),
            _ => {}
        }
        cx.notify();
    }

    /// Every key, before GPUI's actions and the text fields see it. `true` keeps it from them.
    fn key(&mut self, ks: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let handled = self.key_inner(ks, window, cx);
        if handled {
            cx.notify();
        }
        handled
    }

    fn key_inner(&mut self, ks: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let key = ks.key.as_str();
        let m = &ks.modifiers;
        let plain = !m.control && !m.alt && !m.platform && !m.function;
        if let Some((_, o)) = self.preview
            && o.open
        {
            if key == "escape" {
                self.close_preview();
            }
            return true;
        }
        if self.settings.is_some_and(|o| o.open) {
            let Focus::Dialog(k) = self.app_focus else {
                self.app_focus = Focus::Dialog(6);
                return true;
            };
            match key {
                "escape" => self.close_settings(),
                "tab" => self.app_focus = Focus::Dialog(if m.shift { (k + 6) % 7 } else { (k + 1) % 7 }),
                "left" | "up" if k < 5 => {
                    let (lo, hi) = if k < 2 { (0, 1) } else { (2, 4) };
                    let f = Focus::Dialog(if k == lo { hi } else { k - 1 });
                    self.app_focus = f;
                    self.activate(f, window, cx);
                }
                "right" | "down" if k < 5 => {
                    let (lo, hi) = if k < 2 { (0, 1) } else { (2, 4) };
                    let f = Focus::Dialog(if k == hi { lo } else { k + 1 });
                    self.app_focus = f;
                    self.activate(f, window, cx);
                }
                "enter" | "space" => self.activate(self.app_focus, window, cx),
                _ => {}
            }
            return true;
        }
        let search = self.search_focused(window, cx);
        if key == "tab" && !m.control && !m.alt {
            if let Some(c) = &self.composer {
                // The composer's fields in the order they stand: Cc, To, Subject, body.
                let handles = [
                    c.cc.read(cx).focus_handle(cx).clone(),
                    c.to.read(cx).focus_handle(cx).clone(),
                    c.subject.read(cx).focus_handle(cx).clone(),
                    c.body.read(cx).focus_handle(cx).clone(),
                ];
                let at = handles.iter().position(|h| h.is_focused(window));
                let next = match at {
                    Some(i) if m.shift => (i + 3) % 4,
                    Some(i) => (i + 1) % 4,
                    None if m.shift => 3,
                    None => 0,
                };
                window.focus(&handles[next], cx);
                return true;
            }
            let order = self.tab_order();
            let cur = if search { Focus::Search } else { self.app_focus };
            let at = order.iter().position(|&f| f == cur);
            let next = match at {
                Some(i) if m.shift => order[(i + order.len() - 1) % order.len()],
                Some(i) => order[(i + 1) % order.len()],
                None if m.shift => *order.last().unwrap(),
                None => order[0],
            };
            self.focus_to(next, window, cx);
            return true;
        }
        if search {
            match key {
                // Escape clears the search and keeps the field focused (SPEC §3).
                "escape" => {
                    self.search_input.update(cx, |s, cx| s.set_value("", window, cx));
                    self.set_search("");
                    true
                }
                "down" if plain && !self.rows.is_empty() => {
                    self.selected = Some(self.rows[0].conv);
                    self.list.scroll_to_item(0, ScrollStrategy::Top);
                    self.focus_to(Focus::List, window, cx);
                    true
                }
                _ => false,
            }
        } else if self.composer.is_some() {
            false
        } else {
            match self.app_focus {
                Focus::List | Focus::None if plain => match key {
                    "down" => self.move_selection(1),
                    "up" => self.move_selection(-1),
                    "pagedown" => self.move_selection(10),
                    "pageup" => self.move_selection(-10),
                    "home" => self.move_selection(-(self.rows.len() as i64)),
                    "end" => self.move_selection(self.rows.len() as i64),
                    "enter" => self.activate(Focus::List, window, cx),
                    "u" if !m.shift => self.unread(),
                    "s" if !m.shift => self.star(),
                    "e" if !m.shift => self.archive(window, cx),
                    "r" if !m.shift => {
                        if let Some(c) = self.selected {
                            self.open(c, window, cx);
                        }
                        self.reply(window, cx);
                    }
                    _ => return false,
                },
                Focus::Message | Focus::Attach(_) if key == "escape" => self.focus_to(Focus::List, window, cx),
                f if f != Focus::None && f != Focus::List && (key == "enter" || key == "space") => self.activate(f, window, cx),
                _ => return false,
            }
            true
        }
    }

    pub fn set_folder(&mut self, f: usize) {
        if f != self.folder {
            self.folder = f;
            self.refresh();
            self.list.scroll_to_item(0, ScrollStrategy::Top);
        }
    }

    pub fn toggle_theme(&mut self) {
        self.pref = if self.dark() { ThemePref::Light } else { ThemePref::Dark };
    }

    pub fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.now = Instant::now();
        self.settings = Some(Overlay { open: true, at: self.now });
        // The dialog opens with Close focused.
        self.focus_to(Focus::None, window, cx);
        self.app_focus = Focus::Dialog(6);
    }

    pub fn close_settings(&mut self) {
        self.now = Instant::now();
        self.settings = Some(Overlay { open: false, at: self.now });
        self.app_focus = Focus::Settings;
    }

    pub fn set_lang(&mut self, ja: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.ja = ja;
        let l = if ja { "ja" } else { "en" };
        rust_i18n::set_locale(l);
        gpui_kit::component::set_locale(l);
        let ph = t!("search.placeholder").to_string();
        self.search_input.update(cx, |s, cx| s.set_placeholder(ph, window, cx));
    }

    pub fn set_plain(&mut self, p: bool) {
        if let Some(o) = &mut self.opened {
            o.plain = p;
        }
    }

    pub fn open_preview(&mut self, k: usize) {
        self.now = Instant::now();
        self.preview = Some((k, Overlay { open: true, at: self.now }));
    }

    pub fn close_preview(&mut self) {
        if let Some((k, o)) = self.preview
            && o.open
        {
            self.now = Instant::now();
            self.preview = Some((k, Overlay { open: false, at: self.now }));
        }
    }

    pub fn save_file(&self, k: usize, open: bool) {
        if let Some(at) = self.opened.as_ref().and_then(|o| o.views.get(&o.newest())).and_then(|v| v.body.attachments.get(k)) {
            platform::save_file(&at.name, &at.data, open);
        }
    }

    pub fn open(&mut self, conv: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = Some(conv);
        if !(self.opened.as_ref().is_some_and(|o| o.conv == conv) && self.composer.is_none()) {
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
        self.focus_to(Focus::List, window, cx);
    }

    pub fn load_images(&mut self, cx: &mut Context<Self>) {
        let Some(o) = &mut self.opened else { return };
        o.load_images = true;
        let mut urls: Vec<String> = o.views.values().flat_map(|v| v.remote.iter().cloned()).collect();
        urls.retain(|u| !self.remote.contains_key(u));
        urls.dedup();
        for url in urls {
            cx.spawn(async move |this, cx| {
                let u = url.clone();
                let bytes = cx.background_executor().spawn(async move { platform::fetch(&u) }).await;
                let _ = this.update(cx, |this, cx| {
                    if let Some(i) = bytes.as_deref().and_then(img) {
                        this.remote.insert(url, i);
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    pub fn expand(&mut self, m: usize, cx: &mut Context<Self>) {
        let Some(o) = &mut self.opened else { return };
        if o.expanded.remove(&m).is_some() {
            return;
        }
        self.now = Instant::now();
        o.expanded.insert(m, self.now);
        if !o.views.contains_key(&m)
            && let Some(s) = &self.store
        {
            o.views.insert(m, view(&s.msgs[m].raw.bytes()));
        }
        // A message expanded after Load images loads its images too.
        if o.load_images {
            self.load_images(cx);
        }
    }

    pub fn archive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(conv), Some(s)) = (self.selected, &mut self.store) else { return };
        let msgs = s.convs[conv].msgs.clone();
        if !msgs.iter().any(|&m| s.msgs[m].folder == INBOX) {
            return;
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
                Some(next) => self.open(next, window, cx),
                None => {
                    self.selected = None;
                    self.opened = None;
                }
            }
        }
    }

    pub fn star(&mut self) {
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

    pub fn unread(&mut self) {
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

    pub fn reply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(o), Some(s)) = (&self.opened, &self.store) else { return };
        let m = &s.msgs[o.newest()];
        let text = o.views.get(&o.newest()).map(|v| v.plain.iter().map(quote).collect::<Vec<_>>()).unwrap_or_default();
        let wrote = t!("compose.wrote", date = mail::long_date(m.date, self.ja), name = m.from.shown());
        let mut body = format!("\n{wrote}\n");
        for l in text {
            body.push_str(&l);
            body.push('\n');
        }
        let to = if m.from.name.is_empty() { m.from.addr.clone() } else { format!("{} <{}>", m.from.name, m.from.addr) };
        let subject = format!("Re: {}", mail::strip_prefix(&m.subject));
        let mut references = m.refs.clone();
        references.push(m.mid.clone());
        let in_reply_to = m.mid.clone();
        let field = |v: String, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| {
                let mut s = InputState::new(window, cx);
                s.set_value(v, window, cx);
                s
            })
        };
        let cc = field(String::new(), window, cx);
        let to = field(to, window, cx);
        let subject = field(subject, window, cx);
        let body = cx.new(|cx| {
            let mut s = TextareaState::new(window, cx);
            s.set_value(body, window, cx);
            s
        });
        // Each edit redraws the composer, so its errors and Save follow what is typed.
        for e in [&cc, &to, &subject] {
            self._subs.push(cx.subscribe(e, |_, _, _: &InputEvent, cx| cx.notify()));
        }
        self._subs.push(cx.subscribe(&body, |_, _, _: &InputEvent, cx| cx.notify()));
        self.composer = Some(Composer { cc, to: to.clone(), subject, body, in_reply_to, references });
        self.preview = None;
        self.now = Instant::now();
        self.comp_at = Some(self.now);
        self.app_focus = Focus::None;
        to.update(cx, |s, cx| s.focus(window, cx));
    }

    pub fn check(&self, cx: &App2) -> Option<Check> {
        let c = self.composer.as_ref()?;
        let to = c.to.read(cx).value().to_string();
        let cc = c.cc.read(cx).value().to_string();
        let err = |r: Result<Vec<(String, String)>, mail::ToError>| match r {
            Ok(_) => None,
            Err(mail::ToError::Required) => Some(t!("err.to.required").to_string()),
            Err(mail::ToError::Invalid(e)) => Some(t!("err.to.invalid", entry = e).to_string()),
        };
        Some(Check {
            to: err(mail::check_to(&to)),
            cc: if cc.trim().is_empty() { None } else { err(mail::check_to(&cc)) },
            subject: mail::check_subject(&c.subject.read(cx).value()),
            body: mail::check_body(&c.body.read(cx).value()),
        })
    }

    pub fn close_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.composer = None;
        self.now = Instant::now();
        self.comp_at = Some(self.now);
        self.focus_to(Focus::Message, window, cx);
    }

    pub fn save_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Save validates again before writing: the button may be pressed by a driver.
        if !self.check(cx).is_some_and(|c| c.ok()) {
            return;
        }
        let (Some(c), Some(s)) = (&self.composer, &mut self.store) else { return };
        let draft = mail::Draft {
            to: c.to.read(cx).value().to_string(),
            cc: c.cc.read(cx).value().to_string(),
            subject: c.subject.read(cx).value().to_string(),
            body: c.body.read(cx).value().to_string(),
            in_reply_to: c.in_reply_to.clone(),
            references: c.references.clone(),
        };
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
        self.close_composer(window, cx);
    }
}

/// GPUI's `App` context, named apart from this app's `App`.
pub type App2 = gpui_kit::App;

/// One line of the original, quoted for the reply.
fn quote(l: &(usize, String, bool)) -> String {
    let (depth, text, _) = l;
    format!("{}{}{}", ">".repeat(depth + 1), if text.is_empty() { "" } else { " " }, text)
}

/// Parses an opened message once: its body, the HTML as styled lines, the plain text as lines,
/// and its inline images and attachments decoded for GPUI.
pub fn view(bytes: &[u8]) -> View {
    let body = mail::open(bytes);
    let cid = body.cid.iter().filter_map(|(id, data)| Some((id.clone(), img(data)?))).collect();
    let att = body.attachments.iter().map(|a| if a.is_image() { img(&a.data) } else { None }).collect();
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
