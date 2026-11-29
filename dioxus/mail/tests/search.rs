//! Every case of corpus/search-cases.json, on the .eml files (native) and
//! on the .mbox files (web), for the small store and, when MAIL_LARGE names
//! it, the large one: count, top-10 order and the subject/sender marks.

use mail_core::*;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus")
}

fn from_mbox(dir: &Path) -> Store {
    let flags = parse_flags(&std::fs::read_to_string(dir.join("flags.json")).unwrap());
    let mut s = Store::default();
    for (f, name) in FOLDERS.iter().enumerate() {
        let bytes = std::fs::read(dir.join(format!("{name}.mbox"))).unwrap();
        s.add_mbox(f as u8, &bytes, &flags);
    }
    s
}

fn check(set: &str, store: &Store, how: &str) -> (usize, usize) {
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(corpus().join("search-cases.json")).unwrap()).unwrap();
    let cases = doc[set]["cases"].as_array().unwrap();
    let mut ok = 0;
    for c in cases {
        let folder = FOLDERS.iter().position(|f| *f == c["folder"].as_str().unwrap()).unwrap() as u8;
        let query = c["query"].as_str().unwrap();
        let got = store.search(folder, query);
        let q = words(query);
        let mut bad = Vec::new();
        if got.len() as u64 != c["count"].as_u64().unwrap() {
            bad.push(format!("count {} want {}", got.len(), c["count"]));
        }
        for (i, want) in c["top"].as_array().unwrap().iter().enumerate() {
            let Some(r) = got.get(i) else { break };
            let m = &store.msgs[r.newest as usize];
            let conv = &store.threads[r.thread as usize].root;
            if conv != want["conversation"].as_str().unwrap() {
                bad.push(format!("#{i} conversation {conv} want {}", want["conversation"]));
                continue;
            }
            let subject = clean_subject(&m.subject);
            let sender = m.from.display();
            let checks = [
                ("file", Value::from(m.file.clone())),
                ("subject", Value::from(subject)),
                ("sender", Value::from(sender)),
                ("count", Value::from(r.count)),
                ("unread", Value::from(r.unread)),
                ("starred", Value::from(r.starred)),
                ("attachment", Value::from(r.attachment)),
                ("snippet", Value::from(m.snippet.clone())),
            ];
            for (k, v) in checks {
                if want[k] != v {
                    bad.push(format!("#{i} {k} {v} want {}", want[k]));
                }
            }
            if !q.is_empty() {
                if want["score"].as_u64() != Some(r.score as u64) {
                    bad.push(format!("#{i} score {} want {}", r.score, want["score"]));
                }
                let mk = |v: Vec<(usize, usize)>| Value::from(v.into_iter().map(|(a, b)| vec![a, b]).collect::<Vec<_>>());
                for (k, text) in [("subject_marks", subject), ("sender_marks", sender)] {
                    let got = mk(marks(text, &q));
                    if want[k] != got {
                        bad.push(format!("#{i} {k} {got} want {}", want[k]));
                    }
                }
            }
        }
        if bad.is_empty() {
            ok += 1;
        } else {
            eprintln!("{set}/{how} {} {query:?}: {}", c["folder"], bad.join("; "));
        }
    }
    eprintln!("{set} ({how}): {ok}/{}", cases.len());
    (ok, cases.len())
}

#[test]
fn small() {
    let dir = corpus().join("small");
    let a = check("small", &Store::load_dir(&dir).unwrap(), "eml");
    let b = check("small", &from_mbox(&dir), "mbox");
    assert_eq!((a.0, b.0), (a.1, b.1));
}

#[test]
fn large() {
    let Ok(dir) = std::env::var("MAIL_LARGE") else {
        eprintln!("MAIL_LARGE not set: large set skipped");
        return;
    };
    let dir = PathBuf::from(dir);
    let t = std::time::Instant::now();
    let eml = Store::load_dir(&dir).unwrap();
    eprintln!("large: loaded .eml in {:?}", t.elapsed());
    let a = check("large", &eml, "eml");
    drop(eml);
    let t = std::time::Instant::now();
    let mbox = from_mbox(&dir);
    eprintln!("large: loaded .mbox in {:?}", t.elapsed());
    let b = check("large", &mbox, "mbox");
    assert_eq!((a.0, b.0), (a.1, b.1));
}
