//! The mail store as SPEC §1, §3, §4 and §5 define it, with no UI framework
//! in it. The Rust entries (Dioxus web, desktop and native, Leptos, Yew,
//! Sycamore) share this file, so their search, threading and sanitising
//! agree by construction and only the UI differs.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use html5ever::tendril::StrTendril;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{
    BufferQueue, CharacterTokens, EndTag, StartTag, TagToken, Token, TokenSink, TokenSinkResult,
    Tokenizer, TokenizerOpts,
};
use mail_parser::{MessageParser, MessagePart, PartKind};

pub const FOLDERS: [&str; 4] = ["Inbox", "Sent", "Archive", "Drafts"];
pub const INBOX: u8 = 0;
pub const ARCHIVE: u8 = 2;
pub const DRAFTS: u8 = 3;
pub const ME_NAME: &str = "Ada Okafor";
pub const ME_ADDR: &str = "ada@example.com";
/// The corpus's NOW, 2026-11-27T12:00:00Z; never the clock.
pub const NOW: i64 = days_from_civil(2026, 11, 27) * 86_400 + 12 * 3_600;
pub const REMOTE_PREFIX: &str = "http://localhost:8737/remote/";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    En,
    Ja,
}

// ---------------------------------------------------------------- words

/// Maximal runs of Unicode letters and digits, with their char offsets.
pub fn spans(text: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let mut start = None;
    let mut word = String::new();
    let mut i = 0;
    for c in text.chars() {
        if c.is_alphanumeric() {
            start.get_or_insert(i);
            word.push(c);
        } else if let Some(s) = start.take() {
            out.push((s, i, std::mem::take(&mut word).to_lowercase()));
        }
        i += 1;
    }
    if let Some(s) = start {
        out.push((s, i, word.to_lowercase()));
    }
    out
}

pub fn words(text: &str) -> Vec<String> {
    spans(text).into_iter().map(|s| s.2).collect()
}

fn is_cjk(q: &str) -> bool {
    !q.is_empty()
        && q.chars().all(|c| {
            matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF66..=0xFF9F)
        })
}

fn matches(q: &str, w: &str, last: bool) -> bool {
    if is_cjk(q) {
        w.contains(q)
    } else if last {
        w.starts_with(q)
    } else {
        w == q
    }
}

/// `[start, end)` char ranges of `text` to highlight: the whole word, or the
/// typed prefix of the last query word (corpus/search.py `marks`).
pub fn marks(text: &str, q: &[String]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (start, end, w) in spans(text) {
        for (i, qw) in q.iter().enumerate() {
            let last = i + 1 == q.len();
            if matches(qw, &w, last) {
                if is_cjk(qw) {
                    let k = w[..w.find(qw.as_str()).unwrap_or(0)].chars().count();
                    out.push((start + k, start + k + qw.chars().count()));
                } else if last {
                    out.push((start, start + qw.chars().count()));
                } else {
                    out.push((start, end));
                }
                break;
            }
        }
    }
    out
}

/// Splits `text` into (piece, highlighted) runs by char ranges.
pub fn runs(text: &str, marks: &[(usize, usize)]) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    for (i, c) in text.chars().enumerate() {
        let hit = marks.iter().any(|&(s, e)| i >= s && i < e);
        match out.last_mut() {
            Some((s, h)) if *h == hit => s.push(c),
            _ => out.push((c.to_string(), hit)),
        }
    }
    out
}

/// Strips `Re:` / `Fwd:` / `AW:` / `SV:` / `VS:` prefixes, repeated
/// (corpus/search.py `PREFIX`).
pub fn clean_subject(s: &str) -> &str {
    let mut rest = s;
    let mut matched = false;
    loop {
        let t = rest.trim_start();
        let next = ["fwd", "re", "fw", "aw", "sv", "vs"].iter().find_map(|p| {
            let head = t.get(..p.len())?;
            if !head.eq_ignore_ascii_case(p) {
                return None;
            }
            t[p.len()..].trim_start().strip_prefix(':').map(str::trim_start)
        });
        match next {
            Some(r) => {
                rest = r;
                matched = true;
            }
            None => return if matched { rest } else { s },
        }
    }
}

// ---------------------------------------------------------------- MIME

fn ctype(p: &MessagePart) -> (String, String) {
    match p.content_type() {
        Some(ct) => (
            ct.ctype().to_ascii_lowercase(),
            ct.subtype().unwrap_or("").to_ascii_lowercase(),
        ),
        None => ("text".into(), "plain".into()),
    }
}

fn is_attachment(p: &MessagePart) -> bool {
    p.content_disposition()
        .is_some_and(|d| d.ctype().eq_ignore_ascii_case("attachment"))
}

fn is_container(p: &MessagePart) -> bool {
    matches!(p.kind(), PartKind::Multipart | PartKind::Message(_))
}

/// The body text (SPEC §4): the first non-attachment text/plain part, else
/// the text of the first HTML part. Also returns that HTML part, if any.
fn bodies(m: &mail_parser::Message) -> (Option<String>, Option<String>) {
    let (mut plain, mut html) = (None, None);
    for p in m.parts() {
        if is_container(&p) || is_attachment(&p) {
            continue;
        }
        match ctype(&p) {
            (t, s) if t == "text" && s == "plain" && plain.is_none() => {
                plain = p.text().map(|t| t.replace("\r\n", "\n"))
            }
            (t, s) if t == "text" && s == "html" && html.is_none() => {
                html = p.text().map(Cow::into_owned)
            }
            _ => {}
        }
    }
    (plain, html)
}

fn body_text(plain: &Option<String>, html: &Option<String>) -> String {
    match (plain, html) {
        (Some(p), _) => p.clone(),
        (None, Some(h)) => html_text(h),
        _ => String::new(),
    }
}

struct TextSink {
    out: std::cell::RefCell<String>,
    skip: std::cell::Cell<u32>,
}

const SKIP: [&str; 6] = ["head", "style", "script", "template", "noscript", "title"];
const BLOCK: [&str; 16] = [
    "p", "div", "br", "tr", "li", "h1", "h2", "h3", "h4", "h5", "h6", "table", "blockquote", "hr",
    "td", "th",
];

impl TokenSink for TextSink {
    type Handle = ();
    fn process_token(&self, token: Token, _line: u64) -> TokenSinkResult<()> {
        match token {
            TagToken(tag) => {
                let name: &str = &tag.name;
                let brk = if BLOCK.contains(&name) { "\n" } else { " " };
                let skip = SKIP.contains(&name);
                match tag.kind {
                    StartTag => {
                        if skip {
                            self.skip.set(self.skip.get() + 1);
                        }
                        self.out.borrow_mut().push_str(brk);
                        if tag.self_closing {
                            if skip && self.skip.get() > 0 {
                                self.skip.set(self.skip.get() - 1);
                            }
                            self.out.borrow_mut().push_str(brk);
                        } else if name == "script" {
                            return TokenSinkResult::RawData(RawKind::ScriptData);
                        } else if name == "style" {
                            return TokenSinkResult::RawData(RawKind::Rawtext);
                        }
                    }
                    EndTag => {
                        if skip && self.skip.get() > 0 {
                            self.skip.set(self.skip.get() - 1);
                        }
                        self.out.borrow_mut().push_str(brk);
                    }
                }
            }
            CharacterTokens(t) if self.skip.get() == 0 => self.out.borrow_mut().push_str(&t),
            _ => {}
        }
        TokenSinkResult::Continue
    }
}

fn py_lines(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c| {
        matches!(
            c,
            '\n' | '\r' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    })
}

/// HTML as text the way corpus/search.py `html_text` reads it.
pub fn html_text(html: &str) -> String {
    let sink = TextSink { out: Default::default(), skip: Default::default() };
    let input = BufferQueue::default();
    input.push_back(StrTendril::from(html));
    let tok = Tokenizer::new(sink, TokenizerOpts::default());
    let _ = tok.feed(&input);
    tok.end();
    let out = tok.sink.out.borrow();
    py_lines(&out)
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The first 140 characters of the text's own lines (no quotes, no "On … wrote:"), with runs of
/// white space as one space. It reads only as far as it needs: a long body costs no more.
pub fn snippet(text: &str) -> String {
    let mut out = String::new();
    let mut chars = 0;
    let lines = py_lines(text).filter(|l| {
        let t = l.trim();
        !l.trim_start().starts_with('>') && !(t.starts_with("On ") && t.ends_with(" wrote:"))
    });
    'lines: for l in lines {
        for w in l.split_whitespace() {
            if chars > 0 {
                out.push(' ');
                chars += 1;
            }
            out.push_str(w);
            chars += w.chars().count();
            if chars >= 140 {
                break 'lines;
            }
        }
    }
    out.chars().take(140).collect()
}

// ---------------------------------------------------------------- store

#[derive(Clone, Debug)]
pub struct Person {
    pub name: String,
    pub addr: String,
}

impl Person {
    pub fn display(&self) -> &str {
        if self.name.is_empty() { &self.addr } else { &self.name }
    }
}

/// One message, as the list and the index need it; the body is decoded
/// again from `raw` when the message is opened.
#[derive(Clone, Debug)]
pub struct Msg {
    pub folder: u8,
    pub file: String,
    pub raw: Arc<[u8]>,
    pub mid: String,
    pub refs: Vec<String>,
    pub root: String,
    pub subject: String,
    pub from: Person,
    pub date: i64,
    pub snippet: String,
    pub attachments: bool,
    pub seen: bool,
    pub flagged: bool,
}

pub struct Thread {
    pub root: String,
    pub msgs: Vec<u32>,
}

/// A row of the list: one conversation in the open folder (SPEC §3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Row {
    pub thread: u32,
    pub newest: u32,
    pub count: u32,
    pub unread: bool,
    pub starred: bool,
    pub attachment: bool,
    pub score: u32,
}

#[derive(Default)]
pub struct Store {
    pub msgs: Vec<Msg>,
    pub threads: Vec<Thread>,
    by_root: HashMap<String, u32>,
    /// word → (message, field mask: subject 4, sender 2, body 1). The mask
    /// bits are the field weights, so a word's best field is its top bit.
    /// Built after the list shows (see `index_some`); a search first finishes it.
    index: RefCell<BTreeMap<String, Vec<(u32, u8)>>>,
    /// Messages whose words are not in `index` yet, with their body text.
    pending: RefCell<VecDeque<(u32, String)>>,
}

fn raw_header(m: &mail_parser::Message, name: &str) -> String {
    m.headers()
        .get(name)
        .map(|h| String::from_utf8_lossy(h.raw_value()).replace(['\r', '\n'], ""))
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn person(m: Option<mail_parser::Mailbox>) -> Person {
    Person {
        name: m.and_then(|m| m.name()).unwrap_or("").to_string(),
        addr: m.and_then(|m| m.address()).unwrap_or("").to_string(),
    }
}

pub type Flags = HashMap<String, Vec<String>>;

/// `flags.json` without serde: `{"Inbox/00042.eml": ["seen", "flagged"], …}`.
pub fn parse_flags(json: &str) -> Flags {
    let mut out = Flags::new();
    let mut strings = Vec::new();
    let mut chars = json.chars();
    let mut key: Option<String> = None;
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut s = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => s.extend(chars.next()),
                        c => s.push(c),
                    }
                }
                strings.push(s);
            }
            ':' => key = strings.pop(),
            ']' => {
                if let Some(k) = key.take() {
                    out.insert(k, std::mem::take(&mut strings));
                }
            }
            _ => {}
        }
    }
    out
}

/// One message parsed and not yet in a store: the store gives it its id and conversation. Parsing
/// needs no store, so `load_dir` parses on several threads and adds the results in file order.
pub struct Parsed {
    msg: Msg,
    text: String,
}

impl Parsed {
    pub fn new(folder: u8, file: String, raw: Vec<u8>, flags: &[String]) -> Option<Parsed> {
        let parser = MessageParser::new();
        let m = parser.parse(&raw[..])?;
        let mid = raw_header(&m, "Message-ID");
        let refs: Vec<String> =
            raw_header(&m, "References").split_whitespace().map(String::from).collect();
        let irt = raw_header(&m, "In-Reply-To");
        let root = refs
            .first()
            .cloned()
            .unwrap_or_else(|| if irt.is_empty() { mid.clone() } else { irt.clone() });
        let subject = m.subject().unwrap_or("").to_string();
        let from = person(m.from().and_then(|l| l.first()));
        let date = m.date().map(|d| d.to_timestamp()).unwrap_or(0);
        let (plain, html) = bodies(&m);
        let text = body_text(&plain, &html);
        let attachments = m.parts().any(|p| !is_container(&p) && is_attachment(&p));
        drop(m);
        let msg = Msg {
            folder,
            file,
            raw: raw.into(),
            mid,
            refs,
            root,
            subject,
            from,
            date,
            snippet: snippet(&text),
            attachments,
            seen: flags.iter().any(|f| f == "seen"),
            flagged: flags.iter().any(|f| f == "flagged"),
        };
        Some(Parsed { msg, text })
    }
}

impl Store {
    pub fn add(&mut self, folder: u8, file: String, raw: Vec<u8>, flags: &[String]) -> Option<u32> {
        Some(self.push(Parsed::new(folder, file, raw, flags)?))
    }

    /// Gives a parsed message the next id and its conversation (by thread root).
    pub fn push(&mut self, p: Parsed) -> u32 {
        let id = self.msgs.len() as u32;
        let root = &p.msg.root;
        let t = match self.by_root.get(root) {
            Some(&t) => t,
            None => {
                self.threads.push(Thread { root: root.clone(), msgs: Vec::new() });
                let t = self.threads.len() as u32 - 1;
                self.by_root.insert(root.clone(), t);
                t
            }
        };
        self.threads[t as usize].msgs.push(id);
        self.msgs.push(p.msg);
        self.pending.get_mut().push_back((id, p.text));
        id
    }

    /// Indexes up to `n` more messages' words; false once every message is in
    /// the index. Building the index is most of the load's work (a third of a
    /// second natively, seconds in wasm), so the entries show the list first and
    /// call this between frames; a search finishes whatever is left.
    pub fn index_some(&self, n: usize) -> bool {
        let mut pending = self.pending.borrow_mut();
        let mut index = self.index.borrow_mut();
        for _ in 0..n {
            let Some((id, text)) = pending.pop_front() else { break };
            let m = &self.msgs[id as usize];
            let mut fields: HashMap<String, u8> = HashMap::new();
            for w in words(&m.subject) {
                *fields.entry(w).or_default() |= 4;
            }
            for w in words(&format!("{} {}", m.from.name, m.from.addr)) {
                *fields.entry(w).or_default() |= 2;
            }
            for w in words(&text) {
                *fields.entry(w).or_default() |= 1;
            }
            for (w, mask) in fields {
                index.entry(w).or_default().push((id, mask));
            }
        }
        !pending.is_empty()
    }

    /// A folder written as one mboxrd file (the web entries).
    pub fn add_mbox(&mut self, folder: u8, mbox: &[u8], flags: &Flags) {
        let name = FOLDERS[folder as usize];
        for (i, m) in mail_parser::mailbox::mbox::MessageIterator::new(mbox).enumerate() {
            let Ok(m) = m else { continue };
            let file = format!("{name}/{:05}.eml", i + 1);
            let f = flags.get(&file).cloned().unwrap_or_default();
            self.add(folder, file, m.unwrap_contents(), &f);
        }
    }

    /// The store directory of `.eml` files (the native entries). The files are read and parsed on
    /// up to 16 threads, as the other Rust entries read theirs, and added in file order.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_dir(dir: &std::path::Path) -> std::io::Result<Store> {
        let flags = parse_flags(&std::fs::read_to_string(dir.join("flags.json")).unwrap_or_default());
        let mut inputs: Vec<(u8, String)> = Vec::new();
        for (f, name) in FOLDERS.iter().enumerate() {
            let mut files: Vec<_> = match std::fs::read_dir(dir.join(name)) {
                Ok(rd) => rd
                    .filter_map(|e| e.ok())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| n.ends_with(".eml"))
                    .collect(),
                Err(_) => continue,
            };
            files.sort();
            inputs.extend(files.into_iter().map(|file| (f as u8, format!("{name}/{file}"))));
        }
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(16);
        let chunk = inputs.len().div_ceil(threads).max(1);
        // A reader the OS refuses to start is the load's error, as an unreadable file is: the
        // scope joins the readers already started before `?` returns it.
        let parts = std::thread::scope(|s| -> std::io::Result<Vec<std::io::Result<Vec<Parsed>>>> {
            let mut jobs = Vec::new();
            for part in inputs.chunks(chunk) {
                let flags = &flags;
                jobs.push(std::thread::Builder::new().spawn_scoped(s, move || {
                    let mut out = Vec::with_capacity(part.len());
                    for (f, key) in part {
                        let raw = std::fs::read(dir.join(key))?;
                        let fl = flags.get(key).map(Vec::as_slice).unwrap_or(&[]);
                        out.extend(Parsed::new(*f, key.clone(), raw, fl));
                    }
                    Ok(out)
                })?);
            }
            Ok(jobs.into_iter().map(|j| j.join().expect("a store reader panicked")).collect())
        })?;
        let mut store = Store::default();
        for part in parts {
            for p in part? {
                store.push(p);
            }
        }
        Ok(store)
    }

    /// The folder's conversations, newest first, ties by conversation id.
    pub fn rows(&self, folder: u8) -> Vec<Row> {
        let mut rows: Vec<Row> = Vec::new();
        for (t, th) in self.threads.iter().enumerate() {
            let mut newest: Option<u32> = None;
            let (mut unread, mut starred, mut attachment) = (false, false, false);
            for &id in &th.msgs {
                let m = &self.msgs[id as usize];
                attachment |= m.attachments;
                if m.folder != folder {
                    continue;
                }
                unread |= !m.seen;
                starred |= m.flagged;
                newest = Some(match newest {
                    Some(n) if (self.msgs[n as usize].date, &self.msgs[n as usize].mid) >= (m.date, &m.mid) => n,
                    _ => id,
                });
            }
            if let Some(newest) = newest {
                rows.push(Row {
                    thread: t as u32,
                    newest,
                    count: th.msgs.len() as u32,
                    unread,
                    starred,
                    attachment,
                    score: 0,
                });
            }
        }
        rows.sort_by(|a, b| {
            let (ma, mb) = (&self.msgs[a.newest as usize], &self.msgs[b.newest as usize]);
            mb.date.cmp(&ma.date).then_with(|| {
                self.threads[a.thread as usize].root.cmp(&self.threads[b.thread as usize].root)
            })
        });
        rows
    }

    /// The message → score map for a query, AND over its words.
    fn scores(&self, q: &[String]) -> HashMap<u32, u32> {
        while self.index_some(usize::MAX) {}
        let index = self.index.borrow();
        let mut acc: Option<HashMap<u32, u32>> = None;
        for (i, qw) in q.iter().enumerate() {
            let last = i + 1 == q.len();
            let mut best: HashMap<u32, u8> = HashMap::new();
            let mut take = |posts: &Vec<(u32, u8)>| {
                for &(m, mask) in posts {
                    *best.entry(m).or_default() |= mask;
                }
            };
            if is_cjk(qw) {
                index.iter().filter(|(w, _)| w.contains(qw.as_str())).for_each(|(_, p)| take(p));
            } else if last {
                index
                    .range::<str, _>((std::ops::Bound::Included(qw.as_str()), std::ops::Bound::Unbounded))
                    .take_while(|(w, _)| w.starts_with(qw.as_str()))
                    .for_each(|(_, p)| take(p));
            } else if let Some(p) = index.get(qw) {
                take(p);
            }
            let weight = |mask: u8| if mask & 4 != 0 { 4 } else if mask & 2 != 0 { 2 } else { 1 };
            acc = Some(match acc {
                None => best.into_iter().map(|(m, k)| (m, weight(k))).collect(),
                Some(prev) => prev
                    .into_iter()
                    .filter_map(|(m, s)| best.get(&m).map(|&k| (m, s + weight(k))))
                    .collect(),
            });
        }
        acc.unwrap_or_default()
    }

    /// The folder's conversations matching `query`, ranked (SPEC §3); the
    /// whole folder, newest first, for a query with no words.
    pub fn search(&self, folder: u8, query: &str) -> Vec<Row> {
        let rows = self.rows(folder);
        let q = words(query);
        if q.is_empty() {
            return rows;
        }
        let scores = self.scores(&q);
        let mut hits: Vec<Row> = rows
            .into_iter()
            .filter_map(|mut r| {
                let best = self.threads[r.thread as usize]
                    .msgs
                    .iter()
                    .filter(|&&id| self.msgs[id as usize].folder == folder)
                    .filter_map(|id| scores.get(id))
                    .max()?;
                r.score = *best;
                Some(r)
            })
            .collect();
        hits.sort_by(|a, b| b.score.cmp(&a.score));
        hits
    }

    pub fn unread(&self, folder: u8) -> usize {
        self.msgs.iter().filter(|m| m.folder == folder && !m.seen).count()
    }

    pub fn total(&self, folder: u8) -> usize {
        self.msgs.iter().filter(|m| m.folder == folder).count()
    }

    /// The whole conversation, every folder, oldest first.
    pub fn thread_msgs(&self, thread: u32) -> Vec<u32> {
        let mut ids = self.threads[thread as usize].msgs.clone();
        ids.sort_by(|&a, &b| {
            let (ma, mb) = (&self.msgs[a as usize], &self.msgs[b as usize]);
            (ma.date, &ma.mid).cmp(&(mb.date, &mb.mid))
        });
        ids
    }

    pub fn thread_of(&self, msg: u32) -> u32 {
        self.by_root[&self.msgs[msg as usize].root]
    }

    pub fn mark_read(&mut self, thread: u32, seen: bool) {
        for &id in &self.threads[thread as usize].msgs {
            self.msgs[id as usize].seen = seen;
        }
    }

    /// Stars the conversation's messages in `folder`, or unstars the whole
    /// conversation when any of them is starred.
    pub fn toggle_star(&mut self, thread: u32, folder: u8) {
        let ids = self.threads[thread as usize].msgs.clone();
        let on = !ids.iter().any(|&i| self.msgs[i as usize].folder == folder && self.msgs[i as usize].flagged);
        for i in ids {
            let m = &mut self.msgs[i as usize];
            m.flagged = on && m.folder == folder;
        }
    }

    /// Moves the conversation's messages in `folder` to Archive.
    pub fn archive(&mut self, thread: u32, folder: u8) {
        for &id in &self.threads[thread as usize].msgs {
            let m = &mut self.msgs[id as usize];
            if m.folder == folder {
                m.folder = ARCHIVE;
            }
        }
    }
}

// ---------------------------------------------------------------- opening

pub struct Part {
    pub name: String,
    pub mime: String,
    pub bytes: Arc<[u8]>,
}

impl Part {
    pub fn is_image(&self) -> bool {
        self.mime.starts_with("image/")
    }
    pub fn icon(&self) -> &'static str {
        let ext = self.name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        match (self.mime.as_str(), ext.as_str()) {
            (m, _) if m.starts_with("image/") => "file-image",
            (_, "pdf") => "file-pdf",
            (_, "ics") => "file-calendar",
            (_, "csv") => "file-table",
            (_, "txt") => "file-text",
            (_, "zip") => "file-zip",
            _ => "file",
        }
    }
}

/// A message decoded for the view.
pub struct Opened {
    pub subject: String,
    pub from: Person,
    pub to: Vec<Person>,
    pub cc: Vec<Person>,
    pub date: i64,
    pub text: String,
    pub html: Option<String>,
    pub attachments: Vec<Part>,
    /// Content-ID → (type, bytes) for `cid:` images.
    pub inline: HashMap<String, (String, Arc<[u8]>)>,
}

fn people(l: Option<mail_parser::AddressList>) -> Vec<Person> {
    l.map(|l| l.mailboxes().map(|m| person(Some(m))).collect()).unwrap_or_default()
}

pub fn open(raw: &[u8]) -> Option<Opened> {
    let m = MessageParser::new().parse(raw)?;
    let (plain, html) = bodies(&m);
    let mut attachments = Vec::new();
    let mut inline = HashMap::new();
    for p in m.parts() {
        if is_container(&p) {
            continue;
        }
        let (t, s) = ctype(&p);
        let mime = format!("{t}/{s}");
        if is_attachment(&p) {
            attachments.push(Part {
                name: p.attachment_name().unwrap_or("attachment").to_string(),
                mime,
                bytes: p.decoded().into_owned().into(),
            });
        } else if let Some(cid) = p.content_id() {
            inline.insert(cid.to_string(), (mime, p.decoded().into_owned().into()));
        }
    }
    Some(Opened {
        subject: m.subject().unwrap_or("").to_string(),
        from: person(m.from().and_then(|l| l.first())),
        to: people(m.to()),
        cc: people(m.cc()),
        date: m.date().map(|d| d.to_timestamp()).unwrap_or(0),
        text: body_text(&plain, &html),
        html,
        attachments,
        inline,
    })
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            if k <= c.len() {
                out.push(B64[(n >> (18 - 6 * k) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", base64(bytes))
}

/// An empty box that takes the `<img>`'s declared width and height.
const BLOCKED: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8' preserveAspectRatio='none'%3E%3Crect x='0.5' y='0.5' width='7' height='7' fill='%23f1f1f4' stroke='%23b4b4bc' stroke-width='1' vector-effect='non-scaling-stroke'/%3E%3C/svg%3E";

pub struct Sanitised {
    pub html: String,
    /// Remote images left out (blocked) in this rendering.
    pub blocked: usize,
    /// Remote images in the message at all.
    pub remote: usize,
    /// Where this rendering's remote images come from once loaded, which
    /// decides the frame's image policy ([`srcdoc`]).
    pub via: Remote,
}

/// Where a remote image is fetched from once loaded: the web entries go
/// through `store/remote/` like a mail service's image proxy (SPEC §1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Remote {
    Direct,
    StoreProxy,
}

/// What a CSS `url()` (or an image string in `image-set()` and the like)
/// becomes, by the same rules as `<img src>`: `cid:` inlined, remote
/// counted and blocked until loaded, then through the store's image proxy.
/// A remote URL the proxy does not serve, and anything that is neither
/// remote, `cid:` nor `data:` (a relative URL), is dropped rather than
/// fetched.
fn css_url(
    url: &str,
    load: bool,
    remote: Remote,
    inline: &HashMap<String, String>,
    blocked: &AtomicUsize,
    seen: &AtomicUsize,
) -> Option<String> {
    let url = url.trim();
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("data:") {
        return Some(url.to_string());
    }
    if lower.starts_with("cid:") {
        return inline.get(&url[4..]).cloned();
    }
    if !(lower.starts_with("http://") || lower.starts_with("https://") || url.starts_with("//")) {
        return None;
    }
    seen.fetch_add(1, Ordering::Relaxed);
    if !load {
        blocked.fetch_add(1, Ordering::Relaxed);
        return None;
    }
    match remote {
        Remote::Direct => Some(url.to_string()),
        Remote::StoreProxy => url.strip_prefix(REMOTE_PREFIX).map(|name| format!("store/remote/{name}")),
    }
}

/// `css` with every URL it could fetch an image from replaced by what `f`
/// makes of it, `url("data:,")` (nothing) where `f` gives none, or a
/// nothing of its own where a condition compares the URL ([`Nothing`]). Tokenised
/// as a browser would, so escapes and comments cannot hide a `url(`; CSS
/// nested too deep to walk is dropped whole. `css` is a stylesheet.
pub fn css_urls(css: &str, f: &dyn Fn(&str) -> Option<String>) -> String {
    let mut vars = VarUses::default();
    vars.scan(css, true);
    css_urls_in(css, true, &vars.close(), &Nothing::default(), f)
}

/// [`css_urls`] for a stylesheet (`sheet`) or a style attribute, with
/// `vars` what `var()` does with each custom property over the whole
/// message ([`VarUses`]).
fn css_urls_in(
    css: &str,
    sheet: bool,
    vars: &MessageVars,
    nothing: &Nothing,
    f: &dyn Fn(&str) -> Option<String>,
) -> String {
    let mut edits = Vec::new();
    // A style attribute's text is a declaration block for its element; a
    // stylesheet's top level holds none.
    let top = Block { message: vars, class: Class::Element, fonts: false };
    let mut p = cssparser::Parser::new(css);
    let list = if sheet { List::Sheet } else { List::Block };
    if css_walk(&mut p, list, Strings::Text, None, &top, &mut edits).is_err() {
        return String::new();
    }
    // A shadow copies its declaration's value, and a `url()` in it is
    // rewritten in both: each URL, by where it is written, is worked out and
    // counted once.
    let done: RefCell<HashMap<usize, Option<String>>> = RefCell::default();
    let once = |at: usize, url: &str| {
        if let Some(to) = done.borrow().get(&at) {
            return to.clone();
        }
        let to = f(url);
        done.borrow_mut().insert(at, to.clone());
        to
    };
    let mut out = String::with_capacity(css.len());
    apply(css, 0, edits, &vars.prefix, &once, nothing, &mut out);
    out
}

/// What a URL a condition compares becomes when it comes to nothing (blocked,
/// or dropped): `data:,` with a fragment of its own for each URL, over the
/// whole message, which loads the same nothing as `data:,`. One `data:,` for
/// every URL would make `style(--poster: url(b.png))` hold where `--poster`
/// is `url(a.png)` (CodeRabbit 4810423656). A shadow of a name a condition
/// compares numbers its URLs the same way, since a compared value can read
/// the shadow (`--b: image-set(var(--u))`): the URL it copies and the one
/// written out elsewhere come to one nothing (CodeRabbit 4810935232). Only a
/// sender who writes these very `data:` URLs can still match one, and only
/// in their own message.
#[derive(Default)]
struct Nothing(RefCell<HashMap<String, usize>>);

impl Nothing {
    fn of(&self, url: &str) -> String {
        let mut seen = self.0.borrow_mut();
        let next = seen.len() + 1;
        let n = *seen.entry(url.to_string()).or_insert(next);
        format!("data:,#{n}")
    }
}

/// `css`, which starts at byte `base` of what was walked, with `edits` (in
/// order, not overlapping) made, into `out`; `f` gets each URL with where
/// it is written.
fn apply(
    css: &str,
    base: usize,
    edits: Vec<CssEdit>,
    prefix: &str,
    f: &dyn Fn(usize, &str) -> Option<String>,
    nothing: &Nothing,
    out: &mut String,
) {
    let mut at = 0;
    for edit in edits {
        let (start, end) = match &edit {
            CssEdit::Url { start, end, .. } | CssEdit::Name { start, end, .. } => (*start, *end),
            CssEdit::Shadow { at, .. } | CssEdit::Register { at, .. } => (*at, *at),
        };
        out.push_str(&css[at..start]);
        match edit {
            CssEdit::Url { url, whole, fetch, tested, .. } => {
                let to = if fetch { f(base + start, &url) } else { None };
                let to = to.unwrap_or_else(|| if tested { nothing.of(&url) } else { "data:,".into() });
                if whole {
                    out.push_str("url(");
                }
                css_string(&to, out);
                if whole {
                    out.push(')');
                }
            }
            CssEdit::Name { name, .. } => ident(&format!("{prefix}{name}"), out),
            CssEdit::Shadow { name, value, important, edits, .. } => {
                out.push(';');
                ident(&format!("{prefix}{name}"), out);
                out.push(':');
                match value {
                    Some((from, to)) => apply(&css[from..to], base + from, edits, prefix, f, nothing, out),
                    None => {
                        out.push_str("var(");
                        ident(&name, out);
                        out.push(')');
                        if important {
                            out.push_str(" !important");
                        }
                    }
                }
            }
            CssEdit::Register { name, body: (from, to), edits, .. } => {
                out.push_str("@property ");
                ident(&format!("{prefix}{name}"), out);
                out.push('{');
                apply(&css[from..to], base + from, edits, prefix, f, nothing, out);
                out.push('}');
            }
        }
        at = end;
    }
    out.push_str(&css[at..]);
}

/// `name` as a CSS identifier, escaped where it has to be.
fn ident(name: &str, out: &mut String) {
    // Writing to a String cannot fail.
    let _ = cssparser::serialize_identifier(name, out);
}

/// One change [`css_walk`] makes, at byte offsets into the CSS it walks.
enum CssEdit {
    /// A URL's string or whole `url(…)` (`whole`), made into what the URL
    /// becomes; with no `fetch` (an `@import`, a font), always nothing and
    /// not counted as an image. One a condition compares (`tested`) comes to
    /// a nothing of its own ([`Nothing`]).
    Url { start: usize, end: usize, url: String, whole: bool, fetch: bool, tested: bool },
    /// A custom property's name in `var()`, renamed to its shadow.
    Name { start: usize, end: usize, name: String },
    /// After the declaration of `name` that ends at `at`, its shadow: the
    /// value at `value` with `edits` (offsets into the value) made, or, with
    /// no `value`, `var(name)` (a declaration already rewritten in place),
    /// `!important` when the declaration is.
    Shadow { at: usize, name: String, value: Option<(usize, usize)>, important: bool, edits: Vec<CssEdit> },
    /// Before the `@property` rule for `name` whose prelude starts at `at`,
    /// the same rule for its shadow: the rule's `{…}` at `body`, with
    /// `edits` (offsets into the body) made.
    Register { at: usize, name: String, body: (usize, usize), edits: Vec<CssEdit> },
}

/// What a quoted string stands for where the walk is.
#[derive(Clone, Copy, PartialEq)]
enum Strings {
    /// Text, as in `content: "…"`.
    Text,
    /// A URL: inside `image-set()`, `image()` and `cross-fade()`, including
    /// a `var()` fallback there.
    Image,
    /// A custom property's value: every string is a URL when `var()` can
    /// put that declaration into an image and never into text
    /// ([`Block::rewrites`]); otherwise they are text
    /// (`content: var(--label)`) and stay as written.
    Custom,
    /// A custom property's value copied into its shadow, which only images
    /// read: every string is a URL.
    Shadow,
}

/// Which boxes a rule's declarations are for, as far as custom properties
/// go. A pseudo-element inherits from its element and passes nothing on,
/// so a value declared for `::before` is read only by rules for `::before`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Class {
    /// Elements (`.a`, `td > p`, a style attribute): a value declared here
    /// can be inherited by any element or pseudo-element under them.
    Element,
    /// Only `::before`, or only `::after`, boxes (`.a::before:hover`).
    Pseudo(Pseudo),
    /// Anything else (`::marker`, `.a, .b::before`, a rule inside a
    /// pseudo-element's): taken as either.
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Pseudo {
    Before,
    After,
}

/// One selector of a comma-separated list, read token by token: the
/// pseudo-element it ends in, and whether its boxes are unclear.
#[derive(Default)]
struct Selector {
    any: bool,
    pseudo: Option<Pseudo>,
    /// Whitespace after the pseudo-element.
    space: bool,
    unknown: bool,
}

impl Selector {
    fn element(&mut self, name: &str) {
        self.any = true;
        let pe = if name.eq_ignore_ascii_case("before") {
            Some(Pseudo::Before)
        } else if name.eq_ignore_ascii_case("after") {
            Some(Pseudo::After)
        } else {
            None
        };
        match (self.pseudo, pe) {
            (None, Some(pe)) => self.pseudo = Some(pe),
            _ => self.unknown = true,
        }
    }

    /// A pseudo-class, which only narrows the boxes; after a
    /// pseudo-element it must follow it directly (`::before:hover`).
    fn pseudo_class(&mut self) {
        self.any = true;
        self.unknown |= self.space;
    }

    fn other(&mut self) {
        self.any = true;
        self.unknown |= self.pseudo.is_some();
    }

    fn space(&mut self) {
        self.space |= self.pseudo.is_some();
    }

    fn class(&self) -> Class {
        match self.pseudo {
            _ if self.unknown || !self.any => Class::Unknown,
            Some(p) => Class::Pseudo(p),
            None => Class::Element,
        }
    }
}

fn join(a: Option<Class>, b: Class) -> Class {
    match a {
        Some(a) if a != b => Class::Unknown,
        _ => b,
    }
}

/// What a rule whose prelude is `prelude` declares for, inside a rule (or
/// the top level) that declares for `parent`, and whether it is
/// `@font-face`. An at-rule (`@media`, `@supports`, `@layer`) passes
/// `parent` on to what it holds; a rule nested in a pseudo-element's is
/// [`Class::Unknown`]. Only top-level tokens are read: `:not(…)` and the
/// like hold no pseudo-element.
fn rule_class(prelude: &str, parent: Class) -> (Class, bool) {
    use cssparser::Token as T;
    let mut p = cssparser::Parser::new(prelude);
    let mut class: Option<Class> = None;
    let mut part = Selector::default();
    let mut first = true;
    loop {
        let tok = match p.next_including_whitespace_and_comments() {
            Ok(t) => t.clone(),
            Err(_) => break,
        };
        if first && !matches!(tok, T::WhiteSpace(_) | T::Comment(_)) {
            first = false;
            if let T::AtKeyword(name) = &tok {
                return (parent, name.eq_ignore_ascii_case("font-face"));
            }
            if parent != Class::Element {
                return (Class::Unknown, false);
            }
        }
        match tok {
            T::Comma => {
                class = Some(join(class, part.class()));
                part = Selector::default();
            }
            T::WhiteSpace(_) | T::Comment(_) => part.space(),
            T::Colon => match p.next_including_whitespace_and_comments().cloned() {
                Ok(T::Colon) => match p.next_including_whitespace_and_comments().cloned() {
                    Ok(T::Ident(name)) => part.element(&name),
                    _ => part.unknown = true,
                },
                // The legacy one-colon pseudo-elements.
                Ok(T::Ident(name)) if name.eq_ignore_ascii_case("before") || name.eq_ignore_ascii_case("after") => {
                    part.element(&name)
                }
                Ok(T::Ident(name))
                    if name.eq_ignore_ascii_case("first-line") || name.eq_ignore_ascii_case("first-letter") =>
                {
                    part.unknown = true
                }
                Ok(T::Ident(_)) | Ok(T::Function(_)) => part.pseudo_class(),
                _ => part.unknown = true,
            },
            _ => part.other(),
        }
    }
    (join(class, part.class()), false)
}

/// What `var()` does with custom properties in one rule's declarations
/// or a whole message's.
#[derive(Default)]
struct Uses {
    /// Put into an image function (`image-set(var(--x))`), in a property's
    /// value or in a custom property's.
    image: HashSet<String>,
    /// Put into anything else outside a custom property (`content: var(--x)`).
    text: HashSet<String>,
    /// For each custom property declared, the ones its own value uses.
    uses: HashMap<String, HashSet<String>>,
    /// Tested by a condition (`style(--x: …)`, `style(--y: var(--x))`),
    /// which compares the value the sender declared: also in [`Uses::text`].
    tested: HashSet<String>,
}

impl Uses {
    fn merge(&mut self, o: &Uses) {
        self.image.extend(o.image.iter().cloned());
        self.text.extend(o.text.iter().cloned());
        self.tested.extend(o.tested.iter().cloned());
        for (k, v) in &o.uses {
            self.uses.entry(k.clone()).or_default().extend(v.iter().cloned());
        }
    }

    /// Followed through the properties declared (`--w: var(--v);
    /// content: var(--w)` puts `--v` into text too).
    fn close(self) -> Ends {
        Ends {
            image: closure(self.image, &self.uses),
            text: closure(self.text, &self.uses),
            tested: closure(self.tested, &self.uses),
        }
    }
}

/// The custom properties whose declarations can end up in an image, and
/// those that can end up in text.
#[derive(Default)]
struct Ends {
    image: HashSet<String>,
    text: HashSet<String>,
    /// Those whose declarations a condition compares ([`Uses::tested`]).
    tested: HashSet<String>,
}

/// `set` with every name that a name in it uses ([`Uses::uses`]), however
/// deep.
fn closure(mut set: HashSet<String>, uses: &HashMap<String, HashSet<String>>) -> HashSet<String> {
    let mut todo: Vec<String> = set.iter().cloned().collect();
    while let Some(a) = todo.pop() {
        for b in uses.get(&a).into_iter().flatten() {
            if set.insert(b.clone()) {
                todo.push(b.clone());
            }
        }
    }
    set
}

/// [`Uses`] over every stylesheet and style attribute of a message (a
/// property set in one is used in another), and over the rules for each
/// pseudo-element ([`Class`]).
#[derive(Default)]
struct VarUses {
    all: Uses,
    pseudo: HashMap<Pseudo, Uses>,
    /// The [`Class::Unknown`] rules'.
    unknown: Uses,
    /// Every custom property named anywhere.
    names: HashSet<String>,
}

impl VarUses {
    /// Reads a stylesheet (`sheet`) or a style attribute.
    fn scan(&mut self, css: &str, sheet: bool) {
        let mut p = cssparser::Parser::new(css);
        let list = if sheet { List::Sheet } else { List::Block };
        let _ = vars_walk(&mut p, list, false, None, Class::Element, self);
    }

    /// `name` read by a condition. A style query reads its container's
    /// value, which is an element's ([`Class::Element`]) whatever the rule
    /// the condition sits in is for.
    fn tested(&mut self, name: &str) {
        self.each(Class::Element, |u| {
            u.tested.insert(name.to_string());
            u.text.insert(name.to_string());
        });
    }

    /// `f` on [`VarUses::all`], and on the uses of the rules for `class`.
    fn each(&mut self, class: Class, f: impl Fn(&mut Uses)) {
        f(&mut self.all);
        match class {
            Class::Element => {}
            Class::Pseudo(p) => f(self.pseudo.entry(p).or_default()),
            Class::Unknown => f(&mut self.unknown),
        }
    }

    fn close(self) -> MessageVars {
        let VarUses { all, pseudo, unknown, names } = self;
        let worlds = pseudo
            .into_iter()
            .map(|(p, mut u)| {
                u.merge(&unknown);
                (p, u.close())
            })
            .collect();
        let all = all.close();
        let both: HashSet<String> = all.image.intersection(&all.text).cloned().collect();
        // Only a shadow is ever named with the prefix.
        let prefix = if both.is_empty() { String::new() } else { shadow_prefix(&names) };
        MessageVars { all, both, worlds, unknown: unknown.close(), prefix }
    }
}

/// `--mail-image`, or else `--mail-image1`, `--mail-image2` and on: the
/// first that no name in `names` starts with. One pass over the names:
/// `--mail-image` followed by the digits `12x` rules out `1` and `12`
/// (and `--mail-image` itself), and a digit run that starts with `0` rules
/// out only `--mail-image`. So many names that collide cost one look each
/// rather than one per candidate.
fn shadow_prefix(names: &HashSet<String>) -> String {
    const BASE: &str = "--mail-image";
    let mut taken: HashSet<u64> = HashSet::new();
    for n in names {
        prefix_step();
        let Some(rest) = n.strip_prefix(BASE) else { continue };
        taken.insert(0);
        if rest.starts_with('0') {
            continue;
        }
        let mut i: u64 = 0;
        for d in rest.bytes().map_while(|b| b.is_ascii_digit().then(|| u64::from(b - b'0'))) {
            prefix_step();
            match i.checked_mul(10).and_then(|i| i.checked_add(d)) {
                Some(next) => i = next,
                // Past every candidate the search below can reach.
                None => break,
            }
            taken.insert(i);
        }
    }
    let free = (0u64..)
        .find(|i| {
            prefix_step();
            !taken.contains(i)
        })
        .unwrap_or_default();
    if free == 0 { BASE.to_string() } else { format!("{BASE}{free}") }
}

#[cfg(test)]
thread_local! {
    /// The steps [`shadow_prefix`] took on this thread.
    static PREFIX_STEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn prefix_step() {
    #[cfg(test)]
    PREFIX_STEPS.with(|c| c.set(c.get() + 1));
}

/// Where a message's custom properties can end up. Over every rule and
/// style attribute, and following one property's value into another's
/// (`--a: var(--b)`): what a declaration for elements can reach, since what
/// it sets is inherited by everything under its elements. For each
/// pseudo-element, over the rules that can be for it only. What this cannot
/// see (escaped or computed names) the frame's image policy still refuses
/// ([`srcdoc`]); this decides only what is counted and proxied.
struct MessageVars {
    all: Ends,
    /// In both of `all`'s: the names whose image uses read a shadow.
    both: HashSet<String>,
    /// For each pseudo-element, over its rules and the [`Class::Unknown`]
    /// ones.
    worlds: HashMap<Pseudo, Ends>,
    /// Over the [`Class::Unknown`] rules: a pseudo-element no rule is for.
    unknown: Ends,
    /// What the custom property that carries a name's value into images,
    /// its shadow, is called before the name: `--mail-image`, or
    /// `--mail-image1` and on when the message names a property that starts
    /// so, so a shadow is never one of the sender's properties.
    ///
    /// The shadow is declared beside each declaration of the name that can
    /// reach an image, with its URLs rewritten, so `var()` still decides
    /// where it applies (the cascade, inheritance) and the text stays as the
    /// sender wrote it (`content: var(--v)` and `image-set(var(--v))`).
    prefix: String,
}

/// Where a custom property's declaration can end up: in an image, in text,
/// or both (one string, `content: var(--v)` and `image-set(var(--v))`).
#[derive(Clone, Copy, Default, PartialEq)]
struct Reaches {
    image: bool,
    text: bool,
}

/// The declaration block the walk is in, and the message around it.
struct Block<'a> {
    message: &'a MessageVars,
    class: Class,
    /// Inside `@font-face`, whose URLs are fonts.
    fonts: bool,
}

impl Block<'_> {
    /// Where this block's declaration of `name` can end up: for elements,
    /// wherever the message puts the name; for a pseudo-element, wherever
    /// the rules that can be for it put it. Every declaration of a name for
    /// one kind of box gets the same answer, so the cascade, `!important`
    /// and redefinitions pick between declarations treated alike.
    fn reaches(&self, name: &str) -> Reaches {
        let ends = match self.class {
            Class::Pseudo(p) => self.message.worlds.get(&p).unwrap_or(&self.message.unknown),
            Class::Element | Class::Unknown => &self.message.all,
        };
        Reaches { image: ends.image.contains(name), text: ends.text.contains(name) }
    }

    /// Whether this block's declaration of `name` is an image's URL and
    /// nothing else, so its strings are rewritten. One that is also text
    /// stays, and its image uses go through its shadow instead.
    fn rewrites(&self, name: &str) -> bool {
        let r = self.reaches(name);
        r.image && !r.text
    }

    /// Whether this block's declaration of `name` gets a shadow: the
    /// message's image uses of `name` read the shadow, and this declaration
    /// can reach one of them. A declaration only text can read
    /// (`.label::before { --v: "…"; content: var(--v) }`) gets none, so an
    /// image elsewhere that reads `name` stays unset, as it would be.
    fn shadows(&self, name: &str) -> bool {
        self.message.both.contains(name) && self.reaches(name).image
    }

    /// Whether a value here goes into an image: an image function's, or
    /// that of a custom property whose declaration here is rewritten or
    /// copied into a shadow.
    fn into_image(&self, strings: Strings, at: Option<&str>) -> bool {
        match strings {
            Strings::Image | Strings::Shadow => true,
            Strings::Custom => at.is_some_and(|n| self.rewrites(n)),
            Strings::Text => false,
        }
    }
}

/// What a run of CSS is, as CSS Syntax Level 3 parses it, which decides
/// where its rules start and end. Both walks ([`vars_walk`], [`css_walk`])
/// find their rules with [`Rules`], so they cannot disagree with each other
/// on where a rule starts, nor with a browser on which `@property` rules
/// register: a copy put before a rule that the browser reads as part of
/// another rule's prelude would end that rule and set the original free.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum List {
    /// A stylesheet's top level: a list of rules with the top-level flag.
    /// A `<!--` or `-->` between rules is skipped, as it lets a stylesheet
    /// be wrapped in an HTML comment. Anything else that is not an at-rule
    /// starts a qualified rule that runs to its `{…}`, `;` and all, so
    /// `; @property --v {…}` is one rule a browser drops, not a
    /// registration.
    Sheet,
    /// The body of `@media`, `@supports`, `@layer`, `@container` or
    /// `@starting-style` where rules are: a list of rules, as at the top
    /// level but with `<!--` and `-->` tokens like any other.
    Group,
    /// The body of `@scope` where rules are: declarations and rules, as in
    /// a style rule's, but an `@property` in it registers.
    Scope,
    /// A style rule's `{…}`, any other at-rule's, or a style attribute: a
    /// block's contents, declarations and rules that each end at a `;` or at
    /// their `{…}`. An `@property` here registers nothing.
    Block,
    /// What a function, `(…)`, `[…]` or a custom property's `{…}` holds: a
    /// value, with no rules in it, and no declarations either: a `--v: …`
    /// in a selector's `:is(…)` or in a custom property's `{…}` is a part of
    /// what it is in.
    Value,
    /// A `(…)` or a function in an at-rule's prelude, and what it nests: a
    /// condition (`@supports (--v: "…")`, `@container style(--v: "…")`,
    /// `@media (--v: 1)`). A `--v: …` in it tests a declaration and makes
    /// none: its strings are taken as `--v`'s value, as the declarations a
    /// style query compares them with are, so they are rewritten where
    /// those are, but it gets no shadow (which would end the condition).
    /// `--v`, and each name it reads with `var()`, is tested: read as text,
    /// so its declarations keep their value and images read a shadow. A
    /// name it reads in an image's place (`image-set(var(--u))`) reads the
    /// shadow there, as a declaration does.
    Condition,
}

impl List {
    /// What a rule here whose prelude is `prelude` holds in its `{…}`. A
    /// style rule's, or a group rule's inside one, is a block's contents;
    /// so is an at-rule no browser knows, which it drops whole.
    fn inside(self, prelude: &str) -> List {
        use cssparser::Token as T;
        if !self.registers() {
            return List::Block;
        }
        match cssparser::Parser::new(prelude).next() {
            Ok(T::AtKeyword(name)) => match &*name.to_ascii_lowercase() {
                "media" | "supports" | "layer" | "container" | "starting-style" => List::Group,
                "scope" => List::Scope,
                _ => List::Block,
            },
            _ => List::Block,
        }
    }

    /// Whether an `@property` rule here registers its property.
    fn registers(self) -> bool {
        matches!(self, List::Sheet | List::Group | List::Scope)
    }

    /// Whether declarations (`--v: …;`) are made here.
    fn declares(self) -> bool {
        matches!(self, List::Scope | List::Block)
    }

    /// What a `(…)`, `[…]`, function or custom property's `{…}` here holds,
    /// `at` when its token is part of an at-rule's prelude: a condition there
    /// and in one, a value anywhere else.
    fn holds(self, at: bool) -> List {
        if at || self == List::Condition { List::Condition } else { List::Value }
    }

    /// Whether its rules and declarations end at a `;` (a block's
    /// contents), rather than a qualified rule's prelude going on past one.
    fn nested(self) -> bool {
        matches!(self, List::Scope | List::Block)
    }
}

/// Where the rules of a [`List`] start and end, read one token at a time
/// ([`Rules::step`]).
struct Rules {
    list: List,
    item: Item,
    /// Where the rule now read, or the next one, starts: after the last
    /// rule's `{…}` or `;`, or a skipped `<!--` or `-->`, so the whitespace
    /// and comments before it are in its prelude.
    start: cssparser::SourcePosition,
}

/// What [`Rules`] is in.
#[derive(Clone, Copy, PartialEq)]
enum Item {
    /// Between rules.
    Between,
    /// An at-rule's prelude.
    At,
    /// A qualified rule's prelude, or a declaration.
    Other(Lead),
}

/// How a qualified rule or a declaration starts: a custom property's
/// declaration (`--x:`) holds a `{…}` as its value, where any other ends at
/// it.
#[derive(Clone, Copy, PartialEq)]
enum Lead {
    /// `--x` so far.
    Dashed,
    /// `--x:`.
    Custom,
    Other,
}

/// What a token is to the rules around it ([`Rules::step`]).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    /// Whitespace or a comment between rules, or a skipped `<!--` or `-->`.
    Between,
    /// Part of a rule's prelude, a declaration or a value.
    Part,
    /// The `;` that ends an at-rule or a declaration (or a stray one).
    End,
    /// The `{…}` that ends a rule: its block, after which the walk calls
    /// [`Rules::ended`].
    Block,
}

impl Rules {
    fn new(list: List, start: cssparser::SourcePosition) -> Rules {
        Rules { list, item: Item::Between, start }
    }

    /// What `tok`, which ends at `after`, is to the rules: CSS Syntax
    /// Level 3's "consume a list of rules" (with the top-level flag for
    /// [`List::Sheet`]) and "consume a block's contents".
    fn step(&mut self, tok: &cssparser::Token<'_>, after: cssparser::SourcePosition) -> Step {
        use cssparser::Token as T;
        let blank = matches!(tok, T::WhiteSpace(_) | T::Comment(_));
        if matches!(self.list, List::Value | List::Condition) {
            return if matches!(tok, T::Semicolon) { Step::End } else { Step::Part };
        }
        match (self.item, tok) {
            (Item::Between, _) if blank => Step::Between,
            _ if blank => Step::Part,
            (Item::Between, T::CDO | T::CDC) if self.list == List::Sheet => {
                self.start = after;
                Step::Between
            }
            (Item::At, T::Semicolon) => {
                self.item = Item::Between;
                self.start = after;
                Step::End
            }
            (_, T::Semicolon) if self.list.nested() => {
                self.item = Item::Between;
                self.start = after;
                Step::End
            }
            (Item::Other(Lead::Custom), T::CurlyBracketBlock) if self.list.nested() => Step::Part,
            (_, T::CurlyBracketBlock) => {
                self.item = Item::Between;
                Step::Block
            }
            (Item::Between, T::AtKeyword(_)) => {
                self.item = Item::At;
                Step::Part
            }
            (Item::Between, T::Ident(name)) if name.starts_with("--") => {
                self.item = Item::Other(Lead::Dashed);
                Step::Part
            }
            (Item::Between, _) => {
                self.item = Item::Other(Lead::Other);
                Step::Part
            }
            (Item::Other(Lead::Dashed), T::Colon) => {
                self.item = Item::Other(Lead::Custom);
                Step::Part
            }
            (Item::Other(Lead::Dashed), _) => {
                self.item = Item::Other(Lead::Other);
                Step::Part
            }
            _ => Step::Part,
        }
    }

    /// After a rule's `{…}`, which ends at `at`.
    fn ended(&mut self, at: cssparser::SourcePosition) {
        self.start = at;
    }
}

/// What `var()` does in the CSS `p` walks, which is a `list`.
fn vars_walk<'i>(
    p: &mut cssparser::Parser<'i>,
    list: List,
    image: bool,
    prop: Option<&str>,
    class: Class,
    v: &mut VarUses,
) -> Result<(), cssparser::ParseError<()>> {
    use cssparser::Token as T;
    let mut custom_name: Option<String> = None;
    let mut custom: Option<String> = None;
    let mut rules = Rules::new(list, p.position());
    loop {
        let from = p.position();
        let tok = match p.next_including_whitespace_and_comments() {
            Ok(t) => t.clone(),
            Err(_) => return Ok(()),
        };
        let step = rules.step(&tok, p.position());
        // What a `(…)` or a function this token opens holds.
        let nested = list.holds(rules.item == Item::At);
        let after_name = custom_name.take();
        let at = custom.clone().or_else(|| prop.map(str::to_string));
        match tok {
            T::WhiteSpace(_) | T::Comment(_) => custom_name = after_name,
            _ if step == Step::End => custom = None,
            T::Ident(ref name) if name.starts_with("--") => {
                v.names.insert(name.to_string());
                if list.declares() {
                    custom_name = Some(name.to_string());
                } else if list == List::Condition {
                    v.tested(name);
                }
            }
            T::Colon if after_name.is_some() => {
                let name = after_name.unwrap_or_default();
                v.each(class, |u| {
                    u.uses.entry(name.clone()).or_default();
                });
                custom = Some(name);
            }
            T::Function(ref name) if name.eq_ignore_ascii_case("var") => {
                p.parse_nested_block(|p| {
                    if let Ok(T::Ident(name)) = p.next().cloned() {
                        if name.starts_with("--") {
                            let name = name.to_string();
                            v.names.insert(name.clone());
                            // A condition reads a value to compare it, and
                            // puts it nowhere: no use, but what it compares
                            // stays as the sender wrote it (CodeRabbit
                            // 4810423653). Read in an image's place
                            // (`style(--a: image-set(var(--u)))`) it reads the
                            // shadow, as the declaration of `--a` it is
                            // compared with does, so a blocked URL comes to
                            // the same nothing on both sides (CodeRabbit
                            // 4810935232).
                            if nested == List::Condition {
                                v.tested(&name);
                                if image {
                                    v.each(Class::Element, |u| {
                                        u.image.insert(name.clone());
                                    });
                                }
                            } else {
                                v.each(class, |u| {
                                    if image {
                                        u.image.insert(name.clone());
                                    }
                                    match &at {
                                        Some(at) => {
                                            u.uses.entry(at.clone()).or_default().insert(name.clone());
                                        }
                                        None if !image => {
                                            u.text.insert(name.clone());
                                        }
                                        None => {}
                                    }
                                });
                            }
                        }
                    }
                    // The fallback, which can hold its own `var()`.
                    vars_walk(p, nested, image, at.as_deref(), class, v)
                })?;
            }
            // An image's `type("image/png")` is a MIME type: what it reads is
            // text, in a property's value or a custom property's, and no
            // alias of the URL beside it (review 4810103676).
            T::Function(ref name) if name.eq_ignore_ascii_case("type") => {
                p.parse_nested_block(|p| vars_walk(p, nested, false, None, class, v))?;
            }
            T::Function(ref name) => {
                let lower = name.to_ascii_lowercase();
                let inner = image || lower.contains("image") || lower.contains("cross-fade");
                p.parse_nested_block(|p| vars_walk(p, nested, inner, at.as_deref(), class, v))?;
            }
            // A rule's declarations (and the rules nested in them).
            T::CurlyBracketBlock if step == Step::Block => {
                custom = None;
                let prelude = p.slice(rules.start..from);
                let (inner, _) = rule_class(prelude, class);
                p.parse_nested_block(|p| vars_walk(p, list.inside(prelude), image, None, inner, v))?;
                rules.ended(p.position());
            }
            // A custom property's `{…}` value, or a block in a value.
            T::CurlyBracketBlock | T::ParenthesisBlock | T::SquareBracketBlock => {
                p.parse_nested_block(|p| vars_walk(p, nested, image, at.as_deref(), class, v))?;
            }
            _ => {}
        }
    }
}

/// Whether a declaration's value ends in `!important`.
fn important(value: &str) -> bool {
    use cssparser::Token as T;
    let mut p = cssparser::Parser::new(value);
    let mut last: [Option<T<'_>>; 2] = [None, None];
    while let Ok(t) = p.next() {
        last = [last[1].take(), Some(t.clone())];
    }
    matches!(&last, [Some(T::Delim('!')), Some(T::Ident(i))] if i.eq_ignore_ascii_case("important"))
}

/// The edits for the CSS `p` walks, which is a `list`.
fn css_walk<'i>(
    p: &mut cssparser::Parser<'i>,
    list: List,
    strings: Strings,
    prop: Option<&str>,
    block: &Block<'_>,
    edits: &mut Vec<CssEdit>,
) -> Result<(), cssparser::ParseError<()>> {
    use cssparser::Token as T;
    // `@import` names a stylesheet, with a bare string or a `url()`.
    let mut import = false;
    // `--name:` seen; its value runs to the next `;`.
    let mut custom_name: Option<String> = None;
    let mut custom: Option<String> = None;
    // The declaration at this level that gets a shadow, and where its value
    // starts.
    let mut shadowed: Option<(String, cssparser::SourcePosition)> = None;
    let mut rules = Rules::new(list, p.position());
    loop {
        let from = p.position();
        let start = from.byte_index();
        let tok = match p.next_including_whitespace_and_comments() {
            Ok(t) => t.clone(),
            Err(_) => {
                if let Some((name, value)) = shadowed.take() {
                    edits.extend(shadow_of(&name, value.byte_index(), p.slice_from(value), block));
                }
                return Ok(());
            }
        };
        let step = rules.step(&tok, p.position());
        // What a `(…)` or a function this token opens holds, and the block
        // its strings are judged for: a condition's for elements, since a
        // style query reads its container's values.
        let nested = list.holds(rules.item == Item::At);
        let for_elements;
        let inner_block = if nested == List::Condition {
            for_elements = Block { message: block.message, class: Class::Element, fonts: block.fonts };
            &for_elements
        } else {
            block
        };
        let after_import = std::mem::take(&mut import);
        let after_name = std::mem::take(&mut custom_name);
        let here = if custom.is_some() && strings == Strings::Text { Strings::Custom } else { strings };
        // The custom property whose value this is, if any.
        let at = custom.clone().or_else(|| prop.map(str::to_string));
        // A stylesheet or a font, never an image: blanked, and not counted.
        let fetch = !(after_import || block.fonts);
        // Compared by a condition, or copied into the shadow of a name that
        // is, which a compared value can read: each URL that comes to nothing
        // does so apart from the others ([`Nothing`]).
        let tested = at.as_deref().is_some_and(|n| block.message.all.tested.contains(n));
        match tok {
            T::WhiteSpace(_) | T::Comment(_) => {
                import = after_import;
                custom_name = after_name;
            }
            _ if step == Step::End => {
                if let Some((name, value)) = shadowed.take() {
                    edits.extend(shadow_of(&name, value.byte_index(), p.slice(value..from), block));
                }
                custom = None;
            }
            T::AtKeyword(ref name) if name.eq_ignore_ascii_case("import") => import = true,
            T::Ident(ref name) if name.starts_with("--") && (list.declares() || list == List::Condition) => {
                custom_name = Some(name.to_string())
            }
            T::Colon if after_name.is_some() => {
                // A condition's `(--v: …)` declares nothing to shadow (review
                // 4810103666): a copy there would end the condition.
                let declared = list.declares() && strings == Strings::Text;
                if declared && after_name.as_ref().is_some_and(|n| block.shadows(n)) {
                    shadowed = after_name.clone().map(|n| (n, p.position()));
                }
                custom = after_name;
            }
            T::UnquotedUrl(u) => {
                edits.push(CssEdit::Url { start, end: p.position().byte_index(), url: u.to_string(), whole: true, fetch, tested })
            }
            T::QuotedString(s) if after_import || block.into_image(here, at.as_deref()) => {
                edits.push(CssEdit::Url { start, end: p.position().byte_index(), url: s.to_string(), whole: false, fetch, tested })
            }
            T::Function(ref name) if name.eq_ignore_ascii_case("var") && block.into_image(here, at.as_deref()) => {
                // Going into an image, a name whose value is also text reads
                // its shadow; the fallback is walked as the rest of the image.
                p.parse_nested_block(|p| {
                    let state = p.state();
                    p.skip_whitespace();
                    let start = p.position().byte_index();
                    match p.next().cloned() {
                        Ok(T::Ident(name)) if block.message.both.contains(&*name) => {
                            edits.push(CssEdit::Name { start, end: p.position().byte_index(), name: name.to_string() })
                        }
                        _ => p.reset(&state),
                    }
                    css_walk(p, nested, here, at.as_deref(), inner_block, edits)
                })?;
            }
            T::Function(name) if name.eq_ignore_ascii_case("url") || name.eq_ignore_ascii_case("src") => {
                // `url("…")` and `src("…")`: the first string is the URL;
                // anything after it is a modifier the browser ignores here.
                let url = p.parse_nested_block(|p| {
                    let mut url = String::new();
                    while let Ok(t) = p.next() {
                        if let T::QuotedString(s) = t {
                            if url.is_empty() {
                                url = s.to_string();
                            }
                        }
                    }
                    Ok::<_, cssparser::ParseError<()>>(url)
                })?;
                edits.push(CssEdit::Url { start, end: p.position().byte_index(), url, whole: true, fetch, tested });
            }
            T::Function(name) => {
                // Strings stand for URLs in image-set(), image() and
                // cross-fade(), and in what they nest (a `var()` fallback),
                // except a `type("image/png")`.
                let lower = name.to_ascii_lowercase();
                let inner = if lower.contains("image") || lower.contains("cross-fade") {
                    Strings::Image
                } else if lower == "type" {
                    Strings::Text
                } else {
                    here
                };
                p.parse_nested_block(|p| css_walk(p, nested, inner, at.as_deref(), inner_block, edits))?;
            }
            T::CurlyBracketBlock if step == Step::Block => {
                // A rule's `{…}`, which ends whatever its prelude began.
                shadowed = None;
                custom = None;
                let prelude = p.slice(rules.start..from);
                match registration(prelude) {
                    Some(name) if strings == Strings::Text => {
                        register(p, rules.start.byte_index(), &name, list.registers(), block, edits)?
                    }
                    _ => {
                        // Its declarations, for the boxes its prelude picks.
                        let (class, fonts) = rule_class(prelude, block.class);
                        let inner = Block { message: block.message, class, fonts: block.fonts || fonts };
                        p.parse_nested_block(|p| css_walk(p, list.inside(prelude), strings, None, &inner, edits))?;
                    }
                }
                rules.ended(p.position());
            }
            // A custom property's `{…}` value, or a block in a value.
            T::CurlyBracketBlock | T::ParenthesisBlock | T::SquareBracketBlock => {
                p.parse_nested_block(|p| css_walk(p, nested, here, at.as_deref(), inner_block, edits))?;
            }
            _ => {}
        }
    }
}

/// The custom property an `@property` rule with this prelude registers.
fn registration(prelude: &str) -> Option<String> {
    use cssparser::Token as T;
    let mut p = cssparser::Parser::new(prelude);
    if !matches!(p.next(), Ok(T::AtKeyword(k)) if k.eq_ignore_ascii_case("property")) {
        return None;
    }
    let name = match p.next() {
        Ok(T::Ident(n)) if n.starts_with("--") => n.to_string(),
        _ => return None,
    };
    p.is_exhausted().then_some(name)
}

/// A stylesheet's rules as [`css_urls`] reads them ([`css_rules`]).
#[doc(hidden)]
#[derive(Debug, Default)]
pub struct CssRules {
    /// The byte range of each top-level rule, one a browser drops whole
    /// included.
    pub top: Vec<(usize, usize)>,
    /// The name of each `@property` rule that registers, with where its
    /// prelude starts, in order.
    pub registers: Vec<(String, usize)>,
}

/// A stylesheet's rules as [`css_urls`] reads them, for checking [`Rules`]
/// against a browser (`check/rule-lists.mjs`).
#[doc(hidden)]
pub fn css_rules(css: &str) -> CssRules {
    let mut rules = CssRules::default();
    let _ = rules_walk(&mut cssparser::Parser::new(css), List::Sheet, &mut rules.top, &mut rules.registers);
    rules
}

/// [`css_rules`] for the `list` `p` walks; `top` gets its rules' ranges.
fn rules_walk<'i>(
    p: &mut cssparser::Parser<'i>,
    list: List,
    top: &mut Vec<(usize, usize)>,
    registers: &mut Vec<(String, usize)>,
) -> Result<(), cssparser::ParseError<()>> {
    let mut rules = Rules::new(list, p.position());
    loop {
        let from = p.position();
        let begin = rules.start;
        let Ok(tok) = p.next_including_whitespace_and_comments().cloned() else {
            if rules.item != Item::Between {
                top.push((begin.byte_index(), p.position().byte_index()));
            }
            return Ok(());
        };
        match rules.step(&tok, p.position()) {
            Step::End => top.push((begin.byte_index(), p.position().byte_index())),
            Step::Block => {
                let prelude = p.slice(begin..from);
                if let Some(name) = registration(prelude).filter(|_| list.registers()) {
                    registers.push((name, begin.byte_index()));
                }
                p.parse_nested_block(|p| rules_walk(p, list.inside(prelude), &mut Vec::new(), registers))?;
                rules.ended(p.position());
                top.push((begin.byte_index(), p.position().byte_index()));
            }
            Step::Between | Step::Part => {}
        }
    }
}

/// The `{…}` of an `@property` rule for `name`, whose prelude starts at
/// byte `rule`. Its `initial-value` is what every box where `name` is unset
/// computes, so it is decided as a declaration for elements: rewritten in
/// place when only images read `name`, left as text otherwise.
///
/// When `name`'s image uses read its shadow ([`MessageVars::both`]), the
/// shadow is registered the same way just before the rule (`syntax`,
/// `inherits`, with its `initial-value`'s URLs rewritten), so that where
/// the registration stops `name` being inherited (`inherits: false`) or
/// gives it a value where none is declared, the shadow does the same, and
/// an image reads the rewritten copy of what its text would read. A rule
/// left open at the end of the stylesheet gets no copy: its last token can
/// be a string the end left open, which the copy's `}` would land in. Nor
/// does one that registers nothing where it is (not `active`: in a style
/// rule, `@font-face` and the like, [`List::registers`]).
fn register<'i>(
    p: &mut cssparser::Parser<'i>,
    rule: usize,
    name: &str,
    active: bool,
    block: &Block<'_>,
    edits: &mut Vec<CssEdit>,
) -> Result<(), cssparser::ParseError<()>> {
    let all = Block { message: block.message, class: Class::Element, fonts: false };
    let mut inside = Vec::new();
    let body = p.parse_nested_block(|p| {
        let from = p.position();
        property_walk(p, Strings::Custom, name, &all, &mut inside)?;
        while p.next_including_whitespace_and_comments().is_ok() {}
        Ok::<_, cssparser::ParseError<()>>((from, p.position()))
    })?;
    let closed = p.position().byte_index() > body.1.byte_index();
    if closed && active && block.message.both.contains(name) {
        let value = p.slice(body.0..body.1);
        let mut copy = Vec::new();
        if property_walk(&mut cssparser::Parser::new(value), Strings::Shadow, name, &all, &mut copy).is_ok() {
            let (from, to) = (body.0.byte_index(), body.1.byte_index());
            edits.push(CssEdit::Register { at: rule, name: name.to_string(), body: (from, to), edits: copy });
        }
    }
    edits.extend(inside);
    Ok(())
}

/// An `@property` rule's descriptors: `initial-value`'s is walked as a
/// value of `name` in `strings`; the others (`syntax: "*"`) hold no URL.
fn property_walk<'i>(
    p: &mut cssparser::Parser<'i>,
    strings: Strings,
    name: &str,
    block: &Block<'_>,
    edits: &mut Vec<CssEdit>,
) -> Result<(), cssparser::ParseError<()>> {
    use cssparser::Token as T;
    while !p.is_exhausted() {
        p.parse_until_after(cssparser::Delimiter::Semicolon, |p| {
            let initial = matches!(p.next(), Ok(T::Ident(d)) if d.eq_ignore_ascii_case("initial-value"))
                && matches!(p.next(), Ok(T::Colon));
            if initial {
                return css_walk(p, List::Value, strings, Some(name), block, edits);
            }
            while p.next().is_ok() {}
            Ok(())
        })?;
    }
    Ok(())
}

/// The shadow declared after `name`'s declaration, whose value is `value`,
/// starting at byte `at`. A declaration already rewritten in place is read
/// through `var()`, with its `!important`, so its URLs are counted once and
/// the shadow wins where the declaration does; any other gets its value
/// copied (`!important` and all) with the URLs rewritten. A CSS-wide
/// keyword (`inherit`, `initial`, `unset`, `revert`, `revert-layer`) is
/// copied too, even where the declaration is rewritten: it names no value
/// of its own but where to take one from, the parent's, the registration's
/// or another origin's or layer's, and there the shadow must take the
/// shadow's, not `name`'s, which can be the sender's URL as text (review
/// 4810103686). A value too deeply nested to walk gets none, which leaves
/// the images that read it unset.
fn shadow_of(name: &str, at: usize, value: &str, block: &Block<'_>) -> Option<CssEdit> {
    let end = at + value.len();
    if block.rewrites(name) && !wide_keyword(value) {
        let important = important(value);
        return Some(CssEdit::Shadow { at: end, name: name.to_string(), value: None, important, edits: Vec::new() });
    }
    let mut edits = Vec::new();
    css_walk(&mut cssparser::Parser::new(value), List::Value, Strings::Shadow, Some(name), block, &mut edits).ok()?;
    Some(CssEdit::Shadow { at: end, name: name.to_string(), value: Some((at, end)), important: false, edits })
}

/// Whether a declaration's value is a CSS-wide keyword, with or without
/// `!important`.
fn wide_keyword(value: &str) -> bool {
    use cssparser::Token as T;
    let mut p = cssparser::Parser::new(value);
    const WIDE: [&str; 5] = ["inherit", "initial", "unset", "revert", "revert-layer"];
    if !matches!(p.next(), Ok(T::Ident(k)) if WIDE.iter().any(|w| k.eq_ignore_ascii_case(w))) {
        return false;
    }
    p.is_exhausted()
        || (matches!(p.next(), Ok(T::Delim('!')))
            && matches!(p.next(), Ok(T::Ident(i)) if i.eq_ignore_ascii_case("important"))
            && p.is_exhausted())
}

/// A CSS string that is safe both in a style attribute and inside a raw
/// `<style>` element: `<` and `>` are escaped, so an unescaped URL cannot
/// close the element it sits in.
fn css_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '<' | '>' | '\u{0}'..='\u{1f}' | '\u{7f}' => {
                out.push_str(&format!("\\{:x} ", c as u32));
            }
            _ => out.push(c),
        }
    }
    out.push('"');
}

/// The CSS in `html`, as ammonia serialised it: the text of every `<style>`
/// element and the value of every `style` attribute, as byte ranges in
/// order, each with whether it is an attribute (whose `&`, `"`, `<`, `>` and
/// no-break spaces are character references). In that output a `<` outside
/// a tag is always escaped, attribute values are double-quoted with `"`
/// escaped, comments are gone and `<style>` is the only raw-text element, so
/// a plain scan finds every one.
fn style_spans(html: &str) -> Vec<(usize, usize, bool)> {
    let b = html.as_bytes();
    let mut spans = Vec::new();
    let mut i = 0;
    while let Some(lt) = html[i..].find('<').map(|k| i + k) {
        let mut j = lt + 1;
        let mut quoted = false;
        while j < b.len() && (quoted || b[j] != b'>') {
            if b[j] == b'"' {
                quoted = !quoted;
            }
            j += 1;
        }
        let tag = &html[lt + 1..j];
        let name_end = tag.find(|c: char| c.is_ascii_whitespace() || c == '/').unwrap_or(tag.len());
        if !tag.starts_with('/') {
            // name="value" pairs after the tag's name.
            let mut k = name_end;
            let t = tag.as_bytes();
            while k < t.len() {
                while k < t.len() && (t[k].is_ascii_whitespace() || t[k] == b'/') {
                    k += 1;
                }
                let n0 = k;
                while k < t.len() && !t[k].is_ascii_whitespace() && t[k] != b'=' && t[k] != b'/' {
                    k += 1;
                }
                let name = &tag[n0..k];
                if k + 1 < t.len() && t[k] == b'=' && t[k + 1] == b'"' {
                    let v0 = k + 2;
                    let v1 = tag[v0..].find('"').map_or(t.len(), |e| v0 + e);
                    if name.eq_ignore_ascii_case("style") {
                        spans.push((lt + 1 + v0, lt + 1 + v1, true));
                    }
                    k = v1 + 1;
                } else if n0 == k {
                    k += 1;
                }
            }
        }
        if !tag[..name_end].eq_ignore_ascii_case("style") || j >= b.len() {
            i = j.min(b.len());
            continue;
        }
        let body = j + 1;
        let close = html[body..].find("</style>").map(|k| body + k).unwrap_or(html.len());
        spans.push((body, close, false));
        i = close;
    }
    spans
}

/// An attribute value as html5ever serialises it, and back.
fn attr_text(v: &str) -> Cow<'_, str> {
    if !v.contains('&') {
        return Cow::Borrowed(v);
    }
    Cow::Owned(v.replace("&quot;", "\"").replace("&nbsp;", "\u{a0}").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&"))
}

fn attr_value(v: &str) -> String {
    v.replace('&', "&amp;").replace('\u{a0}', "&nbsp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `html` with each of `spans`' CSS passed through `f`, with whether it is
/// a stylesheet.
fn restyle(html: &str, spans: &[(usize, usize, bool)], f: &dyn Fn(&str, bool) -> String) -> String {
    let mut out = String::with_capacity(html.len());
    let mut at = 0;
    for &(start, end, attr) in spans {
        out.push_str(&html[at..start]);
        let css = &html[start..end];
        if attr {
            let text = attr_text(css);
            let to = f(&text, false);
            if to == *text {
                out.push_str(css);
            } else {
                out.push_str(&attr_value(&to));
            }
        } else {
            out.push_str(&f(css, true));
        }
        at = end;
    }
    out.push_str(&html[at..]);
    out
}

/// ammonia, configured for mail: layout tables, inline styles and `<style>`
/// blocks kept, scripts, handlers, forms, frames and `javascript:` dropped;
/// `cid:` images inlined as data URLs; remote images blank until loaded,
/// CSS `url()` included.
pub fn sanitise(o: &Opened, load: bool, remote: Remote) -> Sanitised {
    let html = o.html.as_deref().unwrap_or("");
    // One copy of each inlined image's data URL, shared by the attribute
    // callback and the style-block pass.
    let inline: Arc<HashMap<String, String>> =
        Arc::new(o.inline.iter().map(|(k, (t, b))| (k.clone(), data_url(t, b))).collect());
    let blocked = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(AtomicUsize::new(0));
    let (b2, s2) = (blocked.clone(), seen.clone());
    let inline2 = inline.clone();
    let mut builder = ammonia::Builder::default();
    builder
        .add_tags(["style", "center", "font"])
        .rm_clean_content_tags(["style"])
        .add_clean_content_tags(["title", "iframe", "noscript", "template", "object"])
        .add_generic_attributes([
            "style", "class", "dir", "align", "valign", "width", "height", "bgcolor", "role",
        ])
        .add_tag_attributes("table", ["cellpadding", "cellspacing", "border"])
        .add_tag_attributes("font", ["color", "face", "size"])
        .add_url_schemes(["cid"])
        .link_rel(Some("noopener noreferrer"))
        .set_tag_attribute_value("a", "target", "_blank")
        .attribute_filter(move |el, attr, value| {
            if el != "img" || attr != "src" {
                return Some(value.into());
            }
            if let Some(cid) = value.strip_prefix("cid:") {
                return inline2.get(cid).map(|u| u.clone().into());
            }
            if value.starts_with("http://") || value.starts_with("https://") {
                s2.fetch_add(1, Ordering::Relaxed);
                if !load {
                    b2.fetch_add(1, Ordering::Relaxed);
                    return Some(BLOCKED.into());
                }
                if remote == Remote::StoreProxy {
                    if let Some(name) = value.strip_prefix(REMOTE_PREFIX) {
                        return Some(format!("store/remote/{name}").into());
                    }
                }
                return Some(value.into());
            }
            Some(value.into())
        });
    let clean = builder.clean(html).to_string();
    // Style attributes are rewritten here rather than in the attribute
    // filter, with the style blocks: a custom property set in one can be put
    // into an image in another, so all of them are read first.
    let spans = style_spans(&clean);
    let mut vars = VarUses::default();
    for &(start, end, attr) in &spans {
        let css = &clean[start..end];
        vars.scan(&if attr { attr_text(css) } else { Cow::Borrowed(css) }, !attr);
    }
    let vars = vars.close();
    // One for the message: a condition in one style block compares values
    // declared in another.
    let nothing = Nothing::default();
    let clean = restyle(&clean, &spans, &|css, sheet| {
        css_urls_in(css, sheet, &vars, &nothing, &|u| css_url(u, load, remote, &inline, &blocked, &seen))
    });
    Sanitised {
        html: clean,
        blocked: blocked.load(Ordering::Relaxed),
        remote: seen.load(Ordering::Relaxed),
        via: remote,
    }
}

/// The page shown in the sandboxed frame: the sanitised HTML on a white
/// sheet, with a policy that loads nothing but images (and only inline ones
/// until "Load images").
///
/// `proxy` is the absolute URL `store/remote/` resolves to in the page,
/// for a rendering through [`Remote::StoreProxy`]: once loaded, images may
/// then come from there and nowhere else, so a URL the sanitiser could not
/// see (one CSS puts together only at computed-value time, say) is refused
/// by the browser instead of fetched from its host. With no `proxy` such a
/// rendering loads inline images only. A [`Remote::Direct`] rendering
/// allows any host once loaded.
pub fn srcdoc(s: &Sanitised, loaded: bool, proxy: Option<&str>) -> String {
    let img = match (loaded, s.via, proxy) {
        (false, ..) | (true, Remote::StoreProxy, None) => "data:".to_string(),
        (true, Remote::Direct, _) => "data: http: https: *".to_string(),
        (true, Remote::StoreProxy, Some(p)) => format!("data: {}", csp_path(p)),
    };
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src {img}; style-src 'unsafe-inline'\">\
<base target=\"_blank\">\
<style>html{{background:#fff;color:#1a1a1a;color-scheme:light}}body{{margin:0;padding:16px;font:14px/1.45 'Noto Sans',sans-serif;overflow-wrap:anywhere}}</style>\
</head><body>{}</body></html>",
        s.html
    )
}

/// `url` as a CSP source expression that matches it and the paths under it:
/// no query or fragment, and the characters the policy's grammar would read
/// as separators (or that would end the attribute it sits in) escaped.
fn csp_path(url: &str) -> String {
    let url = url.split(['?', '#']).next().unwrap_or("");
    let mut out = String::with_capacity(url.len());
    for c in url.chars() {
        match c {
            ';' | ',' | '"' | '\'' | '<' | '>' | '&' => out.push_str(&format!("%{:02X}", c as u32)),
            c if c.is_ascii_whitespace() || c.is_ascii_control() => {
                out.push_str(&format!("%{:02X}", c as u32))
            }
            c => out.push(c),
        }
    }
    out
}

// ---------------------------------------------------------------- plain text

/// A paragraph of the plain view: its quote depth and its text pieces,
/// links marked.
pub struct Para {
    pub depth: usize,
    pub pieces: Vec<(String, bool)>,
}

pub fn plain_paras(text: &str) -> Vec<Para> {
    text.split('\n')
        .map(|line| {
            let mut depth = 0;
            let mut rest = line;
            while let Some(r) = rest.trim_start_matches(' ').strip_prefix('>') {
                depth += 1;
                rest = r;
            }
            let rest = if depth > 0 { rest.strip_prefix(' ').unwrap_or(rest) } else { rest };
            Para { depth, pieces: links(rest) }
        })
        .collect()
}

fn links(s: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(i) = ["https://", "http://", "mailto:"].iter().filter_map(|p| rest.find(p)).min() {
        if i > 0 {
            out.push((rest[..i].to_string(), false));
        }
        let end = rest[i..]
            .find(|c: char| c.is_whitespace() || c == '<' || c == '>' || c == '"')
            .map_or(rest.len(), |e| i + e);
        let mut url = &rest[i..end];
        while url.ends_with(['.', ',', ')', ';', ':', '!', '?']) {
            url = &url[..url.len() - 1];
        }
        out.push((url.to_string(), true));
        rest = &rest[i + url.len()..];
    }
    if !rest.is_empty() || out.is_empty() {
        out.push((rest.to_string(), false));
    }
    out
}

// ---------------------------------------------------------------- formats

pub const fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// (year, month, day, hour, minute) in UTC.
pub fn civil(ts: i64) -> (i64, u32, u32, u32, u32) {
    let days = ts.div_euclid(86_400);
    let secs = ts.rem_euclid(86_400);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d, (secs / 3600) as u32, (secs % 3600 / 60) as u32)
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// The row's date: `14:05` today, `Nov 26` this year, `2025-03-01` before.
pub fn row_date(ts: i64, lang: Lang) -> String {
    let (y, m, d, h, mi) = civil(ts);
    let (ny, nm, nd, _, _) = civil(NOW);
    if (y, m, d) == (ny, nm, nd) {
        format!("{h:02}:{mi:02}")
    } else if y == ny {
        match lang {
            Lang::En => format!("{} {d}", MONTHS[m as usize - 1]),
            Lang::Ja => format!("{m}月{d}日"),
        }
    } else {
        format!("{y}-{m:02}-{d:02}")
    }
}

/// The header's date and time.
pub fn long_date(ts: i64, lang: Lang) -> String {
    let (y, m, d, h, mi) = civil(ts);
    match lang {
        Lang::En => format!("{} {d}, {y}, {h:02}:{mi:02}", MONTHS[m as usize - 1]),
        Lang::Ja => format!("{y}年{m}月{d}日 {h}:{mi:02}"),
    }
}

/// Thousands grouped with a comma, the same in en-US and ja-JP.
pub fn number(n: usize) -> String {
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

/// `1.2 MB`, `340 KB`, `812 B` (binary units).
pub fn size(n: usize) -> String {
    if n >= 1 << 20 {
        format!("{:.1} MB", n as f64 / (1 << 20) as f64)
    } else if n >= 1 << 10 {
        format!("{} KB", (n as f64 / 1024.0).round() as usize)
    } else {
        format!("{n} B")
    }
}

/// The first letters of the first two words of the name, else of the address.
pub fn initials(p: &Person) -> String {
    let first = |w: &str| w.chars().find(|c| c.is_alphanumeric()).into_iter().flat_map(char::to_uppercase);
    if p.name.is_empty() {
        words(&p.addr).iter().take(2).flat_map(|w| first(w).collect::<Vec<_>>()).collect()
    } else {
        p.name.split_whitespace().take(2).flat_map(|w| first(w).collect::<Vec<_>>()).collect()
    }
}

/// `hsl(crc32(lowercased address) mod 360, 45 %, 42 %)`.
pub fn avatar_hue(p: &Person) -> u32 {
    crc32fast::hash(p.addr.to_lowercase().as_bytes()) % 360
}

pub fn avatar_color(p: &Person) -> String {
    format!("hsl({}, 45%, 42%)", avatar_hue(p))
}

// ---------------------------------------------------------------- composer

/// What a reply starts with (SPEC §5).
pub struct Reply {
    pub to: String,
    pub subject: String,
    pub body: String,
}

pub fn reply(o: &Opened, lang: Lang, wrote: impl Fn(&str, &str) -> String) -> Reply {
    let to = if o.from.name.is_empty() {
        o.from.addr.clone()
    } else {
        format!("{} <{}>", o.from.name, o.from.addr)
    };
    let quoted: Vec<String> =
        o.text.trim_end_matches('\n').split('\n').map(|l| format!("> {l}")).collect();
    Reply {
        to,
        subject: format!("Re: {}", clean_subject(&o.subject)),
        body: format!("\n{}\n{}", wrote(&long_date(o.date, lang), o.from.display()), quoted.join("\n")),
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ToError {
    Required,
    Invalid(String),
}

/// `name <local@domain>` or `local@domain`, with a dot in the domain.
pub fn parse_address(entry: &str) -> Option<(String, String)> {
    let e = entry.trim();
    let (name, addr) = match (e.rfind('<'), e.ends_with('>')) {
        (Some(i), true) => (e[..i].trim().trim_matches('"').to_string(), &e[i + 1..e.len() - 1]),
        (None, false) => (String::new(), e),
        _ => return None,
    };
    let (local, domain) = addr.split_once('@')?;
    let ok = |s: &str| !s.is_empty() && !s.chars().any(|c| c.is_whitespace() || "<>@,;\"()[]\\".contains(c));
    let domain_ok = ok(domain) && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.');
    (ok(local) && domain_ok).then(|| (name, addr.to_string()))
}

pub fn check_to(to: &str) -> Option<ToError> {
    let entries: Vec<&str> = to.split(',').map(str::trim).filter(|e| !e.is_empty()).collect();
    if entries.is_empty() {
        return Some(ToError::Required);
    }
    entries
        .into_iter()
        .find(|e| parse_address(e).is_none())
        .map(|e| ToError::Invalid(e.to_string()))
}

pub const SUBJECT_MAX: usize = 200;
pub const BODY_MAX: usize = 100_000;

pub fn subject_too_long(s: &str) -> bool {
    s.chars().count() > SUBJECT_MAX
}

pub fn body_too_long(s: &str) -> bool {
    s.chars().count() > BODY_MAX
}

fn addresses(s: &str) -> Vec<(String, String)> {
    s.split(',').map(str::trim).filter(|e| !e.is_empty()).filter_map(parse_address).collect()
}

fn bare(id: &str) -> &str {
    id.trim().trim_start_matches('<').trim_end_matches('>')
}

/// The draft as RFC 5322 bytes (mail-builder: UTF-8, quoted-printable where
/// needed), replying to `orig`.
pub fn draft(orig: &Msg, n: usize, to: &str, cc: &str, subject: &str, body: &str) -> Vec<u8> {
    use mail_builder::MessageBuilder;
    use mail_builder::headers::address::Address;
    let list = |v: Vec<(String, String)>| {
        Address::new_list(
            v.into_iter()
                .map(|(n, a)| if n.is_empty() { Address::new_address(None::<String>, a) } else { Address::new_address(Some(n), a) })
                .collect(),
        )
    };
    let mut refs: Vec<String> = orig.refs.iter().map(|r| bare(r).to_string()).collect();
    refs.push(bare(&orig.mid).to_string());
    let mut b = MessageBuilder::new()
        .message_id(format!("draft-{n}.{NOW}@example.com"))
        .from((ME_NAME, ME_ADDR))
        .to(list(addresses(to)))
        .subject(subject.to_string())
        .in_reply_to(bare(&orig.mid).to_string())
        .references(refs)
        .date(NOW)
        .text_body(body.replace('\n', "\r\n"));
    let cc = addresses(cc);
    if !cc.is_empty() {
        b = b.cc(list(cc));
    }
    b.write_to_vec().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subjects() {
        assert_eq!(clean_subject("Re: RE:Fwd : hi"), "hi");
        assert_eq!(clean_subject("  plain"), "  plain");
        assert_eq!(clean_subject("Fwd: AW: x"), "x");
    }

    #[test]
    fn dates() {
        assert_eq!(civil(NOW), (2026, 11, 27, 12, 0));
        assert_eq!(row_date(NOW - 3600, Lang::En), "11:00");
        assert_eq!(row_date(NOW - 86_400, Lang::Ja), "11月26日");
        assert_eq!(row_date(days_from_civil(2025, 3, 1) * 86_400, Lang::En), "2025-03-01");
    }

    #[test]
    fn addresses() {
        assert_eq!(check_to(""), Some(ToError::Required));
        assert_eq!(check_to("Nia Mensah <nia@example.org>"), None);
        assert_eq!(check_to("a@b"), Some(ToError::Invalid("a@b".into())));
        assert_eq!(check_to("x@y.z, nope"), Some(ToError::Invalid("nope".into())));
    }

    #[test]
    fn text() {
        assert_eq!(html_text("<html><head><title>T</title><style>p{}</style></head><body><p>a &gt; b</p><br>c</body>"), "a > b\nc");
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(number(6099), "6,099");
        assert_eq!(size(1_258_291), "1.2 MB");
    }

    fn names(list: &[&str]) -> HashSet<String> {
        list.iter().map(|n| n.to_string()).collect()
    }

    fn steps() -> usize {
        PREFIX_STEPS.with(|c| c.replace(0))
    }

    #[test]
    fn the_shadow_prefix_is_the_first_no_name_starts_with() {
        assert_eq!(shadow_prefix(&names(&[])), "--mail-image");
        assert_eq!(shadow_prefix(&names(&["--v", "--mail-imag"])), "--mail-image");
        assert_eq!(shadow_prefix(&names(&["--mail-image--v"])), "--mail-image1");
        assert_eq!(shadow_prefix(&names(&["--mail-image0"])), "--mail-image1");
        assert_eq!(shadow_prefix(&names(&["--mail-image--v", "--mail-image1x"])), "--mail-image2");
        // `--mail-image12` starts with `--mail-image1` too.
        assert_eq!(shadow_prefix(&names(&["--mail-image12", "--mail-image2"])), "--mail-image3");
        assert_eq!(shadow_prefix(&names(&["--mail-image99999999999999999999999", "--mail-image1"])), "--mail-image2");
    }

    #[test]
    fn many_colliding_names_cost_one_look_each() {
        // Review 4809446976: each candidate rescanned every name.
        let n = 3000;
        let list: HashSet<String> =
            std::iter::once("--mail-image--v".to_string()).chain((1..=n).map(|i| format!("--mail-image{i}--v"))).collect();
        steps();
        assert_eq!(shadow_prefix(&list), format!("--mail-image{}", n + 1));
        let took = steps();
        // A look per name, per digit after `--mail-image` and per candidate.
        assert!(took <= 10 * n, "{took} steps for {n} names");
    }

    #[test]
    fn a_message_with_no_shadow_picks_no_prefix() {
        let css: String = (1..=3000)
            .map(|i| format!(".a{i} {{ --mail-image{i}--v: \"Label\"; content: var(--mail-image{i}--v); }}\n"))
            .collect();
        steps();
        assert_eq!(css_urls(&css, &|u| Some(u.to_string())), css);
        assert_eq!(steps(), 0);
        // With one shadow, the colliding names are looked at once each.
        let css = format!(
            "{css}.hero::before {{ --v: \"http://h/a.png\"; content: var(--v); background-image: image-set(var(--v)); }}"
        );
        let out = css_urls(&css, &|u| Some(u.to_string()));
        assert!(out.contains("--mail-image3001--v: \"http://h/a.png\""), "{}", &out[out.len() - 200..]);
        let took = steps();
        assert!(took <= 10 * 3000, "{took} steps");
    }
}
