//! PR #20 review: a draft's Message-ID carries the id it is saved under, and kept drafts are
//! numbered after the store's own.

use mail::app::{draft, next_draft_number};
use mail::store::{DRAFTS, Store};

fn message_id(raw: &[u8]) -> String {
    let text = String::from_utf8_lossy(raw);
    text.lines().find_map(|l| l.strip_prefix("Message-ID: ").map(str::to_string)).expect("a Message-ID")
}

#[test]
fn two_ids_give_two_message_ids() {
    let save = |id: &str| draft("Nia Mensah <nia@example.org>", "", "Re: report", "Thanks.", None, &[], id);
    let (a, b) = (message_id(&save("0193a1b2c3d4-0123456789abcdef")), message_id(&save("0193a1b2c3d4-fedcba9876543210")));
    assert!(a.contains("-0193a1b2c3d4-0123456789abcdef@example.com"), "{a}");
    assert_ne!(a, b);
    // Natively the id is the file number, so the Message-ID is the one the native build wrote.
    assert!(message_id(&save("4")).ends_with("-4@example.com>"));
}

#[test]
fn kept_drafts_are_numbered_after_the_store_s_own() {
    let mut store = Store::empty();
    assert_eq!(next_draft_number(&store), 1);
    let raw = draft("nia@example.org", "", "One", "Body.", None, &[], "1");
    store.add(DRAFTS, "Drafts/00007.eml".to_string(), raw.clone());
    assert_eq!(next_draft_number(&store), 8);
    store.add(DRAFTS, format!("Drafts/{:05}.eml", next_draft_number(&store)), raw);
    assert_eq!(next_draft_number(&store), 9);
}
