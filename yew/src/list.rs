//! The conversation list: its header and the virtualised rows.

use crate::state::{Action, ROW_H, St, use_refs, use_st};
use crate::{compose, icon, icons, message};
use mail_core::{self as mail, Row};
use yew::prelude::*;

const OVERSCAN: usize = 4;

#[function_component]
pub fn ListHead() -> Html {
    let st = use_st();
    let n = st.rows.len();
    let count = crate::i18n::targs(
        st.lang,
        "count",
        &[("n", n.into()), ("num", mail::number(n).into())],
    );
    let order = if st.query.trim().is_empty() {
        "order-newest"
    } else {
        "order-relevance"
    };
    html! {
        <div class="list-head">
            <span>{ count }</span>
            <span>{ st.t(order) }</span>
        </div>
    }
}

/// The virtualised list: a sizer of the full height, and only the rows in view (plus 4 above and
/// below) placed in it with `translateY`, keyed by conversation. Yew has no list virtualisation
/// of its own and no maintained crate for 0.23, so the window is computed here.
#[function_component]
pub fn List() -> Html {
    let st = use_st();
    let refs = use_refs();
    {
        let el = refs.list.clone();
        use_effect_with(st.scroll_req, move |&(_, y)| {
            if let Some(el) = el.cast::<web_sys::Element>() {
                el.set_scroll_top(y as i32);
            }
        });
    }
    // The list is as tall as the window lets it be: measured once it is in the page, and again
    // whenever the window changes size, so a taller window shows more rows before any scroll.
    {
        let el = refs.list.clone();
        let st = st.clone();
        use_effect_with((), move |_| {
            let fit = move || {
                if let Some(el) = el.cast::<web_sys::Element>() {
                    st.go(Action::Scrolled(el.scroll_top() as f64, el.client_height() as f64));
                }
            };
            fit();
            let cb = wasm_bindgen::closure::Closure::<dyn Fn()>::new(fit);
            let win = web_sys::window().expect("a window");
            let _ = win.add_event_listener_with_callback("resize", wasm_bindgen::JsCast::unchecked_ref(cb.as_ref()));
            move || {
                let _ = win.remove_event_listener_with_callback("resize", wasm_bindgen::JsCast::unchecked_ref(cb.as_ref()));
            }
        });
    }
    let rows = st.rows.clone();
    let n = rows.len();
    let first = ((st.scroll / ROW_H) as usize)
        .saturating_sub(OVERSCAN)
        .min(n);
    let last = (((st.scroll + st.list_h) / ROW_H).ceil() as usize + OVERSCAN).min(n);
    let leaving = st
        .leaving
        .and_then(|t| rows.iter().position(|r| r.thread == t));
    let slide = !st.reduce;
    let active = st
        .sel
        .filter(|t| rows.iter().any(|r| r.thread == *t))
        .map(|t| format!("row-{t}"));
    let q = mail::words(&st.query);
    let onscroll = {
        let st = st.clone();
        Callback::from(move |e: Event| {
            let el = e.target_unchecked_into::<web_sys::Element>();
            st.go(Action::Scrolled(
                el.scroll_top() as f64,
                el.client_height() as f64,
            ));
        })
    };
    let onkeydown = {
        let st = st.clone();
        Callback::from(move |e: KeyboardEvent| list_key(&st, e))
    };
    html! {
        <div class={if leaving.is_some() { "list archiving" } else { "list" }} role="listbox" tabindex="0"
            aria-label={st.t("list")} aria-activedescendant={active} ref={refs.list.clone()} {onscroll} {onkeydown}>
            if let Some(Err(e)) = &st.loaded {
                <div class="empty-list">{ e.clone() }</div>
            } else if st.loaded.is_some() && n == 0 {
                <div class="empty-list">{ st.t("empty") }</div>
            }
            <div class="sizer" style={format!("height: {}px", n as f64 * ROW_H)}>
                { for (first..last).map(|k| {
                    let y = if slide && leaving.is_some_and(|l| k > l) { (k - 1) as f64 } else { k as f64 } * ROW_H;
                    row_view(&st, rows[k], k, y, n, &q, leaving == Some(k))
                }) }
            </div>
        </div>
    }
}

fn row_view(
    st: &St,
    row: Row,
    pos: usize,
    y: f64,
    size: usize,
    q: &[String],
    leaving: bool,
) -> Html {
    let store = st.store.borrow();
    let m = &store.msgs[row.newest as usize];
    let from = m.from.display().to_string();
    let subject = mail::clean_subject(&m.subject).to_string();
    let selected = st.sel == Some(row.thread);
    let mut name = format!("{from}, {subject}");
    if row.unread {
        name += &format!(", {}", st.t("unread"));
    }
    if row.starred {
        name += &format!(", {}", st.t("starred"));
    }
    let class = classes!(
        "row",
        row.unread.then_some("unread"),
        selected.then_some("selected"),
        leaving.then_some("leaving")
    );
    let thread = row.thread;
    let onclick = {
        let st = st.clone();
        Callback::from(move |_| st.go(Action::Click(thread)))
    };
    html! {
        <div key={thread} id={format!("row-{thread}")} {class} role="option"
            aria-selected={if selected { "true" } else { "false" }} aria-posinset={(pos + 1).to_string()}
            aria-setsize={size.to_string()} aria-label={name} style={format!("transform: translateY({y}px)")} {onclick}>
            <div class="avatar" style={format!("background: {}", mail::avatar_color(&m.from))} aria-hidden="true">
                { mail::initials(&m.from) }
            </div>
            <div class="lines">
                <div class="line">
                    <span class="grow from" dir="auto">{ marked(&from, q) }</span>
                    if row.count > 1 { <span class="fix count">{ format!("({})", row.count) }</span> }
                    <span class="fill" />
                    <span class="fix date">{ mail::row_date(m.date, st.lang) }</span>
                </div>
                <div class="line">
                    <span class="grow subject" dir="auto">{ marked(&subject, q) }</span>
                    <span class="fill" />
                    if row.attachment { <span class="fix">{ icon(icons::CLIP) }</span> }
                    if row.starred { <span class="fix star">{ icon(icons::STAR_ON) }</span> }
                </div>
                <span class="snippet" dir="auto">{ m.snippet.clone() }</span>
            </div>
        </div>
    }
}

/// The text with the parts the query matched in `<mark>`.
fn marked(text: &str, q: &[String]) -> Html {
    mail::runs(text, &mail::marks(text, q))
        .into_iter()
        .map(|(text, hit)| {
            if hit {
                html! { <mark>{ text }</mark> }
            } else {
                html! { <span>{ text }</span> }
            }
        })
        .collect()
}

fn list_key(st: &St, e: KeyboardEvent) {
    let n = st.rows.len();
    if n == 0 {
        return;
    }
    let cur = st.index_of(st.sel);
    let step = |d: isize| match cur {
        Some(c) => (c as isize + d).clamp(0, n as isize - 1) as usize,
        None => 0,
    };
    let to = match e.key().as_str() {
        "ArrowDown" => Some(step(1)),
        "ArrowUp" => Some(step(-1)),
        "PageDown" => Some(step(10)),
        "PageUp" => Some(step(-10)),
        "Home" => Some(0),
        "End" => Some(n - 1),
        "Enter" => {
            e.prevent_default();
            if let Some(t) = st.sel {
                st.go(Action::Open(t));
            }
            None
        }
        c if !e.ctrl_key() && !e.meta_key() && !e.alt_key() => {
            match c {
                "u" => st.go(Action::ToggleRead),
                "s" => st.go(Action::ToggleStar),
                "e" => message::archive(st),
                "r" => compose::reply(st),
                _ => {}
            }
            None
        }
        _ => None,
    };
    if let Some(k) = to {
        e.prevent_default();
        st.go(Action::Select(k));
    }
}
