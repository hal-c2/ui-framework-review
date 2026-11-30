//! What the reading pane is given, from the small store: threads oldest
//! first, MIME parts as cards, `cid:` images from the message's own parts,
//! remote images blocked until loaded, the HTML's scripts gone.

use std::path::PathBuf;

use inbox_ljos_rust::shown;
use ljos::prelude::Value;

fn store() -> mailstore::Store {
    mailstore::Store::open(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../corpus/small")).unwrap()
}

fn by_file(s: &mailstore::Store, file: &str) -> usize {
    s.messages.iter().position(|m| m.file == file).unwrap_or_else(|| panic!("{file}"))
}

#[test]
fn a_thread_is_read_oldest_first_across_folders() {
    let s = store();
    let mut seen_long = false;
    for r in s.conversations(mailstore::INBOX) {
        let t = s.thread_oldest_first(&r);
        assert_eq!(t.len(), r.thread.len());
        assert!(t.windows(2).all(|w| s.messages[w[0]].date <= s.messages[w[1]].date), "{}", r.conversation);
        assert!(t.contains(&r.newest));
        if t.iter().any(|&i| s.messages[i].folder != mailstore::INBOX) {
            seen_long = true;
        }
    }
    assert!(seen_long, "some Inbox thread has a message in another folder");
}

#[test]
fn cid_images_come_from_the_message_and_remote_ones_wait() {
    let s = store();
    let idx = by_file(&s, "Inbox/00026.eml");
    let src = s.html(idx).expect("an HTML part");
    assert!(src.contains("cid:"));
    let remote = shown::remote_urls(&src);
    let (html, blocked) = shown::render(&s, idx, &src, &Default::default(), &remote);
    assert!(!html.contains("cid:"), "every cid: image resolved or dropped");
    assert!(html.contains("data:image/png;base64,"), "the logo is the message's own part");
    assert!(!html.to_lowercase().contains("<script"));
    assert_eq!(blocked, remote.len());
}

#[test]
fn a_remote_image_once_loaded_is_shown_and_no_longer_blocked() {
    let s = store();
    let idx = by_file(&s, "Inbox/00009.eml");
    let src = s.html(idx).expect("an HTML part");
    let remote = shown::remote_urls(&src);
    assert!(!remote.is_empty());
    let mut images = std::collections::HashMap::new();
    images.insert(remote[0].clone(), "data:image/png;base64,AAAA".to_string());
    let (html, blocked) = shown::render(&s, idx, &src, &images, &remote);
    assert!(html.contains("data:image/png;base64,AAAA"));
    assert_eq!(blocked, remote.len() - 1);
}

#[test]
fn attachments_are_cards_with_their_part() {
    let s = store();
    let (idx, m) = s.messages.iter().enumerate().find(|(_, m)| !m.attachments.is_empty()).expect("a message with parts");
    let cards = shown::cards(&s, idx);
    assert_eq!(cards.len(), m.attachments.len());
    let at = |c: &[Value], role: &str| c[shown::CARD_ROLES.iter().position(|r| *r == role).unwrap()].clone();
    for (k, c) in cards.iter().enumerate() {
        assert_eq!(c.len(), shown::CARD_ROLES.len());
        assert_eq!(at(c, "part").to_number(), k as f64);
        assert!(!at(c, "name").to_js_string().is_empty());
        let image = at(c, "image").to_boolean();
        assert_eq!(image, !at(c, "url").to_js_string().is_empty());
    }
}
