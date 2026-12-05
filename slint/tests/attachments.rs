//! FAIRNESS B11: an attachment decodes its own part on Open and Save, to the size its card shows.

use std::sync::Arc;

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
    let raw = Arc::new(raw.into_bytes());
    let msg = mail::store::parse(&raw).unwrap();
    let got: Vec<(String, Vec<u8>, usize)> =
        mail::store::attachments(&msg, &raw).iter().map(|a| (a.name.clone(), a.data().to_vec(), a.size)).collect();
    let want: [(&str, &[u8]); 3] =
        [("a.pdf", b"%PDF-1.4\n"), ("b.csv", "caf\u{e9},2".as_bytes()), ("c.png", b"\x89PNG\r\n\x1a\n")];
    assert_eq!(got.len(), want.len(), "{got:?}");
    for ((name, data, size), (want_name, want_data)) in got.iter().zip(want) {
        assert_eq!((name.as_str(), data.as_slice(), *size), (want_name, want_data, want_data.len()));
    }
}

/// PR #20 review: opening a message decodes only the images a `cid:` can show. A PDF with a
/// Content-ID is decoded on Open or Save like any attachment, not when its message opens.
#[test]
fn only_images_with_a_content_id_are_decoded_when_a_message_opens() {
    let raw = [
        "From: a@example.com",
        "To: b@example.com",
        "Subject: inline parts",
        "MIME-Version: 1.0",
        "Content-Type: multipart/related; boundary=\"b\"",
        "",
        "--b",
        "Content-Type: text/html",
        "",
        "<p><img src=\"cid:logo@x\"></p>",
        "--b",
        "Content-Type: image/png; name=\"logo.png\"",
        "Content-ID: <logo@x>",
        "Content-Transfer-Encoding: base64",
        "",
        "iVBORw0KGgo=",
        "--b",
        "Content-Type: application/pdf; name=\"report.pdf\"",
        "Content-ID: <report@x>",
        "Content-Disposition: attachment; filename=\"report.pdf\"",
        "Content-Transfer-Encoding: base64",
        "",
        "JVBERi0xLjQK",
        "--b--",
        "",
    ]
    .join("\r\n");
    let msg = mail::store::parse(raw.as_bytes()).unwrap();
    let inline = mail::store::inline_parts(&msg);
    assert_eq!(inline.keys().collect::<Vec<_>>(), ["logo@x"]);
    assert_eq!(inline["logo@x"], b"\x89PNG\r\n\x1a\n");
    // The PDF is still listed as an attachment, decoded when it is opened or saved.
    let raw = Arc::new(raw.into_bytes());
    let msg = mail::store::parse(&raw).unwrap();
    let names: Vec<String> = mail::store::attachments(&msg, &raw).iter().map(|a| a.name.clone()).collect();
    assert!(names.contains(&"report.pdf".to_string()), "{names:?}");
}

/// PR #20 review: an inline image labelled `application/octet-stream`, or with no type at all,
/// still reaches the image decoder when the HTML shows its Content-ID in an `<img>` and its bytes
/// are an image's. A generic part the HTML does not show, and a PDF the HTML points an `<img>` at,
/// do not come back. That the PDF is never decoded whole, only its first bytes, is
/// `store::tests::a_generic_part_is_decoded_whole_only_when_its_prefix_is_an_image`.
#[test]
fn a_generic_part_shown_by_an_html_image_is_sniffed() {
    let raw = [
        "From: a@example.com",
        "To: b@example.com",
        "Subject: generic inline parts",
        "MIME-Version: 1.0",
        "Content-Type: multipart/related; boundary=\"b\"",
        "",
        "--b",
        "Content-Type: text/html",
        "",
        "<p><img src=\"cid:octet@x\"><img src=\"cid:untyped@x\"><img src=\"cid:pdf@x\"></p>",
        "--b",
        "Content-Type: application/octet-stream; name=\"octet.png\"",
        "Content-ID: <octet@x>",
        "Content-Transfer-Encoding: base64",
        "",
        "iVBORw0KGgo=",
        "--b",
        "Content-ID: <untyped@x>",
        "Content-Transfer-Encoding: base64",
        "",
        "iVBORw0KGgo=",
        "--b",
        "Content-Type: application/octet-stream; name=\"unshown.png\"",
        "Content-ID: <unshown@x>",
        "Content-Transfer-Encoding: base64",
        "",
        "iVBORw0KGgo=",
        "--b",
        "Content-Type: application/octet-stream; name=\"report.pdf\"",
        "Content-ID: <pdf@x>",
        "Content-Transfer-Encoding: base64",
        "",
        "JVBERi0xLjQK",
        "--b--",
        "",
    ]
    .join("\r\n");
    let msg = mail::store::parse(raw.as_bytes()).unwrap();
    let inline = mail::store::inline_parts(&msg);
    let mut keys: Vec<&String> = inline.keys().collect();
    keys.sort();
    assert_eq!(keys, ["octet@x", "untyped@x"]);
    assert_eq!(inline["octet@x"], b"\x89PNG\r\n\x1a\n");
    assert_eq!(inline["untyped@x"], b"\x89PNG\r\n\x1a\n");
}

/// PR #20 review (CodeRabbit): a pad that closes a group of one symbol decodes to nothing, so
/// `A=` pairs before a GIF's base64 decode to nothing too, and the part is still that GIF. The
/// sniffed prefix decodes past them however many there are, as the whole part's decoding does.
#[test]
fn pads_that_decode_to_nothing_do_not_hide_a_generic_image() {
    let gif = "R0lGODlhAQABAIAAAP///wAAACH5BAEAAAAALAAAAAABAAEAAAICRAEAOw==";
    let pairs = "A=".repeat(30);
    let raw = [
        "From: a@example.com",
        "To: b@example.com",
        "Subject: a padded GIF",
        "MIME-Version: 1.0",
        "Content-Type: multipart/related; boundary=\"b\"",
        "",
        "--b",
        "Content-Type: text/html",
        "",
        "<p><img src=\"cid:gif@x\"></p>",
        "--b",
        "Content-Type: application/octet-stream; name=\"dot.gif\"",
        "Content-ID: <gif@x>",
        "Content-Transfer-Encoding: base64",
        "",
        &pairs,
        gif,
        "--b--",
        "",
    ]
    .join("\r\n");
    let msg = mail::store::parse(raw.as_bytes()).unwrap();
    let whole = mail_parser::Encoding::Base64.decode(gif.as_bytes());
    assert!(whole.starts_with(b"GIF89a") && whole.len() == 43);
    let inline = mail::store::inline_parts(&msg);
    assert_eq!(inline.keys().collect::<Vec<_>>(), ["gif@x"]);
    assert_eq!(inline["gif@x"], whole.as_ref());
}
