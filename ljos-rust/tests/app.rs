//! The whole application without a window: the compiled QML opens on the
//! small store and the Store does what the window asks of it. One test,
//! since the environment it reads is the process's.

use std::path::PathBuf;

use ljos::prelude::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("inbox-ljos-rust-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_window_opens_reads_searches_archives_and_drafts() {
    let store = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../corpus/small");
    let drafts = scratch("drafts");
    let saved = scratch("saved");
    // SAFETY: the only test in this binary; nothing else reads the
    // environment while it is set.
    unsafe {
        std::env::set_var("MAIL_STORE", &store);
        std::env::set_var("MAIL_DRAFTS_DIR", &drafts);
        std::env::set_var("MAIL_SAVE_DIR", &saved);
    }

    let (engine, _root) = inbox_ljos_rust::app().build().expect("the window builds");
    let s = inbox_ljos_rust::store_object().expect("the Store is complete");
    let read = |name: &str| engine.read_by_name(s, name);
    let call = |name: &str, args: &[Value]| engine.invoke_by_name(s, name, args).unwrap();

    assert!(read("ready").to_boolean(), "loaded on the UI thread when there is no handle");
    let rows = read("rowCount").to_number();
    assert_eq!(rows, 169.0_f64.min(rows), "{rows}");
    assert!(rows > 100.0);

    call("selectAt", &[Value::from(0)]);
    let first = read("selectedId").to_js_string();
    assert!(!first.is_empty());
    call("open", &[Value::from(first.as_str())]);
    assert!(read("hasOpen").to_boolean());
    assert!(!read("shownSubject").to_js_string().is_empty());

    engine.write_by_name(s, "query", Value::from("quarterly")).unwrap();
    assert!(read("searching").to_boolean());
    let found = read("rowCount").to_number();
    assert!(found > 0.0 && found < rows, "{found}");
    engine.write_by_name(s, "query", Value::from("")).unwrap();
    assert_eq!(read("rowCount").to_number(), rows);

    call("archive", &[Value::from(first.as_str())]);
    assert_eq!(read("rowCount").to_number(), rows - 1.0);
    assert!(!read("hasOpen").to_boolean() || read("openId").to_js_string() != first);

    call("selectAt", &[Value::from(0)]);
    let next = read("selectedId").to_js_string();
    call("open", &[Value::from(next.as_str())]);
    call("reply", &[]);
    assert!(read("composing").to_boolean());
    assert!(read("draftSubject").to_js_string().to_lowercase().starts_with("re"));

    // A refused draft keeps the composer open.
    call("saveDraft", &[Value::from(""), Value::from(""), Value::from("x"), Value::from("y")]);
    assert!(read("composing").to_boolean());
    assert!(!read("note").to_js_string().is_empty());

    let to = read("draftTo").to_js_string();
    for _ in 0..2 {
        call("reply", &[]);
        call("saveDraft", &[Value::from(to.as_str()), Value::from(""), Value::from("Re: x"), Value::from("hello")]);
        assert!(!read("composing").to_boolean(), "{}", read("note").to_js_string());
    }
    let written: Vec<_> = std::fs::read_dir(&drafts).unwrap().collect();
    assert_eq!(written.len(), 2, "each draft is a new file");

    let stats = engine.aot_stats();
    assert_eq!(stats.mismatches, 0, "the compiled bindings agree with the interpreter");
    let warnings: Vec<String> =
        engine.take_warnings().into_iter().filter(|w| !w.contains("draft not written")).collect();
    assert!(warnings.is_empty(), "{warnings:#?}");
}
