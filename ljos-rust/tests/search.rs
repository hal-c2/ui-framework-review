//! `--search-check`'s lines answer every case of corpus/search-cases.json
//! as the reference does, on the small store and the large one, field by
//! field as ljos/check-search.py compares them.

use std::path::PathBuf;

use serde_json::Value;

fn corpus() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../corpus")
}

fn large() -> PathBuf {
    std::env::var_os("MAIL_LARGE_STORE").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from("/run/media/olafura/4782dfc4-4e70-4adb-85f8-fcf5dd60b84b/ljos-scratch/review3/corpus-large")
    })
}

fn problems(store: &std::path::Path, want: &Value) -> Vec<String> {
    let s = mailstore::Store::open(store).unwrap_or_else(|e| panic!("{}: {e}", store.display()));
    let got: Vec<Value> = inbox_ljos_rust::check::lines(&s)
        .iter()
        .map(|l| serde_json::from_str(l.strip_prefix("SEARCHCASE ").expect("prefix")).expect("json"))
        .collect();
    let mut out = Vec::new();
    for w in want["cases"].as_array().expect("cases") {
        let key = (w["folder"].as_str().unwrap(), w["query"].as_str().unwrap());
        let Some(h) = got.iter().find(|g| (g["folder"].as_str().unwrap(), g["query"].as_str().unwrap()) == key) else {
            out.push(format!("{key:?}: missing"));
            continue;
        };
        if h["count"] != w["count"] {
            out.push(format!("{key:?}: count {} != {}", h["count"], w["count"]));
        }
        let (ht, wt) = (h["top"].as_array().unwrap(), w["top"].as_array().unwrap());
        if ht.len() != wt.len() {
            out.push(format!("{key:?}: {} rows != {}", ht.len(), wt.len()));
        }
        for (i, (hr, wr)) in ht.iter().zip(wt).enumerate() {
            for (field, value) in wr.as_object().unwrap() {
                let hv = hr.get(field).cloned().unwrap_or(if field == "score" { Value::from(-1) } else { Value::Null });
                if &hv != value {
                    out.push(format!("{key:?} row {i} {field}: {hv} != {value}"));
                }
            }
        }
    }
    out
}

fn cases() -> Value {
    serde_json::from_slice(&std::fs::read(corpus().join("search-cases.json")).unwrap()).unwrap()
}

#[test]
fn the_small_store_answers_every_case() {
    let p = problems(&corpus().join("small"), &cases()["small"]);
    assert!(p.is_empty(), "{}", p.join("\n"));
}

#[test]
fn the_large_store_answers_every_case() {
    let dir = large();
    if !dir.is_dir() {
        eprintln!("no large store at {} (MAIL_LARGE_STORE): skipped", dir.display());
        return;
    }
    let p = problems(&dir, &cases()["large"]);
    assert!(p.is_empty(), "{}", p.join("\n"));
}

#[test]
fn every_case_of_the_reference_is_asked() {
    let all = cases();
    let want: Vec<(String, String)> = all["small"]["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["folder"].as_str().unwrap().to_string(), c["query"].as_str().unwrap().to_string()))
        .collect();
    let asked: Vec<(String, String)> =
        inbox_ljos_rust::check::CASES.iter().map(|(f, q)| (f.to_string(), q.to_string())).collect();
    assert_eq!(asked, want);
}
