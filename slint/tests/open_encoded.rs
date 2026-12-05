//! PR #20 review: opening a message leaves a non-image attachment transfer-encoded, even when
//! its base64 is malformed. mail-parser's own `decoded_len` decodes such a part into a new buffer
//! to measure it, so this binary counts the bytes allocated on the test's thread while the
//! message opens, the way `app.rs` opens one: parse, the `cid:` images, the HTML part and the
//! attachment cards.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::Arc;

struct Counting;

thread_local! {
    static ALLOCATED: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: every call is passed to the system allocator unchanged; the count is a side note.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATED.try_with(|n| n.set(n.get() + layout.size()));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCATED.try_with(|n| n.set(n.get() + new_size.saturating_sub(layout.size())));
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

fn base64_lines(data: &[u8]) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len() / 57 * 78 + 80);
    for line in data.chunks(57) {
        for c in line.chunks(3) {
            let n = c.iter().enumerate().fold(0u32, |n, (k, &b)| n | (u32::from(b) << (16 - 8 * k)));
            for k in 0..4 {
                out.push(if k <= c.len() { A[((n >> (18 - 6 * k)) & 63) as usize] as char } else { '=' });
            }
        }
        out.push_str("\r\n");
    }
    out
}

#[test]
fn a_malformed_base64_attachment_stays_encoded_when_its_message_opens() {
    // A 768 KiB "PDF" whose base64 has one `!` in the middle of a line, as the reviewer's did.
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut pdf = b"%PDF-1.4\n".to_vec();
    pdf.extend((pdf.len()..786_432).map(|_| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as u8
    }));
    let mut encoded = base64_lines(&pdf);
    let middle = encoded.len() / 2;
    let at = middle + encoded[middle..].find("\r\n").unwrap() + 2 + 30;
    encoded.insert(at, '!');
    let raw = [
        "From: a@example.com",
        "To: b@example.com",
        "Subject: a large report",
        "MIME-Version: 1.0",
        "Content-Type: multipart/mixed; boundary=\"b\"",
        "",
        "--b",
        "Content-Type: text/plain",
        "",
        "The report is attached.",
        "--b",
        "Content-Type: application/pdf; name=\"report.pdf\"",
        "Content-Disposition: attachment; filename=\"report.pdf\"",
        "Content-Transfer-Encoding: base64",
        "",
        &encoded,
        "--b--",
        "",
    ]
    .join("\r\n");
    let raw = Arc::new(raw.into_bytes());

    let before = ALLOCATED.with(Cell::get);
    let msg = mail::store::parse(&raw).unwrap();
    let cid = mail::store::inline_parts(&msg);
    let html = mail::store::html_part(&msg);
    let cards = mail::store::attachments(&msg, &raw);
    let opened = ALLOCATED.with(Cell::get) - before;

    assert!(cid.is_empty() && html.is_none());
    assert_eq!(cards.len(), 1);
    // The decoded file alone is 786 432 bytes; the message's own bookkeeping is a few KiB.
    assert!(opened < 64 * 1024, "opening the message allocated {opened} bytes");
    // The card's size is what Save writes: mail-parser skips the `!` and decodes the rest.
    let data = cards[0].data();
    assert_eq!((cards[0].size, data.len()), (pdf.len(), pdf.len()));
    assert!(data.as_slice() == pdf.as_slice());
}
