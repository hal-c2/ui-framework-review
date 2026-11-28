//! The data side of the inbox: records, filters, sort, search, the chart's buckets.
//! Plain Rust, no UI types; the views in main.rs read from it.

use serde::Deserialize;
use std::path::PathBuf;
use unicode_normalization::UnicodeNormalization;

pub const ME: &str = "Ada Okafor";
/// SPEC §1: "now" is the fixture's NOW, never the wall clock.
pub const NOW: i64 = 1_795_780_800; // 2026-11-27T12:00:00Z, checked in `tests`

#[derive(Deserialize, Clone, Debug)]
pub struct Raw {
    pub id: u32,
    pub key: String,
    pub title: String,
    pub author: String,
    pub avatar: String,
    pub assignee: String,
    pub status: String,
    pub priority: u8,
    pub tags: Vec<String>,
    pub starred: bool,
    pub comments: u32,
    pub created: String,
    pub updated: String,
    pub body: String,
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub id: u32,
    pub key: String,
    pub title: String,
    pub author: String,
    pub avatar: PathBuf,
    pub assignee: String,
    pub open: bool,
    pub priority: u8,
    pub tags: Vec<String>,
    pub starred: bool,
    pub comments: u32,
    pub created: i64,
    pub updated: i64,
    pub body: String,
    /// Lower-cased title, author and tags, for search.
    pub hay: String,
    /// Collation key for the Title sort.
    pub sort_key: String,
}

impl Issue {
    pub fn from_raw(r: Raw, dir: &std::path::Path) -> Issue {
        let mut i = Issue {
            id: r.id,
            key: r.key,
            title: r.title,
            author: r.author,
            avatar: dir.join(&r.avatar),
            assignee: r.assignee,
            open: r.status == "open",
            priority: r.priority,
            tags: r.tags,
            starred: r.starred,
            comments: r.comments,
            created: parse_iso(&r.created),
            updated: parse_iso(&r.updated),
            body: r.body,
            hay: String::new(),
            sort_key: String::new(),
        };
        i.reindex();
        i
    }

    /// Call after changing the title, author or tags.
    pub fn reindex(&mut self) {
        let mut hay = String::new();
        hay.push_str(&self.title.to_lowercase());
        hay.push('\n');
        hay.push_str(&self.author.to_lowercase());
        for t in &self.tags {
            hay.push('\n');
            hay.push_str(&t.to_lowercase());
        }
        self.hay = hay;
        self.sort_key = collation_key(&self.title);
    }
}

/// Without ICU, "locale-aware" is approximated: compatibility-decompose, drop
/// the combining marks, fold the case. That sorts "Élan" next to "Elan", which a
/// byte order does not.
fn collation_key(s: &str) -> String {
    s.nfkd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .flat_map(|c| c.to_lowercase())
        .collect()
}

pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// "2026-11-27T12:00:00Z" → seconds since the epoch.
pub fn parse_iso(s: &str) -> i64 {
    let n = |a: usize, b: usize| s[a..b].parse::<i64>().unwrap_or(0);
    days_from_civil(n(0, 4), n(5, 7), n(8, 10)) * 86_400 + n(11, 13) * 3600 + n(14, 16) * 60 + n(17, 19)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filter {
    Inbox,
    Assigned,
    Starred,
    Closed,
    Tag(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Updated,
    Created,
    Priority,
    Title,
}

pub const SORTS: [Sort; 4] = [Sort::Updated, Sort::Created, Sort::Priority, Sort::Title];

pub fn tag_list(issues: &[Issue]) -> Vec<String> {
    let mut v: Vec<String> = issues.iter().flat_map(|i| i.tags.iter().cloned()).collect();
    v.sort();
    v.dedup();
    v
}

pub fn people(issues: &[Issue]) -> Vec<String> {
    let mut v: Vec<String> = issues.iter().map(|i| i.author.clone()).collect();
    v.extend(issues.iter().map(|i| i.assignee.clone()).filter(|a| !a.is_empty()));
    v.sort_by_key(|s| collation_key(s));
    v.dedup();
    v
}

pub fn sort_order(issues: &[Issue], sort: Sort) -> Vec<u32> {
    let mut o: Vec<u32> = (0..issues.len() as u32).collect();
    match sort {
        Sort::Updated => o.sort_by(|&a, &b| issues[b as usize].updated.cmp(&issues[a as usize].updated)),
        Sort::Created => o.sort_by(|&a, &b| issues[b as usize].created.cmp(&issues[a as usize].created)),
        Sort::Priority => o.sort_by(|&a, &b| {
            let (x, y) = (&issues[a as usize], &issues[b as usize]);
            x.priority.cmp(&y.priority).then(y.updated.cmp(&x.updated))
        }),
        Sort::Title => o.sort_by(|&a, &b| issues[a as usize].sort_key.cmp(&issues[b as usize].sort_key)),
    }
    o
}

pub fn matches_filter(i: &Issue, f: Filter, tags: &[String]) -> bool {
    match f {
        Filter::Inbox => i.open,
        Filter::Assigned => i.open && i.assignee == ME,
        Filter::Starred => i.starred,
        Filter::Closed => !i.open,
        Filter::Tag(t) => i.open && i.tags.iter().any(|x| *x == tags[t]),
    }
}

pub fn matches_query(i: &Issue, words: &[String]) -> bool {
    words.iter().all(|w| i.hay.contains(w.as_str()))
}

pub fn query_words(q: &str) -> Vec<String> {
    q.split_whitespace().map(|w| w.to_lowercase()).collect()
}

/// Monday 00:00 of the week holding `t`, as days since the epoch.
fn monday_of(t: i64) -> i64 {
    let day = t.div_euclid(86_400);
    // 1970-01-01 was a Thursday; Monday-based weekday index 0..6.
    let wd = (day + 3).rem_euclid(7);
    day - wd
}

/// Issues created in each of the 12 ISO weeks ending with the week of NOW, oldest first.
pub fn weekly<'a>(rows: impl Iterator<Item = &'a Issue>) -> [(i64, u32); 12] {
    let last = monday_of(NOW);
    let first = last - 7 * 11;
    let mut out = [(0i64, 0u32); 12];
    for (k, o) in out.iter_mut().enumerate() {
        o.0 = first + 7 * k as i64;
    }
    for i in rows {
        let d = monday_of(i.created);
        if d >= first && d <= last {
            out[((d - first) / 7) as usize].1 += 1;
        }
    }
    out
}

/// The y extent rounded up to a nice number (1, 2, 5 × 10^k).
pub fn nice_max(max: u32) -> u32 {
    if max <= 1 {
        return 1;
    }
    let mut p = 1u32;
    while p * 10 < max {
        p *= 10;
    }
    for m in [1, 2, 5, 10] {
        if m * p >= max {
            return m * p;
        }
    }
    10 * p
}

pub fn group_thousands(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (k, c) in s.chars().enumerate() {
        if k > 0 && (s.len() - k) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        out.insert(0, '-');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn now_is_now() {
        assert_eq!(parse_iso("2026-11-27T12:00:00Z"), NOW);
        assert_eq!(civil_from_days(NOW / 86_400), (2026, 11, 27));
    }
    #[test]
    fn nice() {
        assert_eq!(nice_max(37), 50);
        assert_eq!(nice_max(100), 100);
        assert_eq!(nice_max(101), 200);
    }
}
