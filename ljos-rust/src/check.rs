//! `--search-check`: the search's answers to SPEC §4's cases as
//! `SEARCHCASE {json}` lines, which `ljos/check-search.py` compares with
//! `corpus/search-cases.json`.

use serde_json::{Value, json};

pub const CASES: &[(&str, &str)] = &[
    ("Inbox", ""),
    ("Inbox", "q"),
    ("Inbox", "quarterly"),
    ("Inbox", "quarterly r"),
    ("Inbox", "quarterly report"),
    ("Inbox", "Quarterly REPORT"),
    ("Inbox", "report quarterly"),
    ("Inbox", "site"),
    ("Inbox", "site survey"),
    ("Inbox", "invoice"),
    ("Inbox", "budget review"),
    ("Inbox", "ada"),
    ("Inbox", "nia example"),
    ("Inbox", "fundur"),
    ("Inbox", "ÞÓRÐUR"),
    ("Inbox", "reikningur"),
    ("Inbox", "請求"),
    ("Inbox", "請求書"),
    ("Inbox", "打ち合わせ"),
    ("Inbox", "الفاتورة"),
    ("Inbox", "🎉"),
    ("Inbox", "zzz"),
    ("Inbox", "-- .."),
    ("Sent", ""),
    ("Sent", "thanks"),
    ("Archive", ""),
    ("Archive", "weekly digest"),
    ("Drafts", ""),
];

fn row(s: &mailstore::Store, r: &mailstore::Row, q: &[String]) -> Value {
    let m = &s.messages[r.newest];
    let sender = m.sender().to_string();
    let subject = mailstore::strip_prefix(&m.subject);
    let pairs = |v: Vec<(usize, usize)>| v.into_iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>();
    let (sm, fm) = if q.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        (pairs(mailstore::marks(&subject, q)), pairs(mailstore::marks(&sender, q)))
    };
    json!({
        "conversation": r.conversation, "file": m.file, "sender": sender, "subject": subject,
        "date": mailstore::format_utc(m.date), "count": r.thread.len(), "unread": s.unread(r),
        "starred": s.starred(r), "attachment": s.attachment(r), "snippet": mailstore::snippet(&m.text),
        "score": r.score.map_or(-1, i64::from), "subject_marks": sm, "sender_marks": fm,
    })
}

/// One line per case.
pub fn lines(s: &mailstore::Store) -> Vec<String> {
    CASES
        .iter()
        .map(|(folder, query)| {
            let f = mailstore::FOLDERS.iter().position(|n| n == folder).unwrap_or(mailstore::INBOX);
            let (rows, words) = s.search(f, query);
            let top: Vec<Value> = rows.iter().take(10).map(|r| row(s, r, &words)).collect();
            let v = json!({"folder": folder, "query": query, "count": rows.len(), "top": top});
            format!("SEARCHCASE {v}")
        })
        .collect()
}
