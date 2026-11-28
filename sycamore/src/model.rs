//! The data model and the pure functions over it: filter, search, sort, chart bins.
use js_sys::{Array, Function, Intl, Object, Reflect};
use serde::Deserialize;
use std::cmp::Ordering;
use std::rc::Rc;
use wasm_bindgen::JsValue;

pub const ME: &str = "Ada Okafor";
const DAY: i64 = 86_400;

#[derive(Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Issue {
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
    #[serde(skip)]
    pub created_ts: i64,
    #[serde(skip)]
    pub updated_ts: i64,
    /// Lower-cased title, author and tags, for search.
    #[serde(skip)]
    pub hay: String,
}

impl Issue {
    pub fn prepare(&mut self) {
        self.created_ts = parse_ts(&self.created);
        self.updated_ts = parse_ts(&self.updated);
        self.refresh_hay();
    }
    pub fn refresh_hay(&mut self) {
        self.hay = format!("{}\n{}\n{}", self.title, self.author, self.tags.join(" ")).to_lowercase();
    }
    pub fn open(&self) -> bool {
        self.status == "open"
    }
}

pub fn now() -> i64 {
    parse_ts("2026-11-27T12:00:00Z")
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// `2026-11-27T12:00:00Z` to seconds since the epoch.
pub fn parse_ts(s: &str) -> i64 {
    let n = |a: usize, b: usize| s.get(a..b).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
    days_from_civil(n(0, 4), n(5, 7), n(8, 10)) * DAY + n(11, 13) * 3600 + n(14, 16) * 60 + n(17, 19)
}

pub fn iso(ts: i64) -> String {
    let (y, m, d) = civil_from_days(ts.div_euclid(DAY));
    let s = ts.rem_euclid(DAY);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", s / 3600, s % 3600 / 60, s % 60)
}

#[derive(Clone, PartialEq, Debug)]
pub enum Filter {
    Inbox,
    Assigned,
    Starred,
    Closed,
    Tag(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Updated,
    Created,
    Priority,
    Title,
}

impl Sort {
    pub const ALL: [Sort; 4] = [Sort::Updated, Sort::Created, Sort::Priority, Sort::Title];
    pub fn key(self) -> &'static str {
        match self {
            Sort::Updated => "sort-updated",
            Sort::Created => "sort-created",
            Sort::Priority => "sort-priority",
            Sort::Title => "sort-title",
        }
    }
    pub fn from_key(k: &str) -> Sort {
        Sort::ALL.into_iter().find(|s| s.key() == k).unwrap_or(Sort::Updated)
    }
}

pub fn matches_filter(i: &Issue, f: &Filter) -> bool {
    match f {
        Filter::Inbox => i.open(),
        Filter::Assigned => i.open() && i.assignee == ME,
        Filter::Starred => i.starred,
        Filter::Closed => !i.open(),
        Filter::Tag(t) => i.open() && i.tags.iter().any(|x| x == t),
    }
}

/// Indices into `issues` (an issue's index is its id minus one), filtered, searched and sorted.
pub fn build_view(issues: &[Rc<Issue>], f: &Filter, query: &str, sort: Sort, locale: &str) -> Vec<usize> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let mut v: Vec<usize> = (0..issues.len())
        .filter(|&k| {
            let i = &issues[k];
            matches_filter(i, f) && words.iter().all(|w| i.hay.contains(w.as_str()))
        })
        .collect();
    match sort {
        Sort::Updated => v.sort_by(|&a, &b| issues[b].updated_ts.cmp(&issues[a].updated_ts).then(b.cmp(&a))),
        Sort::Created => v.sort_by(|&a, &b| issues[b].created_ts.cmp(&issues[a].created_ts).then(b.cmp(&a))),
        Sort::Priority => v.sort_by(|&a, &b| {
            issues[a].priority.cmp(&issues[b].priority).then(issues[b].updated_ts.cmp(&issues[a].updated_ts)).then(b.cmp(&a))
        }),
        Sort::Title => {
            // Intl.Collator is the browser's locale-aware collation; the titles cross to JS once.
            let collator = Intl::Collator::new(&Array::of1(&JsValue::from_str(locale)), &Object::new());
            let compare: Function = collator.compare();
            let mut keyed: Vec<(usize, JsValue)> = v.iter().map(|&k| (k, JsValue::from_str(&issues[k].title))).collect();
            keyed.sort_by(|a, b| {
                let r = compare.call2(&JsValue::NULL, &a.1, &b.1).ok().and_then(|x| x.as_f64()).unwrap_or(0.0);
                r.partial_cmp(&0.0).unwrap_or(Ordering::Equal).then(a.0.cmp(&b.0))
            });
            v = keyed.into_iter().map(|(k, _)| k).collect();
        }
    }
    v
}

pub fn people(issues: &[Rc<Issue>]) -> Vec<String> {
    let mut p: Vec<String> = issues.iter().flat_map(|i| [i.author.clone(), i.assignee.clone()]).filter(|s| !s.is_empty()).collect();
    p.sort();
    p.dedup();
    p
}

pub fn all_tags(issues: &[Rc<Issue>]) -> Vec<String> {
    let mut t: Vec<String> = issues.iter().flat_map(|i| i.tags.iter().cloned()).collect();
    t.sort();
    t.dedup();
    t
}

/// Issues created per ISO week (Monday start) for the 12 weeks ending at NOW: (week start day, count).
pub fn weekly(issues: &[Rc<Issue>], view: &[usize]) -> Vec<(i64, u32)> {
    let today = now().div_euclid(DAY);
    // 1970-01-01 was a Thursday, so Monday is (day + 3) mod 7 days back.
    let this_monday = today - (today + 3).rem_euclid(7);
    let first = this_monday - 11 * 7;
    let mut bins: Vec<(i64, u32)> = (0..12).map(|k| (first + k * 7, 0)).collect();
    for &k in view {
        let d = issues[k].created_ts.div_euclid(DAY);
        if d >= first && d < first + 12 * 7 {
            bins[((d - first) / 7) as usize].1 += 1;
        }
    }
    bins
}

/// The smallest 1, 2, 5 × 10^k at or above `m`.
pub fn nice_ceiling(m: u32) -> u32 {
    let m = m.max(1);
    let mut p = 1u32;
    loop {
        for s in [1, 2, 5] {
            if s * p >= m {
                return s * p;
            }
        }
        p *= 10;
    }
}

pub fn format_number(locale: &str, n: f64) -> String {
    let f = Intl::NumberFormat::new(&Array::of1(&JsValue::from_str(locale)), &Object::new());
    f.format().call1(&JsValue::NULL, &JsValue::from_f64(n)).ok().and_then(|v| v.as_string()).unwrap_or_default()
}

pub fn format_date(locale: &str, ts: i64) -> String {
    let opts = Object::new();
    let _ = Reflect::set(&opts, &"dateStyle".into(), &"medium".into());
    let _ = Reflect::set(&opts, &"timeZone".into(), &"UTC".into());
    let f = Intl::DateTimeFormat::new(&Array::of1(&JsValue::from_str(locale)), &opts);
    f.format().call1(&JsValue::NULL, &js_sys::Date::new(&JsValue::from_f64(ts as f64 * 1000.0))).ok().and_then(|v| v.as_string()).unwrap_or_default()
}

pub enum Ago {
    Days(i64),
    Hours(i64),
    JustNow,
}

pub fn ago(ts: i64) -> Ago {
    let d = (now() - ts).max(0);
    if d >= DAY {
        Ago::Days(d / DAY)
    } else if d >= 3600 {
        Ago::Hours(d / 3600)
    } else {
        Ago::JustNow
    }
}

/// The edit form's rules (SPEC §5): the message key for each failing field.
#[derive(Default, PartialEq, Clone, Debug)]
pub struct Problems {
    pub title: Option<&'static str>,
    pub tags: Option<&'static str>,
    pub body: Option<&'static str>,
}

impl Problems {
    pub fn any(&self) -> bool {
        self.title.is_some() || self.tags.is_some() || self.body.is_some()
    }
}

pub fn validate(title: &str, tags: &str, body: &str) -> Problems {
    let words: Vec<&str> = tags.split_whitespace().collect();
    Problems {
        title: if title.trim().is_empty() {
            Some("err-title-required")
        } else if title.chars().count() > 120 {
            Some("err-title-long")
        } else {
            None
        },
        tags: if words.iter().any(|w| w.is_empty() || !w.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')) {
            Some("err-tags")
        } else if words.len() > 6 {
            Some("err-tags-many")
        } else {
            None
        },
        body: if body.chars().count() > 10_000 { Some("err-body-long") } else { None },
    }
}
