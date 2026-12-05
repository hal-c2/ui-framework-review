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

/// PR #20 review: kept drafts restored in one batch give the store adding them one by one gives:
/// the same files, the same conversations, and each word finds the same drafts. The second draft
/// answers the first, so the batch also has to thread a reply to a draft restored with it.
#[test]
fn a_batch_of_kept_drafts_is_the_store_one_by_one_gives() {
    let first_raw = draft("nia@example.org", "", "One", "Aaaabatchonly words.", None, &[], "b0");
    let first_id = message_id(&first_raw);
    let raws: Vec<Vec<u8>> = vec![
        first_raw,
        draft("nia@example.org", "", "Re: One", "Mmmbatchonly reply.", Some(&first_id), &[], "b1"),
        draft("nia@example.org", "", "Three", "Zzzzbatchonly last.", None, &[], "b2"),
    ];
    let base = || {
        let mut store = Store::empty();
        store.add(DRAFTS, "Drafts/00004.eml".to_string(), draft("ola@example.org", "", "Kept", "Store word.", None, &[], "4"));
        store
    };
    let mut one_by_one = base();
    for raw in raws.clone() {
        let file = format!("Drafts/{:05}.eml", next_draft_number(&one_by_one));
        one_by_one.add(DRAFTS, file, raw);
    }
    let mut batch = base();
    let first = next_draft_number(&batch);
    batch.add_drafts(DRAFTS, first, raws);
    // What each word finds shows the word ids: a draft's ids point at its own words.
    let words = ["aaaabatchonly", "mmmbatchonly", "zzzzbatchonly", "store", "one", "kept", "reply", "nia"];
    let view = |s: &Store| {
        let msgs: Vec<_> = s.msgs.iter().map(|m| (m.file.clone(), m.thread)).collect();
        let threads: Vec<_> = s.threads.iter().map(|t| (t.id.clone(), t.msgs.clone())).collect();
        let found: Vec<Vec<String>> =
            words.iter().map(|q| s.search(DRAFTS, q).0.iter().map(|r| s.msgs[r.newest].file.clone()).collect()).collect();
        (msgs, threads, found)
    };
    assert_eq!(view(&batch), view(&one_by_one));
    assert_eq!(batch.msgs.iter().map(|m| m.file.as_str()).collect::<Vec<_>>(), [
        "Drafts/00004.eml",
        "Drafts/00005.eml",
        "Drafts/00006.eml",
        "Drafts/00007.eml"
    ]);
    let thread_of = |file: &str| batch.msgs.iter().find(|m| m.file == file).map(|m| m.thread).expect(file);
    assert_eq!(thread_of("Drafts/00005.eml"), thread_of("Drafts/00006.eml"), "the reply shares its draft's conversation");
    assert_ne!(thread_of("Drafts/00005.eml"), thread_of("Drafts/00007.eml"));
    for q in ["aaaabatchonly", "mmmbatchonly", "zzzzbatchonly", "store"] {
        assert_eq!(batch.search(DRAFTS, q).0.len(), 1, "{q}");
    }
}
