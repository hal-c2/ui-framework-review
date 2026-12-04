//! The message pane: toolbar, the open conversation (header, remote-images bar, earlier messages,
//! the newest message's body), the attachment strip, the image preview and the reply composer.

use crate::i18n::Arg;
use crate::*;
use mail_core::ToError;

#[component]
pub fn Pane() -> View {
    let st = use_context::<St>();
    let open = create_selector(move || st.open.get());
    let composing = create_selector(move || st.compose.with(|c| c.is_some()));
    let starred = create_selector(move || {
        let Some(t) = open.get() else { return false };
        let f = st.folder.get();
        st.store.with(|s| {
            s.threads[t as usize].msgs.iter().any(|&m| s.msgs[m as usize].folder == f && s.msgs[m as usize].flagged)
        })
    });
    let has_html = create_selector(move || {
        let Some(t) = open.get() else { return false };
        let id = st.store.with(|s| *s.thread_msgs(t).last().unwrap_or(&0));
        st.opened(id).html.is_some()
    });
    let none = move || open.get().is_none();
    let off = |b: bool| b.then_some("");
    let reply = icon(I_REPLY);
    let arch = icon(I_ARCHIVE);
    let mail_i = icon(I_MAIL);
    view! {
        section(class="pane", aria-label=move || st.t("message")) {
            div(class="toolbar", "role"="toolbar") {
                button(
                    class="tool t-reply",
                    "disabled"=move || off(none() || composing.get()),
                    "title"=move || st.t("action-reply"),
                    aria-label=move || st.t("action-reply"),
                    on:click=move |_| start_reply(st),
                ) { (reply) }
                button(
                    class="tool t-archive",
                    "disabled"=move || off(none() || st.folder.get() == mail::ARCHIVE),
                    "title"=move || st.t("action-archive"),
                    aria-label=move || st.t("action-archive"),
                    on:click=move |_| archive(st),
                ) { (arch) }
                button(
                    class=move || if starred.get() { "tool t-star on" } else { "tool t-star" },
                    "disabled"=move || off(none()),
                    "title"=move || st.t(if starred.get() { "action-unstar" } else { "action-star" }),
                    aria-label=move || st.t(if starred.get() { "action-unstar" } else { "action-star" }),
                    aria-pressed=move || tf(starred.get()),
                    on:click=move |_| toggle_star(st),
                ) { (move || icon(if starred.get() { I_STAR_ON } else { I_STAR })) }
                button(
                    class="tool t-unread",
                    "disabled"=move || off(none()),
                    "title"=move || st.t("action-unread"),
                    aria-label=move || st.t("action-unread"),
                    on:click=move |_| {
                        if let Some(t) = st.open.get_untracked() {
                            st.store.update(|s| s.mark_read(t, false));
                        }
                    },
                ) { (mail_i) }
                div(class="toggle", "role"="group") {
                    button(
                        "disabled"=move || off(none() || !has_html.get()),
                        aria-pressed=move || tf(!st.plain.get()),
                        on:click=move |_| st.plain.set(false),
                    ) { (move || st.t("view-html")) }
                    button(
                        "disabled"=move || off(none() || !has_html.get()),
                        aria-pressed=move || tf(st.plain.get()),
                        on:click=move |_| st.plain.set(true),
                    ) { (move || st.t("view-plain")) }
                }
            }
            (move || match open.get() {
                Some(t) => view! { MsgView(thread=t) },
                None => view! { div(class="placeholder") { (move || st.t("select")) } },
            })
            (move || if composing.get() { view! { Composer() } } else { View::new() })
        }
    }
}

/// One shown message's body: its sanitised document and its text.
#[derive(Clone, PartialEq)]
pub struct Doc {
    id: u32,
    srcdoc: Rc<str>,
    remote: usize,
    plain: Rc<str>,
}

fn doc(st: St, id: u32, images: bool) -> Doc {
    let o = st.opened(id);
    let (srcdoc, remote) = match &o.html {
        Some(_) => {
            let s = mail::sanitise(&o, images, platform::REMOTE);
            (mail::srcdoc(&s, images, platform::image_proxy().as_deref()), s.remote)
        }
        None => (String::new(), 0),
    };
    Doc { id, srcdoc: srcdoc.into(), remote, plain: o.text.as_str().into() }
}

/// "Names; past one line, + n more": three names fit the 540 px line, the rest are counted.
fn names(st: St, list: &[mail::Person]) -> String {
    let shown: Vec<&str> = list.iter().take(3).map(|p| p.display()).collect();
    let mut s = shown.join(", ");
    if list.len() > 3 {
        s += &format!(" {}", st.ta("more", &[("n", Arg::N(list.len() - 3))]));
    }
    s
}

#[component(inline_props)]
fn MsgView(thread: u32) -> View {
    let st = use_context::<St>();
    let ids = create_selector(move || st.store.with(|s| s.thread_msgs(thread)));
    let newest = create_selector(move || ids.with(|i| i.last().copied().unwrap_or(0)));
    // Every shown message's sanitised document, made again only when what is shown changes.
    let docs = create_selector(move || {
        let images = st.images.get();
        let mut shown = st.expanded.get_clone();
        shown.push(newest.get());
        shown.into_iter().map(|id| doc(st, id, images)).collect::<Vec<Doc>>()
    });
    // Attachment previews as blob URLs, made once per message and revoked with the view.
    let thumbs = create_memo(move || {
        let o = st.opened(newest.get());
        Rc::new(
            o.attachments
                .iter()
                .map(|p| p.is_image().then(|| Rc::new(ObjUrl::new(&p.mime, &p.bytes))))
                .collect::<Vec<_>>(),
        )
    });
    let blocked = create_selector(move || {
        !st.images.get() && !st.plain.get() && docs.with(|d| d.iter().any(|d| d.remote > 0))
    });
    let strip = create_selector(move || !st.opened(newest.get()).attachments.is_empty());
    let newest_doc = create_selector(move || {
        let id = newest.get();
        docs.with(|d| d.iter().find(|x| x.id == id).cloned())
    });
    let header = move || {
        let o = st.opened(newest.get());
        let when = mail::long_date(o.date, st.lang.get());
        let sender =
            if o.from.name.is_empty() { o.from.addr.clone() } else { format!("{} <{}>", o.from.name, o.from.addr) };
        let subject = o.subject.clone();
        let title = subject.clone();
        let line = |k: &'static str, list: &[mail::Person]| {
            (!list.is_empty()).then(|| {
                let (k, who) = (st.t(k), names(st, list));
                view! { div(class="hl") { span(class="k") { (k) ":" } span(class="who", "dir"="auto") { (who) } } }
            })
        };
        let to = line("header-to", &o.to);
        let cc = line("header-cc", &o.cc);
        view! {
            h1("dir"="auto", "title"=title) { (subject) }
            div(class="hl") {
                span(class="who", "dir"="auto") { (sender) }
                span(class="when") { (when) }
            }
            (to)
            (cc)
        }
    };
    let bar = move || {
        if !blocked.get() {
            return View::new();
        }
        view! {
            div(class="remote-bar", "role"="status") {
                (move || st.t("remote-blocked"))
                button(on:click=move |_| st.images.set(true)) { (move || st.t("remote-load")) }
            }
        }
    };
    let body_class = move || {
        let mut c = String::from("body");
        if blocked.get() {
            c += " barred";
        }
        if strip.get() {
            c += " stripped";
        }
        c
    };
    let main_body = move || {
        let plain = st.plain.get();
        match newest_doc.get_clone() {
            Some(d) => body(d, plain),
            None => View::new(),
        }
    };
    let cards = move || {
        if !strip.get() {
            return View::new();
        }
        let id = newest.get();
        let th = thumbs.get_clone();
        untrack(|| attachment_strip(st, id, th))
    };
    view! {
        article(
            class="view",
            aria-label=move || st.opened(newest.get()).subject.clone(),
            "inert"=move || (st.composing.get() == Phase::Open).then_some("true"),
        ) {
            div(class="header") { (header) }
            (bar)
            div(class=body_class, "tabindex"="-1") {
                Keyed(
                    list=move || {
                        let nw = newest.get();
                        ids.with(|i| i.iter().copied().filter(|&x| x != nw).collect::<Vec<u32>>())
                    },
                    view=move |id| view! { Earlier(id=id, docs=docs) },
                    key=|id| *id,
                )
                div(class="newest") { (main_body) }
            }
            (cards)
        }
    }
}

#[component(inline_props)]
fn Earlier(id: u32, docs: ReadSignal<Vec<Doc>>) -> View {
    let st = use_context::<St>();
    let d = create_selector(move || docs.with(|v| v.iter().find(|x| x.id == id).cloned()));
    let (who, snip, date) = st.store.with_untracked(|s| {
        let m = &s.msgs[id as usize];
        (m.from.display().to_string(), m.snippet.clone(), m.date)
    });
    let grown = move || {
        let plain = st.plain.get();
        match d.get_clone() {
            Some(doc) => {
                let b = body(doc, plain);
                view! { div(class="grown") { (b) } }
            }
            None => View::new(),
        }
    };
    view! {
        button(
            class="earlier",
            aria-expanded=move || tf(d.with(|d| d.is_some())),
            on:click=move |_| {
                st.expanded.update(|v| {
                    if let Some(i) = v.iter().position(|&x| x == id) {
                        v.remove(i);
                    } else {
                        v.push(id);
                    }
                })
            },
        ) {
            span(class="who", "dir"="auto") { (who) }
            span(class="when") { (move || mail::row_date(date, st.lang.get())) }
            span(class="snip", "dir"="auto") { (snip) }
        }
        (grown)
    }
}

/// The message in its sandboxed frame (no scripts), or its text as paragraphs.
fn body(doc: Doc, plain: bool) -> View {
    if doc.srcdoc.is_empty() || plain {
        let paras: Vec<View> = mail::plain_paras(&doc.plain)
            .into_iter()
            .map(|para| {
                let pieces: Vec<View> = para
                    .pieces
                    .into_iter()
                    .map(|(text, link)| {
                        if link {
                            let href = text.clone();
                            view! { a("href"=href, "target"="_blank", "rel"="noopener noreferrer") { (text) } }
                        } else {
                            view! { span { (text) } }
                        }
                    })
                    .collect();
                let quoted = para.depth > 0;
                let class = quoted.then_some("q");
                let style = quoted.then(|| format!("--d: {}", para.depth));
                view! { p("dir"="auto", class=class, "style"=style) { (pieces) } }
            })
            .collect();
        return view! { div(class="plain") { (paras) } };
    }
    let src = doc.srcdoc.to_string();
    view! {
        div(class="sheet") {
            iframe(
                "title"="HTML",
                "srcdoc"=src,
                "sandbox"="allow-popups allow-popups-to-escape-sandbox",
                "referrerpolicy"="no-referrer",
            )
        }
    }
}

// ---------------------------------------------------------------- attachments

fn attachment_strip(st: St, id: u32, thumbs: Rc<Vec<Option<Rc<ObjUrl>>>>) -> View {
    let o = st.opened(id);
    let cards: Vec<View> =
        (0..o.attachments.len()).map(|k| card(st, o.clone(), k, thumbs.get(k).cloned().flatten())).collect();
    view! {
        div(class="strip", "role"="list", aria-label=move || st.t("attachments")) { (cards) }
    }
}

/// A file name elided in the middle, keeping its extension, only past what the card holds.
fn middle(name: &str, max: usize) -> String {
    let c: Vec<char> = name.chars().collect();
    if c.len() <= max {
        return name.to_string();
    }
    let tail = (max / 2).min(c.len());
    let head = max - tail - 1;
    format!("{}…{}", c[..head].iter().collect::<String>(), c[c.len() - tail..].iter().collect::<String>())
}

fn card(st: St, o: Rc<Opened>, k: usize, thumb: Option<Rc<ObjUrl>>) -> View {
    let p = &o.attachments[k];
    let kind = p.mime.split('/').nth(1).unwrap_or("").to_uppercase();
    let meta = format!("{kind} · {}", mail::size(p.bytes.len()));
    let name = p.name.clone();
    let label = format!("{name}, {meta}");
    let short = middle(&name, 14);
    if let Some(url) = thumb {
        let src = url.0.clone();
        return view! {
            button(
                class="card",
                "role"="listitem",
                aria-label=label,
                on:click=move |_| {
                    st.preview.set(Some(Preview { url: url.clone(), name: name.clone() }));
                    st.previewing.set(Phase::Open);
                },
            ) {
                img(class="thumb", "src"=src, "alt"="")
                span(class="meta") {
                    span(class="fname") { (short) }
                    span(class="ftype") { (meta) }
                }
            }
        };
    }
    let file = icon(file_icon(p.icon()));
    let (o2, o3) = (o.clone(), o.clone());
    view! {
        div(class="card", "role"="listitem", aria-label=label) {
            span(class="thumb") { (file) }
            span(class="meta") {
                span(class="fname", "title"=name) { (short) }
                span(class="ftype") { (meta) }
                span(class="acts") {
                    button(on:click=move |_| {
                        let p = &o2.attachments[k];
                        platform::open(&p.mime, &p.bytes)
                    }) { (move || st.t("attachment-open")) }
                    button(on:click=move |_| {
                        let p = &o3.attachments[k];
                        platform::save(&p.name, &p.mime, &p.bytes)
                    }) { (move || st.t("attachment-save")) }
                }
            }
        }
    }
}

#[component]
pub fn PreviewOverlay() -> View {
    let st = use_context::<St>();
    let Some(p) = st.preview.get_clone_untracked() else { return View::new() };
    let shot = create_node_ref();
    on_mount(move || focus(shot));
    let src = p.url.0.clone();
    let alt = p.name.clone();
    let label = p.name.clone();
    view! {
        div(
            class=move || if st.previewing.get() == Phase::Closing { "scrim closing" } else { "scrim" },
            on:click=move |_| close_preview(st),
        ) {
            div(class="shot", "role"="dialog", aria-modal="true", aria-label=label, "tabindex"="-1", r#ref=shot) {
                img("src"=src, "alt"=alt)
            }
        }
    }
}

// ---------------------------------------------------------------- composer

#[component]
fn Composer() -> View {
    let st = use_context::<St>();
    let Some(d) = st.compose.get_clone_untracked() else { return View::new() };
    let to = create_signal(d.to.clone());
    let cc = create_signal(String::new());
    let subject = create_signal(d.subject.clone());
    let body = create_signal(d.body.clone());
    let invalid = move |entry: &str| st.ta("err-to-invalid", &[("entry", Arg::S(entry))]);
    let to_err = create_selector(move || {
        let e = to.with(|v| mail::check_to(v));
        e.map(|e| match e {
            ToError::Required => st.t("err-to-required"),
            ToError::Invalid(entry) => invalid(&entry),
        })
    });
    let cc_err = create_selector(move || {
        let e = cc.with(|v| if v.trim().is_empty() { None } else { mail::check_to(v) });
        match e {
            Some(ToError::Invalid(entry)) => Some(invalid(&entry)),
            _ => None,
        }
    });
    let subject_err = create_selector(move || {
        subject.with(|v| mail::subject_too_long(v)).then(|| st.t("err-subject-long"))
    });
    let body_err = create_selector(move || body.with(|v| mail::body_too_long(v)).then(|| st.t("err-body-long")));
    let bad = create_selector(move || {
        to_err.with(Option::is_some)
            || cc_err.with(Option::is_some)
            || subject_err.with(Option::is_some)
            || body_err.with(Option::is_some)
    });
    let field = move |e: ReadSignal<Option<String>>, base: &'static str, bad: &'static str| {
        move || if e.with(Option::is_some) { bad } else { base }
    };
    let orig = d.orig;
    let save = move |_| {
        let n = st.drafts.get_untracked() + 1;
        let m = st.store.with_untracked(|s| s.msgs[orig as usize].clone());
        let bytes = mail::draft(
            &m,
            n,
            &to.get_clone_untracked(),
            &cc.get_clone_untracked(),
            &subject.get_clone_untracked(),
            &body.get_clone_untracked(),
        );
        // The web keeps drafts in memory, filed as the desktop builds would name them.
        let file = format!("Drafts/draft-{n}.eml");
        st.store.update(|s| {
            s.add(mail::DRAFTS, file, bytes, &["seen".to_string()]);
        });
        st.drafts.set(n);
        end_compose(st);
    };
    view! {
        form(
            class=move || if st.composing.get() == Phase::Closing { "composer closing" } else { "composer" },
            aria-label=move || st.t("action-reply"),
            on:submit=move |e: web_sys::SubmitEvent| e.prevent_default(),
        ) {
            div(class=field(to_err, "field f-to", "field f-to bad")) {
                label("for"="c-to") { (move || st.t("compose-to")) }
                input(
                    "id"="c-to",
                    bind:value=to,
                    aria-invalid=move || tf(to_err.with(Option::is_some)),
                    aria-describedby="c-to-err",
                )
            }
            div("id"="c-to-err", class="err e-to", "role"="alert") { (move || to_err.get_clone().unwrap_or_default()) }
            div(class=field(subject_err, "field f-subject", "field f-subject bad")) {
                label("for"="c-subject") { (move || st.t("compose-subject")) }
                input(
                    "id"="c-subject",
                    "dir"="auto",
                    bind:value=subject,
                    aria-invalid=move || tf(subject_err.with(Option::is_some)),
                    aria-describedby="c-subject-err",
                )
            }
            div("id"="c-subject-err", class="err e-subject", "role"="alert") {
                (move || subject_err.get_clone().unwrap_or_default())
            }
            textarea(
                class=field(body_err, "f-body", "f-body bad"),
                "dir"="auto",
                aria-label=move || st.t("compose-body"),
                aria-invalid=move || tf(body_err.with(Option::is_some)),
                aria-describedby="c-body-err",
                bind:value=body,
            )
            div("id"="c-body-err", class="err e-body", "role"="alert") { (move || body_err.get_clone().unwrap_or_default()) }
            div(class=field(cc_err, "field f-cc", "field f-cc bad")) {
                label("for"="c-cc") { (move || st.t("compose-cc")) }
                input(
                    "id"="c-cc",
                    bind:value=cc,
                    aria-invalid=move || tf(cc_err.with(Option::is_some)),
                    "title"=move || cc_err.get_clone().unwrap_or_default(),
                )
            }
            button(class="btn b-discard", "type"="button", on:click=move |_| end_compose(st)) { (move || st.t("discard")) }
            button(class="btn b-save", "type"="button", "disabled"=move || bad.get().then_some(""), on:click=save) {
                (move || st.t("save"))
            }
        }
    }
}
