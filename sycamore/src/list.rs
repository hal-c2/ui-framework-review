//! The issue list. Windowed by hand: a spacer as tall as every row, and only the rows around
//! `scrollTop` mounted, absolutely positioned. (Sycamore has no virtual-list crate; this is the usual
//! "compute the window from scrollTop" list.) The rows are a `Keyed` list, so a row that stays in the
//! window keeps its DOM node and its `transform` transition runs when its position changes.
use crate::i18n::I18n;
use crate::model::*;
use crate::state::*;
use std::rc::Rc;
use sycamore::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, KeyboardEvent};

pub const ROW: usize = 64;
const OVERSCAN: usize = 20;

/// Keys that move the selection, in the list and in the search field (SPEC §3).
/// `in_text` leaves Home/End to the text field.
pub fn nav_move(e: &KeyboardEvent, in_text: bool) -> Option<Move> {
    match e.key().as_str() {
        "ArrowDown" => Some(Move::By(1)),
        "ArrowUp" => Some(Move::By(-1)),
        "PageDown" => Some(Move::By(10)),
        "PageUp" => Some(Move::By(-10)),
        "Home" if !in_text => Some(Move::Home),
        "End" if !in_text => Some(Move::End),
        "Enter" => Some(Move::Open),
        _ => None,
    }
}

#[derive(Clone, PartialEq)]
pub struct RowData {
    pub issue: Rc<Issue>,
    pub pos: usize,
    pub y: usize,
    pub leaving: bool,
    pub entering: bool,
}

#[derive(Props)]
struct RowProps {
    initial: RowData,
    layout: ReadSignal<Vec<RowData>>,
}

#[component]
fn Row(props: RowProps) -> View {
    let store = use_context::<Store>();
    let cat = use_context::<ReadSignal<I18n>>();
    let id = props.initial.issue.id;
    let avatar = format!("data/{}", props.initial.issue.avatar);
    let (initial, layout) = (props.initial, props.layout);
    // The row's place and class come from the window; its record from the same entry.
    let data = create_memo(move || layout.with(|l| l.iter().find(|d| d.issue.id == id).cloned()).unwrap_or_else(|| initial.clone()));
    let total = move || store.view.with(|v| v.len());
    let selected = move || store.selected.get() == Some(id) && !data.with(|d| d.leaving);
    let ago_text = move || {
        let c = cat.get_clone();
        match ago(data.with(|d| d.issue.updated_ts)) {
            Ago::Days(n) => c.n("ago-days", n, &n.to_string()),
            Ago::Hours(n) => c.n("ago-hours", n, &n.to_string()),
            Ago::JustNow => c.t("ago-now"),
        }
    };
    view! {
        div(
            class=move || {
                let (l, e) = data.with(|d| (d.leaving, d.entering));
                format!("row{}{}", if l { " leaving" } else { "" }, if e { " entering" } else { "" })
            },
            role="option",
            id=format!("row-{id}"),
            aria-selected=move || selected().to_string(),
            aria-posinset=move || (data.with(|d| d.pos) + 1).to_string(),
            aria-setsize=move || total().to_string(),
            aria-label=move || data.with(|d| d.issue.title.clone()),
            style=move || format!("transform: translateY({}px)", data.with(|d| d.y)),
            on:click=move |_| store.selected.set(Some(id)),
        ) {
            img(class="avatar", src=avatar, alt="", width="32", height="32")
            div(class="row-main") {
                div(class="row-title") { (data.with(|d| d.issue.title.clone())) }
                div(class="row-meta") { (move || format!("{} · {} · {}", data.with(|d| d.issue.key.clone()), data.with(|d| d.issue.author.clone()), ago_text())) }
            }
            div(class="row-side") {
                div(class="row-marks") {
                    span(class=move || format!("pmark p{}", data.with(|d| d.issue.priority)), title=move || cat.with(|c| c.t(&format!("priority-{}", data.with(|d| d.issue.priority))))) {}
                    (if data.with(|d| d.issue.starred) { view! { span(class="star", aria-hidden="true") { "★" } } } else { view! {} })
                    span { (data.with(|d| format!("💬 {}", d.issue.comments))) }
                }
                div(class="chips") {
                    Indexed(list=move || data.with(|d| d.issue.tags.iter().take(3).cloned().collect::<Vec<_>>()), view=|g| view! { span(class="chip") { (g) } })
                }
            }
        }
    }
}

#[component]
pub fn List() -> View {
    let store = use_context::<Store>();
    let cat = use_context::<ReadSignal<I18n>>();
    let node = create_node_ref();
    let first = create_signal(0usize);
    let height = create_signal(712usize);

    let layout = create_memo(move || {
        let view = store.view.get_clone();
        let issues = store.issues.get_clone();
        let len = view.len();
        let ghost = store.ghost.get_clone();
        let entering = store.entering.get();
        // Reduced motion: the rows below a removed one wait for the fade, then the gap closes at once.
        let hold_gap = store.reduced.get() && ghost.is_some();
        let ghost_at = ghost.as_ref().map(|g| g.index);
        let first_row = first.get().min(len.saturating_sub(1));
        let lo = first_row.saturating_sub(OVERSCAN);
        let hi = (first_row + height.get() / ROW + 2 + OVERSCAN).min(len);
        let mut rows: Vec<RowData> = (lo..hi)
            .map(|pos| {
                let issue = issues[view[pos]].clone();
                let y = (pos + usize::from(hold_gap && ghost_at.is_some_and(|g| pos >= g))) * ROW;
                RowData { entering: entering == Some(issue.id), issue, pos, y, leaving: false }
            })
            .collect();
        if let Some(g) = ghost {
            rows.push(RowData { y: g.index * ROW, pos: g.index, issue: g.issue, leaving: true, entering: false });
        }
        rows
    });
    let total_h = create_memo(move || (store.view.with(|v| v.len()) + usize::from(store.reduced.get() && store.ghost.with(|g| g.is_some()))) * ROW);
    let slide = create_memo(move || !store.reduced.get() && (store.ghost.with(|g| g.is_some()) || store.entering.get().is_some()));
    let empty = create_memo(move || store.view.with(|v| v.is_empty()) && store.ghost.with(|g| g.is_none()));

    let onscroll = move |_| {
        if let Some(n) = node.try_get() {
            let el: HtmlElement = n.unchecked_into();
            let f = el.scroll_top().max(0) as usize / ROW;
            if f != first.get_untracked() {
                first.set(f);
            }
            let h = el.client_height() as usize;
            if h != height.get_untracked() {
                height.set(h);
            }
        }
    };
    let onkeydown = move |e: KeyboardEvent| {
        if let Some(m) = nav_move(&e, false) {
            e.prevent_default();
            store.do_move(m);
        }
    };

    // Keep the selected row in view after any move.
    create_effect(move || {
        if let (Some(pos), Some(n)) = (store.selected_pos.get(), node.try_get()) {
            let el: HtmlElement = n.unchecked_into();
            let top = (pos * ROW) as i32;
            let (st, h) = (el.scroll_top(), el.client_height());
            if top < st {
                el.set_scroll_top(top);
            } else if top + ROW as i32 > st + h {
                el.set_scroll_top(top + ROW as i32 - h);
            }
        }
    });

    view! {
        div(
            class=move || if slide.get() { "list slide" } else { "list" },
            r#ref=node,
            role="listbox",
            tabindex="0",
            aria-label=move || cat.with(|c| c.t("app-title")),
            aria-activedescendant=move || store.shown.with(|s| s.as_ref().map(|i| format!("row-{}", i.id)).unwrap_or_default()),
            on:scroll=onscroll,
            on:keydown=onkeydown,
        ) {
            div(class="list-spacer", style=move || format!("height: {}px", total_h.get())) {
                Keyed(
                    list=layout,
                    view=move |d| view! { Row(initial=d, layout=layout) },
                    key=|d| d.issue.id,
                )
            }
            (if empty.get() { view! { div(class="empty") { (cat.with(|c| c.t("empty"))) } } } else { view! {} })
        }
    }
}
