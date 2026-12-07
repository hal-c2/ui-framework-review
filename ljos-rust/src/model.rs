//! The conversation list as a native list model: one row per
//! conversation, keyed by its id so a view keeps the rows that stay and
//! animates only those that come or go.

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use ljos::prelude::*;

/// What one list row shows, made once per change of the list.
#[derive(Debug, Clone, PartialEq)]
pub struct RowData {
    pub conversation: String,
    pub sender: String,
    pub addr: String,
    pub subject: String,
    /// Milliseconds since 1970, UTC.
    pub date: f64,
    /// The whole thread, every folder.
    pub count: i32,
    pub unread: bool,
    pub starred: bool,
    pub attachment: bool,
    pub snippet: String,
    /// The subject and the sender with the search's words marked, as rich
    /// text, or "" when nothing is marked.
    pub subject_marked: String,
    pub sender_marked: String,
}

const ROLES: [&str; 12] = [
    "conversation",
    "sender",
    "addr",
    "subject",
    "date",
    "count",
    "unread",
    "starred",
    "attachment",
    "snippet",
    "subjectMarked",
    "senderMarked",
];

/// The rows, shared with the store that changes them.
pub type Rows = Rc<RefCell<Vec<RowData>>>;

pub struct Model(pub Rows);

fn key_of(id: &str) -> RowKey {
    let mut h = DefaultHasher::new();
    id.hash(&mut h);
    h.finish()
}

impl LjosListModel for Model {
    fn row_count(&self) -> usize {
        self.0.borrow().len()
    }

    fn role_names(&self) -> Vec<Atom> {
        ROLES.iter().map(|r| Atom::from(*r)).collect()
    }

    fn data(&self, row: usize, role: &str) -> Value {
        let rows = self.0.borrow();
        let Some(r) = rows.get(row) else { return Value::Undefined };
        match role {
            "conversation" => Value::from(r.conversation.as_str()),
            "sender" => Value::from(r.sender.as_str()),
            "addr" => Value::from(r.addr.as_str()),
            "subject" => Value::from(r.subject.as_str()),
            "date" => Value::from(r.date),
            "count" => Value::from(r.count),
            "unread" => Value::from(r.unread),
            "starred" => Value::from(r.starred),
            "attachment" => Value::from(r.attachment),
            "snippet" => Value::from(r.snippet.as_str()),
            "subjectMarked" => Value::from(r.subject_marked.as_str()),
            "senderMarked" => Value::from(r.sender_marked.as_str()),
            _ => Value::Undefined,
        }
    }

    fn row_key(&self, row: usize) -> RowKey {
        self.0.borrow().get(row).map_or(row as RowKey, |r| key_of(&r.conversation))
    }
}

/// How the list goes from `old` to `new`, as the view is told it.
#[derive(Debug, PartialEq)]
pub enum Change {
    None,
    /// Same rows in the same order; these changed in place.
    Data(Vec<usize>),
    /// Rows went and none came: ranges `(first, count)` in the old list,
    /// last first, so each is right when it is removed.
    Removed(Vec<(usize, usize)>),
    /// Rows came and none went: ranges `(first, count)` in the new list,
    /// first first.
    Inserted(Vec<(usize, usize)>),
    Reset,
}

fn ranges(mut at: Vec<usize>) -> Vec<(usize, usize)> {
    at.sort_unstable();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for i in at {
        match out.last_mut() {
            Some((first, count)) if *first + *count == i => *count += 1,
            _ => out.push((i, 1)),
        }
    }
    out
}

/// Whether `small` is `big` with some rows left out, in order; the
/// positions in `big` of the rows left out.
fn left_out(big: &[RowData], small: &[RowData]) -> Option<Vec<usize>> {
    let mut gone = Vec::new();
    let mut j = 0;
    for (i, r) in big.iter().enumerate() {
        if j < small.len() && small[j].conversation == r.conversation {
            j += 1;
        } else {
            gone.push(i);
        }
    }
    (j == small.len()).then_some(gone)
}

/// The smallest change the view needs. A row that stays but changed is
/// only told in place when nothing came or went; otherwise the rows that
/// stay are told after the removal or the insertion (`changed_after`).
pub fn diff(old: &[RowData], new: &[RowData]) -> Change {
    if old.len() == new.len() && old.iter().zip(new).all(|(a, b)| a.conversation == b.conversation) {
        let changed: Vec<usize> = (0..new.len()).filter(|&i| old[i] != new[i]).collect();
        return if changed.is_empty() { Change::None } else { Change::Data(changed) };
    }
    if new.len() < old.len()
        && let Some(gone) = left_out(old, new)
    {
        let mut r = ranges(gone);
        r.reverse();
        return Change::Removed(r);
    }
    if new.len() > old.len()
        && let Some(came) = left_out(new, old)
    {
        return Change::Inserted(ranges(came));
    }
    Change::Reset
}

/// The rows of `new` that also were in `old` and changed, by their place
/// in `new`.
pub fn changed_after(old: &[RowData], new: &[RowData]) -> Vec<usize> {
    let before: std::collections::HashMap<&str, &RowData> =
        old.iter().map(|r| (r.conversation.as_str(), r)).collect();
    (0..new.len())
        .filter(|&i| before.get(new[i].conversation.as_str()).is_some_and(|o| **o != new[i]))
        .collect()
}

/// Replaces the rows with `new` and tells the view, never holding the
/// rows borrowed while it is told (it reads them back).
pub fn replace(engine: &Engine, rows: &Rows, signals: Option<&ModelSignals>, new: Vec<RowData>) {
    let old = rows.borrow().clone();
    let change = diff(&old, &new);
    let Some(s) = signals else {
        *rows.borrow_mut() = new;
        return;
    };
    match change {
        Change::None => {}
        Change::Data(at) => {
            *rows.borrow_mut() = new;
            for (first, count) in ranges(at) {
                s.data_changed(engine, first, count, &[]);
            }
        }
        Change::Removed(gone) => {
            let after = changed_after(&old, &new);
            let mut now = old.clone();
            for (first, count) in gone {
                s.rows_about_to_be_removed(engine, first, count);
                now.drain(first..first + count);
                *rows.borrow_mut() = now.clone();
                s.rows_removed(engine, first, count);
            }
            *rows.borrow_mut() = new;
            for (first, count) in ranges(after) {
                s.data_changed(engine, first, count, &[]);
            }
        }
        Change::Inserted(came) => {
            let after = changed_after(&old, &new);
            let mut now = old.clone();
            for (first, count) in came {
                s.rows_about_to_be_inserted(engine, first, count);
                for k in 0..count {
                    now.insert(first + k, new[first + k].clone());
                }
                *rows.borrow_mut() = now.clone();
                s.rows_inserted(engine, first, count);
            }
            *rows.borrow_mut() = new;
            for (first, count) in ranges(after) {
                s.data_changed(engine, first, count, &[]);
            }
        }
        Change::Reset => {
            *rows.borrow_mut() = new;
            s.model_reset(engine);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str) -> RowData {
        RowData {
            conversation: id.into(),
            sender: String::new(),
            addr: String::new(),
            subject: String::new(),
            date: 0.0,
            count: 1,
            unread: false,
            starred: false,
            attachment: false,
            snippet: String::new(),
            subject_marked: String::new(),
            sender_marked: String::new(),
        }
    }

    fn rows(ids: &str) -> Vec<RowData> {
        ids.chars().map(|c| row(&c.to_string())).collect()
    }

    #[test]
    fn an_archive_removes_one_row() {
        assert_eq!(diff(&rows("abcd"), &rows("abd")), Change::Removed(vec![(2, 1)]));
        assert_eq!(diff(&rows("abcdef"), &rows("bf")), Change::Removed(vec![(2, 3), (0, 1)]));
    }

    #[test]
    fn widening_a_search_inserts_rows() {
        assert_eq!(diff(&rows("bd"), &rows("abcd")), Change::Inserted(vec![(0, 1), (2, 1)]));
    }

    #[test]
    fn a_reorder_resets_and_a_mark_changes_in_place() {
        assert_eq!(diff(&rows("ab"), &rows("ba")), Change::Reset);
        assert_eq!(diff(&rows("abc"), &rows("abx")), Change::Reset);
        let mut new = rows("abc");
        new[1].unread = true;
        assert_eq!(diff(&rows("abc"), &new), Change::Data(vec![1]));
        assert_eq!(diff(&rows("abc"), &rows("abc")), Change::None);
    }

    #[test]
    fn rows_that_stay_and_change_are_told_after() {
        let mut new = rows("ac");
        new[1].starred = true;
        assert_eq!(changed_after(&rows("abc"), &new), vec![1]);
    }
}
