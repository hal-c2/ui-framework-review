//! The issue list. Windowed by hand: a spacer as tall as every row, and only the rows around
//! `scrollTop` mounted, absolutely positioned. (Yew's ecosystem has no maintained virtual-list
//! crate for 0.23; this is the usual "compute the window from scrollTop" component.)
use crate::i18n::I18n;
use crate::model::*;
use crate::state::*;
use std::rc::Rc;
use web_sys::HtmlElement;
use yew::prelude::*;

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

#[derive(Properties, PartialEq)]
pub struct RowProps {
    pub issue: Rc<Issue>,
    pub pos: usize,
    pub y: usize,
    pub total: usize,
    pub selected: bool,
    pub class: &'static str,
    pub dispatch: UseReducerDispatcher<State>,
}

#[function_component(Row)]
pub fn row(p: &RowProps) -> Html {
    let t = use_context::<I18n>().expect("i18n context");
    let i = &p.issue;
    let ago = match ago(i.updated_ts) {
        Ago::Days(n) => t.n("ago-days", n, &n.to_string()),
        Ago::Hours(n) => t.n("ago-hours", n, &n.to_string()),
        Ago::JustNow => t.t("ago-now"),
    };
    let onclick = {
        let d = p.dispatch.clone();
        let id = i.id;
        Callback::from(move |_| d.dispatch(Action::Select(id)))
    };
    html! {
        <div class={classes!("row", p.class)} role="option" id={format!("row-{}", i.id)}
             aria-selected={p.selected.to_string()} aria-posinset={(p.pos + 1).to_string()} aria-setsize={p.total.to_string()}
             aria-label={i.title.clone()} style={format!("transform: translateY({}px)", p.y)} {onclick}>
            <img class="avatar" src={format!("data/{}", i.avatar)} alt="" width="32" height="32" />
            <div class="row-main">
                <div class="row-title">{ &i.title }</div>
                <div class="row-meta">{ format!("{} · {} · {}", i.key, i.author, ago) }</div>
            </div>
            <div class="row-side">
                <div class="row-marks">
                    <span class={format!("pmark p{}", i.priority)} title={t.t(&format!("priority-{}", i.priority))}></span>
                    if i.starred { <span class="star" aria-hidden="true">{ "★" }</span> }
                    <span>{ format!("💬 {}", i.comments) }</span>
                </div>
                <div class="chips">
                    { for i.tags.iter().take(3).map(|g| html! { <span class="chip" key={g.clone()}>{ g }</span> }) }
                </div>
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct ListProps {
    pub issues: Rc<Vec<Rc<Issue>>>,
    pub view: Rc<Vec<usize>>,
    pub selected_pos: Option<usize>,
    pub entering: Option<u32>,
    pub ghost: Option<Ghost>,
    pub reduced: bool,
    pub dispatch: UseReducerDispatcher<State>,
}

#[function_component(List)]
pub fn list(p: &ListProps) -> Html {
    let t = use_context::<I18n>().expect("i18n context");
    let node = use_node_ref();
    let first = use_state(|| 0usize);
    let height = use_state(|| 712usize);

    let onscroll = {
        let (first, height) = (first.clone(), height.clone());
        Callback::from(move |e: Event| {
            if let Some(el) = e.target_dyn_into::<HtmlElement>() {
                let f = el.scroll_top().max(0) as usize / ROW;
                if f != *first {
                    first.set(f);
                }
                let h = el.client_height() as usize;
                if h != *height {
                    height.set(h);
                }
            }
        })
    };
    let onkeydown = {
        let d = p.dispatch.clone();
        Callback::from(move |e: KeyboardEvent| {
            if let Some(m) = nav_move(&e, false) {
                e.prevent_default();
                d.dispatch(Action::Move(m));
            }
        })
    };

    // Keep the selected row in view after any move.
    {
        let node = node.clone();
        use_effect_with(p.selected_pos, move |pos| {
            if let (Some(pos), Some(el)) = (*pos, node.cast::<HtmlElement>()) {
                let top = (pos * ROW) as i32;
                let (st, h) = (el.scroll_top(), el.client_height());
                if top < st {
                    el.set_scroll_top(top);
                } else if top + ROW as i32 > st + h {
                    el.set_scroll_top(top + ROW as i32 - h);
                }
            }
        });
    }

    let len = p.view.len();
    // Reduced motion: the rows below a removed one wait for the fade, then the gap closes at once.
    let hold_gap = p.reduced && p.ghost.is_some();
    let ghost_at = p.ghost.as_ref().map(|g| g.index);
    let first_row = (*first).min(len.saturating_sub(1));
    let lo = first_row.saturating_sub(OVERSCAN);
    let hi = (first_row + *height / ROW + 2 + OVERSCAN).min(len);
    let total_h = (len + usize::from(hold_gap)) * ROW;
    let slide = !p.reduced && (p.ghost.is_some() || p.entering.is_some());

    let rows = (lo..hi).map(|pos| {
        let issue = p.issues[p.view[pos]].clone();
        let y = (pos + usize::from(hold_gap && ghost_at.is_some_and(|g| pos >= g))) * ROW;
        let class = if p.entering == Some(issue.id) { "entering" } else { "" };
        html! {
            <Row key={issue.id} issue={issue.clone()} {pos} {y} total={len} selected={p.selected_pos == Some(pos)}
                 {class} dispatch={p.dispatch.clone()} />
        }
    });
    let ghost = p.ghost.as_ref().map(|g| {
        html! {
            <Row key={g.issue.id} issue={g.issue.clone()} pos={g.index} y={g.index * ROW} total={len} selected={false}
                 class="leaving" dispatch={p.dispatch.clone()} />
        }
    });

    let active = p.selected_pos.map(|pos| format!("row-{}", p.issues[p.view[pos]].id));
    html! {
        <div class={classes!("list", slide.then_some("slide"))} ref={node} role="listbox" tabindex="0"
             aria-label={t.t("app-title")} aria-activedescendant={active} {onscroll} {onkeydown}>
            <div class="list-spacer" style={format!("height: {total_h}px")}>
                { for rows }
                { ghost }
            </div>
            if len == 0 && p.ghost.is_none() { <div class="empty">{ t.t("empty") }</div> }
        </div>
    }
}
