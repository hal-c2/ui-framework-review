//! The window's behaviour: the store behind the list, the open conversation, the composer.
//!
//! Slint owns layout, focus, keys and motion (ui/*.slint); this file answers its callbacks.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use slint::{
    Color, ComponentHandle, Image, Model, ModelNotify, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString,
    StyledText, Timer, VecModel,
};

use crate::html::{self, Kind};
use crate::store::{self, Attachment, INBOX, NOW, Row, Store, strip_prefix};
use crate::{AppWindow, Block as UiBlock, Card, Earlier, Errors, Fmt, Mark, Motion, RowData};

const ME: (&str, &str) = ("Ada Okafor", "ada@example.com");

/// Where the platform keeps things: native writes files, the web keeps drafts in localStorage.
pub struct Platform {
    pub drafts_dir: Option<std::path::PathBuf>,
    pub save: fn(&str, &[u8]),
    pub open: fn(&str, &str, &[u8]),
    pub open_link: fn(&str),
    /// The URL a remote image is fetched from (the web build serves them under `store/`).
    pub remote_url: fn(&str) -> String,
}

struct Open {
    thread: u32,
    shown: usize,
    has_html: bool,
    plain: bool,
    loaded: bool,
    blocks: Vec<html::Block>,
    cid: HashMap<String, Image>,
    remote: HashMap<String, Image>,
    earlier: Vec<usize>,
    attachments: Vec<Attachment>,
}

struct State {
    store: Store,
    folder: u8,
    query: String,
    rows: Vec<Row>,
    q: Vec<String>,
    selected: Option<u32>,
    open: Option<Open>,
    lang: i32,
    reply_to: Option<usize>,
    platform: Platform,
}

/// The list's model: rows are built when the ListView asks for them, so only the rows in
/// view exist as UI and as `RowData`.
struct Rows {
    state: Rc<RefCell<State>>,
    notify: ModelNotify,
}

impl Model for Rows {
    type Data = RowData;
    fn row_count(&self) -> usize {
        self.state.borrow().rows.len()
    }
    fn row_data(&self, row: usize) -> Option<RowData> {
        let s = self.state.borrow();
        s.rows.get(row).map(|r| row_data(&s, r))
    }
    fn model_tracker(&self) -> &dyn slint::ModelTracker {
        &self.notify
    }
}

struct Ctx {
    ui: slint::Weak<AppWindow>,
    state: Rc<RefCell<State>>,
    rows: Rc<Rows>,
}

thread_local! {
    static CTX: RefCell<Option<Rc<Ctx>>> = const { RefCell::new(None) };
}

fn ctx() -> Rc<Ctx> {
    CTX.with(|c| c.borrow().clone().expect("the window is up"))
}

// ---- formatting ------------------------------------------------------------------------

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// The row's date (SPEC §2): the time today, the day this year, the full date before; UTC.
pub fn row_date(t: i64, lang: i32) -> String {
    let (day, now_day) = (t.div_euclid(86_400), NOW.div_euclid(86_400));
    let (y, m, d) = civil_from_days(day);
    let (ny, _, _) = civil_from_days(now_day);
    let secs = t.rem_euclid(86_400);
    if day == now_day {
        format!("{:02}:{:02}", secs / 3600, secs / 60 % 60)
    } else if y == ny {
        if lang == 1 { format!("{m}月{d}日") } else { format!("{} {d}", MONTHS[m as usize - 1]) }
    } else {
        format!("{y}-{m:02}-{d:02}")
    }
}

/// The header's date and time, for the locale.
pub fn long_date(t: i64, lang: i32) -> String {
    let (y, m, d) = civil_from_days(t.div_euclid(86_400));
    let secs = t.rem_euclid(86_400);
    let (hh, mm) = (secs / 3600, secs / 60 % 60);
    if lang == 1 {
        format!("{y}年{m}月{d}日 {hh:02}:{mm:02}")
    } else {
        format!("{} {d}, {y}, {hh:02}:{mm:02}", MONTHS[m as usize - 1])
    }
}

/// Digits grouped in threes: the same in English and Japanese.
pub fn group(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn size_text(n: usize) -> String {
    let n = n as f64;
    if n < 1024.0 {
        format!("{n} B")
    } else if n < 1024.0 * 1024.0 {
        format!("{:.1} KB", n / 1024.0)
    } else {
        format!("{:.1} MB", n / 1024.0 / 1024.0)
    }
}

pub fn initials(name: &str, addr: &str) -> String {
    let words = store::words(if name.trim().is_empty() { addr } else { name });
    words.iter().take(2).filter_map(|w| w.chars().next()).flat_map(char::to_uppercase).collect()
}

/// `hsl(crc32(lowercased address) mod 360, 45 %, 42 %)` (SPEC §2).
pub fn avatar(addr: &str) -> Color {
    let h = (crc32fast::hash(addr.to_lowercase().as_bytes()) % 360) as f32;
    let (s, l) = (0.45f32, 0.42f32);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match h as u32 / 60 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let to = |v: f32| ((v + m) * 255.0).round() as u8;
    Color::from_rgb_u8(to(r), to(g), to(b))
}

/// The matched ranges (char offsets) of `text` as the text before each and the run itself: the
/// row draws each on the highlight colour under the plain, elided text (ui/parts.slint, MarkBox).
fn marks(text: &str, q: &[String]) -> ModelRc<Mark> {
    let chars: Vec<char> = text.chars().collect();
    let part = |a: usize, b: usize| chars[a..b].iter().collect::<String>().into();
    let v: Vec<Mark> = store::marks(text, q).into_iter().map(|(a, b)| Mark { pre: part(0, a), hit: part(a, b) }).collect();
    ModelRc::new(VecModel::from(v))
}

fn row_data(s: &State, r: &Row) -> RowData {
    let m = &s.store.msgs[r.newest];
    let subject = strip_prefix(&m.subject);
    let sender = m.sender();
    let searching = !s.q.is_empty();
    RowData {
        sender: sender.into(),
        subject: subject.into(),
        snippet: m.snippet.as_str().into(),
        date: row_date(m.date, s.lang).into(),
        count: r.count as i32,
        unread: r.unread,
        starred: r.starred,
        attachment: r.attachment,
        initials: initials(&m.from_name, &m.from_addr).into(),
        avatar: avatar(&m.from_addr),
        sender_marks: if searching { marks(sender, &s.q) } else { ModelRc::default() },
        subject_marks: if searching { marks(subject, &s.q) } else { ModelRc::default() },
        subject_rtl: html::is_rtl(subject),
        snippet_rtl: html::is_rtl(&m.snippet),
    }
}

// ---- the composer's rules (SPEC §5) ----------------------------------------------------

/// Comma-separated entries, commas inside quotes kept.
fn entries(list: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in list.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                cur.push(c);
            }
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter().map(|e| e.trim().to_string()).filter(|e| !e.is_empty()).collect()
}

fn is_addr(a: &str) -> bool {
    let Some((local, domain)) = a.split_once('@') else { return false };
    let ok = |s: &str| !s.is_empty() && !s.chars().any(|c| c.is_whitespace() || "<>@,;\"".contains(c));
    ok(local) && ok(domain) && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

/// `name <local@domain>` or `local@domain`: the name and the address.
fn parse_entry(e: &str) -> Option<(String, String)> {
    if let Some(open) = e.rfind('<') {
        let addr = e[open + 1..].strip_suffix('>')?;
        let name = e[..open].trim().trim_matches('"').trim();
        is_addr(addr).then(|| (name.to_string(), addr.to_string()))
    } else {
        is_addr(e).then(|| (String::new(), e.to_string()))
    }
}

pub fn validate(to: &str, cc: &str, subject: &str, body: &str) -> Errors {
    let mut e = Errors::default();
    let to_list = entries(to);
    if to_list.is_empty() {
        e.to = 1;
    } else if let Some(bad) = to_list.iter().find(|x| parse_entry(x).is_none()) {
        e.to = 2;
        e.to_entry = bad.as_str().into();
    }
    if let Some(bad) = entries(cc).iter().find(|x| parse_entry(x).is_none()) {
        e.cc = 2;
        e.cc_entry = bad.as_str().into();
    }
    e.subject = subject.chars().count() > 200;
    e.body = body.chars().count() > 100_000;
    e
}

fn quote_name(name: &str) -> String {
    if name.chars().any(|c| ",;<>\"@".contains(c)) { format!("\"{}\"", name.replace('"', "")) } else { name.to_string() }
}

/// The number the next draft's file takes: one past the highest `Drafts/NNNNN.eml`.
pub fn next_draft_number(store: &Store) -> usize {
    store.msgs.iter().filter(|m| m.folder == store::DRAFTS).filter_map(|m| m.file.trim_start_matches("Drafts/").trim_end_matches(".eml").parse::<usize>().ok()).max().unwrap_or(0) + 1
}

/// The draft as RFC 5322 (mail-builder picks quoted-printable where the text needs it). `id` makes
/// its Message-ID unique: the file number natively, a random one on the web (`web::draft_id`).
pub fn draft(to: &str, cc: &str, subject: &str, body: &str, reply_mid: Option<&str>, refs: &[String], id: &str) -> Vec<u8> {
    let addrs = |list: &str| -> Vec<(String, String)> { entries(list).iter().filter_map(|e| parse_entry(e)).collect() };
    let unbracket = |s: &str| s.trim_start_matches('<').trim_end_matches('>').to_string();
    let mut b = mail_builder::MessageBuilder::new()
        .message_id(format!("draft-{NOW}-{id}@example.com"))
        .from(ME)
        .to(addrs(to))
        .subject(subject.to_string())
        .date(NOW)
        .text_body(body.replace("\r\n", "\n").replace('\n', "\r\n"));
    let cc = addrs(cc);
    if !cc.is_empty() {
        b = b.cc(cc);
    }
    if let Some(mid) = reply_mid {
        b = b.in_reply_to(unbracket(mid)).references(refs.iter().map(|r| unbracket(r)).collect::<Vec<_>>());
    }
    b.write_to_vec().unwrap_or_default()
}

// ---- images ----------------------------------------------------------------------------

/// Decodes PNG, JPEG or GIF, scaled down to fit `max` px (Slint has no public decoder for
/// bytes, so the image crate does it).
pub fn decode(bytes: &[u8], max: u32) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
    let img = image::load_from_memory(bytes).ok()?;
    let img = if img.width() > max || img.height() > max { img.thumbnail(max, max) } else { img };
    let rgba = img.into_rgba8();
    Some(SharedPixelBuffer::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height()))
}

fn file_icon(mime: &str, name: &str) -> Image {
    let lower = name.to_lowercase();
    let pick = |p: &str| Image::load_from_svg_data(p.as_bytes()).unwrap_or_default();
    if mime.starts_with("image/") {
        pick(include_str!("../../corpus/icons/file-image.svg"))
    } else if mime == "application/pdf" {
        pick(include_str!("../../corpus/icons/file-pdf.svg"))
    } else if mime.contains("zip") || lower.ends_with(".zip") {
        pick(include_str!("../../corpus/icons/file-zip.svg"))
    } else if mime == "text/calendar" || lower.ends_with(".ics") {
        pick(include_str!("../../corpus/icons/file-calendar.svg"))
    } else if mime.contains("spreadsheet") || mime == "text/csv" || lower.ends_with(".csv") || lower.ends_with(".xlsx") {
        pick(include_str!("../../corpus/icons/file-table.svg"))
    } else if mime.starts_with("text/") {
        pick(include_str!("../../corpus/icons/file-text.svg"))
    } else {
        pick(include_str!("../../corpus/icons/file.svg"))
    }
}

fn kind_text(mime: &str, name: &str) -> String {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_uppercase()).unwrap_or_default();
    match mime {
        "image/jpeg" => "JPEG".into(),
        "image/png" => "PNG".into(),
        "image/gif" => "GIF".into(),
        "application/pdf" => "PDF".into(),
        _ if !ext.is_empty() => ext,
        _ => mime.into(),
    }
}

// ---- the controller --------------------------------------------------------------------

impl Ctx {
    fn ui(&self) -> AppWindow {
        self.ui.upgrade().expect("the window is up")
    }

    fn push_counts(&self) {
        let s = self.state.borrow();
        let counts: Vec<SharedString> = (0..4u8)
            .map(|f| {
                let n = if f == store::DRAFTS { s.store.total(f) } else { s.store.unread(f) };
                if n == 0 { SharedString::new() } else { group(n).into() }
            })
            .collect();
        drop(s);
        self.ui().set_folder_counts(ModelRc::new(VecModel::from(counts)));
    }

    fn selected_index(&self) -> i32 {
        let s = self.state.borrow();
        s.selected.and_then(|t| s.rows.iter().position(|r| r.thread == t)).map_or(-1, |i| i as i32)
    }

    /// Re-runs the folder's query; the selection follows its conversation.
    fn refresh(&self, to_top: bool) {
        {
            let mut s = self.state.borrow_mut();
            let (rows, q) = s.store.search(s.folder, &s.query.clone());
            s.rows = rows;
            s.q = q;
        }
        self.rows.notify.reset();
        let ui = self.ui();
        let s = self.state.borrow();
        ui.set_row_count(s.rows.len() as i32);
        ui.set_row_count_text(group(s.rows.len()).into());
        ui.set_searching(!s.q.is_empty());
        drop(s);
        ui.set_selected_index(self.selected_index());
        if to_top {
            ui.set_top_tick(ui.get_top_tick() + 1);
        } else {
            ui.set_ensure_tick(ui.get_ensure_tick() + 1);
        }
    }

    fn select(&self, i: i32) {
        let n = self.state.borrow().rows.len() as i32;
        if n == 0 {
            return;
        }
        let i = i.clamp(0, n - 1);
        let t = self.state.borrow().rows[i as usize].thread;
        self.state.borrow_mut().selected = Some(t);
        let ui = self.ui();
        ui.set_selected_index(i);
        ui.set_ensure_tick(ui.get_ensure_tick() + 1);
    }

    fn update_row_of(&self, thread: u32) {
        let mut s = self.state.borrow_mut();
        let folder = s.folder;
        let fresh = s.store.conversations(folder);
        if let Some(i) = s.rows.iter().position(|r| r.thread == thread) {
            if let Some(f) = fresh.iter().find(|r| r.thread == thread) {
                let score = s.rows[i].score;
                s.rows[i] = Row { score, ..f.clone() };
            }
            drop(s);
            self.rows.notify.row_changed(i);
        }
    }

    /// Opens the selected conversation: marks it read, shows its newest message (SPEC §4).
    fn open_selected(&self) {
        let Some(t) = self.state.borrow().selected else { return };
        let row = self.state.borrow().rows.iter().find(|r| r.thread == t).cloned();
        let Some(row) = row else { return };
        {
            let mut s = self.state.borrow_mut();
            let msgs = s.store.threads[t as usize].msgs.clone();
            for &i in &msgs {
                s.store.msgs[i].seen = true;
            }
            let shown = row.newest;
            let raw = std::sync::Arc::new(s.store.msgs[shown].source.bytes());
            let parsed = store::parse(&raw);
            let (has_html, cid, attachments) = match &parsed {
                Some(m) => {
                    let cid = store::inline_parts(m)
                        .into_iter()
                        .filter_map(|(k, v)| decode(&v, 1600).map(|b| (k, Image::from_rgba8(b))))
                        .collect();
                    (store::html_part(m).is_some(), cid, store::attachments(m, &raw))
                }
                None => (false, HashMap::new(), Vec::new()),
            };
            let earlier = msgs.iter().copied().filter(|&i| i != shown).collect();
            s.open = Some(Open {
                thread: t,
                shown,
                has_html,
                plain: false,
                loaded: false,
                blocks: Vec::new(),
                cid,
                remote: HashMap::new(),
                earlier,
                attachments,
            });
        }
        self.update_row_of(t);
        self.push_counts();
        self.build_blocks();
        self.push_open();
        let ui = self.ui();
        ui.set_pane_pre(true);
        ui.set_body_tick(ui.get_body_tick() + 1);
        let weak = self.ui.clone();
        Timer::single_shot(Duration::from_millis(16), move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_pane_pre(false);
            }
        });
    }

    fn build_blocks(&self) {
        let mut s = self.state.borrow_mut();
        let Some(o) = s.open.as_ref() else { return };
        let (shown, plain, has_html) = (o.shown, o.plain, o.has_html);
        let raw = s.store.msgs[shown].source.bytes();
        let blocks = match store::parse(&raw) {
            Some(m) if has_html && !plain => html::to_blocks(&store::html_part(&m).unwrap_or_default()),
            Some(m) => html::plain_blocks(&store::body_text(&m)),
            None => Vec::new(),
        };
        s.open.as_mut().unwrap().blocks = blocks;
    }

    fn ui_blocks(blocks: &[html::Block], cid: &HashMap<String, Image>, remote: Option<&HashMap<String, Image>>) -> Vec<UiBlock> {
        let rgb = |c: Option<[u8; 3]>| c.map(|[r, g, b]| Color::from_rgb_u8(r, g, b));
        blocks
            .iter()
            .map(|b| {
                let (img, blocked) = if b.kind == Kind::Image {
                    if let Some(id) = b.src.strip_prefix("cid:") {
                        (cid.get(id).cloned(), false)
                    } else if b.src.starts_with("http") {
                        match remote.and_then(|r| r.get(&b.src)) {
                            Some(i) => (Some(i.clone()), false),
                            None => (None, true),
                        }
                    } else {
                        (None, true)
                    }
                } else {
                    (None, false)
                };
                let size = img.as_ref().map(|i| i.size());
                let w = if b.width > 0.0 { b.width } else { size.map_or(0.0, |s| s.width as f32) };
                let h = if b.height > 0.0 {
                    b.height
                } else {
                    size.map_or(0.0, |s| if b.width > 0.0 && s.width > 0 { s.height as f32 * b.width / s.width as f32 } else { s.height as f32 })
                };
                UiBlock {
                    kind: match b.kind {
                        Kind::Text => 0,
                        Kind::Image => 1,
                        Kind::Rule => 2,
                    },
                    text: if b.kind == Kind::Text {
                        StyledText::from_markdown(&b.markdown).unwrap_or_else(|_| StyledText::from_plain_text(&b.markdown))
                    } else {
                        StyledText::default()
                    },
                    size: b.size,
                    color: rgb(b.color).unwrap_or_default(),
                    has_color: b.color.is_some(),
                    bg: rgb(b.bg).unwrap_or_default(),
                    has_bg: b.bg.is_some(),
                    align: b.align,
                    rtl: b.rtl,
                    quote: b.quote,
                    gap: b.gap,
                    img: img.unwrap_or_default(),
                    img_w: w,
                    img_h: h,
                    blocked,
                    alt: b.markdown.as_str().into(),
                }
            })
            .collect()
    }

    fn push_blocks(&self) {
        let s = self.state.borrow();
        let Some(o) = s.open.as_ref() else { return };
        let remote = o.loaded.then_some(&o.remote);
        let blocks = Self::ui_blocks(&o.blocks, &o.cid, remote);
        let has_remote = !html::remote_urls(&o.blocks).is_empty();
        let ui = self.ui();
        ui.set_blocks(ModelRc::new(VecModel::from(blocks)));
        ui.set_html_shown(o.has_html && !o.plain);
        ui.set_blocked(o.has_html && !o.plain && has_remote && !o.loaded);
    }

    fn people_options(&self, list: &[(String, String)]) -> Vec<SharedString> {
        let names: Vec<String> =
            list.iter().map(|(n, a)| if n.is_empty() { a.clone() } else { n.clone() }).collect();
        if names.is_empty() {
            return Vec::new();
        }
        let ui = self.ui();
        let mut out: Vec<SharedString> = vec![names.join(", ").into()];
        for k in (1..names.len()).rev().take(5).collect::<Vec<_>>().into_iter().rev().rev() {
            let more = ui.global::<Fmt>().invoke_more((names.len() - k) as i32);
            out.push(format!("{} {more}", names[..k].join(", ")).into());
        }
        out
    }

    fn push_open(&self) {
        let ui = self.ui();
        let s = self.state.borrow();
        let Some(o) = s.open.as_ref() else {
            ui.set_has_open(false);
            return;
        };
        let m = &s.store.msgs[o.shown];
        ui.set_subject(m.subject.as_str().into());
        ui.set_from_line(
            if m.from_name.is_empty() { m.from_addr.clone() } else { format!("{} <{}>", m.from_name, m.from_addr) }.into(),
        );
        ui.set_date_line(long_date(m.date, s.lang).into());
        let (to, cc) = (m.to.clone(), m.cc.clone());
        let starred = s.store.threads[o.thread as usize].msgs.iter().any(|&i| s.store.msgs[i].flagged);
        let earlier: Vec<Earlier> = o
            .earlier
            .iter()
            .map(|&i| {
                let e = &s.store.msgs[i];
                Earlier {
                    sender: e.sender().into(),
                    date: long_date(e.date, s.lang).into(),
                    snippet: e.snippet.as_str().into(),
                    expanded: false,
                    html: false,
                    blocks: ModelRc::default(),
                }
            })
            .collect();
        let cards: Vec<Card> = o
            .attachments
            .iter()
            .map(|a| Card {
                name: a.name.as_str().into(),
                kind: kind_text(&a.mime, &a.name).into(),
                size: size_text(a.size).into(),
                icon: file_icon(&a.mime, &a.name),
                preview: Image::default(),
                has_preview: false,
                is_image: a.mime.starts_with("image/"),
            })
            .collect();
        let thumbs: Vec<(usize, std::sync::Arc<Vec<u8>>)> =
            o.attachments.iter().enumerate().filter(|(_, a)| a.mime.starts_with("image/")).map(|(k, a)| (k, a.data())).collect();
        let (shown, has_html) = (o.shown, o.has_html);
        drop(s);
        ui.set_to_options(ModelRc::new(VecModel::from(self.people_options(&to))));
        ui.set_cc_options(ModelRc::new(VecModel::from(self.people_options(&cc))));
        ui.set_starred(starred);
        ui.set_has_html(has_html);
        ui.set_earlier(ModelRc::new(VecModel::from(earlier)));
        ui.set_cards(ModelRc::new(VecModel::from(cards)));
        ui.set_has_open(true);
        self.push_blocks();
        thumbnails(shown, thumbs);
    }

    fn toggle_earlier(&self, k: usize) {
        let ui = self.ui();
        let model = ui.get_earlier();
        let Some(mut e) = model.row_data(k) else { return };
        e.expanded = !e.expanded;
        if e.expanded && e.blocks.row_count() == 0 {
            let s = self.state.borrow();
            let Some(o) = s.open.as_ref() else { return };
            let raw = s.store.msgs[o.earlier[k]].source.bytes();
            if let Some(m) = store::parse(&raw) {
                let html_body = store::html_part(&m);
                let cid: HashMap<String, Image> = store::inline_parts(&m)
                    .into_iter()
                    .filter_map(|(id, v)| decode(&v, 1600).map(|b| (id, Image::from_rgba8(b))))
                    .collect();
                let blocks = match &html_body {
                    Some(h) => html::to_blocks(h),
                    None => html::plain_blocks(&store::body_text(&m)),
                };
                e.html = html_body.is_some();
                e.blocks = ModelRc::new(VecModel::from(Self::ui_blocks(&blocks, &cid, None)));
            }
        }
        model.set_row_data(k, e);
    }

    fn load_images(&self) {
        let (urls, shown) = {
            let mut s = self.state.borrow_mut();
            let Some(o) = s.open.as_mut() else { return };
            o.loaded = true;
            (html::remote_urls(&o.blocks), o.shown)
        };
        self.push_blocks();
        let to_url = self.state.borrow().platform.remote_url;
        for url in urls {
            let fetch_from = to_url(&url);
            ehttp::fetch(ehttp::Request::get(fetch_from), move |res| {
                let Ok(res) = res else { return };
                if !res.ok {
                    return;
                }
                let Some(buf) = decode(&res.bytes, 2048) else { return };
                let _ = slint::invoke_from_event_loop(move || {
                    let c = ctx();
                    {
                        let mut s = c.state.borrow_mut();
                        let Some(o) = s.open.as_mut() else { return };
                        if o.shown != shown {
                            return;
                        }
                        o.remote.insert(url, Image::from_rgba8(buf));
                    }
                    c.push_blocks();
                });
            });
        }
    }

    fn toggle_star(&self) {
        let Some(t) = self.state.borrow().selected else { return };
        {
            let mut s = self.state.borrow_mut();
            let folder = s.folder;
            let Some(row) = s.rows.iter().find(|r| r.thread == t).cloned() else { return };
            if row.starred {
                for i in s.store.threads[t as usize].msgs.clone() {
                    if s.store.msgs[i].folder == folder {
                        s.store.msgs[i].flagged = false;
                    }
                }
            } else {
                s.store.msgs[row.newest].flagged = true;
            }
        }
        self.update_row_of(t);
        if self.state.borrow().open.as_ref().is_some_and(|o| o.thread == t) {
            let s = self.state.borrow();
            let starred = s.store.threads[t as usize].msgs.iter().any(|&i| s.store.msgs[i].flagged);
            drop(s);
            self.ui().set_starred(starred);
        }
    }

    fn toggle_read(&self) {
        let Some(t) = self.state.borrow().selected else { return };
        {
            let mut s = self.state.borrow_mut();
            let folder = s.folder;
            let Some(row) = s.rows.iter().find(|r| r.thread == t).cloned() else { return };
            if row.unread {
                for i in s.store.threads[t as usize].msgs.clone() {
                    if s.store.msgs[i].folder == folder {
                        s.store.msgs[i].seen = true;
                    }
                }
            } else {
                s.store.msgs[row.newest].seen = false;
            }
        }
        self.update_row_of(t);
        self.push_counts();
    }

    /// Archive (SPEC §4, §7): the Inbox messages move; the row fades and shrinks over the
    /// list while the rows below slide up into its place; the next row opens.
    fn archive(&self) {
        let Some(t) = self.state.borrow().selected else { return };
        if self.state.borrow().folder != INBOX {
            return;
        }
        let Some(idx) = self.state.borrow().rows.iter().position(|r| r.thread == t) else { return };
        let ghost = {
            let s = self.state.borrow();
            row_data(&s, &s.rows[idx])
        };
        {
            let mut s = self.state.borrow_mut();
            s.store.archive(t);
            s.rows.remove(idx);
            s.selected = s.rows.get(idx).or(s.rows.last()).map(|r| r.thread);
        }
        let ui = self.ui();
        let motion = ui.global::<Motion>();
        motion.set_slide_from(idx as i32);
        motion.set_slide_pre(true);
        ui.set_ghost(ghost);
        ui.set_ghost_index(idx as i32);
        ui.set_ghost_going(false);
        ui.set_ghost_on(true);
        self.rows.notify.row_removed(idx, 1);
        let n = self.state.borrow().rows.len();
        ui.set_row_count(n as i32);
        ui.set_row_count_text(group(n).into());
        ui.set_selected_index(self.selected_index());
        self.push_counts();
        if self.state.borrow().selected.is_some() {
            self.open_selected();
        } else {
            self.state.borrow_mut().open = None;
            ui.set_has_open(false);
        }
        let weak = self.ui.clone();
        Timer::single_shot(Duration::from_millis(16), move || {
            let Some(ui) = weak.upgrade() else { return };
            ui.set_ghost_going(true);
            let motion = ui.global::<Motion>();
            if !motion.get_reduced() {
                motion.set_slide_pre(false);
            }
            let weak = ui.as_weak();
            Timer::single_shot(Duration::from_millis(200), move || {
                let Some(ui) = weak.upgrade() else { return };
                ui.global::<Motion>().set_slide_pre(false);
                ui.set_ghost_on(false);
            });
        });
    }

    fn reply(&self) {
        let s = self.state.borrow();
        let Some(o) = s.open.as_ref() else { return };
        let m = &s.store.msgs[o.shown];
        let to = if m.from_name.is_empty() {
            m.from_addr.clone()
        } else {
            format!("{} <{}>", quote_name(&m.from_name), m.from_addr)
        };
        let subject = format!("Re: {}", strip_prefix(&m.subject));
        let raw = m.source.bytes();
        let text = store::parse(&raw).map(|p| store::body_text(&p)).unwrap_or_default();
        let (date, name, shown) = (long_date(m.date, s.lang), m.sender().to_string(), o.shown);
        drop(s);
        let ui = self.ui();
        ui.set_reply_date(date.into());
        ui.set_reply_name(name.into());
        let quoted: Vec<String> = text.lines().map(|l| format!("> {l}").trim_end().to_string()).collect();
        let body = format!("\n{}\n{}", ui.get_wrote_line(), quoted.join("\n"));
        self.state.borrow_mut().reply_to = Some(shown);
        ui.set_c_to(to.into());
        ui.set_c_cc(SharedString::new());
        ui.set_c_subject(subject.into());
        ui.set_c_body(body.into());
        ui.set_composing(true);
    }

    /// True once the draft is kept; false leaves the composer open (the web's storage refused it).
    fn save_draft(&self, to: &str, cc: &str, subject: &str, body: &str) -> bool {
        if validate(to, cc, subject, body) != Errors::default() {
            return false;
        }
        let mut s = self.state.borrow_mut();
        // Adding a message renumbers the threads: keep a message of the selected one.
        let selected_msg = s.selected.map(|t| s.store.threads[t as usize].msgs[0]);
        let reply = s.reply_to;
        let (mid, refs) = match reply {
            Some(i) => (Some(s.store.msgs[i].mid.clone()), s.store.references_for_reply(i)),
            None => (None, Vec::new()),
        };
        let n = next_draft_number(&s.store);
        // Two tabs of the web build can both count to the same n, so there a draft is known by a
        // random id (its storage key and Message-ID); natively the file number is unique.
        #[cfg(target_arch = "wasm32")]
        let id = crate::web::draft_id();
        #[cfg(not(target_arch = "wasm32"))]
        let id = n.to_string();
        let raw = draft(to, cc, subject, body, mid.as_deref(), &refs, &id);
        let file = format!("Drafts/{n:05}.eml");
        if let Some(dir) = &s.platform.drafts_dir {
            let _ = std::fs::create_dir_all(dir);
            if let Err(e) = std::fs::write(dir.join(format!("{n:05}.eml")), &raw) {
                eprintln!("mail: could not write the draft: {e}");
            }
        }
        #[cfg(target_arch = "wasm32")]
        if let Err(e) = crate::web::keep_draft(&id, &raw) {
            web_sys::console::error_2(&"mail: could not keep the draft".into(), &e);
            return false;
        }
        s.reply_to = None;
        s.store.add(store::DRAFTS, file, raw);
        drop(s);
        self.push_counts();
        let mut s = self.state.borrow_mut();
        s.selected = selected_msg.map(|i| s.store.msgs[i].thread);
        if let Some(shown) = s.open.as_ref().map(|o| o.shown) {
            let t = s.store.msgs[shown].thread;
            let earlier = s.store.threads[t as usize].msgs.iter().copied().filter(|&i| i != shown).collect();
            let o = s.open.as_mut().unwrap();
            o.thread = t;
            o.earlier = earlier;
        }
        drop(s);
        self.refresh(false);
        self.push_open();
        true
    }

    fn relabel(&self) {
        self.rows.notify.reset();
        self.push_open();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn thumbnails(shown: usize, items: Vec<(usize, std::sync::Arc<Vec<u8>>)>) {
    if items.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        for (k, data) in items {
            let Some(buf) = decode(&data, 96) else { continue };
            let _ = slint::invoke_from_event_loop(move || set_thumb(shown, k, buf));
        }
    });
}

#[cfg(target_arch = "wasm32")]
fn thumbnails(shown: usize, items: Vec<(usize, std::sync::Arc<Vec<u8>>)>) {
    // One thread in the browser: each decode waits for the next turn of the event loop.
    for (k, data) in items {
        Timer::single_shot(Duration::from_millis(1), move || {
            if let Some(buf) = decode(&data, 96) {
                set_thumb(shown, k, buf);
            }
        });
    }
}

fn set_thumb(shown: usize, k: usize, buf: SharedPixelBuffer<Rgba8Pixel>) {
    let c = ctx();
    if c.state.borrow().open.as_ref().map(|o| o.shown) != Some(shown) {
        return;
    }
    let cards = c.ui().get_cards();
    if let Some(mut card) = cards.row_data(k) {
        card.preview = Image::from_rgba8(buf);
        card.has_preview = true;
        cards.set_row_data(k, card);
    }
}

/// Puts the worker's store in place of the empty one the window started on. A draft saved
/// before the worker answered is in both (localStorage keeps it), at another index: what was
/// selected, open or being answered is found again by its Message-ID, and let go if it is gone.
pub fn set_store(store: Store) {
    let c = ctx();
    swap_store(&mut c.state.borrow_mut(), store);
    c.refresh(true);
    c.push_counts();
    c.push_open();
}

/// `set_store`'s change to the state, apart from the window it then redraws, so that it can be
/// tested without one (tests/unit/swap_store.rs).
fn swap_store(s: &mut State, store: Store) {
    let old = std::mem::replace(&mut s.store, store);
    let selected = s.selected.and_then(|t| old.threads.get(t as usize)?.msgs.first().copied());
    s.selected = selected.and_then(|i| s.store.same_message(&old, i)).map(|i| s.store.msgs[i].thread);
    s.reply_to = s.reply_to.and_then(|i| s.store.same_message(&old, i));
    let shown = s.open.as_ref().and_then(|o| s.store.same_message(&old, o.shown));
    match shown {
        Some(shown) => {
            let t = s.store.msgs[shown].thread;
            let earlier = s.store.threads[t as usize].msgs.iter().copied().filter(|&i| i != shown).collect();
            let o = s.open.as_mut().expect("an open message");
            (o.shown, o.thread, o.earlier) = (shown, t, earlier);
        }
        None => s.open = None,
    }
}

#[cfg(test)]
#[path = "../tests/unit/swap_store.rs"]
mod swap_store_tests;

/// Builds the window over `store` and wires its callbacks; the caller runs it.
pub fn start(store: Store, platform: Platform) -> AppWindow {
    let ui = AppWindow::new().expect("the window opens");
    let state = Rc::new(RefCell::new(State {
        store,
        folder: INBOX,
        query: String::new(),
        rows: Vec::new(),
        q: Vec::new(),
        selected: None,
        open: None,
        lang: 0,
        reply_to: None,
        platform,
    }));
    let rows = Rc::new(Rows { state: state.clone(), notify: ModelNotify::default() });
    ui.set_rows(ModelRc::from(rows.clone()));
    let c = Rc::new(Ctx { ui: ui.as_weak(), state, rows });
    CTX.with(|x| *x.borrow_mut() = Some(c.clone()));
    let _ = slint::select_bundled_translation("en");
    c.refresh(true);
    c.push_counts();

    ui.on_select_folder(|f| {
        let c = ctx();
        c.state.borrow_mut().folder = f as u8;
        c.ui().set_folder(f);
        c.refresh(true);
    });
    ui.on_search(|text| {
        let c = ctx();
        c.state.borrow_mut().query = text.to_string();
        c.refresh(true);
    });
    ui.on_clear_search(|| {
        let c = ctx();
        c.state.borrow_mut().query.clear();
        c.refresh(false);
    });
    ui.on_move_selection(|d| {
        let c = ctx();
        let cur = c.selected_index();
        c.select(if cur < 0 { 0 } else { cur + d });
    });
    ui.on_select_index(|i| ctx().select(i));
    ui.on_open_selected(|| ctx().open_selected());
    ui.on_toggle_read(|| ctx().toggle_read());
    ui.on_toggle_star(|| ctx().toggle_star());
    ui.on_archive(|| ctx().archive());
    ui.on_reply(|| ctx().reply());
    ui.on_load_images(|| ctx().load_images());
    ui.on_set_plain(|plain| {
        let c = ctx();
        if let Some(o) = c.state.borrow_mut().open.as_mut() {
            o.plain = plain;
        }
        c.build_blocks();
        c.push_blocks();
        let ui = c.ui();
        ui.set_body_tick(ui.get_body_tick() + 1);
    });
    ui.on_toggle_earlier(|k| ctx().toggle_earlier(k as usize));
    ui.on_show_preview(|k| {
        let c = ctx();
        let data = c.state.borrow().open.as_ref().and_then(|o| o.attachments.get(k as usize).map(|a| a.data()));
        if let Some(buf) = data.and_then(|d| decode(&d, 2048)) {
            let ui = c.ui();
            ui.set_preview_img(Image::from_rgba8(buf));
            ui.set_preview_open(true);
        }
    });
    ui.on_open_card(|k| {
        let c = ctx();
        let s = c.state.borrow();
        if let Some(a) = s.open.as_ref().and_then(|o| o.attachments.get(k as usize)) {
            (s.platform.open)(&a.name, &a.mime, &a.data());
        }
    });
    ui.on_save_card(|k| {
        let c = ctx();
        let s = c.state.borrow();
        if let Some(a) = s.open.as_ref().and_then(|o| o.attachments.get(k as usize)) {
            (s.platform.save)(&a.name, &a.data());
        }
    });
    ui.on_open_link(|url| {
        let lower = url.to_lowercase();
        if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:") {
            (ctx().state.borrow().platform.open_link)(&url);
        }
    });
    ui.on_validate(|to, cc, subject, body| validate(to.as_str(), cc.as_str(), subject.as_str(), body.as_str()));
    ui.on_save_draft(|to, cc, subject, body| ctx().save_draft(to.as_str(), cc.as_str(), subject.as_str(), body.as_str()));
    ui.on_set_language(|l| {
        let c = ctx();
        let _ = slint::select_bundled_translation(if l == 1 { "ja" } else { "en" });
        c.state.borrow_mut().lang = l;
        c.ui().set_lang(l);
        c.relabel();
    });
    ui
}
