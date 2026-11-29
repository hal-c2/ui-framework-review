//! The reply composer, validated as you type (SPEC §5).

use crate::i18n::targs;
use crate::platform;
use crate::state::{Action, Phase, St, use_st};
use mail_core::{self as mail, ToError};
use yew::prelude::*;

/// Reply opens the composer on the open conversation's newest message, quoted.
pub fn reply(st: &St) {
    st.go(Action::Reply);
}

/// The composer slides away over 180 ms, then leaves the pane to the message.
pub fn end_compose(st: &St) {
    let st = st.clone();
    wasm_bindgen_futures::spawn_local(async move {
        platform::sleep(180).await;
        st.go(Action::Composing(Phase::Closed));
    });
}

fn field_input(h: &UseStateHandle<String>) -> Callback<InputEvent> {
    let h = h.clone();
    Callback::from(move |e: InputEvent| {
        h.set(
            e.target_unchecked_into::<web_sys::HtmlInputElement>()
                .value(),
        )
    })
}

#[function_component]
pub fn Composer() -> Html {
    let st = use_st();
    let d = st.compose.clone().unwrap_or_else(|| crate::state::Draft {
        orig: 0,
        to: String::new(),
        subject: String::new(),
        body: String::new(),
    });
    let to = use_state(|| d.to.clone());
    let cc = use_state(String::new);
    let subject = use_state(|| d.subject.clone());
    let body = use_state(|| d.body.clone());
    let lang = st.lang;
    let invalid = |entry: String| targs(lang, "err-to-invalid", &[("entry", entry.into())]);
    let to_err = mail::check_to(&to).map(|e| match e {
        ToError::Required => st.t("err-to-required"),
        ToError::Invalid(entry) => invalid(entry),
    });
    let cc_err = match mail::check_to(&cc) {
        Some(ToError::Invalid(entry)) if !cc.trim().is_empty() => Some(invalid(entry)),
        _ => None,
    };
    let subject_err = mail::subject_too_long(&subject).then(|| st.t("err-subject-long"));
    let body_err = mail::body_too_long(&body).then(|| st.t("err-body-long"));
    let bad = to_err.is_some() || cc_err.is_some() || subject_err.is_some() || body_err.is_some();
    let aria = |e: &Option<String>| if e.is_some() { "true" } else { "false" };
    let discard = {
        let st = st.clone();
        Callback::from(move |_| {
            st.go(Action::Composing(Phase::Closing));
            end_compose(&st);
        })
    };
    let save = {
        let st = st.clone();
        let (to, cc, subject, body) = (to.clone(), cc.clone(), subject.clone(), body.clone());
        Callback::from(move |_| {
            st.go(Action::SaveDraft {
                to: (*to).clone(),
                cc: (*cc).clone(),
                subject: (*subject).clone(),
                body: (*body).clone(),
            });
            end_compose(&st);
        })
    };
    let body_input = {
        let body = body.clone();
        Callback::from(move |e: InputEvent| {
            body.set(
                e.target_unchecked_into::<web_sys::HtmlTextAreaElement>()
                    .value(),
            )
        })
    };
    html! {
        <form class={classes!("composer", (st.composing == Phase::Closing).then_some("closing"))}
            aria-label={st.t("action-reply")} onsubmit={|e: SubmitEvent| e.prevent_default()}>
            <div class={classes!("field", "f-to", to_err.is_some().then_some("bad"))}>
                <label for="c-to">{ st.t("compose-to") }</label>
                <input id="c-to" value={(*to).clone()} aria-invalid={aria(&to_err)} aria-describedby="c-to-err"
                    oninput={field_input(&to)} />
            </div>
            <div id="c-to-err" class="err e-to" role="alert">{ to_err.clone().unwrap_or_default() }</div>
            <div class={classes!("field", "f-subject", subject_err.is_some().then_some("bad"))}>
                <label for="c-subject">{ st.t("compose-subject") }</label>
                <input id="c-subject" dir="auto" value={(*subject).clone()} aria-invalid={aria(&subject_err)}
                    aria-describedby="c-subject-err" oninput={field_input(&subject)} />
            </div>
            <div id="c-subject-err" class="err e-subject" role="alert">{ subject_err.clone().unwrap_or_default() }</div>
            <textarea class={classes!("f-body", body_err.is_some().then_some("bad"))} dir="auto"
                aria-label={st.t("compose-body")} aria-invalid={aria(&body_err)} aria-describedby="c-body-err"
                value={(*body).clone()} oninput={body_input} />
            <div id="c-body-err" class="err e-body" role="alert">{ body_err.clone().unwrap_or_default() }</div>
            <div class={classes!("field", "f-cc", cc_err.is_some().then_some("bad"))}>
                <label for="c-cc">{ st.t("compose-cc") }</label>
                <input id="c-cc" value={(*cc).clone()} aria-invalid={aria(&cc_err)}
                    title={cc_err.clone().unwrap_or_default()} oninput={field_input(&cc)} />
            </div>
            <button class="btn b-discard" type="button" onclick={discard}>{ st.t("discard") }</button>
            <button class="btn b-save" type="button" disabled={bad} onclick={save}>{ st.t("save") }</button>
        </form>
    }
}
