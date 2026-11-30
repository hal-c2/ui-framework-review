//! The list head and the virtualised conversation list: a sizer of the full height, and only the
//! rows in view (plus 4 above and below) placed in it with `translateY`, keyed by conversation.

use crate::i18n::Arg;
use crate::*;

#[component]
pub fn ListHead() -> View {
    let st = use_context::<St>();
    view! {
        div(class="list-head") {
            span {
                (move || {
                    let n = st.rows.with(|r| r.len());
                    st.ta("count", &[("n", Arg::N(n)), ("num", Arg::S(&mail::number(n)))])
                })
            }
            span {
                (move || {
                    let searching = st.query.with(|q| !q.trim().is_empty());
                    st.t(if searching { "order-relevance" } else { "order-newest" })
                })
            }
        }
    }
}

/// What one shown row needs from the list: its data, place and state.
#[derive(Clone, PartialEq)]
struct Slot {
    row: Row,
    k: usize,
    y: f64,
    selected: bool,
    leaving: bool,
}

#[component]
pub fn List() -> View {
    let st = use_context::<St>();
    let n = create_selector(move || st.rows.with(|r| r.len()));
    let leaving = create_selector(move || {
        let t = st.leaving.get()?;
        st.rows.with(|r| r.iter().position(|x| x.thread == t))
    });
    follow_window(st);
    // The window moves only when the scroll crosses a row, not on every scroll event.
    let first = create_selector(move || ((st.scroll.get() / ROW_H) as usize).saturating_sub(OVERSCAN));
    let last = create_selector(move || ((st.scroll.get() + st.list_h.get()) / ROW_H).ceil() as usize + OVERSCAN);
    let slots = create_selector(move || {
        let (first, last, leaving) = (first.get(), last.get(), leaving.get());
        let slide = !st.reduce.get();
        let sel = st.sel.get();
        st.rows.with(|rows| {
            let n = rows.len();
            (first.min(n)..last.min(n))
                .map(|k| Slot {
                    row: rows[k],
                    k,
                    y: if slide && leaving.is_some_and(|l| k > l) { (k - 1) as f64 * ROW_H } else { k as f64 * ROW_H },
                    selected: sel == Some(rows[k].thread),
                    leaving: leaving == Some(k),
                })
                .collect::<Vec<_>>()
        })
    });
    let active = move || {
        let t = st.sel.get()?;
        st.rows.with(|r| r.iter().any(|x| x.thread == t)).then(|| format!("row-{t}"))
    };
    let notice = move || match st.loaded.with(|l| l.clone()) {
        Some(Err(e)) => view! { div(class="empty-list") { (e) } },
        Some(Ok(())) if n.get() == 0 => {
            let empty = st.t("empty");
            view! { div(class="empty-list") { (empty) } }
        }
        _ => View::new(),
    };
    view! {
        div(
            class=move || if leaving.get().is_some() { "list archiving" } else { "list" },
            "role"="listbox",
            "tabindex"="0",
            aria-label=move || st.t("list"),
            aria-activedescendant=active,
            r#ref=st.list_el,
            on:scroll=move |_| on_scroll(st),
            on:keydown=move |e: KeyboardEvent| list_key(st, e),
        ) {
            (notice)
            div(class="sizer", "style"=move || format!("height: {}px", n.get() as f64 * ROW_H)) {
                Keyed(
                    list=move || slots.with(|s| s.iter().map(|x| x.row.thread).collect::<Vec<u32>>()),
                    view=move |t| row_view(st, slots, n, t),
                    key=|t| *t,
                )
            }
        }
    }
}

/// The list is as tall as the window lets it be: measured once it is in the page, and again
/// whenever the window changes size, so a taller window shows more rows before any scroll.
fn follow_window(st: St) {
    let fit = move || {
        if let Some(el) = html_el(st.list_el) {
            let ch = el.client_height() as f64;
            if ch > 0.0 && ch != st.list_h.get_untracked() {
                st.list_h.set(ch);
            }
        }
    };
    on_mount(move || {
        fit();
        let cb = wasm_bindgen::closure::Closure::<dyn Fn()>::new(fit);
        let win = web_sys::window().expect("a window");
        let _ = win.add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
        on_cleanup(move || {
            let _ = win.remove_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
        });
    });
}

fn on_scroll(st: St) {
    let Some(el) = html_el(st.list_el) else { return };
    st.scroll.set(el.scroll_top() as f64);
    let ch = el.client_height() as f64;
    if ch > 0.0 && ch != st.list_h.get_untracked() {
        st.list_h.set(ch);
    }
}

/// One row. Keyed rows are made once per conversation, so each follows its own slot.
fn row_view(st: St, slots: ReadSignal<Vec<Slot>>, n: ReadSignal<usize>, thread: u32) -> View {
    // A row leaving the window keeps its last slot until it is dropped.
    let mut kept: Option<Slot> = None;
    let cur = create_selector(move || {
        if let Some(s) = slots.with(|v| v.iter().find(|x| x.row.thread == thread).cloned()) {
            kept = Some(s);
        }
        kept.clone()
    });
    let row = create_selector(move || cur.with(|c| c.as_ref().map(|s| s.row)));
    let class = move || {
        cur.with(|c| {
            let Some(s) = c else { return String::from("row") };
            let mut class = String::from("row");
            if s.row.unread {
                class += " unread";
            }
            if s.selected {
                class += " selected";
            }
            if s.leaving {
                class += " leaving";
            }
            class
        })
    };
    let label = move || {
        let (unread, starred, newest) = cur.with(|c| c.as_ref().map(|s| (s.row.unread, s.row.starred, s.row.newest)))?;
        let (from, subject) = st.store.with_untracked(|s| {
            let m = &s.msgs[newest as usize];
            (m.from.display().to_string(), mail::clean_subject(&m.subject).to_string())
        });
        let mut name = format!("{from}, {subject}");
        if unread {
            name += &format!(", {}", st.t("unread"));
        }
        if starred {
            name += &format!(", {}", st.t("starred"));
        }
        Some(name)
    };
    // The lines change with the conversation's data, the search words and the language.
    let lines = move || {
        let Some(row) = row.get() else { return View::new() };
        let q = st.query.with(|q| mail::words(q));
        let lang = st.lang.get();
        let (from, subject, snippet, date, color, initials) = st.store.with_untracked(|s| {
            let m = &s.msgs[row.newest as usize];
            (
                m.from.display().to_string(),
                mail::clean_subject(&m.subject).to_string(),
                m.snippet.clone(),
                mail::row_date(m.date, lang),
                format!("background: {}", mail::avatar_color(&m.from)),
                mail::initials(&m.from),
            )
        });
        let from_runs = marked(mail::runs(&from, &mail::marks(&from, &q)));
        let subject_runs = marked(mail::runs(&subject, &mail::marks(&subject, &q)));
        let count = (row.count > 1).then(|| {
            let c = format!("({})", row.count);
            view! { span(class="fix count") { (c) } }
        });
        let clip = row.attachment.then(|| {
            let i = icon(I_CLIP);
            view! { span(class="fix") { (i) } }
        });
        let star = row.starred.then(|| {
            let i = icon(I_STAR_ON);
            view! { span(class="fix star") { (i) } }
        });
        view! {
            div(class="avatar", "style"=color, aria-hidden="true") { (initials) }
            div(class="lines") {
                div(class="line") {
                    span(class="grow from", "dir"="auto") { (from_runs) }
                    (count)
                    span(class="fill")
                    span(class="fix date") { (date) }
                }
                div(class="line") {
                    span(class="grow subject", "dir"="auto") { (subject_runs) }
                    span(class="fill")
                    (clip)
                    (star)
                }
                span(class="snippet", "dir"="auto") { (snippet) }
            }
        }
    };
    view! {
        div(
            "id"=format!("row-{thread}"),
            class=class,
            "role"="option",
            aria-selected=move || tf(cur.with(|c| c.as_ref().is_some_and(|s| s.selected))),
            aria-posinset=move || cur.with(|c| c.as_ref().map(|s| (s.k + 1).to_string())),
            aria-setsize=move || n.get().to_string(),
            aria-label=label,
            "style"=move || cur.with(|c| c.as_ref().map(|s| format!("transform: translateY({}px)", s.y))),
            on:click=move |_| {
                st.sel.set(Some(thread));
                open_thread(st, thread);
            },
        ) {
            (lines)
        }
    }
}

fn marked(runs: Vec<(String, bool)>) -> View {
    runs.into_iter()
        .map(|(text, hit)| if hit { view! { mark { (text) } } } else { view! { span { (text) } } })
        .collect::<Vec<View>>()
        .into()
}

fn list_key(st: St, e: KeyboardEvent) {
    let n = st.rows.with_untracked(|r| r.len());
    if n == 0 {
        return;
    }
    let cur = index_of(st, st.sel.get_untracked());
    let step = |d: isize| match cur {
        Some(c) => (c as isize + d).clamp(0, n as isize - 1) as usize,
        None => 0,
    };
    let key = e.key();
    let to = match key.as_str() {
        "ArrowDown" => Some(step(1)),
        "ArrowUp" => Some(step(-1)),
        "PageDown" => Some(step(10)),
        "PageUp" => Some(step(-10)),
        "Home" => Some(0),
        "End" => Some(n - 1),
        "Enter" => {
            e.prevent_default();
            if let Some(t) = st.sel.get_untracked() {
                open_thread(st, t);
            }
            None
        }
        c if !e.ctrl_key() && !e.meta_key() && !e.alt_key() => {
            match c {
                "u" => toggle_read(st),
                "s" => toggle_star(st),
                "e" => archive(st),
                "r" => start_reply(st),
                _ => {}
            }
            None
        }
        _ => None,
    };
    if let Some(k) = to {
        e.prevent_default();
        select(st, k);
    }
}
