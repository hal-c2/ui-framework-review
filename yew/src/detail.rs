//! The detail pane: Conversation, Edit and Insights.
use crate::i18n::I18n;
use crate::model::*;
use crate::state::*;
use std::rc::Rc;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct DetailProps {
    pub issue: Option<Rc<Issue>>,
    pub issues: Rc<Vec<Rc<Issue>>>,
    pub view: Rc<Vec<usize>>,
    pub people: Rc<Vec<String>>,
    pub tab: Tab,
    pub tab_dir: i8,
    pub dispatch: UseReducerDispatcher<State>,
}

#[function_component(Detail)]
pub fn detail(p: &DetailProps) -> Html {
    let t = use_context::<I18n>().expect("i18n context");
    let tabs = Tab::ALL.map(|tab| {
        let d = p.dispatch.clone();
        let selected = tab == p.tab;
        html! {
            <button class="tab" role="tab" id={format!("tab-{}", tab.index())} aria-selected={selected.to_string()}
                    aria-controls="panel" onclick={Callback::from(move |_| d.dispatch(Action::SetTab(tab)))}>
                { t.t(tab.key()) }
            </button>
        }
    });
    let side = if p.tab_dir >= 0 { "from-right" } else { "from-left" };
    let body = match (&p.issue, p.tab) {
        (_, Tab::Insights) => html! { <Insights issues={p.issues.clone()} view={p.view.clone()} /> },
        (None, _) => html! { <div class="placeholder">{ t.t("select") }</div> },
        (Some(i), Tab::Conversation) => html! { <Conversation key={i.id} issue={i.clone()} dispatch={p.dispatch.clone()} /> },
        (Some(i), Tab::Edit) => html! {
            <EditForm key={i.id} issue={i.clone()} people={p.people.clone()} dispatch={p.dispatch.clone()} />
        },
    };
    html! {
        <section class="detail">
            <div class="tabs" role="tablist">{ for tabs }</div>
            <div class={classes!("panel", side)} key={p.tab.index()} id="panel" role="tabpanel" aria-labelledby={format!("tab-{}", p.tab.index())}>
                { body }
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct ConvProps {
    issue: Rc<Issue>,
    dispatch: UseReducerDispatcher<State>,
}

#[function_component(Conversation)]
fn conversation(p: &ConvProps) -> Html {
    let t = use_context::<I18n>().expect("i18n context");
    let i = &p.issue;
    let tag = t.lang.tag();
    let rel = match ago(i.created_ts) {
        Ago::Days(n) => t.n("ago-days", n, &n.to_string()),
        Ago::Hours(n) => t.n("ago-hours", n, &n.to_string()),
        Ago::JustNow => t.t("ago-now"),
    };
    let toggle = {
        let d = p.dispatch.clone();
        Callback::from(move |_| d.dispatch(Action::ToggleClosed))
    };
    let (status_key, action_key) = if i.open() { ("status-open", "action-close") } else { ("status-closed", "action-reopen") };
    html! {
        <div class="conv fade-in">
            <div class="conv-actions">
                <span class={classes!("pill", i.open().then_some("open"))}>{ t.t(status_key) }</span>
                <button class="btn close-btn" onclick={toggle}>{ t.t(action_key) }</button>
            </div>
            <h1 class="issue-title">{ &i.title }</h1>
            <div class="byline">
                <img class="avatar big" src={format!("data/{}", i.avatar)} alt="" width="48" height="48" />
                <div class="who">
                    <span>{ &i.author }</span>
                    <span class="muted">{ format!("{} · {}", format_date(tag, i.created_ts), rel) }</span>
                    <span class="muted">{ format!("{}: {}", t.t("field-assignee"), if i.assignee.is_empty() { t.t("nobody") } else { i.assignee.clone() }) }</span>
                </div>
            </div>
            <div class="chips">{ for i.tags.iter().map(|g| html! { <span class="chip" key={g.clone()}>{ g }</span> }) }</div>
            <div class="body">{ for i.body.split("\n\n").map(|para| html! { <p>{ para }</p> }) }</div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct EditProps {
    issue: Rc<Issue>,
    people: Rc<Vec<String>>,
    dispatch: UseReducerDispatcher<State>,
}

#[function_component(EditForm)]
fn edit_form(p: &EditProps) -> Html {
    let t = use_context::<I18n>().expect("i18n context");
    let i = &p.issue;
    let title = use_state(|| i.title.clone());
    let tags = use_state(|| i.tags.join(" "));
    let body = use_state(|| i.body.clone());
    let priority = use_state(|| i.priority);
    let assignee = use_state(|| i.assignee.clone());
    let problems = validate(&title, &tags, &body);

    let on_title = {
        let s = title.clone();
        Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
    };
    let on_tags = {
        let s = tags.clone();
        Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
    };
    let on_body = {
        let s = body.clone();
        Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlTextAreaElement>().value()))
    };
    let on_priority = {
        let s = priority.clone();
        Callback::from(move |e: Event| s.set(e.target_unchecked_into::<HtmlSelectElement>().value().parse().unwrap_or(2)))
    };
    let on_assignee = {
        let s = assignee.clone();
        Callback::from(move |e: Event| s.set(e.target_unchecked_into::<HtmlSelectElement>().value()))
    };
    let cancel = {
        let d = p.dispatch.clone();
        Callback::from(move |_| d.dispatch(Action::SetTab(Tab::Conversation)))
    };
    let save = {
        let d = p.dispatch.clone();
        let (id, title, tags, body, priority, assignee) = (i.id, title.clone(), tags.clone(), body.clone(), priority.clone(), assignee.clone());
        Callback::from(move |_| {
            d.dispatch(Action::Save {
                id,
                title: (*title).clone(),
                tags: tags.split_whitespace().map(String::from).collect(),
                priority: *priority,
                assignee: (*assignee).clone(),
                body: (*body).clone(),
            })
        })
    };
    let title_len = title.chars().count();
    let msg = |m: Option<&'static str>| m.map(|k| t.t(k));
    html! {
        <form class="edit fade-in" onsubmit={Callback::from(|e: SubmitEvent| e.prevent_default())}>
            <label class="cap" style="top: 8px" for="f-title">{ t.t("field-title") }</label>
            <input id="f-title" class="field" style="top: 40px" type="text" value={(*title).clone()} oninput={on_title}
                   aria-invalid={problems.title.is_some().to_string()} aria-describedby="e-title" />
            <div id="e-title" class="error" style="top: 84px" role="alert">
                <span>{ msg(problems.title) }</span>
                if title_len > 100 { <span>{ format!("{title_len}/120") }</span> }
            </div>
            <label class="cap" style="top: 108px" for="f-tags">{ t.t("field-tags") }</label>
            <input id="f-tags" class="field" style="top: 130px" type="text" value={(*tags).clone()} oninput={on_tags}
                   aria-invalid={problems.tags.is_some().to_string()} aria-describedby="e-tags" />
            <div id="e-tags" class="error" style="top: 174px" role="alert"><span>{ msg(problems.tags) }</span></div>
            <label class="sr-only" for="f-body">{ t.t("field-body") }</label>
            <textarea id="f-body" class="field" style="top: 200px" placeholder={t.t("field-body")} value={(*body).clone()} oninput={on_body}
                      aria-invalid={problems.body.is_some().to_string()} aria-describedby="e-body" />
            <div id="e-body" class="error" style="top: 520px; left: 220px; width: 320px; justify-content: flex-end" role="alert">
                <span>{ msg(problems.body) }</span>
            </div>
            <label class="cap" style="top: 524px; width: 150px" for="f-pri">{ t.t("field-priority") }</label>
            <select id="f-pri" class="sel" style="top: 544px; width: 150px" onchange={on_priority}>
                { for (0u8..4).map(|k| html! { <option value={k.to_string()} selected={*priority == k}>{ t.t(&format!("priority-{k}")) }</option> }) }
            </select>
            <label class="cap" style="top: 524px; left: 160px; width: 150px" for="f-asg">{ t.t("field-assignee") }</label>
            <select id="f-asg" class="sel" style="top: 544px; left: 160px; width: 150px" onchange={on_assignee}>
                <option value="" selected={assignee.is_empty()}>{ t.t("nobody") }</option>
                { for p.people.iter().map(|n| html! { <option value={n.clone()} selected={*assignee == *n}>{ n }</option> }) }
            </select>
            <div class="buttons" style="top: 544px; height: 32px">
                <button type="button" class="btn" style="left: 322px" onclick={cancel}>{ t.t("cancel") }</button>
                <button type="button" class="btn primary" style="left: 428px" onclick={save} disabled={problems.any()}>{ t.t("save") }</button>
            </div>
        </form>
    }
}

#[derive(Properties, PartialEq)]
struct InsightsProps {
    issues: Rc<Vec<Rc<Issue>>>,
    view: Rc<Vec<usize>>,
}

#[function_component(Insights)]
fn insights(p: &InsightsProps) -> Html {
    let t = use_context::<I18n>().expect("i18n context");
    let tag = t.lang.tag();
    let ja = t.lang == crate::i18n::Lang::Ja;
    let bins = use_memo((p.issues.clone(), p.view.clone()), |(issues, view)| weekly(issues, view));
    let max = nice_ceiling(bins.iter().map(|b| b.1).max().unwrap_or(0));
    let (w, h, left, top, bottom) = (540.0, 280.0, 8.0, 28.0, 28.0);
    let slot = (w - left * 2.0) / bins.len() as f64;
    let plot = h - top - bottom;
    let bars = bins.iter().enumerate().map(|(k, &(day, n))| {
        let bh = plot * f64::from(n) / f64::from(max);
        let x = left + slot * k as f64 + slot * 0.15;
        let (_, m, d) = civil_from_days(day);
        let label = if ja { format!("{m}月{d}日") } else { format!("{m}/{d}") };
        html! {
            <g key={k}>
                <rect class="bar" x={x.to_string()} y={(top + plot - bh).to_string()} width={(slot * 0.7).to_string()} height={bh.to_string()} />
                <text x={(x + slot * 0.35).to_string()} y={(top + plot - bh - 5.0).to_string()} text-anchor="middle">{ format_number(tag, f64::from(n)) }</text>
                <text x={(x + slot * 0.35).to_string()} y={(h - 10.0).to_string()} text-anchor="middle">{ label }</text>
            </g>
        }
    });
    let n = p.view.len();
    let by_status = ["open", "closed"].map(|s| {
        let c = p.view.iter().filter(|&&k| p.issues[k].status == s).count();
        html! { <li>{ format!("{}: {}", t.t(&format!("status-{s}")), format_number(tag, c as f64)) }</li> }
    });
    let by_priority = (0u8..4).map(|pr| {
        let c = p.view.iter().filter(|&&k| p.issues[k].priority == pr).count();
        html! { <li>{ format!("{}: {}", t.t(&format!("priority-{pr}")), format_number(tag, c as f64)) }</li> }
    });
    html! {
        <div class="insights fade-in">
            <h3>{ t.t("chart-title") }</h3>
            <svg class="chart" viewBox={format!("0 0 {w} {h}")} role="img"
                 aria-label={format!("{}: {}", t.t("chart-title"), format_number(tag, n as f64))}>
                { for bars }
                <line class="axis" x1={left.to_string()} x2={(w - left).to_string()} y1={(top + plot).to_string()} y2={(top + plot).to_string()} />
                <text x={left.to_string()} y="12">{ format_number(tag, f64::from(max)) }</text>
            </svg>
            <div class="counts">
                <div><h3>{ t.t("by-status") }</h3><ul>{ for by_status }</ul></div>
                <div><h3>{ t.t("by-priority") }</h3><ul>{ for by_priority }</ul></div>
            </div>
        </div>
    }
}
