//! The inbox's logic in plain Rust: the records, the filtered and sorted
//! view the list shows, the chart and the stats. No Qt here; the bridge
//! (src/inbox.rs) turns the results into model signals and properties.
//! The same file serves the CXX-Qt and the Qt Bridge entries.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// 2026-11-27T12:00:00Z, the fixture's "now".
pub const NOW: i64 = 1_796_212_800;
pub const ME: &str = "Ada Okafor";

#[derive(Clone, Default)]
pub struct Issue {
    pub id: i32,
    pub key: String,
    pub title: String,
    pub author: String,
    pub assignee: String,
    pub body: String,
    pub avatar: i32,
    pub closed: bool,
    pub priority: i32,
    pub tags: Vec<String>,
    pub starred: bool,
    pub comments: i32,
    pub created: i64,
    pub updated: i64,
    /// Lower-cased title, author and tags: what search looks at.
    pub hay: String,
    /// Lower-cased title: the Title sort's key.
    pub title_key: String,
}

impl Issue {
    pub fn reindex(&mut self) {
        self.hay = format!("{} {} {}", self.title, self.author, self.tags.join(" ")).to_lowercase();
        self.title_key = self.title.to_lowercase();
    }
    pub fn avatar_nn(&self) -> String {
        format!("{:02}", self.avatar)
    }
}

/// What one change did to the visible list, for the model's signals.
pub enum Change {
    None,
    Updated(usize),
    Removed(usize),
    Inserted(usize),
    Moved { from: usize, to: usize },
}

pub struct Inbox {
    pub issues: Vec<Issue>,
    row_of_id: HashMap<i32, usize>,
    pub people: Vec<String>,
    pub tags: Vec<String>,
    next_id: i32,
    /// The visible list: indices into `issues`, filtered and sorted.
    pub rows: Vec<usize>,
    pub view: i32,
    pub tag: String,
    words: Vec<String>,
    pub sort: i32,
}

/// Where the fixture is: INBOX_DATA, the first argument, next to the binary, or one up.
pub fn find_data() -> Option<PathBuf> {
    let mut tries: Vec<PathBuf> = Vec::new();
    if let Ok(d) = std::env::var("INBOX_DATA") {
        tries.push(d.into());
    }
    if let Some(a) = std::env::args().nth(1) {
        tries.push(a.into());
    }
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        tries.push(dir.join("data"));
        tries.push(dir.join("../data"));
    }
    tries.into_iter().find(|t| t.join("issues.json").exists()).and_then(|t| t.canonicalize().ok())
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// (month, day) of a day number since the epoch.
fn civil_from_days(z: i64) -> (i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (m, d)
}

/// "2026-08-12T15:32:00Z" to seconds since the epoch.
fn parse_time(s: &str) -> i64 {
    let n = |a: usize, b: usize| s.get(a..b).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
    days_from_civil(n(0, 4), n(5, 7), n(8, 10)) * 86_400 + n(11, 13) * 3600 + n(14, 16) * 60 + n(17, 19)
}

impl Inbox {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let arr: Vec<serde_json::Value> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let mut issues = Vec::with_capacity(arr.len() + 16);
        let mut row_of_id = HashMap::with_capacity(arr.len() + 16);
        let (mut people, mut tags) = (BTreeSet::new(), BTreeSet::new());
        let mut next_id = 1;
        for o in &arr {
            let s = |k: &str| o[k].as_str().unwrap_or("").to_string();
            let i32_ = |k: &str| o[k].as_i64().unwrap_or(0) as i32;
            let mut i = Issue {
                id: i32_("id"),
                key: s("key"),
                title: s("title"),
                author: s("author"),
                assignee: s("assignee"),
                body: s("body"),
                // "avatars/NN.png"
                avatar: s("avatar").get(8..10).and_then(|x| x.parse().ok()).unwrap_or(0),
                closed: o["status"].as_str() == Some("closed"),
                priority: i32_("priority"),
                tags: o["tags"].as_array().map(|a| a.iter().filter_map(|t| t.as_str().map(String::from)).collect()).unwrap_or_default(),
                starred: o["starred"].as_bool().unwrap_or(false),
                comments: i32_("comments"),
                created: parse_time(o["created"].as_str().unwrap_or("")),
                updated: parse_time(o["updated"].as_str().unwrap_or("")),
                ..Default::default()
            };
            i.reindex();
            people.insert(i.author.clone());
            if !i.assignee.is_empty() {
                people.insert(i.assignee.clone());
            }
            tags.extend(i.tags.iter().cloned());
            row_of_id.insert(i.id, issues.len());
            next_id = next_id.max(i.id + 1);
            issues.push(i);
        }
        if issues.is_empty() {
            return Err("no issues".into());
        }
        let mut people: Vec<String> = people.into_iter().collect();
        people.sort_by_key(|p| p.to_lowercase());
        let mut inbox = Inbox {
            issues,
            row_of_id,
            people,
            tags: tags.into_iter().collect(),
            next_id,
            rows: Vec::new(),
            view: 0,
            tag: String::new(),
            words: Vec::new(),
            sort: 0,
        };
        inbox.rows = inbox.compute();
        Ok(inbox)
    }

    fn accepts(&self, i: &Issue) -> bool {
        let ok = match self.view {
            0 => !i.closed,
            1 => !i.closed && i.assignee == ME,
            2 => i.starred,
            3 => i.closed,
            4 => !i.closed && i.tags.iter().any(|t| *t == self.tag),
            _ => true,
        };
        ok && self.words.iter().all(|w| i.hay.contains(w.as_str()))
    }

    fn compute(&self) -> Vec<usize> {
        let mut rows: Vec<usize> = (0..self.issues.len()).filter(|&r| self.accepts(&self.issues[r])).collect();
        let is = &self.issues;
        let by_updated = |a: &Issue, b: &Issue| b.updated.cmp(&a.updated).then(b.id.cmp(&a.id));
        match self.sort {
            1 => rows.sort_by(|&x, &y| is[y].created.cmp(&is[x].created).then(is[y].id.cmp(&is[x].id))),
            2 => rows.sort_by(|&x, &y| is[x].priority.cmp(&is[y].priority).then_with(|| by_updated(&is[x], &is[y]))),
            // DECISION: a lower-case compare, not a locale collation (std has none).
            3 => rows.sort_by(|&x, &y| is[x].title_key.cmp(&is[y].title_key).then(is[x].id.cmp(&is[y].id))),
            _ => rows.sort_by(|&x, &y| by_updated(&is[x], &is[y])),
        }
        rows
    }

    /// Re-filter and re-sort everything: the list resets (search, sort, view, save).
    pub fn refresh(&mut self) {
        self.rows = self.compute();
    }

    /// Re-filter after source row `src` changed: what the list will see, and
    /// the new rows. The bridge announces the change, then `commit`s, so the
    /// row count a view reads stays right between the begin and end signals.
    pub fn plan(&self, src: usize) -> (Change, Vec<usize>) {
        let old = self.rows.iter().position(|&r| r == src);
        let rows = self.compute();
        let new = rows.iter().position(|&r| r == src);
        let change = match (old, new) {
            (Some(a), Some(b)) if a == b => Change::Updated(a),
            (Some(a), Some(b)) => Change::Moved { from: a, to: b },
            (Some(a), None) => Change::Removed(a),
            (None, Some(b)) => Change::Inserted(b),
            (None, None) => Change::None,
        };
        (change, rows)
    }
    pub fn commit(&mut self, rows: Vec<usize>) {
        self.rows = rows;
    }

    pub fn set_view(&mut self, view: i32, tag: &str) {
        self.view = view;
        self.tag = tag.to_string();
        self.refresh();
    }
    pub fn set_search(&mut self, text: &str) {
        self.words = text.to_lowercase().split_whitespace().map(String::from).collect();
        self.refresh();
    }
    pub fn set_sort(&mut self, key: i32) {
        self.sort = key;
        self.refresh();
    }

    pub fn count(&self) -> i32 {
        self.rows.len() as i32
    }
    pub fn row_of_id(&self, id: i32) -> Option<usize> {
        self.row_of_id.get(&id).copied()
    }
    pub fn row_of_issue(&self, id: i32) -> Option<usize> {
        let s = self.row_of_id(id)?;
        self.rows.iter().position(|&r| r == s)
    }
    pub fn id_at_row(&self, row: i64) -> i32 {
        if row < 0 {
            return 0;
        }
        self.rows.get(row as usize).map_or(0, |&s| self.issues[s].id)
    }
    pub fn at_row(&self, row: usize) -> Option<&Issue> {
        self.rows.get(row).map(|&s| &self.issues[s])
    }
    pub fn by_id(&self, id: i32) -> Option<&Issue> {
        self.row_of_id(id).map(|s| &self.issues[s])
    }

    /// Keyboard: the row `delta` away from the current issue, clamped.
    pub fn step(&self, current: i32, delta: i32) -> Option<usize> {
        let n = self.rows.len() as i64;
        if n == 0 {
            return None;
        }
        let row = match self.row_of_issue(current) {
            None => {
                if delta > 0 {
                    0
                } else {
                    n - 1
                }
            }
            Some(at) => (at as i64 + delta as i64).clamp(0, n - 1),
        };
        Some(row as usize)
    }

    /// An edit from the form. Returns false when the id is unknown.
    pub fn save(&mut self, id: i32, title: &str, tags: &str, priority: i32, assignee: &str, body: &str) -> bool {
        let Some(s) = self.row_of_id(id) else { return false };
        let i = &mut self.issues[s];
        i.title = title.to_string();
        i.tags = tags.split_whitespace().map(String::from).collect();
        i.priority = priority;
        i.assignee = assignee.to_string();
        i.body = body.to_string();
        i.updated = NOW;
        i.reindex();
        self.refresh();
        true
    }

    /// Whether closing or reopening `id` takes it out of the current view, and
    /// the issue the selection moves to if so.
    pub fn leaving(&self, id: i32) -> Option<(bool, i32)> {
        let s = self.row_of_id(id)?;
        let closed = self.issues[s].closed;
        let leaves = (self.view == 0 || self.view == 1 || self.view == 4) != closed || self.view == 3;
        let mut next = 0;
        if leaves && let Some(at) = self.row_of_issue(id) {
            next = self.id_at_row(at as i64 + 1);
            if next == 0 {
                next = self.id_at_row(at as i64 - 1);
            }
        }
        Some((leaves, next))
    }

    /// Close or reopen in place; returns the source row for `plan`.
    pub fn flip_closed(&mut self, id: i32) -> Option<usize> {
        let s = self.row_of_id(id)?;
        let i = &mut self.issues[s];
        i.closed = !i.closed;
        i.updated = NOW;
        i.reindex();
        Some(s)
    }

    /// A new record from `ME`; returns its id and source row for `plan`.
    pub fn add_new(&mut self) -> (i32, usize) {
        let id = self.next_id;
        self.next_id += 1;
        let mut i = Issue {
            id,
            key: format!("INB-{id}"),
            title: "Untitled issue".into(),
            author: ME.into(),
            priority: 2,
            created: NOW,
            updated: NOW,
            ..Default::default()
        };
        i.reindex();
        self.row_of_id.insert(id, self.issues.len());
        self.issues.push(i);
        (id, self.issues.len() - 1)
    }

    /// 12 ISO weeks (Monday start) ending with the week that holds NOW:
    /// counts of issues created, each week's (month, day), and the y extent.
    pub fn chart(&self) -> ([i32; 12], [(i64, i64); 12], i32) {
        let today = NOW.div_euclid(86_400);
        // 1970-01-01 was a Thursday: ISO weekday 4.
        let dow = (today + 3).rem_euclid(7) + 1;
        let monday = today - (dow - 1);
        let first = (monday - 77) * 86_400;
        let mut counts = [0i32; 12];
        for i in self.rows.iter().map(|&s| &self.issues[s]) {
            if i.created < first {
                continue;
            }
            let w = ((i.created - first) / (7 * 86_400)) as usize;
            if w < 12 {
                counts[w] += 1;
            }
        }
        let mut dates = [(0, 0); 12];
        for (w, d) in dates.iter_mut().enumerate() {
            *d = civil_from_days(monday - 77 + 7 * w as i64);
        }
        let peak = counts.iter().copied().max().unwrap_or(0);
        // The next 1, 2, 5 x 10^k at or above the peak.
        let nice = if peak > 0 {
            let p = 10f64.powf((peak as f64).log10().floor());
            let m = peak as f64 / p;
            (p * if m <= 1.0 {
                1.0
            } else if m <= 2.0 {
                2.0
            } else if m <= 5.0 {
                5.0
            } else {
                10.0
            }) as i32
        } else {
            10
        };
        (counts, dates, nice)
    }

    /// Open, closed and per-priority counts of the visible list.
    pub fn stats(&self) -> (i32, i32, [i32; 4]) {
        let (mut open, mut closed, mut pr) = (0, 0, [0; 4]);
        for i in self.rows.iter().map(|&s| &self.issues[s]) {
            if i.closed {
                closed += 1
            } else {
                open += 1
            }
            pr[i.priority.clamp(0, 3) as usize] += 1;
        }
        (open, closed, pr)
    }
}
