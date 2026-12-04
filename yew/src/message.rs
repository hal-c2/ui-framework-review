//! The message pane: the toolbar, the conversation with its HTML in a sandboxed frame, the
//! attachment strip and the image preview.

use crate::platform::{self, ObjUrl};
use crate::state::{Action, Phase, Preview, St, use_st};
use crate::{compose, icon, icons};
use mail_core::{self as mail, Remote};
use std::rc::Rc;
use yew::prelude::*;

/// Archive fades the row out and closes its gap over 200 ms, then opens the next row.
pub fn archive(st: &St) {
    let f = st.folder;
    let Some(t) = st.current() else { return };
    if f == mail::ARCHIVE || st.leaving.is_some() || st.index_of(Some(t)).is_none() {
        return;
    }
    st.go(Action::Leaving(t));
    let st = st.clone();
    wasm_bindgen_futures::spawn_local(async move {
        platform::sleep(200).await;
        st.go(Action::Archived(t, f));
    });
}

#[function_component]
pub fn Pane() -> Html {
    let st = use_st();
    let open = st.open;
    let none = open.is_none();
    let composing = st.compose.is_some();
    let starred = open.is_some_and(|t| {
        let s = st.store.borrow();
        s.threads[t as usize]
            .msgs
            .iter()
            .any(|&m| s.msgs[m as usize].folder == st.folder && s.msgs[m as usize].flagged)
    });
    let has_html = open.is_some_and(|t| st.opened(st.newest(t)).html.is_some());
    let go = |a: fn() -> Action| {
        let st = st.clone();
        Callback::from(move |_: MouseEvent| st.go(a()))
    };
    let (reply, arch) = (st.clone(), st.clone());
    let star = if starred {
        st.t("action-unstar")
    } else {
        st.t("action-star")
    };
    html! {
        <section class="pane" aria-label={st.t("message")}>
            <div class="toolbar" role="toolbar">
                <button class="tool t-reply" disabled={none || composing} title={st.t("action-reply")}
                    aria-label={st.t("action-reply")} onclick={move |_| compose::reply(&reply)}>{ icon(icons::REPLY) }</button>
                <button class="tool t-archive" disabled={none || st.folder == mail::ARCHIVE} title={st.t("action-archive")}
                    aria-label={st.t("action-archive")} onclick={move |_| archive(&arch)}>{ icon(icons::ARCHIVE) }</button>
                <button class={classes!("tool", "t-star", starred.then_some("on"))} disabled={none} title={star.clone()}
                    aria-label={star} aria-pressed={if starred { "true" } else { "false" }} onclick={go(|| Action::ToggleStar)}>
                    { icon(if starred { icons::STAR_ON } else { icons::STAR }) }
                </button>
                <button class="tool t-unread" disabled={none} title={st.t("action-unread")} aria-label={st.t("action-unread")}
                    onclick={go(|| Action::MarkUnread)}>{ icon(icons::MAIL) }</button>
                <div class="toggle" role="group">
                    <button disabled={none || !has_html} aria-pressed={if st.plain { "false" } else { "true" }}
                        onclick={go(|| Action::Plain(false))}>{ st.t("view-html") }</button>
                    <button disabled={none || !has_html} aria-pressed={if st.plain { "true" } else { "false" }}
                        onclick={go(|| Action::Plain(true))}>{ st.t("view-plain") }</button>
                </div>
            </div>
            if let Some(t) = open {
                <View key={t} thread={t} />
            } else {
                <div class="placeholder">{ st.t("select") }</div>
            }
            if composing { <compose::Composer /> }
        </section>
    }
}

#[derive(Clone, PartialEq)]
pub struct Doc {
    id: u32,
    srcdoc: Rc<str>,
    remote: usize,
    plain: Rc<str>,
}

#[derive(Properties, PartialEq)]
struct ViewProps {
    thread: u32,
}

#[function_component]
fn View(p: &ViewProps) -> Html {
    let st = use_st();
    let ids = st.store.borrow().thread_msgs(p.thread);
    let newest = *ids.last().unwrap_or(&0);
    // Every shown message's sanitised document, made again only when Load images is clicked or
    // an earlier message opens.
    let docs = {
        let st = st.clone();
        use_memo(
            (newest, st.expanded.clone(), st.images),
            move |(newest, expanded, images)| {
                expanded
                    .iter()
                    .chain([newest])
                    .map(|&id| {
                        let o = st.opened(id);
                        let (srcdoc, remote) = match &o.html {
                            Some(_) => {
                                let s = mail::sanitise(&o, *images, Remote::StoreProxy);
                                (mail::srcdoc(&s, *images, platform::image_proxy().as_deref()), s.remote)
                            }
                            None => (String::new(), 0),
                        };
                        Doc {
                            id,
                            srcdoc: srcdoc.into(),
                            remote,
                            plain: o.text.as_str().into(),
                        }
                    })
                    .collect::<Vec<_>>()
            },
        )
    };
    // Attachment previews as object URLs, made once per message and freed with the view.
    let thumbs = {
        let st = st.clone();
        use_memo(newest, move |&id| {
            let o = st.opened(id);
            o.attachments
                .iter()
                .map(|p| {
                    p.is_image()
                        .then(|| Rc::new(ObjUrl::new(&p.mime, &p.bytes)))
                })
                .collect::<Vec<_>>()
        })
    };
    let o = st.opened(newest);
    let blocked = !st.images && !st.plain && docs.iter().any(|d| d.remote > 0);
    let strip = !o.attachments.is_empty();
    let sender = if o.from.name.is_empty() {
        o.from.addr.clone()
    } else {
        format!("{} <{}>", o.from.name, o.from.addr)
    };
    let doc_of = |id: u32| docs.iter().find(|d| d.id == id).cloned();
    let load = {
        let st = st.clone();
        Callback::from(move |_| st.go(Action::Images))
    };
    html! {
        <article class="view" aria-label={o.subject.clone()} inert={st.composing == Phase::Open}>
            <div class="header">
                <h1 dir="auto" title={o.subject.clone()}>{ o.subject.clone() }</h1>
                <div class="hl">
                    <span class="who" dir="auto">{ sender }</span>
                    <span class="when">{ mail::long_date(o.date, st.lang) }</span>
                </div>
                if !o.to.is_empty() {
                    <div class="hl"><span class="k">{ st.t("header-to") }{ ":" }</span><span class="who" dir="auto">{ names(&st, &o.to) }</span></div>
                }
                if !o.cc.is_empty() {
                    <div class="hl"><span class="k">{ st.t("header-cc") }{ ":" }</span><span class="who" dir="auto">{ names(&st, &o.cc) }</span></div>
                }
            </div>
            if blocked {
                <div class="remote-bar" role="status">
                    { st.t("remote-blocked") }
                    <button onclick={load}>{ st.t("remote-load") }</button>
                </div>
            }
            <div class={classes!("body", blocked.then_some("barred"), strip.then_some("stripped"))} tabindex="-1">
                { for ids.iter().copied().filter(|&id| id != newest).map(|id| html! { <Earlier key={id} {id} doc={doc_of(id)} /> }) }
                <div class="newest">
                    if let Some(d) = doc_of(newest) { <Body doc={d} plain={st.plain} /> }
                </div>
            </div>
            if strip {
                <div class="strip" role="list" aria-label={st.t("attachments")}>
                    { for (0..o.attachments.len()).map(|k| html! { <Card key={k} id={newest} {k} thumb={thumbs[k].clone()} /> }) }
                </div>
            }
        </article>
    }
}

/// "Names; past one line, + n more": three names fit the 540 px line, the rest are counted.
fn names(st: &St, list: &[mail::Person]) -> String {
    let shown: Vec<&str> = list.iter().take(3).map(|p| p.display()).collect();
    let mut s = shown.join(", ");
    if list.len() > 3 {
        s += &format!(
            " {}",
            crate::i18n::targs(st.lang, "more", &[("n", (list.len() - 3).into())])
        );
    }
    s
}

#[derive(Properties, PartialEq)]
struct EarlierProps {
    id: u32,
    doc: Option<Doc>,
}

#[function_component]
fn Earlier(p: &EarlierProps) -> Html {
    let st = use_st();
    let store = st.store.borrow();
    let m = &store.msgs[p.id as usize];
    let onclick = {
        let (st, id) = (st.clone(), p.id);
        Callback::from(move |_| st.go(Action::Expand(id)))
    };
    html! {
        <>
            <button class="earlier" aria-expanded={if p.doc.is_some() { "true" } else { "false" }} {onclick}>
                <span class="who" dir="auto">{ m.from.display() }</span>
                <span class="when">{ mail::row_date(m.date, st.lang) }</span>
                <span class="snip" dir="auto">{ m.snippet.clone() }</span>
            </button>
            if let Some(d) = p.doc.clone() {
                <div class="grown"><Body doc={d} plain={st.plain} /></div>
            }
        </>
    }
}

#[derive(Properties, PartialEq)]
struct BodyProps {
    doc: Doc,
    plain: bool,
}

/// The HTML part in a sandboxed frame (no scripts; links open a new tab), or the body text.
#[function_component]
fn Body(p: &BodyProps) -> Html {
    if p.doc.srcdoc.is_empty() || p.plain {
        return html! {
            <div class="plain">
                { for mail::plain_paras(&p.doc.plain).into_iter().map(|para| html! {
                    <p dir="auto" class={if para.depth > 0 { "q" } else { "" }}
                        style={(para.depth > 0).then(|| format!("--d: {}", para.depth))}>
                        { for para.pieces.into_iter().map(|(text, link)| if link {
                            html! { <a href={text.clone()} target="_blank" rel="noopener noreferrer">{ text }</a> }
                        } else {
                            html! { <span>{ text }</span> }
                        }) }
                    </p>
                }) }
            </div>
        };
    }
    html! {
        <div class="sheet">
            <iframe title="HTML" srcdoc={AttrValue::Rc(p.doc.srcdoc.clone())}
                sandbox="allow-popups allow-popups-to-escape-sandbox" referrerpolicy="no-referrer" />
        </div>
    }
}

/// A file name elided in the middle, keeping its extension, only past what the card holds.
fn middle(name: &str, max: usize) -> String {
    let c: Vec<char> = name.chars().collect();
    if c.len() <= max {
        return name.to_string();
    }
    let tail = max / 2;
    let head = max - tail - 1;
    format!(
        "{}…{}",
        c[..head].iter().collect::<String>(),
        c[c.len() - tail..].iter().collect::<String>()
    )
}

#[derive(Properties, PartialEq)]
struct CardProps {
    id: u32,
    k: usize,
    thumb: Option<Rc<ObjUrl>>,
}

#[function_component]
fn Card(p: &CardProps) -> Html {
    let st = use_st();
    let o = st.opened(p.id);
    let part = &o.attachments[p.k];
    let kind = part.mime.split('/').nth(1).unwrap_or("").to_uppercase();
    let meta = format!("{kind} · {}", mail::size(part.bytes.len()));
    let label = format!("{}, {meta}", part.name);
    if let Some(url) = p.thumb.clone() {
        let src = url.0.clone();
        let name = part.name.clone();
        let onclick = Callback::from(move |_| {
            st.go(Action::Preview(Some(Preview {
                url: url.clone(),
                name: name.clone(),
            })));
            st.go(Action::Previewing(Phase::Open));
        });
        return html! {
            <button class="card" role="listitem" aria-label={label} {onclick}>
                <img class="thumb" {src} alt="" />
                <span class="meta">
                    <span class="fname">{ middle(&part.name, 14) }</span>
                    <span class="ftype">{ meta }</span>
                </span>
            </button>
        };
    }
    let (o2, k) = (o.clone(), p.k);
    let o3 = o.clone();
    html! {
        <div class="card" role="listitem" aria-label={label}>
            <span class="thumb">{ icon(icons::file(part.icon())) }</span>
            <span class="meta">
                <span class="fname" title={part.name.clone()}>{ middle(&part.name, 14) }</span>
                <span class="ftype">{ meta }</span>
                <span class="acts">
                    <button onclick={move |_| { let p = &o2.attachments[k]; platform::open(&p.mime, &p.bytes) }}>
                        { st.t("attachment-open") }
                    </button>
                    <button onclick={move |_| { let p = &o3.attachments[k]; platform::save(&p.name, &p.mime, &p.bytes) }}>
                        { st.t("attachment-save") }
                    </button>
                </span>
            </span>
        </div>
    }
}

#[function_component]
pub fn PreviewOverlay() -> Html {
    let st = use_st();
    let shot = use_node_ref();
    {
        let shot = shot.clone();
        use_effect_with((), move |_| platform::focus(&shot));
    }
    let Some(p) = st.preview.clone() else {
        return html! {};
    };
    let onclick = {
        let st = st.clone();
        Callback::from(move |_| close_preview(&st))
    };
    html! {
        <div class={classes!("scrim", (st.previewing == Phase::Closing).then_some("closing"))} {onclick}>
            <div class="shot" role="dialog" aria-modal="true" aria-label={p.name.clone()} tabindex="-1" ref={shot}>
                <img src={p.url.0.clone()} alt={p.name.clone()} />
            </div>
        </div>
    }
}

pub fn close_preview(st: &St) {
    if st.previewing == Phase::Closing {
        return;
    }
    st.go(Action::Previewing(Phase::Closing));
    let st = st.clone();
    wasm_bindgen_futures::spawn_local(async move {
        platform::sleep(150).await;
        st.go(Action::Preview(None));
        st.go(Action::Previewing(Phase::Closed));
    });
}
