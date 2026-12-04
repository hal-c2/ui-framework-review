//! Search agreement with `corpus/search.py` (SPEC §3), over both sets in `corpus/search-cases.json`,
//! through both loaders: the `.eml` folders (native) and the `.mbox` files (web).
//!
//! The large set is read from `MAIL_STORE_LARGE`; without it only the small set runs.

use mail::store::{FOLDERS, Store, marks, strip_prefix};
use serde_json::Value;
use std::path::Path;

fn check(store: &Store, cases: &Value, label: &str) -> (usize, usize) {
    let cases = cases["cases"].as_array().unwrap();
    let mut pass = 0;
    for c in cases {
        let folder = FOLDERS.iter().position(|f| *f == c["folder"].as_str().unwrap()).unwrap() as u8;
        let query = c["query"].as_str().unwrap();
        let (rows, q) = store.search(folder, query);
        let mut problems = Vec::new();
        if rows.len() as u64 != c["count"].as_u64().unwrap() {
            problems.push(format!("count {} != {}", rows.len(), c["count"]));
        }
        for (k, want) in c["top"].as_array().unwrap().iter().enumerate() {
            let Some(r) = rows.get(k) else { break };
            let m = &store.msgs[r.newest];
            let id = &store.threads[r.thread as usize].id;
            if id != want["conversation"].as_str().unwrap() {
                problems.push(format!("row {k}: {id} != {}", want["conversation"]));
                continue;
            }
            let subject = strip_prefix(&m.subject);
            let pairs = |v: &[(usize, usize)]| v.iter().map(|&(a, b)| vec![a, b]).collect::<Vec<_>>();
            let json = |v: &Value| -> Vec<Vec<usize>> {
                v.as_array().map_or(vec![], |a| {
                    a.iter().map(|p| p.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect()).collect()
                })
            };
            if !q.is_empty() {
                if pairs(&marks(subject, &q)) != json(&want["subject_marks"]) {
                    problems.push(format!("row {k}: subject marks of {subject:?}"));
                }
                if pairs(&marks(m.sender(), &q)) != json(&want["sender_marks"]) {
                    problems.push(format!("row {k}: sender marks of {:?}", m.sender()));
                }
            }
            // Beyond the agreement rule: the row's drawn fields.
            let drawn = [
                ("file", m.file.clone(), want["file"].as_str().unwrap().to_string()),
                ("sender", m.sender().to_string(), want["sender"].as_str().unwrap().to_string()),
                ("subject", subject.to_string(), want["subject"].as_str().unwrap().to_string()),
                ("count", r.count.to_string(), want["count"].to_string()),
                ("unread", r.unread.to_string(), want["unread"].to_string()),
                ("starred", r.starred.to_string(), want["starred"].to_string()),
                ("attachment", r.attachment.to_string(), want["attachment"].to_string()),
                ("snippet", m.snippet.clone(), want["snippet"].as_str().unwrap().to_string()),
            ];
            for (what, got, exp) in drawn {
                if got != exp {
                    problems.push(format!("row {k}: {what} {got:?} != {exp:?}"));
                }
            }
        }
        if problems.is_empty() {
            pass += 1;
        } else {
            eprintln!("{label} {:?} {query:?}: {}", c["folder"], problems.join("; "));
        }
    }
    println!("{label}: {pass}/{}", cases.len());
    (pass, cases.len())
}

fn sets() -> Vec<(&'static str, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../corpus");
    let mut out = vec![("small", root.join("small").to_string_lossy().into_owned())];
    if let Ok(large) = std::env::var("MAIL_STORE_LARGE") {
        out.push(("large", large));
    }
    out
}

fn cases() -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../corpus/search-cases.json");
    serde_json::from_str(&std::fs::read_to_string(root).unwrap()).unwrap()
}

#[test]
fn eml_folders_agree_with_the_reference() {
    let all = cases();
    for (set, dir) in sets() {
        let t = std::time::Instant::now();
        let store = Store::open_dir(Path::new(&dir));
        println!("{set}: loaded {} messages from .eml in {:?}", store.msgs.len(), t.elapsed());
        let (pass, n) = check(&store, &all[set], &format!("{set} eml"));
        assert_eq!(pass, n);
    }
}

#[test]
fn mbox_files_agree_with_the_reference() {
    let all = cases();
    for (set, dir) in sets() {
        let dir = Path::new(&dir);
        let mboxes = FOLDERS.iter().map(|f| std::fs::read(dir.join(format!("{f}.mbox"))).unwrap()).collect();
        let flags = std::fs::read_to_string(dir.join("flags.json")).unwrap();
        let store = Store::from_mboxes(mboxes, &flags);
        let (pass, n) = check(&store, &all[set], &format!("{set} mbox"));
        assert_eq!(pass, n);
    }
}

/// PR #20 review: a draft restored after a reload (the web build's `Store::add` from
/// localStorage) is found by words the bundled store never had, and adding those words to the
/// vocabulary leaves every other search as it was.
#[test]
fn a_restored_draft_is_found_by_its_own_words() {
    use mail::app::draft;
    use mail::store::DRAFTS;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../corpus/small");
    let mboxes = FOLDERS.iter().map(|f| std::fs::read(dir.join(format!("{f}.mbox"))).unwrap()).collect();
    let flags = std::fs::read_to_string(dir.join("flags.json")).unwrap();
    let mut store = Store::from_mboxes(mboxes, &flags);
    let found = |store: &Store, q: &str| store.search(DRAFTS, q).0.len();
    assert_eq!(found(&store, "zygotestwordpersistence"), 0);
    // Words that sort before, among and after the store's own.
    let raw = draft("nia@example.org", "", "Zygotestwordpersistence aaaadraftonly", "Mmmdraftonly report.", None, &[], "1");
    store.add(DRAFTS, "Drafts/00099.eml".to_string(), raw);
    for q in ["zygotestwordpersistence", "zygote", "aaaadraftonly", "mmmdraftonly", "zygotestwordpersistence mmmdraftonly"] {
        assert_eq!(found(&store, q), 1, "{q}");
    }
    let mut all = cases();
    let small = all["small"]["cases"].as_array_mut().unwrap();
    small.retain(|c| c["folder"] != "Drafts");
    let (pass, n) = check(&store, &all["small"], "small mbox + a draft");
    assert_eq!(pass, n);
}
