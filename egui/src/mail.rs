//! The mail store (SPEC §1, §3, §4, §5): reading `.eml` files or mbox,
//! conversations, the search index, body text, sanitising and drafts. No UI here.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use mail_parser::{MessageParser, MessagePart};

pub const FOLDERS: [&str; 4] = ["Inbox", "Sent", "Archive", "Drafts"];
pub const INBOX: usize = 0;
pub const ARCHIVE: usize = 2;
pub const DRAFTS: usize = 3;
/// The corpus's "now", 2026-11-27T12:00:00Z (SPEC §1): never the clock.
pub const NOW: i64 = 1_795_780_800;
pub const ME: (&str, &str) = ("Ada Okafor", "ada@example.com");
const WEIGHT: [u32; 3] = [4, 2, 1]; // subject, sender, body

#[derive(Clone, Debug, Default)]
#[cfg_attr(target_arch = "wasm32", derive(serde::Serialize, serde::Deserialize))]
pub struct Person {
    pub name: String,
    pub addr: String,
}

impl Person {
    pub fn shown(&self) -> &str {
        if self.name.is_empty() { &self.addr } else { &self.name }
    }
}

/// One message's list and search data. The body is parsed again when it is opened.
#[cfg_attr(target_arch = "wasm32", derive(serde::Serialize, serde::Deserialize))]
pub struct Msg {
    pub folder: usize,
    pub file: String,
    pub mid: String,
    pub root: String,
    pub refs: Vec<String>,
    pub subject: String,
    pub from: Person,
    pub to: Vec<Person>,
    pub cc: Vec<Person>,
    pub date: i64,
    pub snippet: String,
    pub attachments: bool,
    pub seen: bool,
    pub flagged: bool,
    // The web worker hands the bytes over apart from the index (`wire`).
    #[cfg_attr(target_arch = "wasm32", serde(skip))]
    pub raw: Raw,
    words: [Box<[u32]>; 3],
}

/// Where a message's bytes are: a file (native), memory of their own (drafts), or a range of
/// the buffer the web worker handed over with the whole store.
#[derive(Clone)]
pub enum Raw {
    File(std::path::PathBuf),
    Bytes(Arc<[u8]>),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Shared(Arc<Vec<u8>>, Range<usize>),
}

impl Default for Raw {
    fn default() -> Raw {
        Raw::Bytes(Arc::from([]))
    }
}

impl Raw {
    pub fn bytes(&self) -> Vec<u8> {
        match self {
            Raw::File(p) => std::fs::read(p).unwrap_or_default(),
            Raw::Bytes(b) => b.to_vec(),
            Raw::Shared(b, r) => b[r.clone()].to_vec(),
        }
    }
}

#[cfg_attr(target_arch = "wasm32", derive(serde::Serialize, serde::Deserialize))]
pub struct Conv {
    pub root: String,
    pub msgs: Vec<usize>,
}

/// A list row: one conversation in a folder.
#[derive(Clone, Debug)]
pub struct Row {
    pub conv: usize,
    pub newest: usize,
    pub score: u32,
}

#[cfg_attr(target_arch = "wasm32", derive(serde::Serialize, serde::Deserialize))]
pub struct Store {
    pub msgs: Vec<Msg>,
    pub convs: Vec<Conv>,
    conv_of: Vec<usize>,
    by_root: HashMap<String, usize>,
    vocab: Vec<Box<str>>,
}

// ---------------------------------------------------------------- words

/// A word is a maximal run of letters and digits (SPEC §3), lowercased.
pub fn words(text: &str) -> impl Iterator<Item = (usize, usize, String)> + '_ {
    let mut it = text.char_indices().peekable();
    std::iter::from_fn(move || {
        while let Some(&(_, c)) = it.peek() {
            if c.is_alphanumeric() {
                break;
            }
            it.next();
        }
        let (start, _) = *it.peek()?;
        let mut end = start;
        while let Some(&(i, c)) = it.peek() {
            if !c.is_alphanumeric() {
                break;
            }
            end = i + c.len_utf8();
            it.next();
        }
        Some((start, end, text[start..end].to_lowercase()))
    })
}

/// Han, Hiragana, Katakana and their halfwidth forms match as substrings.
fn is_cjk(word: &str) -> bool {
    word.chars().all(|c| {
        matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF66..=0xFF9F)
    })
}

fn word_matches(q: &str, w: &str, last: bool) -> bool {
    if is_cjk(q) {
        w.contains(q)
    } else if last {
        w.starts_with(q)
    } else {
        w == q
    }
}

/// The vocabulary ids one query word matches.
enum Matcher {
    Range(u32, u32),
    Set(Vec<u32>),
}

impl Matcher {
    fn hits(&self, field: &[u32]) -> bool {
        match self {
            Matcher::Range(lo, hi) => {
                let at = field.partition_point(|x| x < lo);
                at < field.len() && field[at] < *hi
            }
            Matcher::Set(set) => field.iter().any(|id| set.binary_search(id).is_ok()),
        }
    }
}

#[derive(Default)]
pub struct Query {
    pub words: Vec<String>,
    matchers: Vec<Matcher>,
}

impl Query {
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Byte ranges of `text` to highlight: the whole word, or the typed prefix of the last one.
    pub fn marks(&self, text: &str) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        for (start, end, w) in words(text) {
            for (i, q) in self.words.iter().enumerate() {
                let last = i + 1 == self.words.len();
                if !word_matches(q, &w, last) {
                    continue;
                }
                // Lowercasing keeps lengths for the corpus's scripts; map by chars to be safe.
                let orig = &text[start..end];
                let (from, len) = if is_cjk(q) {
                    (w[..w.find(q.as_str()).unwrap_or(0)].chars().count(), q.chars().count())
                } else if last {
                    (0, q.chars().count())
                } else {
                    (0, orig.chars().count())
                };
                let byte = |n: usize| orig.char_indices().nth(n).map_or(orig.len(), |(b, _)| b);
                out.push(start + byte(from)..start + byte(from + len));
                break;
            }
        }
        out
    }
}

// ---------------------------------------------------------------- parsing

fn is_attachment(part: &MessagePart) -> bool {
    part.content_disposition().is_some_and(|d| d.ctype().eq_ignore_ascii_case("attachment"))
}

fn is_type(part: &MessagePart, ty: &str, sub: &str) -> bool {
    match part.content_type() {
        Some(ct) => ct.ctype().eq_ignore_ascii_case(ty) && ct.subtype().is_some_and(|s| s.eq_ignore_ascii_case(sub)),
        None => ty == "text" && sub == "plain",
    }
}

fn people(list: Option<mail_parser::AddressList>) -> Vec<Person> {
    list.map(|l| {
        l.mailboxes()
            .map(|m| Person { name: m.name().unwrap_or("").to_string(), addr: m.address().unwrap_or("").to_string() })
            .collect()
    })
    .unwrap_or_default()
}

fn bracket(id: &str) -> String {
    format!("<{id}>")
}

/// The first `text/plain` part that is not an attachment, else the text of the first HTML part.
pub fn body_text(msg: &mail_parser::Message) -> String {
    let mut html = None;
    for part in msg.root().parts() {
        if part.is_multipart() || is_attachment(&part) {
            continue;
        }
        if is_type(&part, "text", "plain") {
            return part.text().unwrap_or_default().replace("\r\n", "\n");
        }
        if html.is_none() && is_type(&part, "text", "html") {
            html = part.text().map(|t| t.into_owned());
        }
    }
    html.map(|h| html_text(&h)).unwrap_or_default()
}

/// The first 140 characters of the text, quotes and the "On … wrote:" line left out.
pub fn snippet(text: &str) -> String {
    let kept: Vec<&str> = text
        .lines()
        .filter(|l| {
            let t = l.trim();
            !l.trim_start().starts_with('>') && !(t.starts_with("On ") && t.ends_with(" wrote:"))
        })
        .collect();
    kept.join(" ").split_whitespace().collect::<Vec<_>>().join(" ").chars().take(140).collect()
}

struct Parsed {
    msg: Msg,
    fields: [Vec<String>; 3],
}

/// The parse reading the store makes of each message, with the view's parser.
fn index_message(bytes: &[u8]) -> Option<mail_parser::Message<'_>> {
    parser().parse(bytes)
}

fn parse_one(folder: usize, file: String, raw: Raw, bytes: &[u8], flags: &[String]) -> Option<Parsed> {
    let m = index_message(bytes)?;
    let mid = m.message_id().map(bracket).unwrap_or_else(|| bracket(&file));
    let refs: Vec<String> = m.references().map(|l| l.iter().map(bracket).collect()).unwrap_or_default();
    let irt = m.in_reply_to().and_then(|l| l.iter().next().map(bracket));
    let root = refs.first().cloned().or(irt).unwrap_or_else(|| mid.clone());
    let subject = m.subject().unwrap_or("").to_string();
    let from = people(m.from()).into_iter().next().unwrap_or_default();
    let text = body_text(&m);
    let attachments = m.root().parts().any(|p| !p.is_multipart() && is_attachment(&p));
    let fields = [
        words(&subject).map(|w| w.2).collect(),
        words(&format!("{} {}", from.name, from.addr)).map(|w| w.2).collect(),
        words(&text).map(|w| w.2).collect(),
    ];
    let msg = Msg {
        folder,
        file,
        mid,
        root,
        refs,
        subject,
        from,
        to: people(m.to()),
        cc: people(m.cc()),
        date: m.date().map(|d| d.to_timestamp()).unwrap_or(0),
        snippet: snippet(&text),
        attachments,
        seen: flags.iter().any(|f| f == "seen"),
        flagged: flags.iter().any(|f| f == "flagged"),
        raw,
        words: Default::default(),
    };
    Some(Parsed { msg, fields })
}

/// One message to read: folder, file name, where the bytes are, the bytes.
pub struct Input {
    pub folder: usize,
    pub file: String,
    pub raw: Raw,
}

pub type Flags = HashMap<String, Vec<String>>;

pub fn parse_flags(json: &[u8]) -> Flags {
    serde_json::from_slice(json).unwrap_or_default()
}

impl Store {
    /// Reads the `.eml` files of a store directory (native), in parallel.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_dir(dir: &std::path::Path) -> Store {
        let flags = parse_flags(&std::fs::read(dir.join("flags.json")).unwrap_or_default());
        let mut inputs = Vec::new();
        for (f, name) in FOLDERS.iter().enumerate() {
            let mut files: Vec<_> = std::fs::read_dir(dir.join(name))
                .map(|d| d.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
                .unwrap_or_default();
            files.retain(|n: &String| n.ends_with(".eml"));
            files.sort();
            for n in files {
                inputs.push(Input { folder: f, file: format!("{name}/{n}"), raw: Raw::File(dir.join(name).join(&n)) });
            }
        }
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(16);
        let chunk = inputs.len().div_ceil(threads).max(1);
        let parsed: Vec<Parsed> = std::thread::scope(|s| {
            let jobs: Vec<_> = inputs
                .chunks(chunk)
                .map(|part| {
                    let flags = &flags;
                    s.spawn(move || {
                        part.iter()
                            .filter_map(|i| {
                                let Raw::File(p) = &i.raw else { return None };
                                let bytes = std::fs::read(p).ok()?;
                                let fl = flags.get(&i.file).map(Vec::as_slice).unwrap_or(&[]);
                                parse_one(i.folder, i.file.clone(), i.raw.clone(), &bytes, fl)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter().flat_map(|j| j.join().unwrap_or_default()).collect()
        });
        Store::build(parsed)
    }

    /// Reads one mbox per folder (web): message k of `Inbox.mbox` is `Inbox/{k:05}.eml`.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn open_mbox(mboxes: &[Vec<u8>; 4], flags: &Flags) -> Store {
        let mut parsed = Vec::new();
        for (f, mbox) in mboxes.iter().enumerate() {
            let it = mail_parser::mailbox::mbox::MessageIterator::new(&mbox[..]);
            for (k, m) in it.filter_map(Result::ok).enumerate() {
                let file = format!("{}/{:05}.eml", FOLDERS[f], k + 1);
                let bytes: Arc<[u8]> = m.unwrap_contents().into();
                let fl = flags.get(&file).map(Vec::as_slice).unwrap_or(&[]);
                if let Some(p) = parse_one(f, file, Raw::Bytes(bytes.clone()), &bytes, fl) {
                    parsed.push(p);
                }
            }
        }
        Store::build(parsed)
    }

    fn build(parsed: Vec<Parsed>) -> Store {
        let mut set: HashSet<&str> = HashSet::new();
        for p in &parsed {
            for f in &p.fields {
                set.extend(f.iter().map(String::as_str));
            }
        }
        let mut vocab: Vec<Box<str>> = set.into_iter().map(Box::from).collect();
        vocab.sort_unstable();
        let mut msgs = Vec::with_capacity(parsed.len());
        for Parsed { mut msg, fields } in parsed {
            msg.words = fields.map(|f| {
                let mut ids: Vec<u32> =
                    f.iter().map(|w| vocab.binary_search_by(|v| (**v).cmp(w.as_str())).unwrap_or(0) as u32).collect();
                ids.sort_unstable();
                ids.dedup();
                ids.into_boxed_slice()
            });
            msgs.push(msg);
        }
        let mut store = Store { msgs, convs: Vec::new(), conv_of: Vec::new(), by_root: HashMap::new(), vocab };
        for i in 0..store.msgs.len() {
            store.thread(i);
        }
        store
    }

    fn thread(&mut self, i: usize) {
        let root = self.msgs[i].root.clone();
        let c = *self.by_root.entry(root.clone()).or_insert_with(|| {
            self.convs.push(Conv { root, msgs: Vec::new() });
            self.convs.len() - 1
        });
        self.convs[c].msgs.push(i);
        self.conv_of.push(c);
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn conv_of(&self, msg: usize) -> usize {
        self.conv_of[msg]
    }

    pub fn query(&self, text: &str) -> Query {
        let qw: Vec<String> = words(text).map(|w| w.2).collect();
        let n = qw.len();
        let matchers = qw
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let last = i + 1 == n;
                if is_cjk(q) {
                    Matcher::Set((0..self.vocab.len() as u32).filter(|&id| self.vocab[id as usize].contains(q.as_str())).collect())
                } else {
                    let lo = self.vocab.partition_point(|v| &**v < q.as_str());
                    let hi = if last {
                        lo + self.vocab[lo..].partition_point(|v| v.starts_with(q.as_str()))
                    } else {
                        lo + usize::from(self.vocab.get(lo).is_some_and(|v| **v == *q))
                    };
                    Matcher::Range(lo as u32, hi as u32)
                }
            })
            .collect();
        Query { words: qw, matchers }
    }

    /// The message's score, or None when some query word matches none of its fields.
    fn score(&self, m: &Msg, q: &Query) -> Option<u32> {
        let mut total = 0;
        for mt in &q.matchers {
            let best = (0..3).filter(|&f| mt.hits(&m.words[f])).map(|f| WEIGHT[f]).max()?;
            total += best;
        }
        Some(total)
    }

    /// The folder's conversations, newest first, ties by conversation id; ranked when searching.
    pub fn rows(&self, folder: usize, q: &Query) -> Vec<Row> {
        let mut rows = Vec::new();
        for (c, conv) in self.convs.iter().enumerate() {
            let mut newest: Option<usize> = None;
            let mut score: Option<u32> = None;
            for &i in &conv.msgs {
                let m = &self.msgs[i];
                if m.folder != folder {
                    continue;
                }
                if newest.is_none_or(|n| (m.date, &m.mid) > (self.msgs[n].date, &self.msgs[n].mid)) {
                    newest = Some(i);
                }
                if !q.is_empty()
                    && let Some(s) = self.score(m, q)
                {
                    score = Some(score.map_or(s, |b: u32| b.max(s)));
                }
            }
            let Some(newest) = newest else { continue };
            if q.is_empty() || score.is_some() {
                rows.push(Row { conv: c, newest, score: score.unwrap_or(0) });
            }
        }
        rows.sort_by(|a, b| {
            let (ma, mb) = (&self.msgs[a.newest], &self.msgs[b.newest]);
            b.score
                .cmp(&a.score)
                .then(mb.date.cmp(&ma.date))
                .then_with(|| self.convs[a.conv].root.cmp(&self.convs[b.conv].root))
        });
        rows
    }

    /// Unread messages per folder; Drafts shows its total (SPEC §3).
    pub fn counts(&self) -> [usize; 4] {
        let mut out = [0; 4];
        for m in &self.msgs {
            if m.folder == DRAFTS || !m.seen {
                out[m.folder] += 1;
            }
        }
        out
    }

    pub fn row_unread(&self, r: &Row, folder: usize) -> bool {
        self.convs[r.conv].msgs.iter().any(|&i| self.msgs[i].folder == folder && !self.msgs[i].seen)
    }

    pub fn row_starred(&self, r: &Row, folder: usize) -> bool {
        self.convs[r.conv].msgs.iter().any(|&i| self.msgs[i].folder == folder && self.msgs[i].flagged)
    }

    pub fn row_attachment(&self, r: &Row) -> bool {
        self.convs[r.conv].msgs.iter().any(|&i| self.msgs[i].attachments)
    }

    /// The whole conversation, every folder's messages, oldest first.
    pub fn thread_of(&self, conv: usize) -> Vec<usize> {
        let mut v = self.convs[conv].msgs.clone();
        v.sort_by_key(|&i| (self.msgs[i].date, self.msgs[i].mid.clone()));
        v
    }

    /// Adds a saved draft to the Drafts folder (and its conversation).
    pub fn add(&mut self, folder: usize, file: String, bytes: Arc<[u8]>, raw: Raw) {
        if let Some(mut p) = parse_one(folder, file, raw, &bytes, &["seen".to_string()]) {
            // A new word is outside the vocabulary; drafts are not searched by new words, which is fine
            // for a reply quoting words the store already has.
            p.msg.words = p.fields.map(|f| {
                let mut ids: Vec<u32> =
                    f.iter().filter_map(|w| self.vocab.binary_search_by(|v| (**v).cmp(w.as_str())).ok()).map(|i| i as u32).collect();
                ids.sort_unstable();
                ids.dedup();
                ids.into_boxed_slice()
            });
            self.msgs.push(p.msg);
            self.thread(self.msgs.len() - 1);
        }
    }
}

/// The store as the web build's worker hands it to the page (FAIRNESS B11): the index with the
/// message bytes left out, in bincode, and every message's bytes end to end in one buffer, so
/// the page copies one buffer instead of parsing anything.
#[cfg(target_arch = "wasm32")]
pub mod wire {
    use super::{Raw, Store};
    use std::sync::Arc;

    /// A message's bytes where they already are: the blob is filled in one copy, sized once.
    fn bytes(r: &Raw) -> &[u8] {
        match r {
            Raw::Bytes(b) => b,
            Raw::Shared(b, r) => &b[r.clone()],
            Raw::File(_) => &[],
        }
    }

    pub fn encode(store: &Store) -> (Vec<u8>, Vec<u8>) {
        let mut blob = Vec::with_capacity(store.msgs.iter().map(|m| bytes(&m.raw).len()).sum());
        let mut ends = Vec::with_capacity(store.msgs.len());
        for m in &store.msgs {
            blob.extend_from_slice(bytes(&m.raw));
            ends.push(blob.len());
        }
        (bincode::serialize(&(store, ends)).unwrap_or_default(), blob)
    }

    pub fn decode(index: &[u8], blob: Arc<Vec<u8>>) -> Option<Store> {
        let (mut store, ends): (Store, Vec<usize>) = bincode::deserialize(index).ok()?;
        let mut start = 0;
        for (m, end) in store.msgs.iter_mut().zip(ends) {
            m.raw = Raw::Shared(blob.clone(), start..end);
            start = end;
        }
        Some(store)
    }
}

/// Removes `Re:` / `Fwd:` / `AW:` prefixes (SPEC §2), with the space around them.
pub fn strip_prefix(subject: &str) -> &str {
    let mut s = subject;
    let mut stripped = false;
    loop {
        let t = s.trim_start();
        let lower = t.get(..4.min(t.len())).unwrap_or("").to_ascii_lowercase();
        let n = ["fwd", "re", "fw", "aw", "sv", "vs"].iter().find_map(|p| {
            if !lower.starts_with(p) {
                return None;
            }
            let rest = t[p.len()..].trim_start();
            rest.starts_with(':').then(|| t.len() - rest.len() + 1)
        });
        match n {
            Some(n) => {
                s = t[n..].trim_start();
                stripped = true;
            }
            None => return if stripped { s } else { subject },
        }
    }
}

// ---------------------------------------------------------------- the message view

pub struct Attachment {
    pub name: String,
    pub mime: String,
    pub size: usize,
    /// An image is decoded when its message opens, for its thumbnail. Any other file stays
    /// transfer-encoded in the message until Open or Save asks for it (FAIRNESS B11).
    image: Option<Arc<[u8]>>,
    message: Arc<[u8]>,
    part: mail_parser::PartId,
}

impl Attachment {
    pub fn is_image(&self) -> bool {
        self.mime.starts_with("image/")
    }

    /// The file's bytes, decoded now unless it is an image.
    pub fn data(&self) -> Arc<[u8]> {
        if let Some(d) = &self.image {
            return d.clone();
        }
        parser()
            .parse(&self.message[..])
            .and_then(|m| m.part(self.part).map(|p| Arc::from(p.decoded().into_owned())))
            .unwrap_or_else(|| Arc::from([]))
    }
}

/// An opened message: what the message view shows.
pub struct Body {
    pub text: String,
    pub flowed: bool,
    pub html: Option<String>,
    pub cid: HashMap<String, Arc<[u8]>>,
    pub attachments: Vec<Attachment>,
}

/// The parser reading the store, the message view and its attachments use. An attached message
/// that is transfer-encoded (a forwarded `.eml` in base64, say) stays one opaque part: it is
/// decoded on Open or Save like any other file (FAIRNESS B11), not when the store is read or its
/// message opens; the index needs only the message's headers and root parts. `open` and
/// `Attachment::data` must share it, so a part keeps its id between the two parses.
fn parser() -> MessageParser {
    MessageParser::new().max_encoded_nesting(0)
}

pub fn open(bytes: &[u8]) -> Body {
    let mut body = Body { text: String::new(), flowed: false, html: None, cid: HashMap::new(), attachments: Vec::new() };
    let Some(m) = parser().parse(bytes) else { return body };
    body.text = body_text(&m);
    let mut message: Option<Arc<[u8]>> = None;
    for part in m.root().parts() {
        if part.is_multipart() {
            continue;
        }
        if is_attachment(&part) {
            let mime = part
                .content_type()
                .map(|c| format!("{}/{}", c.ctype(), c.subtype().unwrap_or("")).to_ascii_lowercase())
                .unwrap_or_else(|| "application/octet-stream".into());
            let image = mime.starts_with("image/").then(|| Arc::from(part.decoded().into_owned()));
            // An image is decoded already; only the others keep the message to decode from.
            let source = match image {
                Some(_) => Arc::from([]),
                None => message.get_or_insert_with(|| Arc::from(bytes)).clone(),
            };
            body.attachments.push(Attachment {
                name: part.attachment_name().unwrap_or("attachment").to_string(),
                mime,
                size: part.decoded_len(),
                image,
                message: source,
                part: part.id(),
            });
        } else if let Some(id) = part.content_id() {
            body.cid.insert(id.trim_matches(['<', '>']).to_string(), part.decoded().into_owned().into());
        } else if body.html.is_none() && is_type(&part, "text", "html") {
            body.html = part.text().map(|t| t.into_owned());
        } else if is_type(&part, "text", "plain") && !body.flowed {
            body.flowed = part
                .content_type()
                .and_then(|c| c.attribute("format").map(|f| f.eq_ignore_ascii_case("flowed")))
                .unwrap_or(false);
        }
    }
    body
}

/// RFC 3676: joins soft-broken lines of a `format=flowed` body for display.
pub fn unflow(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut soft = false;
    for line in text.split('\n') {
        let quote = line.chars().take_while(|&c| c == '>').count();
        let mut content = &line[quote..];
        if let Some(rest) = content.strip_prefix(' ') {
            content = rest;
        }
        if !soft {
            out.push_str(&">".repeat(quote));
            if quote > 0 {
                out.push(' ');
            }
        }
        soft = content.ends_with(' ') && content != "-- ";
        out.push_str(content);
        if !soft {
            out.push('\n');
        }
    }
    out
}

/// One line of plain text for display: its quote depth and its text.
pub fn quote_depth(line: &str) -> (usize, &str) {
    let mut depth = 0;
    let mut rest = line;
    while let Some(r) = rest.trim_start_matches(' ').strip_prefix('>') {
        depth += 1;
        rest = r;
    }
    (depth, if depth > 0 { rest.strip_prefix(' ').unwrap_or(rest) } else { line })
}

/// The first strong directional character decides a paragraph's direction (SPEC §4).
pub fn is_rtl(text: &str) -> bool {
    for c in text.chars() {
        let u = c as u32;
        if matches!(u, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF) && c.is_alphabetic() {
            return true;
        }
        if c.is_alphabetic() {
            return false;
        }
    }
    false
}

// ---------------------------------------------------------------- HTML

/// The HTML sanitised with ammonia: no script, handler, form, iframe or `javascript:` URL;
/// `cid:` and http(s) images kept, so the view can show or block them.
pub fn sanitize(html: &str) -> String {
    ammonia::Builder::default()
        .add_url_schemes(["cid"])
        .add_generic_attributes(["style", "align", "valign", "width", "height", "bgcolor", "dir"])
        .add_tags(["center", "font"])
        .add_tag_attributes("font", ["color", "face", "size"])
        .add_clean_content_tags(["title"])
        .clean(html)
        .to_string()
}

/// `<img>` sources of sanitised HTML that are fetched from the network.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub fn remote_images(clean: &str) -> Vec<(String, f32, f32)> {
    let mut out = Vec::new();
    for tag in clean.split("<img ").skip(1) {
        let tag = &tag[..tag.find('>').unwrap_or(tag.len())];
        let attr = |name: &str| {
            let at = tag.find(&format!("{name}=\""))? + name.len() + 2;
            Some(tag[at..at + tag[at..].find('"')?].to_string())
        };
        if let Some(src) = attr("src").filter(|s| s.starts_with("http://") || s.starts_with("https://")) {
            let num = |n: &str| attr(n).and_then(|v| v.trim_end_matches("px").parse().ok()).unwrap_or(0.0);
            out.push((src.replace("&amp;", "&"), num("width"), num("height")));
        }
    }
    out
}

/// The text of an HTML part (SPEC §4): `<body>` without head, style, script, template and
/// noscript, entities decoded, every tag a word break and block elements line breaks.
pub fn html_text(html: &str) -> String {
    use html5ever::tendril::StrTendril;
    use html5ever::tokenizer::{
        BufferQueue, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer, TokenizerOpts, states::RawKind,
    };
    use std::cell::{Cell, RefCell};

    const SKIP: [&str; 6] = ["head", "style", "script", "template", "noscript", "title"];
    const BLOCK: [&str; 16] =
        ["p", "div", "br", "tr", "li", "h1", "h2", "h3", "h4", "h5", "h6", "table", "blockquote", "hr", "td", "th"];
    struct Sink {
        out: RefCell<String>,
        skip: Cell<usize>,
    }
    impl TokenSink for Sink {
        type Handle = ();
        fn process_token(&self, token: Token, _line: u64) -> TokenSinkResult<()> {
            match token {
                Token::TagToken(tag) => {
                    let name: &str = &tag.name;
                    if SKIP.contains(&name) {
                        if tag.kind == TagKind::StartTag {
                            self.skip.set(self.skip.get() + 1);
                        } else if self.skip.get() > 0 {
                            self.skip.set(self.skip.get() - 1);
                        }
                    }
                    self.out.borrow_mut().push(if BLOCK.contains(&name) { '\n' } else { ' ' });
                    if tag.kind == TagKind::StartTag && !tag.self_closing {
                        match name {
                            "script" => return TokenSinkResult::RawData(RawKind::ScriptData),
                            "style" | "title" => return TokenSinkResult::RawData(RawKind::Rawtext),
                            _ => {}
                        }
                    }
                }
                Token::CharacterTokens(t) if self.skip.get() == 0 => self.out.borrow_mut().push_str(&t),
                Token::NullCharacterToken | Token::CharacterTokens(_) => {}
                _ => {}
            }
            TokenSinkResult::Continue
        }
    }
    let sink = Sink { out: RefCell::new(String::new()), skip: Cell::new(0) };
    let tok = Tokenizer::new(sink, TokenizerOpts::default());
    let queue = BufferQueue::default();
    queue.push_back(StrTendril::from_slice(html));
    let _ = tok.feed(&queue);
    tok.end();
    let out = tok.sink.out.take();
    out.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

// ---------------------------------------------------------------- composer and drafts

pub struct Draft {
    pub to: String,
    pub cc: String,
    pub subject: String,
    pub body: String,
    pub in_reply_to: String,
    pub references: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ToError {
    Required,
    Invalid(String),
}

fn split_addr(entry: &str) -> Option<(String, String)> {
    let entry = entry.trim();
    let (name, addr) = match (entry.rfind('<'), entry.ends_with('>')) {
        (Some(lt), true) => (entry[..lt].trim().trim_matches('"').to_string(), &entry[lt + 1..entry.len() - 1]),
        (None, false) => (String::new(), entry),
        _ => return None,
    };
    let (local, domain) = addr.split_once('@')?;
    let ok = !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !addr.chars().any(|c| c.is_whitespace() || c == '<' || c == '>' || c == ',');
    ok.then(|| (name, addr.to_string()))
}

/// SPEC §5: at least one address, each `name <local@domain>` or `local@domain`.
pub fn check_to(to: &str) -> Result<Vec<(String, String)>, ToError> {
    let entries: Vec<&str> = to.split(',').map(str::trim).filter(|e| !e.is_empty()).collect();
    if entries.is_empty() {
        return Err(ToError::Required);
    }
    entries.iter().map(|e| split_addr(e).ok_or_else(|| ToError::Invalid(e.to_string()))).collect()
}

pub fn check_subject(subject: &str) -> bool {
    subject.chars().count() <= 200
}

pub fn check_body(body: &str) -> bool {
    body.chars().count() <= 100_000
}

/// The draft as RFC 5322 bytes: `Date` = NOW, UTF-8, quoted-printable where needed (mail-builder).
pub fn draft_bytes(d: &Draft, n: usize) -> Vec<u8> {
    use mail_builder::MessageBuilder;
    let to = check_to(&d.to).unwrap_or_default();
    let cc = check_to(&d.cc).unwrap_or_default();
    let mut b = MessageBuilder::new()
        .from(ME)
        .to(to.iter().map(|(n, a)| (n.as_str(), a.as_str())).collect::<Vec<_>>())
        .subject(d.subject.as_str())
        .date(NOW)
        .message_id(format!("draft{n:05}.{NOW}@mail.example.com"))
        .text_body(d.body.as_str());
    if !cc.is_empty() {
        b = b.cc(cc.iter().map(|(n, a)| (n.as_str(), a.as_str())).collect::<Vec<_>>());
    }
    if !d.in_reply_to.is_empty() {
        let strip = |s: &str| s.trim_matches(['<', '>']).to_string();
        b = b
            .in_reply_to(strip(&d.in_reply_to))
            .references(d.references.iter().map(|r| strip(r)).collect::<Vec<_>>());
    }
    b.write_to_vec().unwrap_or_default()
}

// ---------------------------------------------------------------- formatting

/// `1,234` (English and Japanese group the same way).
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

pub fn size(bytes: usize) -> String {
    match bytes {
        b if b < 1024 => format!("{b} B"),
        b if b < 1024 * 1024 => format!("{:.0} KB", b as f64 / 1024.0),
        b => format!("{:.1} MB", b as f64 / (1024.0 * 1024.0)),
    }
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

fn civil(ts: i64) -> (i64, u32, u32, u32, u32) {
    let dt = chrono::DateTime::from_timestamp(ts, 0).unwrap_or_default();
    use chrono::{Datelike, Timelike};
    (dt.year() as i64, dt.month(), dt.day(), dt.hour(), dt.minute())
}

/// The row's date (SPEC §2): `14:05` today, `Nov 26` this year, `2025-03-01` before. UTC.
pub fn row_date(ts: i64, ja: bool) -> String {
    let (y, mo, d, h, mi) = civil(ts);
    let (ny, nmo, nd, _, _) = civil(NOW);
    if (y, mo, d) == (ny, nmo, nd) {
        format!("{h:02}:{mi:02}")
    } else if y == ny {
        if ja { format!("{mo}月{d}日") } else { format!("{} {d}", MONTHS[mo as usize - 1]) }
    } else {
        format!("{y}-{mo:02}-{d:02}")
    }
}

/// The header's locale date and time.
pub fn long_date(ts: i64, ja: bool) -> String {
    let (y, mo, d, h, mi) = civil(ts);
    if ja { format!("{y}年{mo}月{d}日 {h}:{mi:02}") } else { format!("{} {d}, {y}, {h:02}:{mi:02}", MONTHS[mo as usize - 1]) }
}

/// The colour of an avatar: `hsl(crc32(lowercased address) mod 360, 45 %, 42 %)`, as RGB.
pub fn avatar_rgb(addr: &str) -> [u8; 3] {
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
    [((r + m) * 255.0).round() as u8, ((g + m) * 255.0).round() as u8, ((b + m) * 255.0).round() as u8]
}

/// Initials: the first letters of the first two words of the name, else of the address.
pub fn initials(p: &Person) -> String {
    let src = if p.name.is_empty() { p.addr.split('@').next().unwrap_or("") } else { &p.name };
    src.split(|c: char| c.is_whitespace() || c == '.' || c == '_' || c == '-')
        .filter(|w| !w.is_empty())
        .take(2)
        .filter_map(|w| w.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

#[cfg(test)]
mod tests {
    //! SPEC §3: every case in `corpus/search-cases.json` against this store and search code.
    use super::*;

    fn char_marks(text: &str, marks: &[Range<usize>]) -> Vec<[usize; 2]> {
        marks.iter().map(|r| [text[..r.start].chars().count(), text[..r.end].chars().count()]).collect()
    }

    fn check(set: &str, dir: &std::path::Path) -> usize {
        let cases: serde_json::Value =
            serde_json::from_slice(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../corpus/search-cases.json")).unwrap())
                .unwrap();
        let store = Store::open_dir(dir);
        let mut ok = 0;
        let list = cases[set]["cases"].as_array().unwrap();
        for c in list {
            let folder = FOLDERS.iter().position(|f| *f == c["folder"].as_str().unwrap()).unwrap();
            let q = store.query(c["query"].as_str().unwrap());
            let rows = store.rows(folder, &q);
            let mut diffs = Vec::new();
            if rows.len() as u64 != c["count"].as_u64().unwrap() {
                diffs.push(format!("count {} != {}", rows.len(), c["count"]));
            }
            for (r, want) in rows.iter().zip(c["top"].as_array().unwrap()) {
                let m = &store.msgs[r.newest];
                let subject = strip_prefix(&m.subject);
                let got = [
                    ("conversation", serde_json::json!(store.convs[r.conv].root)),
                    ("file", serde_json::json!(m.file)),
                    ("sender", serde_json::json!(m.from.shown())),
                    ("subject", serde_json::json!(subject)),
                    ("count", serde_json::json!(store.convs[r.conv].msgs.len())),
                    ("unread", serde_json::json!(store.row_unread(r, folder))),
                    ("starred", serde_json::json!(store.row_starred(r, folder))),
                    ("attachment", serde_json::json!(store.row_attachment(r))),
                    ("snippet", serde_json::json!(m.snippet)),
                ];
                for (k, v) in got {
                    if want[k] != v {
                        diffs.push(format!("{k}: {v} != {}", want[k]));
                    }
                }
                if !q.is_empty() {
                    let sm = char_marks(subject, &q.marks(subject));
                    let fm = char_marks(m.from.shown(), &q.marks(m.from.shown()));
                    if serde_json::json!(sm) != want["subject_marks"] || serde_json::json!(fm) != want["sender_marks"] {
                        diffs.push(format!("marks {sm:?} {fm:?} != {} {}", want["subject_marks"], want["sender_marks"]));
                    }
                    if serde_json::json!(r.score) != want["score"] {
                        diffs.push(format!("score {} != {}", r.score, want["score"]));
                    }
                }
            }
            if diffs.is_empty() {
                ok += 1;
            } else {
                println!("{set} {} {:?}: {}", c["folder"], c["query"], diffs.join("; "));
            }
        }
        println!("{set} {ok}/{}", list.len());
        assert_eq!(ok, list.len(), "{set}: cases differ");
        ok
    }

    #[test]
    fn search_cases_small() {
        check("small", std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../corpus/small")));
    }

    /// Needs the large store: `MAIL_STORE_LARGE=<dir> cargo test`.
    #[test]
    fn search_cases_large() {
        match std::env::var_os("MAIL_STORE_LARGE") {
            Some(dir) => {
                check("large", std::path::Path::new(&dir));
            }
            None => println!("large: MAIL_STORE_LARGE not set, skipped"),
        }
    }

    /// FAIRNESS B11: an attachment decodes its own part on Open and Save, to the size its card shows.
    #[test]
    fn attachments_decode_their_own_part() {
        let raw = [
            "From: a@example.com",
            "To: b@example.com",
            "Subject: three files",
            "MIME-Version: 1.0",
            "Content-Type: multipart/mixed; boundary=\"b\"",
            "",
            "--b",
            "Content-Type: text/plain",
            "",
            "Three files.",
            "--b",
            "Content-Type: application/pdf; name=\"a.pdf\"",
            "Content-Disposition: attachment; filename=\"a.pdf\"",
            "Content-Transfer-Encoding: base64",
            "",
            "JVBERi0xLjQK",
            "--b",
            "Content-Type: text/csv; name=\"b.csv\"",
            "Content-Disposition: attachment; filename=\"b.csv\"",
            "Content-Transfer-Encoding: quoted-printable",
            "",
            "caf=C3=A9,2",
            "--b",
            "Content-Type: image/png; name=\"c.png\"",
            "Content-Disposition: attachment; filename=\"c.png\"",
            "Content-Transfer-Encoding: base64",
            "",
            "iVBORw0KGgo=",
            "--b--",
            "",
        ]
        .join("\r\n");
        let body = open(raw.as_bytes());
        let got: Vec<(&str, Vec<u8>, usize)> =
            body.attachments.iter().map(|a| (a.name.as_str(), a.data().to_vec(), a.size)).collect();
        let want: [(&str, &[u8]); 3] =
            [("a.pdf", b"%PDF-1.4\n"), ("b.csv", "caf\u{e9},2".as_bytes()), ("c.png", b"\x89PNG\r\n\x1a\n")];
        assert_eq!(got.len(), want.len(), "{got:?}");
        for ((name, data, size), (want_name, want_data)) in got.iter().zip(want) {
            assert_eq!((*name, data.as_slice(), *size), (want_name, want_data, want_data.len()));
        }
    }

    /// FAIRNESS B11: an attached message in base64 is one file, decoded on Open or Save, not when
    /// the store is read or the message holding it opens.
    #[test]
    fn an_encoded_attached_message_is_decoded_on_open_or_save() {
        let inner = [
            "From: c@example.com",
            "Subject: inner",
            "MIME-Version: 1.0",
            "Content-Type: multipart/mixed; boundary=\"i\"",
            "",
            "--i",
            "Content-Type: text/plain",
            "",
            "Inner.",
            "--i",
            "Content-Type: text/plain; name=\"inner.txt\"",
            "Content-Disposition: attachment; filename=\"inner.txt\"",
            "",
            "nested",
            "--i--",
            "",
        ]
        .join("\r\n");
        let raw = [
            "From: a@example.com",
            "To: b@example.com",
            "Subject: forwarded",
            "MIME-Version: 1.0",
            "Content-Type: multipart/mixed; boundary=\"b\"",
            "",
            "--b",
            "Content-Type: text/plain",
            "",
            "Forwarded.",
            "--b",
            "Content-Type: message/rfc822; name=\"fwd.eml\"",
            "Content-Disposition: attachment; filename=\"fwd.eml\"",
            "Content-Transfer-Encoding: base64",
            "",
            "RnJvbTogY0BleGFtcGxlLmNvbQ0KU3ViamVjdDogaW5uZXINCk1JTUUtVmVyc2lvbjogMS4wDQpD",
            "b250ZW50LVR5cGU6IG11bHRpcGFydC9taXhlZDsgYm91bmRhcnk9ImkiDQoNCi0taQ0KQ29udGVu",
            "dC1UeXBlOiB0ZXh0L3BsYWluDQoNCklubmVyLg0KLS1pDQpDb250ZW50LVR5cGU6IHRleHQvcGxh",
            "aW47IG5hbWU9ImlubmVyLnR4dCINCkNvbnRlbnQtRGlzcG9zaXRpb246IGF0dGFjaG1lbnQ7IGZp",
            "bGVuYW1lPSJpbm5lci50eHQiDQoNCm5lc3RlZA0KLS1pLS0NCg==",
            "--b--",
            "",
        ]
        .join("\r\n");
        // The fixture is one a default parser decodes when the message opens: the inner file shows
        // among every message's parts (`root().parts()` leaves nested messages out). The view's
        // parser leaves it one opaque part.
        let inner_named = |m: &mail_parser::Message| m.parts().any(|p| p.attachment_name() == Some("inner.txt"));
        assert!(inner_named(&MessageParser::default().parse(raw.as_bytes()).expect("message")));
        assert!(!inner_named(&parser().parse(raw.as_bytes()).expect("message")));
        assert!(!inner_named(&index_message(raw.as_bytes()).expect("message")));

        // The index has the message's own text and its attachment, and none of the inner words.
        let p = parse_one(0, "Inbox/00000.eml".into(), Raw::Bytes(Arc::from(raw.as_bytes())), raw.as_bytes(), &[])
            .expect("indexed");
        assert_eq!(p.msg.snippet, "Forwarded.");
        assert!(p.msg.attachments);
        assert_eq!(p.fields[2], ["forwarded"]);

        let body = open(raw.as_bytes());
        assert_eq!(body.text.trim(), "Forwarded.");
        let got: Vec<(&str, &str, usize)> =
            body.attachments.iter().map(|a| (a.name.as_str(), a.mime.as_str(), a.size)).collect();
        assert_eq!(got, [("fwd.eml", "message/rfc822", inner.len())]);
        assert_eq!(&body.attachments[0].data()[..], inner.as_bytes());
    }
}
