//! The detail pane: Conversation, Edit and Insights.
use crate::i18n::{I18n, Lang};
use crate::model::*;
use crate::state::*;
use std::rc::Rc;
use sycamore::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Event, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};

fn value_of<T: JsCast>(e: &Event, get: impl Fn(&T) -> String) -> String {
    e.target().map(|t| get(&t.unchecked_into::<T>())).unwrap_or_default()
}

#[component]
pub fn Detail() -> View {
    let store = use_context::<Store>();
    let cat = use_context::<ReadSignal<I18n>>();
    // The edit form is built once per selected record; the conversation follows the record itself.
    let sel_id = create_selector(move || store.shown.with(|s| s.as_ref().map(|i| i.id)));
    let tabs: Vec<View> = Tab::ALL.map(|tab| {
        view! {
            button(
                class="tab", role="tab", id=format!("tab-{}", tab.index()),
                aria-selected=move || (store.tab.get() == tab).to_string(),
                aria-controls="panel",
                on:click=move |_| store.set_tab(tab),
            ) { (cat.with(|c| c.t(tab.key()))) }
        }
    })
    .into_iter()
    .collect();
    let placeholder = move || view! { div(class="placeholder") { (cat.with(|c| c.t("select"))) } };
    // The panel is rebuilt when the tab changes, so its slide-in plays again.
    let panel = move || {
        let tab = store.tab.get();
        let side = if store.tab_dir.get_untracked() >= 0 { "from-right" } else { "from-left" };
        let inner = move || match tab {
            Tab::Insights => view! { Insights() },
            Tab::Conversation => match store.shown.get_clone() {
                None => placeholder(),
                Some(i) => view! { Conversation(issue=i) },
            },
            Tab::Edit => match sel_id.get() {
                None => placeholder(),
                Some(_) => match untrack(|| store.shown.get_clone()) {
                    None => placeholder(),
                    Some(i) => view! { EditForm(issue=i) },
                },
            },
        };
        view! {
            div(class=format!("panel {side}"), id="panel", role="tabpanel", aria-labelledby=format!("tab-{}", tab.index())) { (inner) }
        }
    };
    view! {
        section(class="detail") {
            div(class="tabs", role="tablist") { (tabs) }
            (panel)
        }
    }
}

#[derive(Props)]
struct IssueProps {
    issue: Rc<Issue>,
}

#[component]
fn Conversation(props: IssueProps) -> View {
    let store = use_context::<Store>();
    let cat = use_context::<ReadSignal<I18n>>();
    let i = props.issue;
    let t = move |k: &str| cat.with(|c| c.t(k));
    let rel = {
        let ts = i.created_ts;
        move || {
            let c = cat.get_clone();
            match ago(ts) {
                Ago::Days(n) => c.n("ago-days", n, &n.to_string()),
                Ago::Hours(n) => c.n("ago-hours", n, &n.to_string()),
                Ago::JustNow => c.t("ago-now"),
            }
        }
    };
    let open = i.open();
    let created = i.created_ts;
    let assignee = i.assignee.clone();
    let (title_text, author, avatar) = (i.title.clone(), i.author.clone(), format!("data/{}", i.avatar));
    let paras: Vec<View> = i.body.split("\n\n").map(|p| { let s = p.to_string(); view! { p { (s) } } }).collect();
    let chips: Vec<View> = i.tags.iter().map(|g| { let g = g.clone(); view! { span(class="chip") { (g) } } }).collect();
    view! {
        div(class="conv fade-in") {
            div(class="conv-actions") {
                span(class=if open { "pill open" } else { "pill" }) { (t(if open { "status-open" } else { "status-closed" })) }
                button(class="btn close-btn", on:click=move |_| store.toggle_closed()) { (t(if open { "action-close" } else { "action-reopen" })) }
            }
            h1(class="issue-title") { (title_text) }
            div(class="byline") {
                img(class="avatar big", src=avatar, alt="", width="48", height="48")
                div(class="who") {
                    span { (author) }
                    span(class="muted") { (move || format!("{} · {}", format_date(cat.with(|c| c.lang.tag()), created), rel())) }
                    span(class="muted") { (move || format!("{}: {}", t("field-assignee"), if assignee.is_empty() { t("nobody") } else { assignee.clone() })) }
                }
            }
            div(class="chips") { (chips) }
            div(class="body") { (paras) }
        }
    }
}

#[component]
fn EditForm(props: IssueProps) -> View {
    let store = use_context::<Store>();
    let cat = use_context::<ReadSignal<I18n>>();
    let i = props.issue;
    let id = i.id;
    let title = create_signal(i.title.clone());
    let tags = create_signal(i.tags.join(" "));
    let body = create_signal(i.body.clone());
    let priority = create_signal(i.priority);
    let assignee = create_signal(i.assignee.clone());
    let problems = create_memo(move || validate(&title.get_clone(), &tags.get_clone(), &body.get_clone()));
    let t = move |k: &str| cat.with(|c| c.t(k));
    let msg = move |pick: fn(&Problems) -> Option<&'static str>| move || problems.with(|p| pick(p)).map(|k| t(k)).unwrap_or_default();
    let title_len = create_memo(move || title.with(|s| s.chars().count()));
    let save = move |_| {
        store.save(
            id,
            title.get_clone_untracked(),
            tags.with_untracked(|s| s.split_whitespace().map(String::from).collect()),
            priority.get_untracked(),
            assignee.get_clone_untracked(),
            body.get_clone_untracked(),
        )
    };
    let people = store.people.get_clone();
    let options: Vec<View> = people
        .iter()
        .map(|n| {
            let n = n.clone();
            let (m, v) = (n.clone(), n.clone());
            view! { option(value=v, prop:selected=move || assignee.with(|a| *a == m)) { (n) } }
        })
        .collect();
    let priorities: Vec<View> = (0u8..4)
        .map(|k| view! { option(value=k.to_string(), prop:selected=move || priority.get() == k) { (t(&format!("priority-{k}"))) } })
        .collect();
    view! {
        form(class="edit fade-in", on:submit=|e: web_sys::SubmitEvent| e.prevent_default()) {
            label(class="cap", style="top: 8px", r#for="f-title") { (t("field-title")) }
            input(id="f-title", class="field", style="top: 40px", r#type="text", prop:value=move || title.get_clone(),
                  on:input=move |e: Event| title.set(value_of::<HtmlInputElement>(&e, |x| x.value())),
                  aria-invalid=move || problems.with(|p| p.title.is_some()).to_string(), aria-describedby="e-title")
            div(id="e-title", class="error", style="top: 84px", role="alert") {
                span { (msg(|p| p.title)) }
                (if title_len.get() > 100 { view! { span { (format!("{}/120", title_len.get())) } } } else { view! {} })
            }
            label(class="cap", style="top: 108px", r#for="f-tags") { (t("field-tags")) }
            input(id="f-tags", class="field", style="top: 130px", r#type="text", prop:value=move || tags.get_clone(),
                  on:input=move |e: Event| tags.set(value_of::<HtmlInputElement>(&e, |x| x.value())),
                  aria-invalid=move || problems.with(|p| p.tags.is_some()).to_string(), aria-describedby="e-tags")
            div(id="e-tags", class="error", style="top: 174px", role="alert") { span { (msg(|p| p.tags)) } }
            label(class="sr-only", r#for="f-body") { (t("field-body")) }
            textarea(id="f-body", class="field", style="top: 200px", placeholder=t("field-body"), prop:value=move || body.get_clone(),
                     on:input=move |e: Event| body.set(value_of::<HtmlTextAreaElement>(&e, |x| x.value())),
                     aria-invalid=move || problems.with(|p| p.body.is_some()).to_string(), aria-describedby="e-body")
            div(id="e-body", class="error", style="top: 520px; left: 220px; width: 320px; justify-content: flex-end", role="alert") { span { (msg(|p| p.body)) } }
            label(class="cap", style="top: 524px; width: 150px", r#for="f-pri") { (t("field-priority")) }
            select(id="f-pri", class="sel", style="top: 544px; width: 150px",
                   on:change=move |e: Event| priority.set(value_of::<HtmlSelectElement>(&e, |x| x.value()).parse().unwrap_or(2))) { (priorities) }
            label(class="cap", style="top: 524px; left: 160px; width: 150px", r#for="f-asg") { (t("field-assignee")) }
            select(id="f-asg", class="sel", style="top: 544px; left: 160px; width: 150px",
                   on:change=move |e: Event| assignee.set(value_of::<HtmlSelectElement>(&e, |x| x.value()))) {
                option(value="", prop:selected=move || assignee.with(|a| a.is_empty())) { (t("nobody")) }
                (options)
            }
            div(class="buttons", style="top: 544px; height: 32px") {
                button(r#type="button", class="btn", style="left: 322px", on:click=move |_| store.set_tab(Tab::Conversation)) { (t("cancel")) }
                button(r#type="button", class="btn primary", style="left: 428px", on:click=save, disabled=move || problems.with(|p| p.any())) { (t("save")) }
            }
        }
    }
}

#[component]
fn Insights() -> View {
    let store = use_context::<Store>();
    let cat = use_context::<ReadSignal<I18n>>();
    let bins = create_memo(move || {
        let (is, v) = (store.issues.get_clone(), store.view.get_clone());
        weekly(&is, &v)
    });
    let t = move |k: &str| cat.with(|c| c.t(k));
    let chart = move || {
        let tag = cat.with(|c| c.lang.tag());
        let ja = cat.with(|c| c.lang == Lang::Ja);
        let bins = bins.get_clone();
        let max = nice_ceiling(bins.iter().map(|b| b.1).max().unwrap_or(0));
        let (w, h, left, top, bottom) = (540.0, 280.0, 8.0, 28.0, 28.0);
        let slot = (w - left * 2.0) / bins.len() as f64;
        let plot = h - top - bottom;
        let bars: Vec<View> = bins
            .iter()
            .enumerate()
            .map(|(k, &(day, n))| {
                let bh = plot * f64::from(n) / f64::from(max);
                let x = left + slot * k as f64 + slot * 0.15;
                let (_, m, d) = civil_from_days(day);
                let label = if ja { format!("{m}月{d}日") } else { format!("{m}/{d}") };
                let (x1, x2) = ((x + slot * 0.35).to_string(), (x + slot * 0.35).to_string());
                view! {
                    g {
                        rect(class="bar", x=x.to_string(), y=(top + plot - bh).to_string(), width=(slot * 0.7).to_string(), height=bh.to_string())
                        text(x=x1, y=(top + plot - bh - 5.0).to_string(), text-anchor="middle") { (format_number(tag, f64::from(n))) }
                        text(x=x2, y=(h - 10.0).to_string(), text-anchor="middle") { (label) }
                    }
                }
            })
            .collect();
        let n = store.view.with(|v| v.len());
        view! {
            svg(class="chart", viewBox=format!("0 0 {w} {h}"), "role"="img", aria-label=format!("{}: {}", t("chart-title"), format_number(tag, n as f64))) {
                (bars)
                line(class="axis", x1=left.to_string(), x2=(w - left).to_string(), y1=(top + plot).to_string(), y2=(top + plot).to_string())
                text(x=left.to_string(), y="12") { (format_number(tag, f64::from(max))) }
            }
        }
    };
    let counts = move || {
        let tag = cat.with(|c| c.lang.tag());
        let (is, v) = (store.issues.get_clone(), store.view.get_clone());
        let by_status: Vec<View> = ["open", "closed"]
            .map(|s| {
                let c = v.iter().filter(|&&k| is[k].status == s).count();
                view! { li { (format!("{}: {}", t(&format!("status-{s}")), format_number(tag, c as f64))) } }
            })
            .into_iter()
            .collect();
        let by_priority: Vec<View> = (0u8..4)
            .map(|pr| {
                let c = v.iter().filter(|&&k| is[k].priority == pr).count();
                view! { li { (format!("{}: {}", t(&format!("priority-{pr}")), format_number(tag, c as f64))) } }
            })
            .collect();
        view! {
            div(class="counts") {
                div { h3 { (t("by-status")) } ul { (by_status) } }
                div { h3 { (t("by-priority")) } ul { (by_priority) } }
            }
        }
    };
    view! {
        div(class="insights fade-in") {
            h3 { (t("chart-title")) }
            (chart)
            (counts)
        }
    }
}
