//! The fixture: loaded from disk at start, parsed, kept in memory.
use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc};
use rust_i18n::t;
use serde::Deserialize;

/// "Now" is the fixture's NOW, never the wall clock.
pub const NOW: i64 = 1_795_780_800; // 2026-11-27T12:00:00Z

#[derive(Deserialize, Clone)]
struct Raw {
    id: u32,
    key: String,
    title: String,
    author: String,
    assignee: String,
    avatar: String,
    status: String,
    priority: u8,
    tags: Vec<String>,
    starred: bool,
    comments: u32,
    created: String,
    updated: String,
    body: String,
}

pub struct Issue {
    pub id: u32,
    pub key: String,
    pub title: String,
    pub author: String,
    pub assignee: String,
    pub avatar: u8,
    pub closed: bool,
    pub priority: u8,
    pub tags: Vec<String>,
    pub starred: bool,
    pub comments: u32,
    pub created_ts: i64,
    pub updated_ts: i64,
    pub body: String,
    /// Lower-cased title, author and tags, for search and sort.
    pub hay: String,
    pub title_lc: String,
}

impl Issue {
    pub fn reindex(&mut self) {
        self.title_lc = self.title.to_lowercase();
        self.hay = format!("{}\n{}\n{}", self.title_lc, self.author.to_lowercase(), self.tags.join("\n"));
    }
    pub fn new_blank(id: u32, me: &str) -> Issue {
        let mut i = Issue {
            id,
            key: format!("INB-{id}"),
            title: "Untitled issue".into(),
            author: me.into(),
            assignee: String::new(),
            avatar: 0,
            closed: false,
            priority: 2,
            tags: vec![],
            starred: false,
            comments: 0,
            created_ts: NOW,
            updated_ts: NOW,
            body: String::new(),
            hay: String::new(),
            title_lc: String::new(),
        };
        i.reindex();
        i
    }
}

pub fn data_dir() -> std::path::PathBuf {
    if let Ok(d) = std::env::var("INBOX_DATA") {
        return d.into();
    }
    for c in ["data", concat!(env!("CARGO_MANIFEST_DIR"), "/data")] {
        let p = std::path::PathBuf::from(c);
        if p.join("issues.json").exists() {
            return std::fs::canonicalize(p).unwrap();
        }
    }
    panic!("issues.json not found: set INBOX_DATA");
}

fn ts(s: &str) -> i64 {
    DateTime::parse_from_rfc3339(s).map(|d| d.timestamp()).unwrap_or(0)
}

pub fn load(path: &std::path::Path) -> Vec<Issue> {
    let f = std::io::BufReader::new(std::fs::File::open(path).expect("open issues.json"));
    let raw: Vec<Raw> = serde_json::from_reader(f).expect("parse issues.json");
    raw.into_iter()
        .map(|r| {
            let mut i = Issue {
                id: r.id,
                key: r.key,
                title: r.title,
                author: r.author,
                assignee: r.assignee,
                avatar: r.avatar.trim_start_matches("avatars/").trim_end_matches(".png").parse().unwrap_or(0),
                closed: r.status == "closed",
                priority: r.priority,
                tags: r.tags,
                starred: r.starred,
                comments: r.comments,
                created_ts: ts(&r.created),
                updated_ts: ts(&r.updated),
                body: r.body,
                hay: String::new(),
                title_lc: String::new(),
            };
            i.reindex();
            i
        })
        .collect()
}

/// Monday 00:00 UTC of the oldest of the 12 ISO weeks ending at NOW.
pub fn first_week_start() -> i64 {
    let now = Utc.timestamp_opt(NOW, 0).unwrap().date_naive();
    let monday = now - chrono::Days::new(now.weekday().num_days_from_monday() as u64);
    let first = monday - chrono::Days::new(11 * 7);
    first.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp()
}

pub fn nice(max: u32) -> u32 {
    let mut pow = 1u32;
    while pow * 10 <= max {
        pow *= 10;
    }
    for m in [1, 2, 5, 10] {
        if m * pow >= max {
            return m * pow;
        }
    }
    10 * pow
}

/// Thousands separators; en and ja both group by three with a comma.
pub fn fmt_n(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (k, c) in s.chars().enumerate() {
        if k > 0 && (s.len() - k) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn relative(ts: i64) -> String {
    let d = NOW - ts;
    if d < 3600 {
        t!("ago.now").to_string()
    } else if d < 86400 {
        t!("ago.hours", n = d / 3600).to_string()
    } else {
        t!("ago.days", n = d / 86400).to_string()
    }
}

fn date(ts: i64) -> NaiveDate {
    Utc.timestamp_opt(ts, 0).unwrap().date_naive()
}

pub fn fmt_date(ts: i64, ja: bool) -> String {
    let d = date(ts);
    if ja {
        format!("{}/{:02}/{:02}", d.year(), d.month(), d.day())
    } else {
        format!("{:02}/{:02}/{}", d.month(), d.day(), d.year())
    }
}

pub fn fmt_md(ts: i64, ja: bool) -> String {
    let d = date(ts);
    if ja { format!("{}月{}日", d.month(), d.day()) } else { format!("{}/{}", d.month(), d.day()) }
}
