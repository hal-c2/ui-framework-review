//! The mail store (SPEC §1, §3): messages, conversations and the search index.
//!
//! It mirrors `corpus/search.py`, the reference every entry must agree with.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use mail_parser::{MessageParser, MessageRef};
use regex::Regex;

pub const FOLDERS: [&str; 4] = ["Inbox", "Sent", "Archive", "Drafts"];
pub const INBOX: u8 = 0;
pub const ARCHIVE: u8 = 2;
pub const DRAFTS: u8 = 3;
/// SPEC §1: "now" is the corpus's, never the clock.
pub const NOW: i64 = 1_795_780_800; // 2026-11-27T12:00:00Z

const SUBJECT: usize = 0;
const SENDER: usize = 1;
const BODY: usize = 2;
const WEIGHT: [u32; 3] = [4, 2, 1];

static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{L}\p{N}]+").unwrap());
static PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*((re|fwd?|aw|sv|vs)\s*:\s*)+").unwrap());
static WROTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^On .* wrote:$").unwrap());

/// Where a message's bytes live: its `.eml` file, or a range of a fetched mbox.
#[derive(Clone)]
pub enum Source {
    File(std::path::PathBuf),
    Mbox(Arc<Vec<u8>>, usize, usize),
    Bytes(Arc<Vec<u8>>),
}

impl Default for Source {
    fn default() -> Self {
        Source::Bytes(Arc::default())
    }
}

impl Source {
    pub fn bytes(&self) -> Vec<u8> {
        match self {
            Source::File(p) => std::fs::read(p).unwrap_or_default(),
            Source::Mbox(buf, a, b) => unescape_mboxrd(&buf[*a..*b]),
            Source::Bytes(b) => b.to_vec(),
        }
    }
}

#[cfg_attr(target_arch = "wasm32", derive(serde::Serialize, serde::Deserialize))]
pub struct Msg {
    pub folder: u8,
    pub file: String,
    pub mid: String,
    /// The conversation id (SPEC §1).
    pub root: String,
    /// `References`, else `In-Reply-To`: what a reply carries forward.
    pub refs: Vec<String>,
    pub thread: u32,
    pub subject: String,
    pub from_name: String,
    pub from_addr: String,
    pub to: Vec<(String, String)>,
    pub cc: Vec<(String, String)>,
    pub date: i64,
    pub snippet: String,
    pub attachments: bool,
    pub seen: bool,
    pub flagged: bool,
    /// The web worker sends the store without its bytes; [`wire::decode`] puts them back.
    #[cfg_attr(target_arch = "wasm32", serde(skip))]
    pub source: Source,
    /// Sorted ids into [`Store::vocab`], per field.
    words: [Vec<u32>; 3],
}

impl Msg {
    pub fn sender(&self) -> &str {
        if self.from_name.is_empty() { &self.from_addr } else { &self.from_name }
    }
}

#[cfg_attr(target_arch = "wasm32", derive(serde::Serialize, serde::Deserialize))]
pub struct Thread {
    pub id: String,
    pub msgs: Vec<usize>,
}

/// One row of a folder: a conversation, placed by its newest message in that folder.
#[derive(Clone, Debug)]
pub struct Row {
    pub thread: u32,
    pub newest: usize,
    pub count: usize,
    pub unread: bool,
    pub starred: bool,
    pub attachment: bool,
    pub score: Option<u32>,
}

#[cfg_attr(target_arch = "wasm32", derive(serde::Serialize, serde::Deserialize))]
pub struct Store {
    pub msgs: Vec<Msg>,
    /// Sorted by conversation id, so a stable sort by date gives SPEC §3's tie order.
    pub threads: Vec<Thread>,
    vocab: Vec<Box<str>>,
}

pub fn words(text: &str) -> Vec<String> {
    WORD.find_iter(text).map(|m| m.as_str().to_lowercase()).collect()
}

pub fn is_cjk(q: &str) -> bool {
    !q.is_empty()
        && q.chars().all(|c| {
            matches!(c, '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}'
                | '\u{F900}'..='\u{FAFF}' | '\u{FF66}'..='\u{FF9F}')
        })
}

pub fn strip_prefix(subject: &str) -> &str {
    PREFIX.find(subject).map_or(subject, |m| &subject[m.end()..])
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

/// `[start, end)` character ranges of `text` to highlight: the whole word, or the typed prefix.
pub fn marks(text: &str, q: &[String]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for m in WORD.find_iter(text) {
        let start = text[..m.start()].chars().count();
        let w = m.as_str().to_lowercase();
        let end = start + m.as_str().chars().count();
        for (i, qw) in q.iter().enumerate() {
            let last = i == q.len() - 1;
            if matches(qw, &w, last) {
                if is_cjk(qw) {
                    let k = w[..w.find(qw.as_str()).unwrap()].chars().count();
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

/// SPEC §4's body text of HTML: `<body>` without head/style/script/template/noscript,
/// every tag a word break, block elements line breaks.
pub fn html_text(html: &str) -> String {
    use scraper::{Html, Node};
    const SKIP: [&str; 6] = ["head", "style", "script", "template", "noscript", "title"];
    const BLOCK: [&str; 16] = [
        "p", "div", "br", "tr", "li", "h1", "h2", "h3", "h4", "h5", "h6", "table", "blockquote", "hr", "td", "th",
    ];
    fn walk(node: ego_tree::NodeRef<Node>, out: &mut String) {
        for child in node.children() {
            match child.value() {
                Node::Text(t) => out.push_str(t),
                Node::Element(e) => {
                    let name = e.name();
                    if SKIP.contains(&name) {
                        continue;
                    }
                    let sep = if BLOCK.contains(&name) { '\n' } else { ' ' };
                    out.push(sep);
                    walk(child, out);
                    out.push(sep);
                }
                _ => walk(child, out),
            }
        }
    }
    let doc = Html::parse_document(html);
    let mut out = String::new();
    walk(doc.tree.root(), &mut out);
    let lines: Vec<String> = out
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect();
    lines.join("\n")
}

pub fn snippet(text: &str) -> String {
    let keep: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('>') && !WROTE.is_match(l.trim()))
        .collect();
    let joined = keep.join(" ");
    let collapsed = joined.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.chars().take(140).collect()
}

fn is_attachment_part(p: &mail_parser::MessagePart) -> bool {
    p.content_disposition().is_some_and(|d| d.is_attachment())
}

fn ctype(p: &mail_parser::MessagePart) -> (String, String) {
    match p.content_type() {
        Some(ct) => (
            ct.ctype().to_ascii_lowercase(),
            ct.subtype().unwrap_or("").to_ascii_lowercase(),
        ),
        None => ("text".into(), "plain".into()),
    }
}

/// The first non-attachment `text/plain` part, else the first HTML part's text (SPEC §4).
pub fn body_text(msg: &mail_parser::Message) -> String {
    let mut html = None;
    for p in msg.parts() {
        if p.is_multipart() || is_attachment_part(&p) {
            continue;
        }
        match ctype(&p) {
            (t, s) if t == "text" && s == "plain" => {
                return p.text().map(|t| t.replace("\r\n", "\n")).unwrap_or_default();
            }
            (t, s) if t == "text" && s == "html" && html.is_none() => html = p.text(),
            _ => {}
        }
    }
    html.map(|h| html_text(&h)).unwrap_or_default()
}

/// The first HTML part that is not an attachment, if any.
pub fn html_part(msg: &mail_parser::Message) -> Option<String> {
    msg.parts()
        .find(|p| !p.is_multipart() && !is_attachment_part(p) && ctype(p) == ("text".into(), "html".into()))
        .and_then(|p| p.text().map(|t| t.into_owned()))
}

pub struct Attachment {
    pub name: String,
    pub mime: String,
    /// The decoded size, counted without decoding.
    pub size: usize,
    /// An image is decoded when its message opens, for its thumbnail. Any other file stays
    /// transfer-encoded in the message until Open or Save asks for it (FAIRNESS B11).
    image: Option<Arc<Vec<u8>>>,
    message: Arc<Vec<u8>>,
    part: mail_parser::PartId,
}

impl Attachment {
    /// The file's bytes, decoded now unless it is an image.
    pub fn data(&self) -> Arc<Vec<u8>> {
        if let Some(d) = &self.image {
            return d.clone();
        }
        parse(&self.message)
            .and_then(|m| m.part(self.part).map(|p| Arc::new(p.decoded().into_owned())))
            .unwrap_or_default()
    }
}

/// `msg`'s attachments; `raw` is the bytes it was parsed from, kept for a later decode.
pub fn attachments(msg: &mail_parser::Message, raw: &Arc<Vec<u8>>) -> Vec<Attachment> {
    msg.parts()
        .filter(|p| !p.is_multipart() && is_attachment_part(p))
        .map(|p| {
            let (t, s) = ctype(&p);
            let mime = format!("{t}/{s}");
            Attachment {
                name: p.attachment_name().unwrap_or("attachment").to_string(),
                size: decoded_size(&p),
                image: mime.starts_with("image/").then(|| Arc::new(p.decoded().into_owned())),
                // An image is decoded already; only the others keep the message to decode from.
                message: if mime.starts_with("image/") { Arc::default() } else { raw.clone() },
                mime,
                part: p.id(),
            }
        })
        .collect()
}

/// The size `p.decoded()` would return, counted without decoding: what the card shows and what
/// Save writes. mail-parser's own `decoded_len` counts base64 without decoding only while every
/// byte is a symbol, white space or `=`; one stray byte (a `!`, a `-`) makes it decode the whole
/// part into a new buffer just to measure it, and opening the message would decode the file
/// after all (PR #20 review). So base64 is counted here, by the rules of the decoder `decoded()`
/// falls back to on such input, which on well-formed input are the strict decoder's too.
fn decoded_size(p: &mail_parser::MessagePart) -> usize {
    match p.encoding() {
        mail_parser::Encoding::Base64 => base64_size(p.raw_body()),
        // Quoted-printable and the identity encodings are counted without a buffer already.
        _ => p.decoded_len(),
    }
}

fn base64_size(raw: &[u8]) -> usize {
    Base64Groups(raw).map(|(_, n)| n).sum()
}

/// `raw` decoded by the rules of mail-parser 1.0.2's tolerant base64 decoder, one group at a
/// time, without a buffer: symbols fill groups of four, each three bytes; a `=` closes the group,
/// three symbols giving two bytes, two one, one none; the end of the input closes it as `=` does;
/// every other byte is skipped. On well-formed input these are its strict decoder's results too.
/// Each item is a group's bytes and how many of them count (1 to 3).
struct Base64Groups<'a>(&'a [u8]);

impl Iterator for Base64Groups<'_> {
    type Item = ([u8; 3], usize);

    fn next(&mut self) -> Option<Self::Item> {
        let (mut bits, mut n) = (0u32, 0);
        while let Some((&b, rest)) = self.0.split_first() {
            self.0 = rest;
            let v = match b {
                b'A'..=b'Z' => b - b'A',
                b'a'..=b'z' => b - b'a' + 26,
                b'0'..=b'9' => b - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                b'=' if n >= 2 => break,
                // A group of one symbol closes to nothing.
                b'=' => {
                    (bits, n) = (0, 0);
                    continue;
                }
                _ => continue,
            };
            bits = (bits << 6) | u32::from(v);
            n += 1;
            if n == 4 {
                return Some(([(bits >> 16) as u8, (bits >> 8) as u8, bits as u8], 3));
            }
        }
        match n {
            2 => Some(([(bits >> 4) as u8, 0, 0], 1)),
            3 => Some(([(bits >> 10) as u8, (bits >> 2) as u8, 0], 2)),
            _ => None,
        }
    }
}

/// `cid:` targets: Content-ID (without brackets) to decoded bytes. Only images: they are all a
/// `cid:` can show, and any other part with a Content-ID (a PDF, say) is decoded on Open or Save
/// like any attachment (FAIRNESS B11), not when its message opens.
///
/// A part is an image by its type, or, when its type says nothing (`application/octet-stream` or
/// none), when the HTML shows its Content-ID in an `<img>` and its bytes are an image's: mailers
/// do send inline images labelled that way. Such a part's first bytes are decoded and sniffed
/// first, and the whole part only when they are an image this build decodes; a PDF stays encoded.
pub fn inline_parts(msg: &mail_parser::Message) -> HashMap<String, Vec<u8>> {
    let id = |p: &mail_parser::MessagePart| {
        p.content_id().map(|c| c.trim().trim_start_matches('<').trim_end_matches('>').to_string())
    };
    let generic = |p: &mail_parser::MessagePart| {
        p.content_type().is_none() || ctype(p) == ("application".into(), "octet-stream".into())
    };
    // The HTML is read only when a generic part with a Content-ID could be one of its images.
    let shown: Option<std::collections::HashSet<String>> = msg
        .parts()
        .any(|p| !p.is_multipart() && generic(&p) && p.content_id().is_some())
        .then(|| html_part(msg).map(|h| img_cids(&h)).unwrap_or_default());
    msg.parts()
        .filter(|p| !p.is_multipart())
        .filter_map(|p| {
            let id = id(&p)?;
            if ctype(&p).0 == "image" {
                return Some((id, p.decoded().into_owned()));
            }
            if !generic(&p) || !shown.as_ref().is_some_and(|s| s.contains(&id)) {
                return None;
            }
            // A format the build cannot decode would be dropped by the decoder anyway.
            if !image::guess_format(decoded_prefix(p.raw_body(), p.encoding()).get()).is_ok_and(|f| f.reading_enabled()) {
                return None;
            }
            let data = p.decoded().into_owned();
            #[cfg(test)]
            tests::GENERIC_DECODED.with(|n| n.set(n.get() + data.len()));
            Some((id, data))
        })
        .collect()
}

/// Enough decoded bytes to sniff: `image::guess_format`'s longest signature is 12 bytes (WebP,
/// AVIF), and the image crate's own reader sniffs 16.
const SNIFF: usize = 16;

/// The first `SNIFF` bytes of `raw` decoded from `encoding` (all of it when shorter), decoded
/// into a fixed buffer by the rules of the decoder `decoded()` runs, mail-parser 1.0.2's, up to
/// the 16th byte that is settled. That decoder reserves room for all the encoded bytes it is
/// given before it writes one, so even a cut of the body allocated in proportion to the padding,
/// line breaks and skipped bytes before the 16th decoded byte: 1 MiB of spaces after twelve
/// base64 symbols made a PDF allocate about as much to be found not to be an image (PR #20
/// review). Here nothing is allocated, whatever the input.
fn decoded_prefix(raw: &[u8], encoding: mail_parser::Encoding) -> Prefix {
    let mut head = Prefix::default();
    match encoding {
        mail_parser::Encoding::Base64 => {
            for (bytes, n) in Base64Groups(raw) {
                head.put_all(&bytes[..n]);
                if head.full() {
                    break;
                }
            }
        }
        mail_parser::Encoding::QuotedPrintable => qp_prefix(raw, &mut head),
        mail_parser::Encoding::None => head.put_all(&raw[..raw.len().min(SNIFF)]),
    }
    #[cfg(test)]
    tests::GENERIC_DECODED.with(|n| n.set(n.get() + head.len));
    head
}

/// Up to `SNIFF` decoded bytes, and the spaces and tabs that quoted-printable has decoded after
/// them but not yet settled: they are dropped if a line break or the end follows, and kept
/// otherwise. Only as many of them as could still fit are held.
#[derive(Default)]
struct Prefix {
    bytes: [u8; SNIFF],
    len: usize,
    blanks: [u8; SNIFF],
    held: usize,
}

impl Prefix {
    fn get(&self) -> &[u8] {
        &self.bytes[..self.len]
    }

    fn full(&self) -> bool {
        self.len == SNIFF
    }

    fn put(&mut self, b: u8) {
        self.keep_blanks();
        if self.len < SNIFF {
            self.bytes[self.len] = b;
            self.len += 1;
        }
    }

    fn put_all(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.put(b);
        }
    }

    fn blank(&mut self, b: u8) {
        if self.len + self.held < SNIFF {
            self.blanks[self.held] = b;
            self.held += 1;
        }
    }

    fn keep_blanks(&mut self) {
        let held = std::mem::take(&mut self.held);
        self.bytes[self.len..self.len + held].copy_from_slice(&self.blanks[..held]);
        self.len += held;
    }

    fn drop_blanks(&mut self) {
        self.held = 0;
    }
}

/// Quoted-printable `raw` decoded into `head` until it is full, by mail-parser 1.0.2's rules for
/// a body: `=` and two hex digits (either case) is that byte; `=`, spaces and tabs, and a line
/// break or the end is a soft break, nothing; any other `=` is kept with the byte after it,
/// unless that byte is a CR, which goes; a line break (CRLF or LF) is kept and drops the spaces
/// and tabs before it, as the end does; a CR without its LF goes; every other byte is itself.
fn qp_prefix(raw: &[u8], head: &mut Prefix) {
    let hex = |b: u8| (b as char).to_digit(16);
    let mut i = 0;
    while let Some(&b) = raw.get(i) {
        if head.full() {
            return;
        }
        let rest = &raw[i + 1..];
        i += 1;
        match b {
            b'=' => {
                if let [h, l, ..] = *rest
                    && let (Some(h), Some(l)) = (hex(h), hex(l))
                {
                    head.put(((h << 4) | l) as u8);
                    i += 2;
                    continue;
                }
                let pad = rest.iter().take_while(|&&c| c == b' ' || c == b'\t').count();
                match &rest[pad..] {
                    [] => i += pad,
                    [b'\n', ..] => i += pad + 1,
                    [b'\r', b'\n', ..] => i += pad + 2,
                    // Malformed: the `=` and the byte right after it, padding or not.
                    _ => {
                        head.put(b'=');
                        if rest[0] != b'\r' {
                            head.put(rest[0]);
                        }
                        i += 1;
                        continue;
                    }
                }
                // A soft break settles the spaces and tabs before it.
                head.keep_blanks();
            }
            b'\r' if rest.first() == Some(&b'\n') => {
                head.drop_blanks();
                head.put(b'\r');
                head.put(b'\n');
                i += 1;
            }
            b'\n' => {
                head.drop_blanks();
                head.put(b'\n');
            }
            b'\r' => {}
            b' ' | b'\t' => head.blank(b),
            _ => head.put(b),
        }
    }
}

/// The Content-IDs that the HTML's `<img src="cid:…">` elements show. It walks the tree, as
/// `html.rs` does, rather than taking a CSS selector, whose parser the web build does not carry.
fn img_cids(html: &str) -> std::collections::HashSet<String> {
    scraper::Html::parse_document(html)
        .tree
        .values()
        .filter_map(|n| match n {
            scraper::Node::Element(e) if e.name() == "img" => e.attr("src"),
            _ => None,
        })
        .filter_map(|src| src.trim().strip_prefix("cid:").map(str::to_string))
        .collect()
}

pub fn parse(raw: &[u8]) -> Option<mail_parser::Message<'_>> {
    MessageParser::new().parse(raw)
}

fn bracket(id: &str) -> String {
    let id = id.trim();
    if id.starts_with('<') { id.to_string() } else { format!("<{id}>") }
}

fn people(list: Option<mail_parser::AddressList>) -> Vec<(String, String)> {
    list.map(|l| {
        l.mailboxes()
            .map(|m| (m.name().unwrap_or("").to_string(), m.address().unwrap_or("").to_string()))
            .collect()
    })
    .unwrap_or_default()
}

struct Parsed {
    msg: Msg,
    words: [Vec<String>; 3],
}

fn parse_one(folder: u8, file: String, raw: &[u8], source: Source, flags: &[String]) -> Option<Parsed> {
    let m = parse(raw)?;
    let r: MessageRef = m.root();
    let mid = bracket(r.message_id().unwrap_or(&file));
    let refs: Vec<String> =
        r.references().map(|l| l.iter().map(bracket).collect()).unwrap_or_default();
    let irt = r.in_reply_to().and_then(|l| l.first().map(bracket));
    let root = refs.first().cloned().or(irt).unwrap_or_else(|| mid.clone());
    let subject = r.subject().unwrap_or("").to_string();
    let (from_name, from_addr) = people(r.from()).into_iter().next().unwrap_or_default();
    let text = body_text(&m);
    let attachments = m.parts().any(|p| !p.is_multipart() && is_attachment_part(&p));
    let words = [
        dedup(words(&subject)),
        dedup(words(&format!("{from_name} {from_addr}"))),
        dedup(words(&text)),
    ];
    Some(Parsed {
        words,
        msg: Msg {
            folder,
            file,
            mid,
            root,
            refs: if refs.is_empty() { r.in_reply_to().and_then(|l| l.first().map(bracket)).into_iter().collect() } else { refs },
            thread: 0,
            snippet: snippet(&text),
            subject,
            from_name,
            from_addr,
            to: people(r.to()),
            cc: people(r.cc()),
            date: r.date().map(|d| d.to_timestamp()).unwrap_or(0),
            attachments,
            seen: flags.iter().any(|f| f == "seen"),
            flagged: flags.iter().any(|f| f == "flagged"),
            source,
            words: Default::default(),
        },
    })
}

fn dedup(mut v: Vec<String>) -> Vec<String> {
    v.sort_unstable();
    v.dedup();
    v
}

/// The mbox's messages as `(start, end)` byte ranges, each still mboxrd-escaped.
pub fn split_mbox(buf: &[u8]) -> Vec<(usize, usize)> {
    let mut starts = Vec::new();
    let mut pos = 0;
    while pos < buf.len() {
        let end = buf[pos..].iter().position(|&b| b == b'\n').map_or(buf.len(), |i| pos + i + 1);
        if buf[pos..end].starts_with(b"From ") {
            starts.push((pos, end));
        }
        pos = end;
    }
    let mut out = Vec::new();
    for (i, &(_, body)) in starts.iter().enumerate() {
        let next = starts.get(i + 1).map_or(buf.len(), |s| s.0);
        out.push((body, next));
    }
    out
}

pub fn unescape_mboxrd(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    for line in bytes.split_inclusive(|&b| b == b'\n') {
        let quoted = line.iter().take_while(|&&b| b == b'>').count();
        if quoted > 0 && line[quoted..].starts_with(b"From ") {
            out.extend_from_slice(&line[1..]);
        } else {
            out.extend_from_slice(line);
        }
    }
    // The writer ends each message with the blank line that separates it from the next.
    if out.ends_with(b"\n\n") {
        out.pop();
    }
    out
}

/// One message to load: folder, file name ("Inbox/00042.eml"), where its bytes are.
pub struct Item {
    pub folder: u8,
    pub file: String,
    pub source: Source,
}

impl Store {
    /// A store with no mail: the window shows it until the real one is read (native start-up).
    pub fn empty() -> Store {
        Store { msgs: Vec::new(), threads: Vec::new(), vocab: Vec::new() }
    }

    /// The native store: `MAIL_STORE`'s folders of `.eml` files and `flags.json`.
    pub fn open_dir(dir: &std::path::Path) -> Store {
        let flags = std::fs::read_to_string(dir.join("flags.json")).unwrap_or_default();
        let mut items = Vec::new();
        for (f, name) in FOLDERS.iter().enumerate() {
            let mut files: Vec<_> = std::fs::read_dir(dir.join(name))
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "eml"))
                .collect();
            files.sort();
            for p in files {
                let file = format!("{name}/{}", p.file_name().unwrap().to_string_lossy());
                items.push(Item { folder: f as u8, file, source: Source::File(p) });
            }
        }
        Store::load(items, &flags)
    }

    /// The web store: one fetched mbox per folder, in the `.eml` files' order (SPEC §1).
    pub fn from_mboxes(mboxes: Vec<Vec<u8>>, flags: &str) -> Store {
        let mut items = Vec::new();
        for (f, buf) in mboxes.into_iter().enumerate() {
            let buf = Arc::new(buf);
            for (i, (a, b)) in split_mbox(&buf).into_iter().enumerate() {
                let file = format!("{}/{:05}.eml", FOLDERS[f], i + 1);
                items.push(Item { folder: f as u8, file, source: Source::Mbox(buf.clone(), a, b) });
            }
        }
        Store::load(items, flags)
    }

    pub fn load(items: Vec<Item>, flags_json: &str) -> Store {
        let flags: HashMap<String, Vec<String>> = serde_json::from_str(flags_json).unwrap_or_default();
        let none = Vec::new();
        let work = |it: &Item| {
            let raw = it.source.bytes();
            let fl = flags.get(&it.file).unwrap_or(&none);
            parse_one(it.folder, it.file.clone(), &raw, it.source.clone(), fl)
        };
        let parsed: Vec<Parsed> = parallel_map(&items, work).into_iter().flatten().collect();

        let mut vocab: Vec<Box<str>> = Vec::new();
        {
            let mut seen = std::collections::HashSet::new();
            for p in &parsed {
                for field in &p.words {
                    for w in field {
                        if seen.insert(w.as_str()) {
                            vocab.push(w.as_str().into());
                        }
                    }
                }
            }
        }
        vocab.sort_unstable();
        let mut msgs = Vec::with_capacity(parsed.len());
        for p in parsed {
            let mut m = p.msg;
            for (f, field) in p.words.iter().enumerate() {
                m.words[f] = field.iter().map(|w| vocab.binary_search_by(|v| (**v).cmp(w)).unwrap() as u32).collect();
                m.words[f].sort_unstable();
            }
            msgs.push(m);
        }
        let mut store = Store { msgs, threads: Vec::new(), vocab };
        store.rethread();
        store
    }

    fn rethread(&mut self) {
        let mut by_root: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, m) in self.msgs.iter().enumerate() {
            by_root.entry(m.root.clone()).or_default().push(i);
        }
        let mut threads: Vec<Thread> = by_root.into_iter().map(|(id, msgs)| Thread { id, msgs }).collect();
        threads.sort_by(|a, b| a.id.cmp(&b.id));
        for (t, th) in threads.iter_mut().enumerate() {
            th.msgs.sort_by_key(|&i| (self.msgs[i].date, self.msgs[i].mid.clone()));
            for &i in &th.msgs {
                self.msgs[i].thread = t as u32;
            }
        }
        self.threads = threads;
    }

    /// The `References` of a reply to message `i`.
    pub fn references_for_reply(&self, i: usize) -> Vec<String> {
        let m = &self.msgs[i];
        let mut refs = m.refs.clone();
        refs.push(m.mid.clone());
        refs
    }

    /// Adds a saved draft to the Drafts folder.
    pub fn add(&mut self, folder: u8, file: String, raw: Vec<u8>) {
        let parsed = Self::parse_draft(folder, file, raw);
        self.push(parsed.into_iter().collect());
    }

    /// The index in `self` of `other`'s message `i`, found by its Message-ID: the web build's
    /// window runs on an empty store until the worker answers, and what was selected, open or
    /// being answered then is found again in the worker's store.
    pub fn same_message(&self, other: &Store, i: usize) -> Option<usize> {
        let mid = &other.msgs.get(i)?.mid;
        self.msgs.iter().position(|m| &m.mid == mid)
    }

    /// Adds kept drafts to `folder` in this order, numbered from `first` on as `Drafts/NNNNN.eml`
    /// does (a draft that does not parse takes no number). However many there are, the
    /// vocabulary is merged and every message's ids remapped once, and the conversations are
    /// rebuilt once, as `add` does for one.
    pub fn add_drafts(&mut self, folder: u8, first: usize, raws: Vec<Vec<u8>>) {
        let mut parsed = Vec::with_capacity(raws.len());
        for raw in raws {
            let file = format!("{}/{:05}.eml", FOLDERS[folder as usize], first + parsed.len());
            parsed.extend(Self::parse_draft(folder, file, raw));
        }
        self.push(parsed);
    }

    fn parse_draft(folder: u8, file: String, raw: Vec<u8>) -> Option<Parsed> {
        let raw = Arc::new(raw);
        parse_one(folder, file, &raw, Source::Bytes(raw.clone()), &["seen".to_string()])
    }

    fn push(&mut self, parsed: Vec<Parsed>) {
        if parsed.is_empty() {
            return;
        }
        self.learn(parsed.iter().flat_map(|p| p.words.iter().flatten()));
        for p in parsed {
            let mut m = p.msg;
            for (f, field) in p.words.iter().enumerate() {
                m.words[f] = field.iter().map(|w| self.vocab.binary_search_by(|v| (**v).cmp(w)).unwrap() as u32).collect();
                m.words[f].sort_unstable();
            }
            self.msgs.push(m);
        }
        self.rethread();
    }

    /// Puts the words the vocabulary lacks into it, so a draft is found by its own words. The
    /// vocabulary stays sorted, which moves later words' ids; the move keeps order, so every
    /// message's sorted id lists stay sorted.
    fn learn<'a>(&mut self, words: impl Iterator<Item = &'a String>) {
        let mut fresh: Vec<&str> =
            words.map(String::as_str).filter(|w| self.vocab.binary_search_by(|v| (**v).cmp(w)).is_err()).collect();
        if fresh.is_empty() {
            return;
        }
        fresh.sort_unstable();
        fresh.dedup();
        let mut vocab: Vec<Box<str>> = Vec::with_capacity(self.vocab.len() + fresh.len());
        let mut moved = Vec::with_capacity(self.vocab.len());
        let mut fresh = fresh.into_iter().peekable();
        for v in std::mem::take(&mut self.vocab) {
            while let Some(w) = fresh.next_if(|w| *w < &*v) {
                vocab.push(w.into());
            }
            moved.push(vocab.len() as u32);
            vocab.push(v);
        }
        vocab.extend(fresh.map(Box::from));
        self.vocab = vocab;
        for m in &mut self.msgs {
            for id in m.words.iter_mut().flatten() {
                *id = moved[*id as usize];
            }
        }
    }

    pub fn unread(&self, folder: u8) -> usize {
        self.msgs.iter().filter(|m| m.folder == folder && !m.seen).count()
    }

    pub fn total(&self, folder: u8) -> usize {
        self.msgs.iter().filter(|m| m.folder == folder).count()
    }

    /// The folder's conversations, newest first, ties by conversation id (SPEC §3).
    pub fn conversations(&self, folder: u8) -> Vec<Row> {
        let mut rows: Vec<Row> = self
            .threads
            .iter()
            .enumerate()
            .filter_map(|(t, th)| self.row(t, th, folder, None))
            .collect();
        rows.sort_by(|a, b| self.msgs[b.newest].date.cmp(&self.msgs[a.newest].date));
        rows
    }

    fn row(&self, t: usize, th: &Thread, folder: u8, score: Option<u32>) -> Option<Row> {
        let here = th.msgs.iter().copied().filter(|&i| self.msgs[i].folder == folder);
        let newest = here.clone().max_by(|&a, &b| {
            let (ma, mb) = (&self.msgs[a], &self.msgs[b]);
            (ma.date, &ma.mid).cmp(&(mb.date, &mb.mid))
        })?;
        Some(Row {
            thread: t as u32,
            newest,
            count: th.msgs.len(),
            unread: here.clone().any(|i| !self.msgs[i].seen),
            starred: here.clone().any(|i| self.msgs[i].flagged),
            attachment: th.msgs.iter().any(|&i| self.msgs[i].attachments),
            score,
        })
    }

    /// The ranked conversations for `query` (SPEC §3), and its words.
    pub fn search(&self, folder: u8, query: &str) -> (Vec<Row>, Vec<String>) {
        let q = words(query);
        let rows = self.conversations(folder);
        if q.is_empty() {
            return (rows, q);
        }
        let matchers: Vec<Matcher> = q.iter().enumerate().map(|(i, w)| self.matcher(w, i == q.len() - 1)).collect();
        let mut hits: Vec<Row> = rows
            .into_iter()
            .filter_map(|mut r| {
                let best = self.threads[r.thread as usize]
                    .msgs
                    .iter()
                    .filter(|&&i| self.msgs[i].folder == folder)
                    .filter_map(|&i| self.score(&self.msgs[i], &matchers))
                    .max()?;
                r.score = Some(best);
                Some(r)
            })
            .collect();
        hits.sort_by(|a, b| b.score.cmp(&a.score));
        (hits, q)
    }

    fn score(&self, m: &Msg, matchers: &[Matcher]) -> Option<u32> {
        let mut total = 0;
        for mt in matchers {
            let best = [SUBJECT, SENDER, BODY]
                .into_iter()
                .filter(|&f| mt.hits(&m.words[f]))
                .map(|f| WEIGHT[f])
                .max()?;
            total += best;
        }
        Some(total)
    }

    fn matcher(&self, q: &str, last: bool) -> Matcher {
        if is_cjk(q) {
            let mut bits = vec![0u64; self.vocab.len().div_ceil(64)];
            for (i, w) in self.vocab.iter().enumerate() {
                if w.contains(q) {
                    bits[i / 64] |= 1 << (i % 64);
                }
            }
            Matcher::Set(bits)
        } else if last {
            let lo = self.vocab.partition_point(|w| &**w < q);
            let hi = lo + self.vocab[lo..].partition_point(|w| w.starts_with(q));
            Matcher::Range(lo as u32, hi as u32)
        } else {
            match self.vocab.binary_search_by(|w| (**w).cmp(q)) {
                Ok(i) => Matcher::Range(i as u32, i as u32 + 1),
                Err(_) => Matcher::Range(0, 0),
            }
        }
    }

    /// Moves the conversation's Inbox messages to Archive.
    pub fn archive(&mut self, thread: u32) {
        for &i in &self.threads[thread as usize].msgs {
            if self.msgs[i].folder == INBOX {
                self.msgs[i].folder = ARCHIVE;
            }
        }
    }
}

/// How one query word is matched against a field's sorted word ids.
enum Matcher {
    /// Exact and prefix matches are a contiguous range of the sorted vocabulary.
    Range(u32, u32),
    /// Japanese substrings: a bit per vocabulary word.
    Set(Vec<u64>),
}

impl Matcher {
    fn hits(&self, field: &[u32]) -> bool {
        match self {
            Matcher::Range(lo, hi) => {
                let i = field.partition_point(|x| x < lo);
                i < field.len() && field[i] < *hi
            }
            Matcher::Set(bits) => field.iter().any(|&x| bits[x as usize / 64] & (1 << (x % 64)) != 0),
        }
    }
}

/// What the web build's store worker (`src/bin/store-worker.rs`) posts to the page: the parsed
/// store without the message bytes, and the four mboxes the messages are ranges of. The page
/// decodes the index and parses none of their mail (FAIRNESS B11).
#[cfg(target_arch = "wasm32")]
pub mod wire {
    use super::{Arc, Source, Store};

    /// The index, and each folder's mbox in folder order (empty for a folder with no mail).
    pub fn encode(store: Store) -> (Vec<u8>, Vec<Vec<u8>>) {
        let ranges: Vec<(usize, usize)> = store
            .msgs
            .iter()
            .map(|m| match &m.source {
                Source::Mbox(_, a, b) => (*a, *b),
                _ => (0, 0),
            })
            .collect();
        let index = bincode::serialize(&(&store, ranges)).unwrap_or_default();
        let mut bufs: Vec<Arc<Vec<u8>>> = vec![Arc::default(); super::FOLDERS.len()];
        for m in &store.msgs {
            if let Source::Mbox(b, _, _) = &m.source {
                bufs[m.folder as usize] = b.clone();
            }
        }
        drop(store);
        let mboxes = bufs.into_iter().map(|b| Arc::try_unwrap(b).unwrap_or_else(|b| (*b).clone())).collect();
        (index, mboxes)
    }

    pub fn decode(index: &[u8], mboxes: Vec<Arc<Vec<u8>>>) -> Option<Store> {
        let (mut store, ranges): (Store, Vec<(usize, usize)>) = bincode::deserialize(index).ok()?;
        for (m, (a, b)) in store.msgs.iter_mut().zip(ranges) {
            m.source = Source::Mbox(mboxes.get(m.folder as usize)?.clone(), a, b);
        }
        Some(store)
    }
}

fn parallel_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    #[cfg(target_arch = "wasm32")]
    {
        items.iter().map(f).collect()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let n = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
        let chunk = items.len().div_ceil(n).max(1);
        std::thread::scope(|s| {
            let handles: Vec<_> = items.chunks(chunk).map(|c| s.spawn(|| c.iter().map(&f).collect::<Vec<R>>())).collect();
            handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    thread_local! {
        /// Bytes `inline_parts` transfer-decoded from generic (untyped or octet-stream) parts on
        /// this thread: the sniffed prefixes and the parts decoded whole.
        pub(super) static GENERIC_DECODED: Cell<usize> = const { Cell::new(0) };
    }

    fn base64(data: &[u8]) -> String {
        const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for (i, c) in data.chunks(3).enumerate() {
            if i > 0 && i % 19 == 0 {
                out.push_str("\r\n");
            }
            let n = c.iter().enumerate().fold(0u32, |n, (k, &b)| n | (u32::from(b) << (16 - 8 * k)));
            for k in 0..4 {
                out.push(if k <= c.len() { A[((n >> (18 - 6 * k)) & 63) as usize] as char } else { '=' });
            }
        }
        out
    }

    /// Every byte escaped, with a soft line break after every 25 escapes (75 columns).
    fn quoted_printable(data: &[u8]) -> String {
        let mut out = String::new();
        for (i, b) in data.iter().enumerate() {
            if i > 0 && i % 25 == 0 {
                out.push_str("=\r\n");
            }
            out.push_str(&format!("={b:02X}"));
        }
        out
    }

    /// A message whose HTML shows one `application/octet-stream` part, `body` in `encoding`.
    fn shown_generic(encoding: &str, body: &str) -> String {
        [
            "From: a@example.com",
            "Subject: one generic part",
            "MIME-Version: 1.0",
            "Content-Type: multipart/related; boundary=\"b\"",
            "",
            "--b",
            "Content-Type: text/html",
            "",
            "<p><img src=\"cid:part@x\"></p>",
            "--b",
            "Content-Type: application/octet-stream",
            "Content-ID: <part@x>",
            &format!("Content-Transfer-Encoding: {encoding}"),
            "",
            body,
            "--b--",
            "",
        ]
        .join("\r\n")
    }

    fn pdf() -> Vec<u8> {
        let mut pdf = b"%PDF-1.4\n".to_vec();
        pdf.extend((0..60_000u32).map(|i| b"0123456789 obj\n"[i as usize % 15]));
        pdf
    }

    /// PR #20 review: a generic part the HTML shows is sniffed from a bounded decoded prefix. A
    /// 60 KB PDF is never decoded whole when its message opens, in either transfer encoding; an
    /// image is, once its prefix says it is one.
    #[test]
    fn a_generic_part_is_decoded_whole_only_when_its_prefix_is_an_image() {
        let decoded = |raw: &str| {
            GENERIC_DECODED.with(|n| n.set(0));
            let msg = super::parse(raw.as_bytes()).unwrap();
            let inline = super::inline_parts(&msg);
            (inline, GENERIC_DECODED.with(Cell::get))
        };
        let pdf = pdf();
        for (encoding, body) in [("base64", base64(&pdf)), ("quoted-printable", quoted_printable(&pdf))] {
            let (inline, n) = decoded(&shown_generic(encoding, &body));
            assert!(inline.is_empty(), "{encoding}: {:?}", inline.keys());
            assert!(n <= 2 * super::SNIFF, "{encoding}: {n} bytes of a {}-byte PDF decoded", pdf.len());
        }
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.extend(std::iter::repeat_n(7u8, 5_000));
        for (encoding, body) in [("base64", base64(&png)), ("quoted-printable", quoted_printable(&png))] {
            let (inline, n) = decoded(&shown_generic(encoding, &body));
            assert_eq!(inline.get("part@x"), Some(&png), "{encoding}");
            assert!(n > png.len() && n <= png.len() + 2 * super::SNIFF, "{encoding}: {n}");
        }
    }

    /// The prefix is the decoded part's start, long enough for every signature `guess_format`
    /// knows, and sniffs as the whole part does, however the encoding's lines and escapes fall.
    #[test]
    fn the_sniffed_prefix_is_the_start_of_the_decoded_part() {
        let webp = b"RIFF\x10\0\0\0WEBPVP8 rest".to_vec();
        let gif = b"GIF89a\x01\0\x01\0".to_vec();
        let jpeg = [0xff, 0xd8, 0xff, 0xe0].repeat(40);
        let samples = [pdf(), webp, gif, jpeg, b"\x89PNG".to_vec(), Vec::new()];
        for data in &samples {
            // Literal where it can be, escaped where it must: one long line.
            let qp_text: String = data
                .iter()
                .map(|&b| if b.is_ascii_graphic() && b != b'=' { (b as char).to_string() } else { format!("={b:02X}") })
                .collect();
            for (encoding, body) in [
                ("base64", base64(data)),
                ("base64", base64(data).replace("\r\n", " \r\n\t")),
                ("quoted-printable", quoted_printable(data)),
                ("quoted-printable", qp_text),
                ("binary", String::from_utf8_lossy(data).into_owned()),
            ] {
                let raw = shown_generic(encoding, &body);
                let msg = super::parse(raw.as_bytes()).unwrap();
                let part = msg.parts().find(|p| p.content_id().is_some()).unwrap();
                let (head, whole) = (super::decoded_prefix(part.raw_body(), part.encoding()), part.decoded());
                let head = head.get();
                assert!(whole.starts_with(head), "{encoding} {:?}: {head:?}", &data[..data.len().min(12)]);
                assert!(head.len() >= super::SNIFF.min(whole.len()), "{encoding}: {} of {}", head.len(), whole.len());
                assert_eq!(image::guess_format(head).ok(), image::guess_format(&whole).ok(), "{encoding}");
            }
        }
    }

    /// The part of `raw` (a message from `shown_generic`) that has a Content-ID: its sniffed
    /// prefix and its whole decoding.
    fn prefix_and_whole(raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let msg = super::parse(raw).unwrap();
        let part = msg.parts().find(|p| p.content_id().is_some()).unwrap();
        (super::decoded_prefix(part.raw_body(), part.encoding()).get().to_vec(), part.decoded().into_owned())
    }

    /// PR #20 review: a soft line break carrying spaces or tabs before its line break decodes to
    /// nothing, so it must not count toward the sniffed bytes. A GIF labelled octet-stream whose
    /// first line is `G=`, 20 spaces and CRLF is still shown, as are the same bytes under the
    /// other forms quoted-printable allows: LF line breaks, tabs, lowercase hex, and soft breaks
    /// with and without padding.
    #[test]
    fn a_soft_break_padded_with_white_space_does_not_hide_an_image() {
        let mut gif = b"GIF89a\x01\0\x01\0\x80\0\0".to_vec();
        gif.extend((0..200u8).map(|i| i.wrapping_mul(37)));
        let escaped = |b: &u8, hex: fn(u8) -> String| match b {
            b'!'..=b'<' | b'>'..=b'~' if *b != b'-' => (*b as char).to_string(),
            _ => hex(*b),
        };
        let upper = |b: u8| format!("={b:02X}");
        let lower = |b: u8| format!("={b:02x}");
        let rest = |hex: fn(u8) -> String| gif[1..].iter().map(|b| escaped(b, hex)).collect::<String>();
        let bodies = [
            format!("G={}\r\n{}", " ".repeat(20), rest(upper)),
            format!("G={}\n{}", "\t".repeat(20), rest(upper)),
            format!("G= \t \t\r\n{}", rest(lower)),
            gif.iter().map(|b| format!("{}=\r\n", lower(*b))).collect(),
            gif.iter().map(|b| format!("{}={}\n", escaped(b, upper), " \t".repeat(9))).collect(),
            gif.iter().map(|b| format!("{}= \r\n=\t\r\n", escaped(b, lower))).collect(),
        ];
        for body in &bodies {
            let raw = shown_generic("quoted-printable", body);
            let (head, whole) = prefix_and_whole(raw.as_bytes());
            assert_eq!(whole, gif, "{body:?}");
            assert_eq!(head, &gif[..super::SNIFF], "{body:?}");
            let msg = super::parse(raw.as_bytes()).unwrap();
            assert_eq!(super::inline_parts(&msg).get("part@x"), Some(&gif), "{body:?}");
        }
    }

    /// Property: for any quoted-printable body, well formed or not, the sniffed prefix is the
    /// whole decoding's first SNIFF bytes (all of it when shorter). The bodies are generated from
    /// a fixed seed: literals, 8-bit bytes, escapes in either case, soft breaks with up to 30
    /// spaces and tabs before CRLF or LF, hard breaks with white space before them, bare CRs,
    /// malformed escapes, lone `=`s, and now and then a line longer than 998 bytes or a long run
    /// (PR #20 review: the prefix's buffer is fixed, so long runs that decode to little must not
    /// cut it short): thousands of blanks padding a soft break or mid-line, hundreds of soft
    /// breaks in a row, bare CRs or hard breaks; a third start with an image's signature.
    #[test]
    fn the_prefix_is_the_whole_decodings_start_for_any_quoted_printable_body() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % n as u64) as usize
        };
        const LITERAL: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!\"#$%&'()*+,./:;<>?@[\\]^_`{|}~";
        const HEX: &[u8] = b"0123456789ABCDEFabcdef";
        let signatures: [&[u8]; 3] = [b"GIF89a", b"\x89PNG\r\n\x1a\n", b"\xff\xd8\xff"];
        for case in 0..4000 {
            let mut body = Vec::new();
            if next(3) == 0 {
                for &b in signatures[next(3)] {
                    if LITERAL.contains(&b) && next(2) == 0 {
                        body.push(b);
                    } else {
                        let hex = if next(2) == 0 { format!("={b:02X}") } else { format!("={b:02x}") };
                        body.extend(hex.bytes());
                    }
                    if next(4) == 0 {
                        body.push(b'=');
                        body.extend((0..next(31)).map(|_| if next(2) == 0 { b' ' } else { b'\t' }));
                        body.extend_from_slice(if next(2) == 0 { b"\r\n" } else { b"\n" });
                    }
                }
            }
            for _ in 0..next(120) {
                let pad = |next: &mut dyn FnMut(usize) -> usize, most: usize| -> Vec<u8> {
                    (0..next(most + 1)).map(|_| if next(2) == 0 { b' ' } else { b'\t' }).collect()
                };
                let brk: &[u8] = if next(2) == 0 { b"\r\n" } else { b"\n" };
                match next(12) {
                    0..=3 => body.push(LITERAL[next(LITERAL.len())]),
                    4 => body.push(0x80 + next(128) as u8),
                    5 | 6 => {
                        body.push(b'=');
                        body.push(HEX[next(HEX.len())]);
                        body.push(HEX[next(HEX.len())]);
                    }
                    7 => {
                        body.push(b'=');
                        body.extend(pad(&mut next, 30));
                        body.extend_from_slice(brk);
                    }
                    8 => {
                        body.extend(pad(&mut next, 3));
                        body.extend_from_slice(brk);
                    }
                    9 => body.extend(pad(&mut next, 3)),
                    10 => body.push(b'\r'),
                    _ => match next(5) {
                        0 => body.extend((0..1000 + next(200)).map(|_| LITERAL[next(LITERAL.len())])),
                        1 => match next(6) {
                            0 => {
                                body.push(b'=');
                                body.extend(pad(&mut next, 3000));
                                body.extend_from_slice(brk);
                            }
                            1 => body.extend(pad(&mut next, 3000)),
                            2 => body.extend(brk.repeat(next(500))),
                            3 => body.extend(b"=\r\n".repeat(next(500))),
                            4 => body.extend(std::iter::repeat_n(b'\r', next(2000))),
                            _ => body.push(b'='),
                        },
                        2 => body.extend_from_slice(b"=G"),
                        3 => body.extend([b'=', HEX[next(HEX.len())], b'z']),
                        _ => body.extend(b"==".iter().copied().chain([HEX[next(HEX.len())]])),
                    },
                }
            }
            let mut raw = shown_generic("quoted-printable", "").into_bytes();
            let at = raw.len() - "\r\n--b--\r\n".len();
            raw.splice(at..at, body.iter().copied());
            let (head, whole) = prefix_and_whole(&raw);
            let n = super::SNIFF.min(whole.len());
            assert_eq!(head.get(..n), Some(&whole[..n]), "case {case}: {:?}", String::from_utf8_lossy(&body));
            assert_eq!(head.len(), n, "case {case}");
        }
    }

    /// Property (PR #20 review): the size counted for a base64 attachment is the length that
    /// mail-parser's decoder gives it, well formed or not. Seeded random bodies of symbols, white
    /// space (SP, HT, CR, LF, VT, FF), `=` anywhere, bytes outside the alphabet (`!`, `-`, `_`,
    /// `.`, `:`, NUL, 8-bit) and now and then a run of thousands of symbols, as a long line of a
    /// real file is.
    #[test]
    fn the_counted_base64_size_is_the_decoded_length_for_any_body() {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut next = move |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % n as u64) as usize
        };
        const SYMBOLS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        const SPACE: &[u8] = b" \t\r\n\x0b\x0c";
        const STRAY: &[u8] = b"!-_.:\0\x80\xc3\xff";
        let (mut malformed, mut padded) = (0, 0);
        for case in 0..4000 {
            let mut body = Vec::new();
            for _ in 0..next(200) {
                match next(20) {
                    0..=11 => body.push(SYMBOLS[next(SYMBOLS.len())]),
                    12 | 13 => body.push(SPACE[next(SPACE.len())]),
                    14 => body.extend_from_slice(b"\r\n"),
                    15 | 16 => body.push(b'='),
                    17 | 18 => body.push(STRAY[next(STRAY.len())]),
                    _ => body.extend((0..4000 + next(5000)).map(|_| SYMBOLS[next(SYMBOLS.len())])),
                }
            }
            let (decoded, bad) = mail_parser::Encoding::Base64.decode_checked(&body);
            malformed += usize::from(bad);
            padded += usize::from(!bad && body.contains(&b'='));
            assert_eq!(super::base64_size(&body), decoded.len(), "case {case}: {:?}", String::from_utf8_lossy(&body));
        }
        // Both of mail-parser's paths were taken, the strict count's and the tolerant decoder's.
        assert!(malformed > 1000 && padded > 50, "malformed {malformed}, well-formed with padding {padded}");
    }

    /// Property (PR #20 review): the base64 prefix, decoded group by group into a fixed buffer, is
    /// the first SNIFF bytes of what mail-parser's decoder gives (all of it when shorter), and the
    /// groups together are the whole decoding. Seeded random bodies as above, and now and then a
    /// long run that decodes to nothing: thousands of spaces, CRLFs, stray bytes or `=`s, or up to
    /// 300 symbol-pad pairs. A third start with an image's signature, half of those after up to 59
    /// such pairs, the rest of the body following.
    #[test]
    fn the_base64_prefix_is_the_decoders_start_for_any_body() {
        let mut state = 0x6a09_e667_f3bc_c908u64;
        let mut next = move |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % n as u64) as usize
        };
        const SYMBOLS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        const SPACE: &[u8] = b" \t\r\n\x0b\x0c";
        const STRAY: &[u8] = b"!-_.:\0\x80\xc3\xff";
        let signatures: [&[u8]; 3] = [b"GIF89a", b"\x89PNG\r\n\x1a\n", b"\xff\xd8\xff"];
        let (mut malformed, mut long) = (0, 0);
        for case in 0..4000 {
            let mut body = Vec::new();
            if next(3) == 0 {
                // Half of them after a run of symbol-pad pairs, which decode to nothing (PR #20
                // review: a cut after 24 symbols left `A=` pairs nothing to sniff).
                for _ in 0..next(2) * next(60) {
                    body.extend([SYMBOLS[next(SYMBOLS.len())], b'=']);
                }
                let sig = base64(signatures[next(3)]);
                body.extend(sig.trim_end_matches('=').bytes().take(4 * next(3) + 2 + next(3)));
            }
            for _ in 0..next(120) {
                match next(25) {
                    0..=11 => body.push(SYMBOLS[next(SYMBOLS.len())]),
                    12 | 13 => body.push(SPACE[next(SPACE.len())]),
                    14 => body.extend_from_slice(b"\r\n"),
                    15 | 16 => body.push(b'='),
                    17 | 18 => body.push(STRAY[next(STRAY.len())]),
                    19 => body.extend(std::iter::repeat_n(b' ', 1000 + next(5000))),
                    20 => body.extend(b"\r\n".repeat(500 + next(2000))),
                    21 => body.extend((0..1000 + next(3000)).map(|_| STRAY[next(STRAY.len())])),
                    22 => body.extend(std::iter::repeat_n(b'=', 1 + next(2000))),
                    23 => (0..1 + next(300)).for_each(|_| body.extend([SYMBOLS[next(SYMBOLS.len())], b'='])),
                    _ => body.extend((0..1000 + next(3000)).map(|_| SYMBOLS[next(SYMBOLS.len())])),
                }
            }
            let (decoded, bad) = mail_parser::Encoding::Base64.decode_checked(&body);
            malformed += usize::from(bad);
            long += usize::from(body.len() > 5000);
            let groups: Vec<u8> = super::Base64Groups(&body).flat_map(|(b, n)| b.into_iter().take(n)).collect();
            assert_eq!(groups, decoded.as_ref(), "case {case}: {:?}", String::from_utf8_lossy(&body));
            let head = super::decoded_prefix(&body, mail_parser::Encoding::Base64);
            let n = super::SNIFF.min(decoded.len());
            assert_eq!(head.get(), &decoded[..n], "case {case}: {:?}", String::from_utf8_lossy(&body));
        }
        assert!(malformed > 1000 && long > 1000, "malformed {malformed}, long {long}");
    }
}
