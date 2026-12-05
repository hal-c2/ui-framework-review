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
