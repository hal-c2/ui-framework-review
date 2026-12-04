//! The app's state and what each action does to it. Drawing is in `views.rs`; egui is immediate
//! mode, so a view returns the actions its widgets asked for and they are applied here, after
//! the frame's drawing has stopped borrowing the store.
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use egui::Id;

use crate::mail::{self, ARCHIVE, Body, DRAFTS, INBOX, Query, Row, Store};
use crate::rich;

pub const ROW_H: f32 = 72.0;
pub const LIST_ID: &str = "list";

#[derive(Clone, Copy, PartialEq)]
pub enum ThemePref {
    Light,
    Dark,
    System,
}

pub enum Act {
    Folder(usize),
    Open(usize),
    Archive,
    Star,
    Unread,
    Reply,
    Plain(bool),
    LoadImages,
    Expand(usize),
    Preview(usize),
    ClosePreview,
    SaveFile(usize),
    OpenFile(usize),
    SaveDraft,
    Discard,
    Settings,
}

/// An opened message: its parsed body and what the view draws from it.
pub struct View {
    pub body: Body,
    pub html: Vec<rich::Line>,
    /// Plain text, line by line: quote depth, text, right to left.
    pub plain: Vec<(usize, String, bool)>,
    pub remote: usize,
    pub cid: HashMap<String, String>,
    /// Each attachment's image URI, empty when it is not an image.
    pub att: Vec<String>,
    uris: Vec<String>,
}

pub struct Opened {
    pub conv: usize,
    /// The whole conversation, oldest first; the last one is shown expanded.
    pub thread: Vec<usize>,
    pub expanded: HashSet<usize>,
    pub views: HashMap<usize, View>,
    /// Height of each earlier message when expanded, measured as it is drawn.
    pub heights: HashMap<usize, f32>,
    pub plain: bool,
    pub load_images: bool,
    pub serial: u32,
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
    pub body: String,
    pub in_reply_to: String,
    pub references: Vec<String>,
}

/// The archived row while it leaves the list (SPEC §7).
pub struct RowAnim {
    pub at: usize,
    pub ghost: Row,
    pub serial: u32,
}

/// Filled once by the loader: the store, or `None` when it could not be read.
pub type Slot = Arc<Mutex<Option<Option<Store>>>>;

pub struct App {
    pub store: Option<Store>,
    pub slot: Slot,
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
    /// The serial of the last composer open or close, for its cross-fade.
    pub comp_serial: u32,
    pub ja: bool,
    pub theme: ThemePref,
    pub reduce: bool,
    pub settings: bool,
    pub settings_focus: bool,
    pub return_focus: bool,
    pub preview: Option<usize>,
    pub preview_shown: Option<usize>,
    pub scroll_to: Option<f32>,
    pub scroll_y: f32,
    pub list_h: f32,
    pub anim: Option<RowAnim>,
    pub serial: u32,
}

impl App {
    pub fn new(slot: Slot, reduce: bool) -> Self {
        App {
            store: None,
            slot,
            load_failed: false,
            folder: INBOX,
            search: String::new(),
            query: Query::default(),
            rows: Vec::new(),
            counts: [0; 4],
            selected: None,
            opened: None,
            composer: None,
            comp_serial: 0,
            ja: false,
            theme: ThemePref::System,
            reduce,
            settings: false,
            settings_focus: false,
            return_focus: false,
            preview: None,
            preview_shown: None,
            scroll_to: None,
            scroll_y: 0.0,
            list_h: 712.0,
            anim: None,
            serial: 0,
        }
    }

    /// Takes the store once its loader has filled the slot (the loader asks for a repaint).
    pub fn poll_store(&mut self) {
        if self.store.is_none() {
            let Some(taken) = self.slot.lock().unwrap().take() else { return };
            // With no store the app still runs on an empty one, so drafts and settings work.
            self.load_failed = taken.is_none();
            self.store = Some(taken.unwrap_or_else(|| Store::open_mbox(&Default::default(), &Default::default())));
            self.refresh();
        }
    }

    pub fn refresh(&mut self) {
        let Some(s) = &self.store else { return };
        self.rows = s.rows(self.folder, &self.query);
        self.counts = s.counts();
    }

    pub fn set_search(&mut self, text: &str) {
        if let Some(s) = &self.store {
            self.query = s.query(text);
        }
        self.refresh();
        self.scroll_to = Some(0.0);
    }

    pub fn pos_of(&self, conv: usize) -> Option<usize> {
        self.rows.iter().position(|r| r.conv == conv)
    }

    pub fn next_serial(&mut self, ctx: &egui::Context, what: &'static str) -> u32 {
        self.serial += 1;
        // egui's animation helper tweens from the first value it sees for an id.
        ctx.animate_value_with_time(Id::unique((what, self.serial)), 0.0, 0.0);
        self.serial
    }

    pub fn scroll_into_view(&mut self, pos: usize) {
        let top = pos as f32 * ROW_H;
        if top < self.scroll_y {
            self.scroll_to = Some(top);
        } else if top + ROW_H > self.scroll_y + self.list_h {
            self.scroll_to = Some(top + ROW_H - self.list_h);
        }
    }

    pub fn move_selection(&mut self, delta: i64) {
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
        self.scroll_into_view(next);
    }

    pub fn apply(&mut self, ctx: &egui::Context, acts: Vec<Act>) {
        for a in acts {
            self.act(ctx, a);
        }
    }

    fn act(&mut self, ctx: &egui::Context, a: Act) {
        match a {
            Act::Folder(f) => {
                if f != self.folder {
                    self.folder = f;
                    self.refresh();
                    self.scroll_to = Some(0.0);
                }
            }
            Act::Open(conv) => self.open(ctx, conv),
            Act::Archive => self.archive(ctx),
            Act::Star => self.star(),
            Act::Unread => self.unread(),
            Act::Reply => self.reply(ctx),
            Act::Plain(p) => {
                if let Some(o) = &mut self.opened {
                    o.plain = p;
                }
            }
            Act::LoadImages => {
                if let Some(o) = &mut self.opened {
                    o.load_images = true;
                }
            }
            Act::Expand(m) => self.expand(ctx, m),
            Act::Preview(k) => {
                self.preview = Some(k);
                self.preview_shown = Some(k);
            }
            Act::ClosePreview => self.preview = None,
            Act::SaveFile(k) | Act::OpenFile(k) => {
                let open = matches!(a, Act::OpenFile(_));
                if let Some(at) = self.opened.as_ref().and_then(|o| o.views.get(&o.newest())).and_then(|v| v.body.attachments.get(k)) {
                    crate::platform::save_file(&at.name, &at.data(), open);
                }
            }
            Act::SaveDraft => self.save_draft(ctx),
            Act::Discard => self.close_composer(ctx),
            Act::Settings => {
                self.settings = true;
                self.settings_focus = true;
            }
        }
    }

    fn forget(&mut self, ctx: &egui::Context) {
        if let Some(o) = self.opened.take() {
            for v in o.views.values() {
                for u in &v.uris {
                    ctx.forget_image(u);
                }
            }
        }
    }

    pub fn open(&mut self, ctx: &egui::Context, conv: usize) {
        self.selected = Some(conv);
        if self.opened.as_ref().is_some_and(|o| o.conv == conv) && self.composer.is_none() {
            return;
        }
        self.composer = None;
        self.preview = None;
        self.forget(ctx);
        let Some(s) = &mut self.store else { return };
        let thread = s.thread_of(conv);
        for &m in &thread {
            s.msgs[m].seen = true;
        }
        let newest = *thread.last().unwrap();
        let mut views = HashMap::new();
        views.insert(newest, view(ctx, newest, &s.msgs[newest].raw.bytes()));
        let serial = self.next_serial(ctx, "open");
        self.opened = Some(Opened {
            conv,
            thread,
            expanded: HashSet::new(),
            views,
            heights: HashMap::new(),
            plain: false,
            load_images: false,
            serial,
        });
        self.counts = self.store.as_ref().unwrap().counts();
    }

    fn expand(&mut self, ctx: &egui::Context, m: usize) {
        let Some(o) = &mut self.opened else { return };
        if !o.expanded.insert(m) {
            o.expanded.remove(&m);
            return;
        }
        if !o.views.contains_key(&m)
            && let Some(s) = &self.store
        {
            o.views.insert(m, view(ctx, m, &s.msgs[m].raw.bytes()));
        }
    }

    fn archive(&mut self, ctx: &egui::Context) {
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
            let serial = self.next_serial(ctx, "row");
            self.anim = Some(RowAnim { at, ghost, serial });
            // The selection moves to the next row, which opens.
            match self.rows.get(at).or(self.rows.last()).map(|r| r.conv) {
                Some(next) => self.open(ctx, next),
                None => {
                    self.selected = None;
                    self.forget(ctx);
                }
            }
        }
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

    fn reply(&mut self, ctx: &egui::Context) {
        let (Some(o), Some(s)) = (&self.opened, &self.store) else { return };
        let m = &s.msgs[o.newest()];
        let text = o.views.get(&o.newest()).map(|v| v.plain.iter().map(|l| quote(l)).collect::<Vec<_>>()).unwrap_or_default();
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
            body,
            in_reply_to: m.mid.clone(),
            references,
        });
        self.preview = None;
        self.comp_serial = self.next_serial(ctx, "composer");
    }

    fn close_composer(&mut self, ctx: &egui::Context) {
        self.composer = None;
        self.comp_serial = self.next_serial(ctx, "composer");
    }

    fn save_draft(&mut self, ctx: &egui::Context) {
        let (Some(c), Some(s)) = (&self.composer, &mut self.store) else { return };
        let draft = mail::Draft {
            to: c.to.clone(),
            cc: c.cc.clone(),
            subject: c.subject.clone(),
            body: c.body.clone(),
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
        let (file, raw) = crate::platform::write_draft(n, &bytes);
        s.add(DRAFTS, file, bytes, raw);
        self.refresh();
        self.close_composer(ctx);
    }
}

/// One line of the original, quoted for the reply.
fn quote(l: &(usize, String, bool)) -> String {
    let (depth, text, _) = l;
    format!("{}{}{}", ">".repeat(depth + 1), if text.is_empty() { "" } else { " " }, text)
}

/// The URI an image's bytes are known by: egui's image loaders pick a decoder by extension.
fn image_uri(prefix: &str, data: &[u8]) -> Option<String> {
    let ext = match image::guess_format(data).ok()? {
        image::ImageFormat::Png => "png",
        image::ImageFormat::Jpeg => "jpg",
        image::ImageFormat::Gif => "gif",
        image::ImageFormat::WebP => "webp",
        _ => return None,
    };
    Some(format!("{prefix}.{ext}"))
}

/// Parses an opened message once: its body, the HTML as styled lines, the plain text as lines,
/// and its inline images and attachments registered with egui's byte loader.
pub fn view(ctx: &egui::Context, msg: usize, bytes: &[u8]) -> View {
    let body = mail::open(bytes);
    let mut uris = Vec::new();
    let mut cid = HashMap::new();
    for (k, (id, data)) in body.cid.iter().enumerate() {
        if let Some(u) = image_uri(&format!("bytes://m{msg}/cid{k}"), data) {
            ctx.include_bytes(u.clone(), egui::load::Bytes::Shared(data.clone()));
            cid.insert(id.clone(), u.clone());
            uris.push(u);
        }
    }
    let att = body
        .attachments
        .iter()
        .enumerate()
        .map(|(k, a)| {
            let u = if a.is_image() { image_uri(&format!("bytes://m{msg}/att{k}"), &a.data()) } else { None };
            match u {
                Some(u) => {
                    ctx.include_bytes(u.clone(), egui::load::Bytes::Shared(a.data()));
                    uris.push(u.clone());
                    u
                }
                None => String::new(),
            }
        })
        .collect();
    let html = body.html.as_deref().map(|h| rich::lines(&mail::sanitize(h))).unwrap_or_default();
    let remote = html
        .iter()
        .filter(|l| matches!(l, rich::Line::Image { src, .. } if src.starts_with("http://") || src.starts_with("https://")))
        .count();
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
    View { body, html, plain, remote, cid, att, uris }
}
