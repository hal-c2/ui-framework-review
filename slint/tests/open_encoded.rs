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

/// Every byte escaped, with a soft line break after every 25 escapes (75 columns).
fn quoted_printable(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 3 + data.len() / 25 * 3);
    for (i, b) in data.iter().enumerate() {
        if i > 0 && i % 25 == 0 {
            out.push_str("=\r\n");
        }
        out.push_str(&format!("={b:02X}"));
    }
    out
}

/// PR #20 review: a PDF labelled `application/octet-stream` that the HTML shows by its
/// Content-ID is sniffed from its first 16 decoded bytes, and finding that it is no image
/// allocates no more however long the runs before those bytes that decode to little or nothing:
/// 1 MiB of spaces after the first 12 base64 symbols (the reviewer's message), of CRLFs or of
/// bytes outside the alphabet; in quoted-printable, a soft break padded with 1 MiB of spaces,
/// 1 MiB of soft breaks in a row, or 1 MiB of bare CRs.
#[test]
fn a_shown_octet_stream_pdf_is_sniffed_in_bounded_memory_whatever_its_padding() {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut pdf = b"%PDF-1.4\n".to_vec();
    pdf.extend((pdf.len()..262_144).map(|_| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as u8
    }));
    const MIB: usize = 1 << 20;
    let b64 = base64_lines(&pdf);
    let qp = quoted_printable(&pdf);
    // The first 12 base64 symbols or 4 escapes: 9 or 4 decoded bytes, short of the 16 sniffed.
    let (b64_head, b64_rest) = b64.split_at(12);
    let (qp_head, qp_rest) = qp.split_at(12);
    let cases = [
        ("base64", "spaces", format!("{b64_head}{}{b64_rest}", " ".repeat(MIB))),
        ("base64", "CRLFs", format!("{b64_head}{}{b64_rest}", "\r\n".repeat(MIB / 2))),
        ("base64", "stray bytes", format!("{b64_head}{}{b64_rest}", "!".repeat(MIB))),
        ("quoted-printable", "padded soft break", format!("{qp_head}={}\r\n{qp_rest}", " ".repeat(MIB))),
        ("quoted-printable", "soft breaks", format!("{qp_head}{}{qp_rest}", "=\r\n".repeat(MIB / 3))),
        ("quoted-printable", "bare CRs", format!("{qp_head}{}{qp_rest}", "\r".repeat(MIB))),
    ];
    let mut failures = Vec::new();
    for (encoding, run, body) in &cases {
        let raw = [
            "From: a@example.com",
            "To: b@example.com",
            "Subject: a large report",
            "MIME-Version: 1.0",
            "Content-Type: multipart/mixed; boundary=\"b\"",
            "",
            "--b",
            "Content-Type: text/html",
            "",
            "<p>The report:</p><p><img src=\"cid:report@x\"></p>",
            "--b",
            "Content-Type: application/octet-stream; name=\"report.pdf\"",
            "Content-Disposition: attachment; filename=\"report.pdf\"",
            "Content-ID: <report@x>",
            &format!("Content-Transfer-Encoding: {encoding}"),
            "",
            body,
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

        assert!(cid.is_empty(), "{encoding} {run}: {:?}", cid.keys());
        assert!(html.is_some_and(|h| h.contains("cid:report@x")), "{encoding} {run}");
        assert_eq!(cards.len(), 1, "{encoding} {run}");
        let data = cards[0].data();
        assert_eq!((cards[0].size, data.len()), (pdf.len(), pdf.len()), "{encoding} {run}");
        assert!(data.as_slice() == pdf.as_slice(), "{encoding} {run}");
        // The file alone is 256 KiB and each run 1 MiB; the message's bookkeeping is a few KiB.
        if opened >= 64 * 1024 {
            failures.push(format!("{encoding} with {run}: opening the message allocated {opened} bytes"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
