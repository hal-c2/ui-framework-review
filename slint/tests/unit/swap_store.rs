//! PR #20 review: `set_store` puts the worker's store in place of the empty one the window
//! started on, and finds again by Message-ID what was selected, open or being answered. Drafts
//! saved before the worker answered are in the empty store and again in the worker's (kept and
//! restored by `add_drafts`), at other indexes and in other conversations. These run its change to
//! the state (`swap_store`) without a window: the app module's test, because `State` and `Open`
//! are the module's own. Each worker store holds several messages before the drafts, so a
//! message found by its old index is another one.

use super::*;
use crate::store::{DRAFTS, FOLDERS};

/// The Message-ID a draft was written with, bracketed as the store keeps it.
fn message_id(raw: &[u8]) -> String {
    let text = String::from_utf8_lossy(raw);
    text.lines().find_map(|l| l.strip_prefix("Message-ID: ").map(str::to_string)).expect("a Message-ID")
}

fn state(store: Store) -> State {
    State {
        store,
        folder: DRAFTS,
        query: String::new(),
        rows: Vec::new(),
        q: Vec::new(),
        selected: None,
        open: None,
        lang: 0,
        reply_to: None,
        platform: Platform {
            drafts_dir: None,
            save: |_, _| {},
            open: |_, _, _| {},
            open_link: |_| {},
            remote_url: |url| url.to_string(),
        },
    }
}

/// Message `shown` opened the way `open_selected` opens it, with the reader's own choices (plain
/// text, remote images loaded) set so that a swap that rebuilds the open message shows.
fn open(s: &mut State, shown: usize) {
    let thread = s.store.msgs[shown].thread;
    let earlier = s.store.threads[thread as usize].msgs.iter().copied().filter(|&i| i != shown).collect();
    s.selected = Some(thread);
    s.open = Some(Open {
        thread,
        shown,
        has_html: false,
        plain: true,
        loaded: true,
        blocks: Vec::new(),
        cid: HashMap::new(),
        remote: HashMap::new(),
        earlier,
        attachments: Vec::new(),
    });
}

fn mbox(msgs: &[(&str, &str, &str, &str)]) -> Vec<u8> {
    let mut out = String::new();
    for (mid, irt, subject, date) in msgs {
        out += "From nia@example.org Thu Dec 03 09:00:00 2026\n";
        out += &format!("From: Nia Mensah <nia@example.org>\nTo: Ada Okafor <ada@example.com>\nSubject: {subject}\n");
        out += &format!("Date: {date}\nMessage-ID: <{mid}>\n");
        if !irt.is_empty() {
            out += &format!("In-Reply-To: <{irt}>\nReferences: <{irt}>\n");
        }
        out += "MIME-Version: 1.0\nContent-Type: text/plain; charset=utf-8\n\nBody.\n\n";
    }
    out.into_bytes()
}

/// The worker's store: three Inbox messages (two in one conversation) and one draft of its own,
/// all sorting before the page's drafts, then the drafts kept in localStorage, restored as
/// web.rs restores them.
fn worker_store(kept: Vec<Vec<u8>>) -> Store {
    let inbox = mbox(&[
        ("a1@example.org", "", "Harbour lights", "Mon, 30 Nov 2026 09:00:00 +0000"),
        ("a2@example.org", "a1@example.org", "Re: Harbour lights", "Tue, 01 Dec 2026 09:00:00 +0000"),
        ("b1@example.org", "", "Tide tables", "Wed, 02 Dec 2026 09:00:00 +0000"),
    ]);
    let own_draft = draft("nia@example.org", "", "From disk", "Kept on disk.", None, &[], "1");
    let mut drafts = String::from("From ada@example.com Thu Dec 03 09:00:00 2026\n");
    drafts += &String::from_utf8_lossy(&own_draft).replace("\r\n", "\n");
    drafts += "\n";
    let mut mboxes = vec![Vec::new(); FOLDERS.len()];
    mboxes[INBOX as usize] = inbox;
    mboxes[DRAFTS as usize] = drafts.into_bytes();
    let mut store = Store::from_mboxes(mboxes, "{}");
    assert_eq!(store.msgs.len(), 4, "the worker's own four messages");
    let first = next_draft_number(&store);
    store.add_drafts(DRAFTS, first, kept);
    store
}

/// Two drafts saved on the empty store before the worker answered, the second answering the first
/// (opened, then Reply), as `save_draft` saves them.
fn two_drafts() -> (Store, Vec<u8>, Vec<u8>) {
    let mut page = Store::empty();
    let first = draft("nia@example.org", "", "Agenda", "First.", None, &[], "0193a1b2c3d4-aaaa");
    page.add(DRAFTS, format!("Drafts/{:05}.eml", next_draft_number(&page)), first.clone());
    let refs = page.references_for_reply(0);
    let reply = draft("nia@example.org", "", "Re: Agenda", "Second.", Some(&page.msgs[0].mid), &refs, "0193a1b2c3d4-bbbb");
    page.add(DRAFTS, format!("Drafts/{:05}.eml", next_draft_number(&page)), reply.clone());
    (page, first, reply)
}

fn index_of(store: &Store, mid: &str) -> usize {
    store.msgs.iter().position(|m| m.mid == mid).expect(mid)
}

/// (a) The open, selected draft stays open and selected: the same message, its conversation in
/// the new store, and the conversation's other message by its new index.
#[test]
fn an_open_draft_stays_open_with_its_conversation_rebuilt() {
    let (page, first, reply) = two_drafts();
    let (first_id, reply_id) = (message_id(&first), message_id(&reply));
    let mut s = state(page);
    let shown = index_of(&s.store, &reply_id);
    open(&mut s, shown);
    assert_eq!(s.open.as_ref().unwrap().earlier, [index_of(&s.store, &first_id)]);
    let (old_thread, old_shown) = (s.selected.unwrap(), s.open.as_ref().unwrap().shown);

    swap_store(&mut s, worker_store(vec![first, reply]));

    let (shown, earlier) = (index_of(&s.store, &reply_id), index_of(&s.store, &first_id));
    let thread = s.store.msgs[shown].thread;
    // Moved, so that keeping the old index or conversation number would be wrong.
    assert_ne!(shown, old_shown);
    assert_ne!(thread, old_thread);
    assert_eq!(s.selected, Some(thread));
    let o = s.open.as_ref().expect("the draft is still open");
    assert_eq!((o.shown, o.thread), (shown, thread));
    assert_eq!(o.earlier, [earlier], "the conversation's other message, by its index in the new store");
    assert_eq!(s.store.msgs[o.earlier[0]].mid, first_id);
    assert!(o.plain && o.loaded, "the open message is the reader's, kept, not opened anew");
}

/// (b) The draft being answered is the same message in the new store.
#[test]
fn the_message_being_answered_is_found_again() {
    let (page, first, reply) = two_drafts();
    let reply_id = message_id(&reply);
    let mut s = state(page);
    let shown = index_of(&s.store, &reply_id);
    open(&mut s, shown);
    s.reply_to = Some(shown);
    let old = s.reply_to;

    swap_store(&mut s, worker_store(vec![first, reply]));

    let want = index_of(&s.store, &reply_id);
    assert_ne!(Some(want), old);
    assert_eq!(s.reply_to, Some(want));
    // What the reply's References are made of comes from the same message.
    assert_eq!(s.store.msgs[want].mid, reply_id);
}

/// (c) A message the new store lacks is let go: nothing stays open on another message's index.
#[test]
fn an_open_draft_the_new_store_lacks_is_closed() {
    let (page, _first, reply) = two_drafts();
    let mut s = state(page);
    let shown = index_of(&s.store, &message_id(&reply));
    open(&mut s, shown);
    s.reply_to = Some(shown);

    // Neither draft reached the worker's store (their storage was cleared in the meantime).
    swap_store(&mut s, worker_store(Vec::new()));

    assert!(s.open.is_none(), "the open message is gone");
    assert_eq!(s.selected, None);
    assert_eq!(s.reply_to, None);
}

/// (c) The open draft is gone but its conversation's first message is not: the selection follows
/// that message to its conversation, and the open draft is still let go.
#[test]
fn the_selection_follows_its_first_message_when_the_open_one_is_gone() {
    let (page, first, reply) = two_drafts();
    let first_id = message_id(&first);
    let mut s = state(page);
    let shown = index_of(&s.store, &message_id(&reply));
    open(&mut s, shown);
    s.reply_to = Some(shown);

    swap_store(&mut s, worker_store(vec![first]));

    assert!(s.open.is_none(), "the open reply is gone");
    assert_eq!(s.reply_to, None);
    assert_eq!(s.selected, Some(s.store.msgs[index_of(&s.store, &first_id)].thread));
}

/// (d) Of several drafts saved on the empty store, the middle one is open: in the new store each
/// index points at another message, and only the Message-ID finds the right one.
#[test]
fn of_several_drafts_the_open_one_is_found_by_message_id() {
    let mut page = Store::empty();
    let raws: Vec<Vec<u8>> = ["x", "y", "z"]
        .iter()
        .map(|k| {
            let raw = draft("nia@example.org", "", &format!("Note {k}"), "Text.", None, &[], &format!("0193a1b2c3d4-{k}"));
            page.add(DRAFTS, format!("Drafts/{:05}.eml", next_draft_number(&page)), raw.clone());
            raw
        })
        .collect();
    let ids: Vec<String> = raws.iter().map(Vec::as_slice).map(message_id).collect();
    let mut s = state(page);
    let middle = index_of(&s.store, &ids[1]);
    open(&mut s, middle);
    s.reply_to = Some(middle);

    swap_store(&mut s, worker_store(raws));

    let want = index_of(&s.store, &ids[1]);
    assert!(s.store.msgs.len() > want && want != middle);
    let o = s.open.as_ref().expect("still open");
    assert_eq!(s.store.msgs[o.shown].mid, ids[1]);
    assert_eq!(o.shown, want);
    assert_eq!(s.store.msgs[o.shown].subject, "Note y");
    assert!(o.earlier.is_empty(), "a draft of its own: no other message in its conversation");
    assert_eq!(s.selected, Some(s.store.msgs[want].thread));
    assert_eq!(s.reply_to, Some(want));
}
