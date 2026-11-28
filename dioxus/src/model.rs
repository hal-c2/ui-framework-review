//! Plain data and logic of the inbox: records, filtering, sorting, searching,
//! dates and the weekly chart. No UI framework in here; the same file is used
//! by the Dioxus and the Leptos version (it is the application's own domain
//! code, which a team would not rewrite per framework).
use serde::Deserialize;
use std::cmp::Ordering;
use std::sync::Arc;

pub const ME: &str = "Ada Okafor";
/// The fixture's "now", 2026-11-27T12:00:00Z, as Unix seconds.
pub const NOW: i64 = 1_795_780_800;
pub const NOW_ISO: &str = "2026-11-27T12:00:00Z";
pub const ROW_H: f64 = 64.0;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Raw {
    pub id: u32,
    pub key: String,
    pub title: String,
    pub author: String,
    pub assignee: String,
    pub avatar: String,
    pub status: String,
    pub priority: u8,
    pub tags: Vec<String>,
    pub starred: bool,
    pub comments: u32,
    pub created: String,
    pub updated: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub raw: Raw,
    pub created_ts: i64,
    pub updated_ts: i64,
    pub open: bool,
    /// Lower-cased "title \n author \n tags": what a search word is looked up in.
    pub hay: String,
}

impl Issue {
    pub fn new(raw: Raw) -> Arc<Issue> {
        let hay = format!("{}\n{}\n{}", raw.title, raw.author, raw.tags.join(" ")).to_lowercase();
        Arc::new(Issue {
            created_ts: parse_iso(&raw.created),
            updated_ts: parse_iso(&raw.updated),
            open: raw.status == "open",
            hay,
            raw,
        })
    }
}

pub fn parse_issues(text: &str) -> Result<Vec<Arc<Issue>>, serde_json::Error> {
    let raws: Vec<Raw> = serde_json::from_str(text)?;
    Ok(raws.into_iter().map(Issue::new).collect())
}

/// Days since 1970-01-01 for a civil date (proleptic Gregorian).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// `2026-11-27T12:00:00Z` → Unix seconds.
pub fn parse_iso(s: &str) -> i64 {
    let n = |a: usize, b: usize| s.get(a..b).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
    days_from_civil(n(0, 4), n(5, 7), n(8, 10)) * 86_400 + n(11, 13) * 3600 + n(14, 16) * 60 + n(17, 19)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rel {
    Now,
    Hours(i64),
    Days(i64),
}

pub fn relative(ts: i64) -> Rel {
    let d = (NOW - ts).max(0);
    if d < 3600 {
        Rel::Now
    } else if d < 86_400 {
        Rel::Hours(d / 3600)
    } else {
        Rel::Days(d / 86_400)
    }
}

/// Number with the locale's grouping: `7,051` (en and ja both use a comma).
pub fn fmt_num(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// Locale date: `11/27/2026` or `2026/11/27`.
pub fn fmt_date(ts: i64, ja: bool) -> String {
    let (y, m, d) = civil_from_days(ts.div_euclid(86_400));
    if ja { format!("{y}/{m:02}/{d:02}") } else { format!("{m}/{d}/{y}") }
}

pub fn fmt_week(day: i64, ja: bool) -> String {
    let (_, m, d) = civil_from_days(day);
    if ja { format!("{m}月{d}日") } else { format!("{m}/{d}") }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Filter {
    Inbox,
    Assigned,
    Starred,
    Closed,
    Tag(&'static str),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sort {
    Updated,
    Created,
    Priority,
    Title,
}

impl Sort {
    pub const ALL: [Sort; 4] = [Sort::Updated, Sort::Created, Sort::Priority, Sort::Title];
    pub fn code(self) -> &'static str {
        match self {
            Sort::Updated => "updated",
            Sort::Created => "created",
            Sort::Priority => "priority",
            Sort::Title => "title",
        }
    }
    pub fn from_code(s: &str) -> Sort {
        match s {
            "created" => Sort::Created,
            "priority" => Sort::Priority,
            "title" => Sort::Title,
            _ => Sort::Updated,
        }
    }
}

fn matches(i: &Issue, f: Filter) -> bool {
    match f {
        Filter::Inbox => i.open,
        Filter::Assigned => i.open && i.raw.assignee == ME,
        Filter::Starred => i.raw.starred,
        Filter::Closed => !i.open,
        Filter::Tag(t) => i.open && i.raw.tags.iter().any(|x| x == t),
    }
}

thread_local! {
    static COLLATOR: js_sys::Function = {
        let c = js_sys::Intl::Collator::new(&js_sys::Array::new(), &js_sys::Object::new());
        c.compare()
    };
}

/// Locale-aware title order through the browser's own `Intl.Collator`.
fn collate(a: &str, b: &str) -> Ordering {
    COLLATOR.with(|f| {
        let r = f.call2(&wasm_bindgen::JsValue::NULL, &a.into(), &b.into()).ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
        r.partial_cmp(&0.0).unwrap_or(Ordering::Equal)
    })
}

/// The ids of the issues in view, in order. Ids are `index + 1` (new issues
/// take the next one), so an id is also a position in `issues`.
pub fn compute_view(issues: &[Arc<Issue>], filter: Filter, sort: Sort, query: &str) -> Vec<u32> {
    let words: Vec<String> = query.split_whitespace().map(|w| w.to_lowercase()).collect();
    let mut out: Vec<&Arc<Issue>> = issues
        .iter()
        .filter(|i| matches(i, filter) && words.iter().all(|w| i.hay.contains(w.as_str())))
        .collect();
    match sort {
        Sort::Updated => out.sort_by(|a, b| b.updated_ts.cmp(&a.updated_ts).then(a.raw.id.cmp(&b.raw.id))),
        Sort::Created => out.sort_by(|a, b| b.created_ts.cmp(&a.created_ts).then(a.raw.id.cmp(&b.raw.id))),
        Sort::Priority => out.sort_by(|a, b| {
            a.raw.priority.cmp(&b.raw.priority).then(b.updated_ts.cmp(&a.updated_ts)).then(a.raw.id.cmp(&b.raw.id))
        }),
        Sort::Title => out.sort_by(|a, b| collate(&a.raw.title, &b.raw.title).then(a.raw.id.cmp(&b.raw.id))),
    }
    out.into_iter().map(|i| i.raw.id).collect()
}

/// Issues created per ISO week (Monday start) for the 12 weeks ending at NOW.
pub fn weekly(issues: &[Arc<Issue>], view: &[u32]) -> ([u32; 12], [i64; 12]) {
    let today = NOW.div_euclid(86_400);
    // 1970-01-01 was a Thursday; Monday = 0.
    let monday = today - (today + 3).rem_euclid(7);
    let first = monday - 11 * 7;
    let mut counts = [0u32; 12];
    let mut days = [0i64; 12];
    for (k, d) in days.iter_mut().enumerate() {
        *d = first + 7 * k as i64;
    }
    for id in view {
        let day = issues[*id as usize - 1].created_ts.div_euclid(86_400);
        if day >= first && day < monday + 7 {
            counts[((day - first) / 7) as usize] += 1;
        }
    }
    (counts, days)
}

/// A "nice" axis maximum: 1, 2, 5 times a power of ten, not below `v`.
pub fn nice_max(v: u32) -> u32 {
    let v = v.max(1);
    let mut p = 1u32;
    while p * 10 < v {
        p *= 10;
    }
    for m in [1, 2, 5, 10] {
        if p * m >= v {
            return p * m;
        }
    }
    p * 10
}

pub struct Counts {
    pub open: u32,
    pub closed: u32,
    pub priority: [u32; 4],
}

pub fn counts(issues: &[Arc<Issue>], view: &[u32]) -> Counts {
    let mut c = Counts { open: 0, closed: 0, priority: [0; 4] };
    for id in view {
        let i = &issues[*id as usize - 1];
        if i.open { c.open += 1 } else { c.closed += 1 }
        c.priority[(i.raw.priority as usize).min(3)] += 1;
    }
    c
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FieldErr {
    TitleRequired,
    TitleLong,
    Tags,
    TagsMany,
    BodyLong,
}

pub fn title_err(t: &str) -> Option<FieldErr> {
    if t.trim().is_empty() {
        Some(FieldErr::TitleRequired)
    } else if t.chars().count() > 120 {
        Some(FieldErr::TitleLong)
    } else {
        None
    }
}

pub fn tags_err(t: &str) -> Option<FieldErr> {
    let words: Vec<&str> = t.split_whitespace().collect();
    if words.iter().any(|w| w.is_empty() || !w.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')) {
        Some(FieldErr::Tags)
    } else if words.len() > 6 {
        Some(FieldErr::TagsMany)
    } else {
        None
    }
}

pub fn body_err(t: &str) -> Option<FieldErr> {
    (t.chars().count() > 10_000).then_some(FieldErr::BodyLong)
}

pub fn iso_now() -> String {
    NOW_ISO.to_string()
}

pub fn people(issues: &[Arc<Issue>]) -> Vec<String> {
    let mut v: Vec<String> = issues.iter().map(|i| i.raw.assignee.clone()).filter(|a| !a.is_empty()).collect();
    v.sort();
    v.dedup();
    v
}

pub fn all_tags(issues: &[Arc<Issue>]) -> Vec<&'static str> {
    let mut v: Vec<String> = issues.iter().flat_map(|i| i.raw.tags.iter().cloned()).collect();
    v.sort();
    v.dedup();
    // Labels live for the whole run, so `Filter` can stay `Copy`.
    v.into_iter().map(|s| &*Box::leak(s.into_boxed_str())).collect()
}
