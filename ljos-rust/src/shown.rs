//! One message as the reading pane shows it: its header, its plain text
//! as paragraphs, its attachments as cards, and its HTML sanitised.

use std::cell::RefCell;
use std::collections::HashMap;

use ljos::prelude::*;

use crate::format;

fn text(s: &str) -> Value {
    Value::from(s)
}

/// The header of the message the pane shows. `Default` is no message.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Header {
    pub file: String,
    pub subject: String,
    pub name: String,
    pub addr: String,
    /// The recipients that fit, and how many more there are.
    pub to: String,
    pub to_more: i32,
    pub cc: String,
    pub cc_more: i32,
    /// Milliseconds since 1970, UTC.
    pub date: f64,
    pub text: String,
    pub has_html: bool,
}

fn names(list: &[mailstore::Addr]) -> Vec<String> {
    list.iter().map(|a| if a.name.is_empty() { a.addr.clone() } else { a.name.clone() }).collect()
}

/// Message `idx`'s header.
pub fn header(mail: &mailstore::Store, idx: usize) -> Header {
    let m = &mail.messages[idx];
    let (to, to_more) = format::fit(&names(&m.to));
    let (cc, cc_more) = format::fit(&names(&m.cc));
    Header {
        file: m.file.clone(),
        subject: m.subject.clone(),
        name: m.from.name.clone(),
        addr: m.from.addr.clone(),
        to,
        to_more: to_more as i32,
        cc,
        cc_more: cc_more as i32,
        date: (m.date * 1000) as f64,
        text: m.text.clone(),
        has_html: m.has_html,
    }
}

/// The roles of an attachment card.
pub const CARD_ROLES: &[&str] = &["name", "mime", "size", "image", "url", "icon", "part"];

/// Message `idx`'s attachments as cards: an image (one the rich text can
/// decode) carries its bytes as a `data:` URL for the preview.
pub fn cards(mail: &mailstore::Store, idx: usize) -> Vec<Vec<Value>> {
    let m = &mail.messages[idx];
    m.attachments
        .iter()
        .enumerate()
        .map(|(k, a)| {
            let image = format::shows_image(&a.mime);
            let url = if image {
                mail.attachment_bytes(idx, k).map(|b| format::data_url(&a.mime, &b)).unwrap_or_default()
            } else {
                String::new()
            };
            vec![
                text(if a.name.is_empty() { "attachment" } else { &a.name }),
                text(&a.mime),
                Value::from(a.size as f64),
                Value::from(image && !url.is_empty()),
                text(&url),
                text(format::icon_of(&a.mime, &a.name)),
                Value::from(k as i32),
            ]
        })
        .collect()
}

/// The roles of an earlier message's row.
pub const EARLIER_ROLES: &[&str] = &["file", "name", "addr", "date", "snippet", "text", "expanded"];

/// Message `idx` as one of the rows before the newest, collapsed.
pub fn earlier(mail: &mailstore::Store, idx: usize) -> Vec<Value> {
    let m = &mail.messages[idx];
    vec![
        text(&m.file),
        text(&m.from.name),
        text(&m.from.addr),
        Value::from((m.date * 1000) as f64),
        text(&mailstore::snippet(&m.text)),
        text(&m.text),
        Value::from(false),
    ]
}

/// The remote images an HTML body would load, in order, once each.
pub fn remote_urls(html: &str) -> Vec<String> {
    let seen = RefCell::new(Vec::<String>::new());
    let record = |src: &str| -> Option<String> {
        let mut s = seen.borrow_mut();
        if !s.iter().any(|u| u == src) {
            s.push(src.to_string());
        }
        None
    };
    mailstore::sanitize_remote(html, true, &|_| None, &format::box_url, &record);
    seen.into_inner()
}

/// The HTML of message `idx` as the pane shows it, and how many remote
/// images are still blocked: `cid:` images from its own parts, each loaded
/// remote image as its `data:` URL, every other one a box of its size.
pub fn render(
    mail: &mailstore::Store,
    idx: usize,
    src: &str,
    images: &HashMap<String, String>,
    remote: &[String],
) -> (String, usize) {
    let cid = |c: &str| mail.part_by_cid(idx, c).map(|(mime, bytes)| format::data_url(&mime, &bytes));
    if images.is_empty() {
        let s = mailstore::sanitize(src, false, &cid, &format::box_url);
        return (s.html, s.blocked);
    }
    let lookup = |u: &str| images.get(u).cloned();
    let s = mailstore::sanitize_remote(src, true, &cid, &format::box_url, &lookup);
    (s.html, remote.iter().filter(|u| !images.contains_key(*u)).count())
}

/// A reply's To, Subject and body (SPEC §5): to the sender, `Re: ` once,
/// the text quoted under `intro`.
pub fn reply_fields(m: &mailstore::Message, intro: &str) -> (String, String, String) {
    reply_to(&m.from, &m.subject, &m.text, intro)
}

fn reply_to(from: &mailstore::Addr, subject: &str, text: &str, intro: &str) -> (String, String, String) {
    let to = if from.name.is_empty() { from.addr.clone() } else { format!("{} <{}>", from.name, from.addr) };
    let has_re = {
        let t = subject.trim_start();
        // `get` and not an index: a subject may start with a character
        // wider than one byte.
        t.get(..2).is_some_and(|re| re.eq_ignore_ascii_case("re")) && t[2..].trim_start().starts_with(':')
    };
    let subject = if has_re { subject.to_string() } else { format!("Re: {subject}") };
    let quoted: Vec<String> =
        text.split('\n').map(|l| if l.starts_with('>') { format!(">{l}") } else { format!("> {l}") }).collect();
    (to, subject, format!("\n\n{intro}\n{}", quoted.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(name: &str, subject: &str, text: &str, intro: &str) -> (String, String, String) {
        reply_to(&mailstore::Addr { name: name.into(), addr: "nia@example.org".into() }, subject, text, intro)
    }

    #[test]
    fn a_reply_quotes_once_and_prefixes_once() {
        let (to, subject, body) = reply("Nia", "Budget", "hi\n> old", "On X, Nia wrote:");
        assert_eq!(to, "Nia <nia@example.org>");
        assert_eq!(subject, "Re: Budget");
        assert_eq!(body, "\n\nOn X, Nia wrote:\n> hi\n>> old");
        let (to, subject, _) = reply("", " RE : Budget", "", "");
        assert_eq!(to, "nia@example.org");
        assert_eq!(subject, " RE : Budget");
        assert_eq!(reply("", "Reply all", "", "").1, "Re: Reply all");
    }

    #[test]
    fn a_subject_that_starts_with_a_wide_character_is_prefixed() {
        assert_eq!(reply("", "日本語", "", "").1, "Re: 日本語");
        assert_eq!(reply("", "Résumé", "", "").1, "Re: Résumé");
        assert_eq!(reply("", "ré: x", "", "").1, "Re: ré: x");
    }

    #[test]
    fn remote_images_are_blocked_until_loaded() {
        let html = r#"<p>x</p><img src="http://127.0.0.1:1/a.png" width="20" height="10"><img src="http://127.0.0.1:1/a.png">"#;
        let urls = remote_urls(html);
        assert_eq!(urls, vec!["http://127.0.0.1:1/a.png".to_string()]);
    }
}
