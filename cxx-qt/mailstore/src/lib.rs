//! The mail store of the mail app SPEC (§1, §3, §4, §5): `.eml` folders and
//! `flags.json` in, conversations, search, bodies, sanitised HTML and
//! drafts out. `corpus/search.py` is the reference it must agree with.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use mail_parser::{HeaderName, MessageParser, MessagePart};
use rayon::prelude::*;

mod compose;
pub mod remote;
mod sanitize;
mod text;

pub use compose::{ToError, avatar_hue, entries, initials, parse_entry, validate_to};
pub use sanitize::{Sanitized, sanitize, sanitize_remote};
pub use text::{html_text, marks, marks_utf16, snippet, strip_prefix, words};

/// The corpus's "now", 2026-11-27T12:00:00Z; never the clock.
pub const NOW: i64 = 1795780800;
pub const FOLDERS: [&str; 4] = ["Inbox", "Sent", "Archive", "Drafts"];
pub const INBOX: usize = 0;
pub const ARCHIVE: usize = 2;
pub const DRAFTS: usize = 3;
/// "Me", the sender of every draft.
pub const ME: (&str, &str) = ("Ada Okafor", "ada@example.com");
pub const SUBJECT_MAX: usize = 200;
pub const BODY_MAX: usize = 100_000;

const WEIGHT: [u32; 3] = [4, 2, 1]; // subject, sender, body

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}: {1}")]
    Io(PathBuf, #[source] std::io::Error),
    #[error("{0}: not a message")]
    Parse(PathBuf),
    #[error("{0}: no Message-ID")]
    NoMessageId(PathBuf),
    #[error("flags.json: {0}")]
    Flags(#[from] serde_json::Error),
    #[error("To: {0}")]
    To(ToError),
    #[error("Subject: at most {SUBJECT_MAX} characters")]
    SubjectTooLong,
    #[error("Body: at most {BODY_MAX} characters")]
    BodyTooLong,
    #[error("no message {0}")]
    NoMessage(usize),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Addr {
    pub name: String,
    pub addr: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Attachment {
    pub name: String,
    pub mime: String,
    /// Decoded bytes.
    pub size: usize,
}

#[derive(Debug, Clone)]
pub struct Message {
    /// Index into [`FOLDERS`].
    pub folder: usize,
    /// `Inbox/00042.eml`: the flags.json key.
    pub file: String,
    pub path: PathBuf,
    /// With angle brackets, as written.
    pub mid: String,
    /// The conversation: the first References id, else In-Reply-To, else `mid`.
    pub root: String,
    pub references: Vec<String>,
    pub in_reply_to: String,
    /// RFC 2047 decoded, prefixes kept.
    pub subject: String,
    pub from: Addr,
    pub to: Vec<Addr>,
    pub cc: Vec<Addr>,
    /// Unix seconds, UTC.
    pub date: i64,
    /// SPEC §4's body text.
    pub text: String,
    pub has_html: bool,
    pub attachments: Vec<Attachment>,
    pub seen: bool,
    pub flagged: bool,
    /// Subject, sender and body words as parsed, until the store indexes them.
    fields: [Vec<String>; 3],
    /// The same words as sorted, distinct ids into the store's vocabulary.
    words: [Vec<u32>; 3],
}

impl Message {
    /// The display name, else the address.
    pub fn sender(&self) -> &str {
        if self.from.name.is_empty() { &self.from.addr } else { &self.from.name }
    }

    /// The query's score for this message, or `None` when a word matches
    /// none of its fields (search.py `score`).
    fn score(&self, q: &[Matcher]) -> Option<u32> {
        let mut total = 0;
        for m in q {
            total += (0..3).filter(|&f| m.hits(&self.words[f])).map(|f| WEIGHT[f]).max()?;
        }
        Some(total)
    }
}

/// The vocabulary ids one query word matches, worked out once per query.
struct Matcher {
    /// The ids of the sorted vocabulary a prefix (or the exact word) takes: they are adjacent.
    range: std::ops::Range<u32>,
    /// Any other id it matches: CJK words (which match inside words) and
    /// words added after the store was opened, which are not in sorted order.
    other: Vec<bool>,
}

impl Matcher {
    fn hits(&self, ids: &[u32]) -> bool {
        let from = ids.partition_point(|&id| id < self.range.start);
        ids.get(from).is_some_and(|&id| id < self.range.end)
            || (!self.other.is_empty() && ids.iter().any(|&id| self.other.get(id as usize).copied().unwrap_or(false)))
    }
}

/// A conversation as a folder lists it (search.py `conversations` row).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub conversation: String,
    /// Its newest message in the folder.
    pub newest: usize,
    /// Its messages in the folder, in store order.
    pub here: Vec<usize>,
    /// Its messages in every folder, in store order.
    pub thread: Vec<usize>,
    /// The best message's score while searching.
    pub score: Option<u32>,
}

#[derive(Debug, Default)]
pub struct Store {
    pub messages: Vec<Message>,
    threads: HashMap<String, Vec<usize>>,
    /// Every distinct search word: sorted up to `sorted`, then the words later drafts brought.
    vocab: Vec<String>,
    sorted: usize,
    /// Each folder's conversations, newest first, made on first use and
    /// dropped when a message moves or arrives.
    base: [OnceLock<Vec<Row>>; FOLDERS.len()],
}

/// Leaf parts in Python's `walk()` order, descending into `message/rfc822`.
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

fn all_leaves<'m>(m: &'m mail_parser::Message<'_>) -> Vec<MessagePart<'m>> {
    let mut out = Vec::new();
    leaves(m.root_part(), &mut out);
    out
}

/// Python's `get_content_type()`: lowercased, `text/plain` when missing.
fn mime(p: &MessagePart<'_>) -> String {
    match p.content_type() {
        Some(ct) => match ct.subtype() {
            Some(sub) => format!("{}/{}", ct.ctype(), sub).to_ascii_lowercase(),
            None => "text/plain".into(),
        },
        None => "text/plain".into(),
    }
}

fn is_attachment(p: &MessagePart<'_>) -> bool {
    p.content_disposition().is_some_and(|d| d.ctype().eq_ignore_ascii_case("attachment"))
}

fn part_text(p: &MessagePart<'_>) -> String {
    match p.text() {
        Some(t) => t.into_owned(),
        None => String::from_utf8_lossy(&p.decoded()).into_owned(),
    }
}

/// The first field of that name (Python's `msg[name]`), raw and unfolded.
fn first_raw(m: &mail_parser::Message<'_>, name: HeaderName<'_>) -> Option<String> {
    let h = m.root().headers().all(name).next()?;
    let v = String::from_utf8_lossy(h.raw_value());
    Some(v.replace("\r\n", "").replace('\n', "").trim().to_string())
}

fn addrs(list: Option<mail_parser::AddressList<'_>>) -> Vec<Addr> {
    list.map(|l| {
        l.mailboxes()
            .map(|mb| Addr { name: mb.name().unwrap_or("").to_string(), addr: mb.address().unwrap_or("").to_string() })
            .collect()
    })
    .unwrap_or_default()
}

fn parse(folder: usize, path: &Path, raw: &[u8], flags: &[String]) -> Result<Message, Error> {
    let m = MessageParser::new().parse(raw).ok_or_else(|| Error::Parse(path.to_path_buf()))?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mid = first_raw(&m, HeaderName::MessageId)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Error::NoMessageId(path.to_path_buf()))?;
    let references: Vec<String> = first_raw(&m, HeaderName::References)
        .map(|r| r.split_whitespace().map(String::from).collect())
        .unwrap_or_default();
    let in_reply_to = first_raw(&m, HeaderName::InReplyTo).unwrap_or_default();
    let root = references
        .first()
        .cloned()
        .unwrap_or_else(|| if in_reply_to.is_empty() { mid.clone() } else { in_reply_to.clone() });
    let headers = m.root().headers();
    let first = |n: HeaderName<'static>| headers.all(n).next().map(|h| h.value());
    let subject = first(HeaderName::Subject).and_then(|v| v.as_text().map(String::from)).unwrap_or_default();
    let from = addrs(first(HeaderName::From).and_then(|v| v.as_address())).into_iter().next().unwrap_or_default();
    let to = addrs(first(HeaderName::To).and_then(|v| v.as_address()));
    let cc = addrs(first(HeaderName::Cc).and_then(|v| v.as_address()));
    let date = first(HeaderName::Date).and_then(|v| v.as_datetime()).map(|d| d.to_timestamp()).unwrap_or(0);

    let (mut plain, mut html, mut attachments) = (None, None, Vec::new());
    for p in all_leaves(&m) {
        if is_attachment(&p) {
            attachments.push(Attachment {
                name: p.attachment_name().unwrap_or("").to_string(),
                mime: mime(&p),
                size: p.decoded_len(),
            });
            continue;
        }
        match mime(&p).as_str() {
            "text/plain" if plain.is_none() => plain = Some(part_text(&p)),
            "text/html" if html.is_none() => html = Some(part_text(&p)),
            _ => {}
        }
    }
    let has_html = html.is_some();
    let text = match (plain, html) {
        (Some(p), _) => p.replace("\r\n", "\n"),
        (None, Some(h)) => html_text(&h),
        _ => String::new(),
    };
    let fields = [words(&subject), words(&format!("{} {}", from.name, from.addr)), words(&text)];
    Ok(Message {
        folder,
        file: format!("{}/{name}", FOLDERS[folder]),
        path: path.to_path_buf(),
        mid,
        root,
        references,
        in_reply_to,
        subject,
        from,
        to,
        cc,
        date,
        text,
        has_html,
        attachments,
        seen: flags.iter().any(|f| f == "seen"),
        flagged: flags.iter().any(|f| f == "flagged"),
        fields,
        words: Default::default(),
    })
}

fn read(path: &Path) -> Result<Vec<u8>, Error> {
    std::fs::read(path).map_err(|e| Error::Io(path.to_path_buf(), e))
}

fn eml_files(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(Error::Io(dir.to_path_buf(), e)),
    };
    let mut files = Vec::new();
    for e in rd {
        let p = e.map_err(|e| Error::Io(dir.to_path_buf(), e))?.path();
        if p.extension().is_some_and(|x| x == "eml") && p.is_file() {
            files.push(p);
        }
    }
    files.sort();
    Ok(files)
}

impl Store {
    /// Reads the four folders' `*.eml` (sorted by name) and `flags.json`,
    /// parsing in parallel.
    pub fn open(dir: &Path) -> Result<Store, Error> {
        let flags_path = dir.join("flags.json");
        let flags: HashMap<String, Vec<String>> = match std::fs::read(&flags_path) {
            Ok(b) => serde_json::from_slice(&b)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => HashMap::new(),
            Err(e) => return Err(Error::Io(flags_path, e)),
        };
        let mut jobs = Vec::new();
        for (f, name) in FOLDERS.iter().enumerate() {
            for p in eml_files(&dir.join(name))? {
                jobs.push((f, p));
            }
        }
        let none = Vec::new();
        let messages = jobs
            .par_iter()
            .map(|(f, p)| {
                let key = format!("{}/{}", FOLDERS[*f], p.file_name().unwrap_or_default().to_string_lossy());
                parse(*f, p, &read(p)?, flags.get(&key).unwrap_or(&none))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut store = Store { messages, ..Store::default() };
        store.index();
        for i in 0..store.messages.len() {
            store.threads.entry(store.messages[i].root.clone()).or_default().push(i);
        }
        Ok(store)
    }

    /// The search index, as the qt entry keeps it: one sorted vocabulary,
    /// and each message's fields as sorted ids into it, so a query word is
    /// looked up once in the vocabulary, not compared with every word of
    /// every message.
    fn index(&mut self) {
        let mut set: HashSet<&str> = HashSet::new();
        for m in &self.messages {
            for f in &m.fields {
                set.extend(f.iter().map(String::as_str));
            }
        }
        let mut vocab: Vec<String> = set.into_iter().map(str::to_string).collect();
        vocab.sort_unstable();
        self.messages.par_iter_mut().for_each(|m| {
            m.words = std::mem::take(&mut m.fields).map(|f| {
                let mut ids: Vec<u32> =
                    f.iter().map(|w| vocab.binary_search(w).expect("the vocabulary holds every word") as u32).collect();
                ids.sort_unstable();
                ids.dedup();
                ids
            });
        });
        self.sorted = vocab.len();
        self.vocab = vocab;
    }

    /// A word's id, adding it after the sorted part when it is new.
    fn word_id(&mut self, w: &str) -> u32 {
        if let Ok(i) = self.vocab[..self.sorted].binary_search_by(|v| v.as_str().cmp(w)) {
            return i as u32;
        }
        if let Some(i) = self.vocab[self.sorted..].iter().position(|v| v == w) {
            return (self.sorted + i) as u32;
        }
        self.vocab.push(w.to_string());
        (self.vocab.len() - 1) as u32
    }

    fn push(&mut self, mut m: Message) -> usize {
        m.words = std::mem::take(&mut m.fields).map(|f| {
            let mut ids: Vec<u32> = f.iter().map(|w| self.word_id(w)).collect();
            ids.sort_unstable();
            ids.dedup();
            ids
        });
        let i = self.messages.len();
        self.threads.entry(m.root.clone()).or_default().push(i);
        self.messages.push(m);
        self.base = Default::default();
        i
    }

    /// What each query word matches in the vocabulary (search.py `matches`:
    /// a CJK word inside any word, the last word as a prefix, the others whole).
    fn matchers(&self, q: &[String]) -> Vec<Matcher> {
        let sorted = &self.vocab[..self.sorted];
        q.iter()
            .enumerate()
            .map(|(i, qw)| {
                let last = i + 1 == q.len();
                let cjk = text::is_cjk_word(qw);
                let (range, scan_from) = if cjk {
                    (0..0, 0)
                } else {
                    let start = sorted.partition_point(|v| v.as_str() < qw.as_str());
                    let end = if last {
                        start + sorted[start..].partition_point(|v| v.starts_with(qw.as_str()))
                    } else {
                        start + usize::from(sorted.get(start).is_some_and(|v| v == qw))
                    };
                    (start as u32..end as u32, self.sorted)
                };
                let mut other = Vec::new();
                if self.vocab[scan_from..].iter().any(|w| text::matches(qw, w, last, cjk)) {
                    other = vec![false; self.vocab.len()];
                    for (id, w) in self.vocab.iter().enumerate().skip(scan_from) {
                        other[id] = text::matches(qw, w, last, cjk);
                    }
                }
                Matcher { range, other }
            })
            .collect()
    }

    fn newer(&self, a: usize, b: usize) -> bool {
        let (a, b) = (&self.messages[a], &self.messages[b]);
        (a.date, &a.mid) > (b.date, &b.mid)
    }

    fn row(&self, root: &str, thread: &[usize], folder: usize) -> Option<Row> {
        let here: Vec<usize> = thread.iter().copied().filter(|&i| self.messages[i].folder == folder).collect();
        let mut newest = *here.first()?;
        for &i in &here[1..] {
            if self.newer(i, newest) {
                newest = i;
            }
        }
        Some(Row { conversation: root.to_string(), newest, here, thread: thread.to_vec(), score: None })
    }

    /// The folder's conversations, newest first, ties by conversation id.
    pub fn conversations(&self, folder: usize) -> Vec<Row> {
        self.base(folder).to_vec()
    }

    fn base(&self, folder: usize) -> &[Row] {
        let Some(cell) = self.base.get(folder) else { return &[] };
        cell.get_or_init(|| {
            let mut rows: Vec<Row> = self.threads.iter().filter_map(|(r, t)| self.row(r, t, folder)).collect();
            rows.sort_by(|a, b| a.conversation.cmp(&b.conversation));
            rows.sort_by(|a, b| self.messages[b.newest].date.cmp(&self.messages[a.newest].date));
            rows
        })
    }

    /// The folder's conversations matching `query`, best first, and the
    /// query's words. With no words, every row and no score.
    pub fn search(&self, folder: usize, query: &str) -> (Vec<Row>, Vec<String>) {
        let q = words(query);
        if q.is_empty() {
            return (self.conversations(folder), q);
        }
        let matchers = self.matchers(&q);
        let mut hits: Vec<Row> = self
            .base(folder)
            .iter()
            .filter_map(|r| {
                let score = r.here.iter().filter_map(|&i| self.messages[i].score(&matchers)).max()?;
                Some(Row { score: Some(score), ..r.clone() })
            })
            .collect();
        hits.sort_by(|a, b| b.score.cmp(&a.score));
        (hits, q)
    }

    /// The conversation's row in `folder`, if it has messages there.
    pub fn row_of(&self, conversation: &str, folder: usize) -> Option<Row> {
        self.row(conversation, self.threads.get(conversation)?, folder)
    }

    pub fn unread(&self, r: &Row) -> bool {
        r.here.iter().any(|&i| !self.messages[i].seen)
    }

    pub fn starred(&self, r: &Row) -> bool {
        r.here.iter().any(|&i| self.messages[i].flagged)
    }

    pub fn attachment(&self, r: &Row) -> bool {
        r.thread.iter().any(|&i| !self.messages[i].attachments.is_empty())
    }

    pub fn folder_unread(&self, folder: usize) -> usize {
        self.messages.iter().filter(|m| m.folder == folder && !m.seen).count()
    }

    pub fn folder_len(&self, folder: usize) -> usize {
        self.messages.iter().filter(|m| m.folder == folder).count()
    }

    /// The whole conversation, every folder, oldest first (ties by mid).
    pub fn thread_oldest_first(&self, r: &Row) -> Vec<usize> {
        let mut t = self.threads.get(&r.conversation).cloned().unwrap_or_else(|| r.thread.clone());
        t.sort_by(|&a, &b| {
            let (a, b) = (&self.messages[a], &self.messages[b]);
            (a.date, &a.mid).cmp(&(b.date, &b.mid))
        });
        t
    }

    fn with_parts<T>(&self, idx: usize, f: impl FnOnce(Vec<MessagePart<'_>>) -> Option<T>) -> Option<T> {
        let raw = std::fs::read(&self.messages.get(idx)?.path).ok()?;
        let m = MessageParser::new().parse(&raw)?;
        f(all_leaves(&m))
    }

    /// The first non-attachment `text/html` part, decoded (re-reads the file).
    pub fn html(&self, idx: usize) -> Option<String> {
        self.with_parts(idx, |parts| {
            parts.into_iter().find(|p| !is_attachment(p) && mime(p) == "text/html").map(|p| part_text(&p))
        })
    }

    /// Whether the body text is `format=flowed` (RFC 3676): the parameter of
    /// the first non-attachment `text/plain` part (re-reads the file).
    pub fn flowed(&self, idx: usize) -> bool {
        self.with_parts(idx, |parts| {
            let p = parts.into_iter().find(|p| !is_attachment(p) && mime(p) == "text/plain")?;
            Some(p.content_type()?.attribute("format").is_some_and(|f| f.eq_ignore_ascii_case("flowed")))
        })
        .unwrap_or(false)
    }

    /// The part a `cid:` URL names (`cid` without `cid:` and brackets):
    /// its type and decoded bytes.
    pub fn part_by_cid(&self, idx: usize, cid: &str) -> Option<(String, Vec<u8>)> {
        let cid = cid.trim().trim_start_matches("cid:").trim_start_matches('<').trim_end_matches('>');
        self.with_parts(idx, |parts| {
            parts
                .into_iter()
                .find(|p| p.content_id().is_some_and(|c| c.trim_start_matches('<').trim_end_matches('>') == cid))
                .map(|p| (mime(&p), p.decoded().into_owned()))
        })
    }

    /// The decoded bytes of the message's `k`th attachment.
    pub fn attachment_bytes(&self, idx: usize, k: usize) -> Option<Vec<u8>> {
        self.with_parts(idx, |parts| parts.into_iter().filter(is_attachment).nth(k).map(|p| p.decoded().into_owned()))
    }

    pub fn set_seen(&mut self, idx: usize, seen: bool) {
        if let Some(m) = self.messages.get_mut(idx) {
            m.seen = seen;
        }
    }

    pub fn set_flagged(&mut self, idx: usize, on: bool) {
        if let Some(m) = self.messages.get_mut(idx) {
            m.flagged = on;
        }
    }

    /// Moves the conversation's Inbox messages to Archive; how many moved.
    pub fn archive(&mut self, conversation: &str) -> usize {
        let Some(t) = self.threads.get(conversation) else { return 0 };
        let mut n = 0;
        for &i in t {
            if self.messages[i].folder == INBOX {
                self.messages[i].folder = ARCHIVE;
                n += 1;
            }
        }
        if n > 0 {
            self.base = Default::default();
        }
        n
    }

    /// The original's body text, each line prefixed `> ` (`>` when empty).
    pub fn quoted(&self, idx: usize) -> String {
        let Some(m) = self.messages.get(idx) else { return String::new() };
        m.text
            .lines()
            .map(|l| if l.is_empty() { ">".to_string() } else { format!("> {l}") })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The composer's opening state for a reply (SPEC §5): To, Subject, body.
    pub fn reply_fields(&self, idx: usize, date: &str) -> Option<(String, String, String)> {
        let m = self.messages.get(idx)?;
        let to =
            if m.from.name.is_empty() { m.from.addr.clone() } else { format!("{} <{}>", m.from.name, m.from.addr) };
        let subject = format!("Re: {}", strip_prefix(&m.subject));
        let body = format!("\nOn {date}, {} wrote:\n{}", m.sender(), self.quoted(idx));
        Some((to, subject, body))
    }

    /// Writes a draft (RFC 5322) as the next free `NNNNN.eml` in `dir` and
    /// adds it to the Drafts folder, seen.
    pub fn save_draft(
        &mut self,
        dir: &Path,
        reply_to: Option<usize>,
        to: &str,
        cc: &str,
        subject: &str,
        body: &str,
    ) -> Result<PathBuf, Error> {
        use mail_builder::MessageBuilder;
        use mail_builder::headers::address::Address;

        validate_to(to).map_err(Error::To)?;
        if !cc.trim().is_empty() {
            validate_to(cc).map_err(Error::To)?;
        }
        if subject.chars().count() > SUBJECT_MAX {
            return Err(Error::SubjectTooLong);
        }
        if body.chars().count() > BODY_MAX {
            return Err(Error::BodyTooLong);
        }
        let original = match reply_to {
            Some(i) => Some(self.messages.get(i).ok_or(Error::NoMessage(i))?.clone()),
            None => None,
        };
        std::fs::create_dir_all(dir).map_err(|e| Error::Io(dir.to_path_buf(), e))?;
        let next = eml_files(dir)?
            .iter()
            .filter_map(|p| p.file_stem()?.to_str()?.parse::<u32>().ok())
            .max()
            .map_or(1, |n| n + 1);
        let name = format!("{next:05}.eml");
        let path = dir.join(&name);

        let list = |s: &str| -> Address<'static> {
            Address::new_list(entries(s).filter_map(parse_entry).map(|(n, a)| Address::new_address(n, a)).collect())
        };
        let bare = |id: &str| id.trim().trim_start_matches('<').trim_end_matches('>').to_string();
        let hash = crc32fast::hash(format!("{to}\0{cc}\0{subject}\0{body}").as_bytes());
        let mut b = MessageBuilder::new()
            .from(Address::new_address(Some(ME.0), ME.1))
            .to(list(to))
            .subject(subject.to_string())
            .date(NOW)
            .message_id(format!("draft.{next:05}.{hash:08x}@example.com"));
        if !cc.trim().is_empty() {
            b = b.cc(list(cc));
        }
        if let Some(o) = &original {
            let mut refs: Vec<String> = o.references.iter().map(|r| bare(r)).collect();
            refs.push(bare(&o.mid));
            b = b.in_reply_to(bare(&o.mid)).references(refs);
        }
        let raw = b
            .text_body(body.replace("\r\n", "\n").replace('\n', "\r\n"))
            .write_to_vec()
            .map_err(|e| Error::Io(path.clone(), e))?;
        // create_new: never overwrite a file another writer took meanwhile.
        {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map_err(|e| Error::Io(path.clone(), e))?;
            f.write_all(&raw).map_err(|e| Error::Io(path.clone(), e))?;
        }
        let mut m = parse(DRAFTS, &path, &raw, &["seen".to_string()])?;
        m.file = format!("{}/{name}", FOLDERS[DRAFTS]);
        self.push(m);
        Ok(path)
    }
}

/// `2026-11-27T12:00:00Z` for unix seconds.
pub fn format_utc(ts: i64) -> String {
    let days = ts.div_euclid(86_400);
    let secs = ts.rem_euclid(86_400);
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", secs / 3600, secs % 3600 / 60, secs % 60)
}
