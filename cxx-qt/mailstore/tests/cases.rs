//! Every case of corpus/search-cases.json, on both stores, field by field.

use std::path::{Path, PathBuf};
use std::time::Instant;

use mailstore::*;
use serde_json::{Value, json};

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn small() -> PathBuf {
    manifest().join("../../corpus/small")
}

fn large() -> PathBuf {
    std::env::var_os("MAIL_LARGE_STORE").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from("/run/media/olafura/4782dfc4-4e70-4adb-85f8-fcf5dd60b84b/ljos-scratch/review3/corpus-large")
    })
}

fn cases() -> Value {
    let p = manifest().join("../../corpus/search-cases.json");
    serde_json::from_slice(&std::fs::read(&p).expect("search-cases.json")).expect("json")
}

fn folder(name: &str) -> usize {
    FOLDERS.iter().position(|f| *f == name).expect("folder")
}

fn row_json(s: &Store, r: &Row, q: &[String]) -> Value {
    let m = &s.messages[r.newest];
    let sender = m.sender().to_string();
    let subject = strip_prefix(&m.subject);
    let mut o = json!({
        "conversation": r.conversation, "file": m.file, "sender": sender, "subject": subject,
        "date": format_utc(m.date), "count": r.thread.len(), "unread": s.unread(r),
        "starred": s.starred(r), "attachment": s.attachment(r), "snippet": snippet(&m.text),
    });
    if let Some(sc) = r.score {
        o["score"] = json!(sc);
    }
    if !q.is_empty() {
        let pairs = |v: Vec<(usize, usize)>| v.into_iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>();
        o["subject_marks"] = json!(pairs(marks(&subject, q)));
        o["sender_marks"] = json!(pairs(marks(&sender, q)));
    }
    o
}

/// The first field where `got` and `want` differ.
fn first_diff(path: &str, got: &Value, want: &Value) -> Option<String> {
    match (got, want) {
        (Value::Object(g), Value::Object(w)) => {
            for k in w.keys().chain(g.keys()) {
                let (a, b) = (g.get(k).unwrap_or(&Value::Null), w.get(k).unwrap_or(&Value::Null));
                if let Some(d) = first_diff(&format!("{path}.{k}"), a, b) {
                    return Some(d);
                }
            }
            None
        }
        (Value::Array(g), Value::Array(w)) if g.len() == w.len() => {
            g.iter().zip(w).enumerate().find_map(|(i, (a, b))| first_diff(&format!("{path}[{i}]"), a, b))
        }
        _ if got == want => None,
        _ => Some(format!("{path}: got {got}, want {want}")),
    }
}

fn run_set(name: &str, dir: &Path, want: &Value) -> (usize, usize) {
    let t = Instant::now();
    let s = Store::open(dir).unwrap_or_else(|e| panic!("{name}: {e}"));
    println!("{name}: Store::open {} messages in {:.1} ms", s.messages.len(), t.elapsed().as_secs_f64() * 1e3);

    let mut summary = serde_json::Map::new();
    for (f, fname) in FOLDERS.iter().enumerate() {
        summary.insert(
            fname.to_string(),
            json!({"messages": s.folder_len(f), "unread": s.folder_unread(f), "conversations": s.conversations(f).len()}),
        );
    }
    match first_diff("summary", &Value::Object(summary), &want["summary"]) {
        None => println!("{name} summary ok"),
        Some(d) => panic!("{name} summary differs: {d}"),
    }

    let cases = want["cases"].as_array().expect("cases");
    let mut ok = 0;
    for c in cases {
        let (f, q) = (c["folder"].as_str().unwrap(), c["query"].as_str().unwrap());
        let t = Instant::now();
        let (rows, words) = s.search(folder(f), q);
        let us = t.elapsed().as_micros();
        let got = json!({
            "folder": f, "query": q, "count": rows.len(),
            "top": rows.iter().take(10).map(|r| row_json(&s, r, &words)).collect::<Vec<_>>(),
        });
        match first_diff("", &got, c) {
            None => {
                ok += 1;
                println!("{name} {f:8} {q:?}: ok ({} rows, {us} µs)", rows.len());
            }
            Some(d) => println!("{name} {f:8} {q:?}: DIFF {d}"),
        }
    }
    (ok, cases.len())
}

#[test]
fn search_cases_agree_with_the_reference() {
    let all = cases();
    let (s_ok, s_n) = run_set("small", &small(), &all["small"]);
    let (l_ok, l_n) = run_set("large", &large(), &all["large"]);
    println!("small {s_ok}/{s_n}, large {l_ok}/{l_n}");
    assert_eq!((s_ok, l_ok), (s_n, l_n));
}

/// MAILSTORE_DUMP=<dir>: per-message fields of both stores as JSON
/// lines, the shape of the lead's dump.py, for diffing a parse.
#[test]
fn dump_when_asked() {
    let Some(out) = std::env::var_os("MAILSTORE_DUMP") else { return };
    for (name, dir) in [("small", small()), ("large", large())] {
        let s = Store::open(&dir).unwrap();
        let mut text = String::new();
        for m in &s.messages {
            let att: Vec<Value> = m.attachments.iter().map(|a| json!([a.name, a.mime, a.size])).collect();
            text.push_str(
                &json!({"file": m.file, "mid": m.mid, "root": m.root, "subject": m.subject, "name": m.from.name,
                "addr": m.from.addr, "date": m.date, "text": m.text, "att": att, "snippet": snippet(&m.text)})
                .to_string(),
            );
            text.push('\n');
        }
        std::fs::write(PathBuf::from(&out).join(format!("rs-{name}.jsonl")), text).unwrap();
    }
    // A draft for Python's email package to read back.
    let mut s = Store::open(&small()).unwrap();
    let orig = s.messages.iter().position(|m| !m.references.is_empty() && m.folder == INBOX).unwrap();
    let (to, subject, body) = s.reply_fields(orig, "27 Nov 2026").unwrap();
    let body = format!("Þakka þér, 請求書 is fine — Ada {}{body}", "long line ".repeat(20));
    let dir = PathBuf::from(&out).join("drafts");
    let p = s.save_draft(&dir, Some(orig), &to, "Nia Example <nia@example.org>", &subject, &body).unwrap();
    std::fs::write(dir.join("expected.json"), json!({"file": p, "body": body, "subject": subject}).to_string()).unwrap();
}

fn find(s: &Store, needle: &str) -> Vec<usize> {
    (0..s.messages.len()).filter(|&i| s.html(i).is_some_and(|h| h.contains(needle))).collect()
}

#[test]
fn hostile_html_is_defused() {
    let s = Store::open(&small()).unwrap();
    let hostile = find(&s, "<script");
    assert!(!hostile.is_empty());
    for i in hostile {
        let html = s.html(i).unwrap();
        let out =
            sanitize(&html, false, &|c| Some(format!("image://cid/{c}")), &|w, h| format!("image://blank/{w}x{h}"));
        let l = out.html.to_ascii_lowercase();
        for bad in ["<script", "<form", "<input", "<iframe", "onload", "onclick", "javascript:", "pwned"] {
            assert!(!l.contains(bad), "{}: {bad} left in {}", s.messages[i].file, out.html);
        }
        assert!(l.contains("rel=\"noopener noreferrer\""), "{}", out.html);
    }
}

#[test]
fn remote_images_are_blocked_and_cid_rewritten() {
    let s = Store::open(&small()).unwrap();
    let remote = find(&s, "http://localhost:8737");
    assert!(!remote.is_empty());
    for &i in &remote {
        let html = s.html(i).unwrap();
        let declared = html.matches("<img").count();
        let out = sanitize(&html, false, &|_| None, &|w, h| format!("image://blank/{w}x{h}"));
        assert!(out.blocked > 0 && out.blocked <= declared, "{}", s.messages[i].file);
        assert!(!out.html.contains("src=\"http"), "{}", out.html);
        assert_eq!(out.html.matches("image://blank/").count(), out.blocked);
        let loaded = sanitize(&html, true, &|_| None, &|_, _| unreachable!());
        assert_eq!(loaded.blocked, 0);
        assert!(loaded.html.contains("src=\"http://localhost:8737"), "{}", loaded.html);
    }
    let cids = find(&s, "cid:");
    assert!(!cids.is_empty());
    for &i in &cids {
        let html = s.html(i).unwrap();
        let out = sanitize(&html, false, &|c| Some(format!("image://cid/{c}")), &|_, _| String::new());
        assert!(!out.html.contains("\"cid:"), "{}", out.html);
        let id = out.html.split("image://cid/").nth(1).unwrap().split('"').next().unwrap();
        let (mime, bytes) = s.part_by_cid(i, id).expect("the cid part");
        assert!(mime.starts_with("image/") && !bytes.is_empty(), "{mime}");
        let dropped = sanitize(&html, false, &|_| None, &|_, _| String::new());
        assert!(!dropped.html.contains("cid:"));
    }
    let px = sanitize(
        "<p>x</p><img src=\"https://a.example.net/p.png\" width=\"600\" height=\"200px\"><img src=\"//b.example.net/x\"><a href=\"javascript:alert(1)\">y</a><div style=\"background:url(http://t.example.net/t)\">z</div>",
        false,
        &|_| None,
        &|w, h| format!("image://blank/{w}x{h}"),
    );
    assert_eq!(px.blocked, 1);
    assert!(px.html.contains("src=\"image://blank/600x200\""), "{}", px.html);
    assert!(
        !px.html.contains("b.example.net") && !px.html.contains("javascript") && !px.html.contains("t.example.net"),
        "{}",
        px.html
    );
}

#[test]
fn attachments_decode() {
    let s = Store::open(&small()).unwrap();
    let i = s.messages.iter().position(|m| m.attachments.iter().any(|a| a.mime == "application/pdf")).unwrap();
    let m = &s.messages[i];
    for (k, a) in m.attachments.iter().enumerate() {
        let b = s.attachment_bytes(i, k).unwrap();
        assert_eq!(b.len(), a.size, "{} {}", m.file, a.name);
        if a.mime == "application/pdf" {
            assert!(b.starts_with(b"%PDF"), "{}", a.name);
        }
    }
}

#[test]
fn format_flowed_is_seen() {
    let s = Store::open(&small()).unwrap();
    let i = s.messages.iter().position(|m| m.file == "Inbox/00004.eml").unwrap();
    assert!(s.flowed(i), "Inbox/00004.eml is format=flowed");
    let plain = s.messages.iter().position(|m| m.file == "Inbox/00001.eml").unwrap();
    assert!(!s.flowed(plain));
}

/// The messages of the folder's rows that `query` finds.
fn hits(s: &Store, folder: usize, query: &str) -> Vec<usize> {
    s.search(folder, query).0.into_iter().flat_map(|r| r.here).collect()
}

#[test]
fn a_draft_round_trips() {
    let mut s = Store::open(&small()).unwrap();
    let dir = std::env::temp_dir().join(format!("mailstore-draft-{}", std::process::id()));
    assert!(
        dir.starts_with("/run/media/olafura/4782dfc4-4e70-4adb-85f8-fcf5dd60b84b/ljos-scratch/tmp"),
        "TMPDIR must be the data drive's: {}",
        dir.display()
    );
    let orig = s.messages.iter().position(|m| !m.references.is_empty() && m.folder == INBOX).unwrap();
    let drafts = s.folder_len(DRAFTS);
    // A word no message of the corpus has, so a draft brings it to the vocabulary after the sorted part.
    let fresh = "zyxquorbl";
    for f in 0..FOLDERS.len() {
        assert!(hits(&s, f, fresh).is_empty(), "{fresh} is in {}", FOLDERS[f]);
    }
    // Drafts is listed and searched before the save, so its rows are cached: a save that kept them
    // would answer the searches below from the old rows.
    s.conversations(DRAFTS);
    assert!(hits(&s, DRAFTS, "zyxquo").is_empty());
    let (to, subject, body) = s.reply_fields(orig, "27 Nov 2026").unwrap();
    assert!(subject.starts_with("Re: ") && !subject.starts_with("Re: Re:"));
    let body = format!("Þakka þér, 請求書 is fine, {fresh} — Ada{body}");
    assert!(validate_to("").is_err());
    assert!(s.save_draft(&dir, Some(orig), "", "", &subject, &body).is_err());
    let path = s.save_draft(&dir, Some(orig), &to, "Nia Example <nia@example.org>", &subject, &body).unwrap();
    assert_eq!(path.file_name().unwrap(), "00001.eml");
    let d1 = s.messages.iter().position(|m| m.path == path).unwrap();
    // The first draft is found at once, before another save could drop the cached rows.
    assert!(hits(&s, DRAFTS, "zyxquo").contains(&d1), "a prefix of the new word finds the draft");
    assert!(hits(&s, DRAFTS, &format!("{fresh} {fresh}")).contains(&d1), "the new word, whole, finds the draft");
    // The second draft takes the word's id from the words added after the sorted part.
    let path2 = s.save_draft(&dir, None, "b@example.net", "", "Second", &format!("x {fresh}")).unwrap();
    assert_eq!(path2.file_name().unwrap(), "00002.eml");
    assert_eq!(s.folder_len(DRAFTS), drafts + 2);
    let d2 = s.messages.iter().position(|m| m.path == path2).unwrap();

    // A prefix (the last query word) and an exact word (any word before it) find each draft that has it.
    let prefix = hits(&s, DRAFTS, "zyxquo");
    assert!(prefix.contains(&d1) && prefix.contains(&d2), "prefix: {prefix:?}, drafts {d1} {d2}");
    let exact = hits(&s, DRAFTS, &format!("{fresh} fine"));
    assert!(exact.contains(&d1) && !exact.contains(&d2), "exact: {exact:?}, drafts {d1} {d2}");
    assert!(!hits(&s, DRAFTS, "zyxquo fine").contains(&d1), "a word before the last is matched whole");
    for f in [INBOX, ARCHIVE] {
        assert!(hits(&s, f, fresh).is_empty(), "a draft's word stays out of {}", FOLDERS[f]);
    }
    // Every word the draft was indexed with, corpus words and new ones alike, finds it as an exact
    // word: each of its ids names that word in the vocabulary.
    let m = &s.messages[d1];
    let indexed = [words(&m.subject), words(&format!("{} {}", m.from.name, m.from.addr)), words(&m.text)];
    for w in indexed.iter().flatten() {
        assert!(hits(&s, DRAFTS, &format!("{w} {w}")).contains(&d1), "{w:?} does not find the draft");
    }

    let raw = std::fs::read(&path).unwrap();
    let head = String::from_utf8_lossy(&raw[..raw.windows(4).position(|w| w == b"\r\n\r\n").unwrap()]).to_string();
    println!("draft headers:\n{head}");
    let p = mail_parser::MessageParser::new().parse(&raw).unwrap();
    let o = s.messages[orig].clone();
    let d = s.messages.iter().find(|m| m.path == path).unwrap();
    assert_eq!(d.folder, DRAFTS);
    assert!(d.seen);
    assert_eq!(d.date, NOW);
    assert_eq!(p.date().unwrap().to_timestamp(), NOW);
    assert_eq!(d.from, Addr { name: "Ada Okafor".into(), addr: "ada@example.com".into() });
    assert_eq!(d.to, vec![o.from.clone()]);
    assert_eq!(d.cc, vec![Addr { name: "Nia Example".into(), addr: "nia@example.org".into() }]);
    assert_eq!(d.subject, subject);
    assert_eq!(d.in_reply_to, o.mid);
    let mut refs = o.references.clone();
    refs.push(o.mid.clone());
    assert_eq!(d.references, refs);
    assert_eq!(d.root, o.root, "the draft joins the conversation");
    assert_eq!(d.text, body);
    assert!(d.mid.starts_with('<') && d.mid.ends_with("@example.com>"));
    let ct = p.root_part().content_type().unwrap();
    assert_eq!(ct.attribute("charset").map(str::to_ascii_lowercase).as_deref(), Some("utf-8"));
    let row = s.row_of(&o.root, DRAFTS).unwrap();
    assert!(row.thread.contains(&orig));
    std::fs::remove_dir_all(&dir).unwrap();
}
