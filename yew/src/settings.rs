//! The modal settings dialog: language, theme and reduced motion (SPEC §6).

use crate::platform;
use crate::state::{Action, Phase, Refs, St, Theme, use_refs, use_st};
use mail_core::Lang;
use yew::prelude::*;

/// The dialog fades out over 150 ms, then focus returns to the Settings button.
pub fn close_settings(st: &St, refs: &Refs) {
    if st.settings != Phase::Open {
        return;
    }
    st.go(Action::Settings(Phase::Closing));
    let (st, button) = (st.clone(), refs.settings.clone());
    wasm_bindgen_futures::spawn_local(async move {
        platform::sleep(150).await;
        st.go(Action::Settings(Phase::Closed));
        platform::focus(&button);
    });
}

#[function_component]
pub fn Settings() -> Html {
    let st = use_st();
    let refs = use_refs();
    let (en, ja) = (use_node_ref(), use_node_ref());
    {
        // Focus moves into the dialog, onto the checked language.
        let first = if st.lang == Lang::Ja {
            ja.clone()
        } else {
            en.clone()
        };
        use_effect_with((), move |_| platform::focus(&first));
    }
    let set = |a: fn() -> Action| {
        let st = st.clone();
        Callback::from(move |_: Event| st.go(a()))
    };
    let reduce = {
        let st = st.clone();
        Callback::from(move |e: Event| {
            st.go(Action::Reduce(
                e.target_unchecked_into::<web_sys::HtmlInputElement>()
                    .checked(),
            ))
        })
    };
    let close = {
        let st = st.clone();
        Callback::from(move |_| close_settings(&st, &refs))
    };
    let radio = |class: &'static str,
                 name: &'static str,
                 checked: bool,
                 onchange: Callback<Event>,
                 label: String| {
        html! {
            <label {class}>
                <input type="radio" {name} {checked} {onchange} />
                { label }
            </label>
        }
    };
    html! {
        <div class={classes!("scrim", (st.settings == Phase::Closing).then_some("closing"))}>
            <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="settings-title"
                onclick={|e: MouseEvent| e.stop_propagation()}>
                <h2 id="settings-title">{ st.t("settings") }</h2>
                <div class="lbl l-lang" id="lbl-lang">{ st.t("language") }</div>
                <div role="radiogroup" aria-labelledby="lbl-lang">
                    <label class="radio r-en">
                        <input type="radio" name="lang" ref={en} checked={st.lang == Lang::En} onchange={set(|| Action::Lang(Lang::En))} />
                        { "English" }
                    </label>
                    <label class="radio r-ja" lang="ja">
                        <input type="radio" name="lang" ref={ja} checked={st.lang == Lang::Ja} onchange={set(|| Action::Lang(Lang::Ja))} />
                        { "日本語" }
                    </label>
                </div>
                <div class="lbl l-theme" id="lbl-theme">{ st.t("theme") }</div>
                <div role="radiogroup" aria-labelledby="lbl-theme">
                    { radio("radio r-light", "theme", st.theme == Theme::Light, set(|| Action::Theme(Theme::Light)), st.t("light")) }
                    { radio("radio r-dark", "theme", st.theme == Theme::Dark, set(|| Action::Theme(Theme::Dark)), st.t("dark")) }
                    { radio("radio r-system", "theme", st.theme == Theme::System, set(|| Action::Theme(Theme::System)), st.t("system")) }
                </div>
                <label class="check">
                    <input type="checkbox" checked={st.reduce} onchange={reduce} />
                    { st.t("reduce") }
                </label>
                <button class="b-close" onclick={close}>{ st.t("close") }</button>
            </div>
        </div>
    }
}
