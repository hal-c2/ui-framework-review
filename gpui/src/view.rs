//! The window at SPEC §2's coordinates, as GPUI elements: each region placed absolutely, flex
//! rows and columns inside them. GPUI ends lines with "…" itself (`truncate`), so only the
//! header's "+ n more" measures text, with the window's own text system.
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::v_virtual_list;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{
    App, COMPOSE_MS, EXPAND_MS, Focus, OPEN_MS, OVERLAY_MS, Opened, ROW_H, ROW_MS, ThemePref, View, ease_out,
};
use crate::mail::{self, Row};
use crate::platform;
use crate::rich::{Line, Span as RSpan};
use crate::theme::{Pal, alpha, pal, rgb, sheet, sheet_link, sheet_text};

const SANS: &str = "Noto Sans";
const MONO: &str = "Noto Sans Mono";
const HEADING: [f32; 7] = [14.0, 24.0, 20.0, 17.0, 15.0, 14.0, 13.0];

fn cjk(s: &str) -> bool {
    s.chars().any(|c| matches!(c as u32, 0x3000..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF | 0xFF00..=0xFFEF))
}

/// SemiBold for a heading, but Bold for one with CJK in it: Noto Sans CJK has no 600 weight,
/// and the fallback then takes a serif CJK face.
fn semi(s: &str) -> FontWeight {
    if cjk(s) { FontWeight::BOLD } else { FontWeight::SEMIBOLD }
}

fn ico(name: &str, size: f32, c: Hsla) -> Svg {
    svg().path(format!("icons/{name}.svg")).size(px(size)).flex_none().text_color(c)
}

fn hrow() -> Div {
    div().flex().flex_row().items_center()
}

fn label(s: impl Into<SharedString>, size: f32, c: Hsla) -> Div {
    div().text_size(px(size)).text_color(c).whitespace_nowrap().child(s.into())
}

/// A focus ring: 2 px of accent when `on`.
fn ring<E: Styled>(e: E, on: bool, p: &Pal) -> E {
    if on { e.border_2().border_color(p.accent) } else { e }
}

/// The width `s` takes on one line at `size`.
fn measure(window: &Window, s: &str, size: f32) -> f32 {
    let run = TextRun { len: s.len(), font: font(SANS), color: black(), background_color: None, underline: None, strikethrough: None };
    f32::from(window.text_system().shape_line(s.to_string().into(), px(size), &[run], None).width)
}

/// A line with its search marks on the highlight colour.
fn marked(s: String, marks: &[Range<usize>], mark: Hsla) -> StyledText {
    let mut hl = Vec::new();
    let mut at = 0;
    for r in marks {
        let (a, b) = (r.start.min(s.len()), r.end.min(s.len()));
        if a < at || a >= b || !s.is_char_boundary(a) || !s.is_char_boundary(b) {
            continue;
        }
        hl.push((a..b, HighlightStyle { background_color: Some(mark), ..Default::default() }));
        at = b;
    }
    StyledText::new(s).with_highlights(hl)
}

fn is_url(w: &str) -> bool {
    w.starts_with("http://") || w.starts_with("https://") || w.starts_with("mailto:")
}

/// A message's text runs as one `StyledText`: colours, weights and marks as highlights, code
/// in the monospace family, links clickable.
fn rich_line(id: (&'static str, usize), text: String, hl: Vec<(Range<usize>, HighlightStyle)>, mono: Vec<(Range<usize>, SharedString)>, links: Vec<(Range<usize>, String)>) -> AnyElement {
    let styled = StyledText::new(text).with_highlights(hl).with_font_family_overrides(mono);
    if links.is_empty() {
        return styled.into_any_element();
    }
    let (ranges, urls): (Vec<_>, Vec<_>) = links.into_iter().unzip();
    InteractiveText::new(id, styled)
        .on_click(ranges, move |ix, _window, _cx| {
            if let Some(u) = urls.get(ix) {
                platform::open_url(u);
            }
        })
        .into_any_element()
}

fn html_runs(spans: &[RSpan], heading: bool) -> (String, Vec<(Range<usize>, HighlightStyle)>, Vec<(Range<usize>, SharedString)>, Vec<(Range<usize>, String)>) {
    let (mut text, mut hl, mut mono, mut links) = (String::new(), Vec::new(), Vec::new(), Vec::new());
    for sp in spans {
        if sp.text.is_empty() {
            continue;
        }
        let r = text.len()..text.len() + sp.text.len();
        text.push_str(&sp.text);
        let link = sp.link.is_some();
        let color = sp.color.map(|[r, g, b]| rgb(r, g, b)).unwrap_or(if link { sheet_link() } else { sheet_text() });
        hl.push((
            r.clone(),
            HighlightStyle {
                color: Some(color),
                font_weight: if heading { Some(semi(&sp.text)) } else if sp.bold { Some(FontWeight::BOLD) } else { None },
                font_style: sp.italic.then_some(FontStyle::Italic),
                background_color: sp.bg.map(|[r, g, b]| rgb(r, g, b)),
                underline: link.then_some(UnderlineStyle { thickness: px(1.0), color: Some(color), wavy: false }),
                strikethrough: sp.strike.then_some(StrikethroughStyle { thickness: px(1.0), color: Some(color) }),
                ..Default::default()
            },
        ));
        if sp.code {
            mono.push((r.clone(), SharedString::from(MONO)));
        }
        if let Some(l) = &sp.link {
            links.push((r, l.clone()));
        }
    }
    (text, hl, mono, links)
}

pub fn file_icon(mime: &str, name: &str) -> &'static str {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    if mime.starts_with("image/") {
        "file-image"
    } else if mime == "application/pdf" || ext == "pdf" {
        "file-pdf"
    } else if mime == "text/calendar" || ext == "ics" {
        "file-calendar"
    } else if mime == "text/csv" || matches!(ext.as_str(), "csv" | "xlsx" | "ods") {
        "file-table"
    } else if mime.contains("zip") || ext == "zip" {
        "file-zip"
    } else if mime.starts_with("text/") {
        "file-text"
    } else {
        "file"
    }
}

impl Opened {
    /// Whether nothing shown has a remote image: the newest message, and any expanded one.
    fn remote_none(&self, newest: &View) -> bool {
        newest.remote.is_empty() && self.expanded.keys().all(|m| self.views.get(m).is_none_or(|v| v.remote.is_empty()))
    }
}

impl Render for App {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.now = std::time::Instant::now();
        let vs = window.viewport_size();
        self.win = (f32::from(vs.width), f32::from(vs.height));
        self.sync_theme(window, cx);
        // Frames are asked for only while something moves (SPEC §8).
        if self.animating() {
            window.request_animation_frame();
        }
        if self.anim.as_ref().is_some_and(|a| self.t(a.start, ROW_MS) >= 1.0) {
            self.anim = None;
            self.sizes = None;
        }
        if self.settings.is_some_and(|o| !o.open && self.t(o.at, OVERLAY_MS) >= 1.0) {
            self.settings = None;
        }
        if self.preview.is_some_and(|(_, o)| !o.open && self.t(o.at, OVERLAY_MS) >= 1.0) {
            self.preview = None;
        }
        let p = pal(self.dark());
        div()
            .id("root")
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .bg(p.bg)
            .text_color(p.text)
            .font_family(SANS)
            .text_size(px(14.0))
            .child(self.sidebar(&p, cx))
            .child(div().absolute().left(px(220.0)).top_0().w(px(1.0)).h_full().bg(p.border))
            .child(self.top_bar(&p, cx))
            .child(div().absolute().left(px(221.0)).top(px(56.0)).right_0().h(px(1.0)).bg(p.border))
            .child(self.list(&p, cx))
            .child(div().absolute().left(px(self.list_x())).top(px(57.0)).w(px(1.0)).bottom_0().bg(p.border))
            .child(self.detail(&p, window, cx))
            .children(self.dialog(&p, cx))
            .children(self.preview_layer(cx))
    }
}

impl App {
    /// The list's right edge. The sidebar keeps 220 and the message pane takes what is left;
    /// the list keeps 480 and gives way first, to 360, when the window is narrower than 1280.
    fn list_x(&self) -> f32 {
        220.0 + (self.win.0 - 800.0).clamp(360.0, 480.0)
    }

    /// The message pane's content width: 540 at 1280 wide.
    fn content_w(&self) -> f32 {
        self.win.0 - self.list_x() - 40.0
    }

    /// Below 560 wide the message pane's toolbar keeps only its icons.
    fn compact(&self) -> bool {
        self.win.0 - self.list_x() < 560.0
    }

    fn ring_on(&self, f: Focus) -> bool {
        self.app_focus == f
    }

    fn sidebar(&self, p: &Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let names = ["folder.inbox", "folder.sent", "folder.archive", "folder.drafts"];
        let icons = ["inbox", "sent", "archive", "drafts"];
        let title = t!("app.title").to_string();
        let mut col = div()
            .absolute()
            .left_0()
            .top_0()
            .w(px(220.0))
            .h_full()
            .bg(p.panel)
            .child(
                div()
                    .id("title")
                    .role(Role::Heading)
                    .aria_level(1)
                    .aria_label(title.clone())
                    .absolute()
                    .left(px(20.0))
                    .top_0()
                    .h(px(56.0))
                    .flex()
                    .items_center()
                    .text_size(px(18.0))
                    .font_weight(semi(&title))
                    .child(title),
            );
        for k in 0..4 {
            let sel = self.folder == k;
            let unread = self.counts[k];
            let name = t!(names[k]).to_string();
            let hover = p.hover;
            let b = ring(
                hrow()
                    .id(("folder", k))
                    .role(Role::Button)
                    .aria_label(name.clone())
                    .aria_selected(sel)
                    .absolute()
                    .left(px(8.0))
                    .top(px(72.0 + 40.0 * k as f32))
                    .w(px(204.0))
                    .h(px(40.0))
                    .px(px(12.0))
                    .gap(px(12.0))
                    .rounded(px(8.0))
                    .when(sel, |d| d.bg(p.sel))
                    .when(!sel, |d| d.hover(move |s| s.bg(hover)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.activate(Focus::Folder(k), window, cx)))
                    .child(ico(icons[k], 16.0, p.text))
                    .child(div().flex_1().child(name))
                    .when(unread > 0, |d| d.child(label(mail::group(unread), 12.0, p.muted))),
                self.ring_on(Focus::Folder(k)),
                p,
            );
            col = col.child(b);
        }
        let hover = p.hover;
        let settings = t!("settings").to_string();
        col.child(ring(
            hrow()
                .id("settings")
                .role(Role::Button)
                .aria_label(settings.clone())
                .absolute()
                .left(px(8.0))
                .bottom(px(18.0))
                .w(px(204.0))
                .h(px(36.0))
                .px(px(12.0))
                .gap(px(12.0))
                .rounded(px(8.0))
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.activate(Focus::Settings, window, cx)))
                .child(ico("settings", 16.0, p.text))
                .child(settings),
            self.ring_on(Focus::Settings),
            p,
        ))
    }

    fn top_bar(&self, p: &Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = self.dark();
        let hover = p.hover;
        div()
            .absolute()
            .left(px(221.0))
            .top_0()
            .right_0()
            .h(px(56.0))
            .child(
                div()
                    .absolute()
                    .left(px(15.0))
                    .top(px(12.0))
                    .w(px(400.0))
                    .h(px(32.0))
                    .rounded(px(6.0))
                    .border_1()
                    .border_color(if self.app_focus == Focus::Search { p.accent } else { p.border })
                    .bg(p.bg)
                    .child(div().absolute().left(px(10.0)).top(px(7.0)).child(ico("search", 16.0, p.muted)))
                    .child(
                        div()
                            .absolute()
                            .left(px(32.0))
                            .right(px(8.0))
                            .top_0()
                            .bottom_0()
                            .flex()
                            .items_center()
                            .child(Input::new(&self.search_input).appearance(false).aria_label(t!("search.placeholder").to_string())),
                    ),
            )
            .child(ring(
                div()
                    .id("theme")
                    .role(Role::Button)
                    .aria_label(t!(if dark { "light" } else { "dark" }).to_string())
                    .absolute()
                    .right(px(22.0))
                    .top(px(12.0))
                    .size(px(32.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.activate(Focus::Theme, window, cx)))
                    .child(ico(if dark { "sun" } else { "moon" }, 16.0, p.text)),
                self.ring_on(Focus::Theme),
                p,
            ))
    }

    fn list(&mut self, p: &Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let n = self.rows.len();
        let count = if n == 1 { t!("count.one").to_string() } else { t!("count.other", n = mail::group(n)).to_string() };
        let order = if self.query.is_empty() { t!("order.newest") } else { t!("order.relevance") };
        let header = hrow()
            .h(px(31.0))
            .pl(px(15.0))
            .pr(px(16.0))
            .child(label(count.clone(), 12.0, p.muted))
            .child(div().flex_1())
            .child(label(order.to_string(), 12.0, p.muted));
        let ghost = self.ghost();
        let body: AnyElement = match &self.store {
            None => div().pt(px(24.0)).flex().justify_center().text_color(p.muted).child("…").into_any_element(),
            Some(_) if n == 0 && ghost.is_none() => div().pt(px(24.0)).flex().justify_center().text_color(p.muted).child(t!("empty").to_string()).into_any_element(),
            Some(_) => {
                let items = n + usize::from(ghost.is_some());
                // Row heights change only while an archived row closes its gap.
                let lw = px(self.list_x() - 221.0);
                let sizes = match (&self.sizes, ghost) {
                    (Some((k, s)), None) if *k == items && s.first().is_none_or(|z| z.width == lw) => s.clone(),
                    _ => {
                        let mut v = vec![size(lw, px(ROW_H)); items];
                        if let Some((at, h, _)) = ghost {
                            v[at] = size(lw, px(h));
                        }
                        let v = Rc::new(v);
                        self.sizes = ghost.is_none().then(|| (items, v.clone()));
                        v
                    }
                };
                v_virtual_list(cx.entity().clone(), "rows", sizes, |this, range, _window, cx| {
                    let p = pal(this.dark());
                    range.map(|i| this.item(i, &p, cx)).collect::<Vec<_>>()
                })
                .track_scroll(&self.list)
                .size_full()
                .into_any_element()
            }
        };
        div()
            .absolute()
            .left(px(221.0))
            .top(px(57.0))
            .w(px(self.list_x() - 221.0))
            .bottom_0()
            .flex()
            .flex_col()
            .child(header)
            .child(ring(
                div().id("list").role(Role::List).aria_label(t!("list").to_string()).flex_1().min_h_0().w_full().overflow_hidden().child(body),
                self.ring_on(Focus::List),
                p,
            ))
    }

    /// The archived row while it leaves: where it stood, its height now, and its opacity.
    fn ghost(&self) -> Option<(usize, f32, f32)> {
        let a = self.anim.as_ref()?;
        let t = self.t(a.start, ROW_MS);
        if t >= 1.0 {
            return None;
        }
        let e = ease_out(t);
        // Reduced motion: the row keeps its height and fades, then goes.
        let h = if self.reduce { ROW_H } else { ROW_H * (1.0 - e) };
        let fade = if self.reduce { 1.0 - t } else { 1.0 - e };
        Some((a.at.min(self.rows.len()), h, fade))
    }

    /// The `i`th item of the virtual list: a row, or the archived row closing its gap.
    fn item(&self, i: usize, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let ghost = self.ghost();
        if let Some((at, h, fade)) = ghost
            && i == at
            && let Some(a) = &self.anim
        {
            return div().h(px(h)).overflow_hidden().child(self.row(&a.ghost.clone(), p, fade, false, usize::MAX, cx)).into_any_element();
        }
        let k = if ghost.is_some_and(|(at, _, _)| i > at) { i - 1 } else { i };
        let Some(r) = self.rows.get(k) else { return div().into_any_element() };
        self.row(r, p, 1.0, self.selected == Some(r.conv), k, cx)
    }

    fn row(&self, row: &Row, p: &Pal, a: f32, selected: bool, pos: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(s) = &self.store else { return div().into_any_element() };
        let m = &s.msgs[row.newest];
        let unread = s.row_unread(row, self.folder);
        let [r, g, b] = mail::avatar_rgb(&m.from.addr);
        let date = mail::row_date(m.date, self.ja);
        let n = s.convs[row.conv].msgs.len();
        let sender = m.from.shown().to_string();
        let smarks = self.query.marks(&sender);
        let srtl = mail::is_rtl(&sender);
        let subject = mail::strip_prefix(&m.subject).to_string();
        let jmarks = self.query.marks(&subject);
        let jrtl = mail::is_rtl(&subject);
        let snippet = m.snippet.clone();
        let nrtl = mail::is_rtl(&snippet);
        let starred = s.row_starred(row, self.folder);
        let clip = s.row_attachment(row);
        let aria = format!("{}, {}, {}{}", sender, subject, date, if unread { format!(", {}", t!("unread")) } else { String::new() });
        let line1 = hrow()
            .h(px(20.0))
            .when(srtl, |d| d.child(div().flex_1()))
            .child(div().min_w_0().truncate().when(unread, |d| d.font_weight(FontWeight::BOLD)).child(marked(sender, &smarks, p.mark)))
            .when(n > 1, |d| d.child(label(format!("({n})"), 12.0, p.muted).ml(px(6.0))))
            .when(!srtl, |d| d.child(div().flex_1()))
            .child(label(date, 12.0, p.muted).ml(px(12.0)).flex_none());
        let line2 = hrow()
            .h(px(20.0))
            .when(jrtl, |d| d.child(div().flex_1()))
            .child(div().min_w_0().truncate().child(marked(subject, &jmarks, p.mark)))
            .when(!jrtl, |d| d.child(div().flex_1()))
            .when(clip, |d| d.child(ico("paperclip", 16.0, p.muted).ml(px(4.0))))
            .when(starred, |d| d.child(ico("star-filled", 16.0, p.star).ml(px(4.0))));
        let line3 = div().h(px(20.0)).flex().items_center().text_size(px(12.0)).text_color(p.muted).child(div().w_full().truncate().when(nrtl, |d| d.text_right()).child(snippet));
        let conv = row.conv;
        let hover = p.hover;
        let live = a >= 1.0;
        div()
            .id(("row", conv))
            .role(Role::ListItem)
            .aria_label(aria)
            .aria_selected(selected)
            .when(pos != usize::MAX, |d| d.aria_position_in_set(pos + 1).aria_size_of_set(self.rows.len()))
            .relative()
            .w_full()
            .h(px(ROW_H))
            .flex_none()
            .opacity(a)
            .when(selected, |d| d.bg(p.sel))
            .when(!selected && live, |d| d.hover(move |s| s.bg(hover)))
            .when(live, |d| d.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open(conv, window, cx))))
            .when(unread, |d| d.child(div().absolute().left_0().top_0().w(px(3.0)).h_full().bg(p.accent)))
            .child(
                div()
                    .absolute()
                    .left(px(15.0))
                    .top(px(20.0))
                    .size(px(32.0))
                    .rounded_full()
                    .bg(rgb(r, g, b))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(white())
                    .child(mail::initials(&m.from)),
            )
            .child(div().absolute().left(px(59.0)).top(px(6.0)).w(px(self.list_x() - 221.0 - 75.0)).flex().flex_col().child(line1).child(line2).child(line3))
            .into_any_element()
    }

    fn detail(&self, p: &Pal, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pane = div().absolute().left(px(self.list_x() + 1.0)).top(px(57.0)).right_0().bottom_0().flex().flex_col().overflow_hidden();
        // The composer slides in over the message; closing it brings the message back with a
        // fade (SPEC §7).
        let cp = self.comp_at.map_or(1.0, |a| self.t(a, COMPOSE_MS));
        if self.composer.is_some() {
            return pane.child(self.composer_view(p, cp, window, cx));
        }
        let Some(o) = &self.opened else {
            return pane
                .child(self.toolbar(p, cx))
                .child(div().flex_1().flex().items_center().justify_center().text_color(p.muted).child(t!("select").to_string()));
        };
        let Some(s) = &self.store else { return pane };
        let newest = o.newest();
        let m = &s.msgs[newest];
        let Some(v) = o.views.get(&newest) else { return pane };
        let mut col = div().size_full().flex().flex_col().child(self.toolbar(p, cx)).child(self.header(m, p, window));
        if !o.remote_none(v) && !o.load_images {
            let hover = p.hover;
            col = col.child(
                hrow()
                    .h(px(36.0))
                    .w_full()
                    .flex_none()
                    .bg(p.bar)
                    .pl(px(19.0))
                    .pr(px(18.0))
                    .text_size(px(13.0))
                    .child(div().flex_1().child(t!("remote.blocked").to_string()))
                    .child(
                        div()
                            .id("load")
                            .role(Role::Button)
                            .aria_label(t!("remote.load").to_string())
                            .w(px(124.0))
                            .h(px(28.0))
                            .rounded(px(6.0))
                            .bg(p.chip)
                            .hover(move |s| s.bg(hover))
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                                this.load_images(cx);
                                cx.notify();
                            }))
                            .child(t!("remote.load").to_string()),
                    ),
            );
        }
        let mut body = div().w(px(self.content_w())).flex().flex_col();
        for &t in &o.thread[..o.thread.len() - 1] {
            body = body.child(self.earlier(s, o, t, p, cx));
        }
        body = body.child(div().h(px(8.0))).child(self.message_body(v, o, p, ("newest", newest))).child(div().h(px(16.0)));
        col = col.child(ring(
            div().id("message").flex_1().min_h_0().pl(px(19.0)).pr(px(8.0)).overflow_y_scroll().child(body),
            self.ring_on(Focus::Message),
            p,
        ));
        if !v.body.attachments.is_empty() {
            col = col.child(self.strip(v, p, cx));
        }
        // A newly opened message fades in (120 ms), as does the message after the composer.
        let fade = (1.0 - self.t(o.at, OPEN_MS)).max(1.0 - cp);
        pane.child(col.opacity(1.0 - fade))
    }

    fn toolbar(&self, p: &Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let starred = self.starred();
        let plain = self.opened.as_ref().is_some_and(|o| o.plain);
        let mut bar = hrow().mt(px(7.0)).h(px(28.0)).flex_none().pl(px(11.0)).pr(px(20.0));
        let compact = self.compact();
        let tools: [(f32, &str, Option<String>, String); 4] = [
            (80.0, "reply", Some(t!("action.reply").to_string()), t!("action.reply").to_string()),
            (88.0, "archive", Some(t!("action.archive").to_string()), t!("action.archive").to_string()),
            (48.0, if starred { "star-filled" } else { "star" }, None, t!(if starred { "action.unstar" } else { "action.star" }).to_string()),
            (80.0, "mail", None, t!("action.unread").to_string()),
        ];
        for (k, (w, icon, text, aria)) in tools.into_iter().enumerate() {
            let (w, text) = if compact { (40.0, None) } else { (w, text) };
            let enabled = self.tool_enabled(k);
            let col = if enabled { p.text } else { alpha(p.muted, 0.6) };
            let icol = if icon == "star-filled" && enabled { p.star } else { col };
            let hover = p.hover;
            let b = hrow()
                .id(("tool", k))
                .role(Role::Button)
                .aria_label(aria)
                .w(px(w))
                .h(px(28.0))
                .justify_center()
                .gap(px(6.0))
                .rounded(px(6.0))
                .ml(px(if k == 0 { 0.0 } else if k == 3 { 8.0 } else { 4.0 }))
                .text_size(px(13.0))
                .text_color(col)
                .child(ico(icon, 16.0, icol))
                .when_some(text, |d, t| d.child(t))
                .when(enabled, |d| {
                    d.hover(move |s| s.bg(hover)).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.activate(Focus::Tool(k), window, cx)))
                });
            bar = bar.child(ring(b, self.ring_on(Focus::Tool(k)), p));
        }
        bar = bar.child(div().flex_1());
        let html_on = self.tool_enabled(4);
        for (k, is_plain) in [(4, false), (5, true)] {
            let on = html_on && plain == is_plain;
            let col = if html_on { p.text } else { alpha(p.muted, 0.6) };
            let l = t!(if is_plain { "view.plain" } else { "view.html" }).to_string();
            let focused = self.ring_on(Focus::Tool(k));
            let b = div()
                .id(("tool", k))
                .role(Role::Tab)
                .aria_label(l.clone())
                .aria_selected(on)
                .w(px(64.0))
                .h(px(28.0))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(13.0))
                .text_color(col)
                .bg(if on { p.sel } else { p.chip })
                .border_color(if focused { p.accent } else { p.border })
                .map(|d| if focused { d.border_2() } else { d.border_1() })
                .map(|d| if is_plain { d.rounded_r(px(6.0)) } else { d.rounded_l(px(6.0)) })
                .when(html_on, |d| d.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.activate(Focus::Tool(k), window, cx))))
                .child(l);
            bar = bar.child(b);
        }
        bar
    }

    fn header(&self, m: &mail::Msg, p: &Pal, window: &Window) -> impl IntoElement {
        let w = self.content_w();
        let date = mail::long_date(m.date, self.ja);
        let from = if m.from.name.is_empty() { m.from.addr.clone() } else { format!("{} <{}>", m.from.name, m.from.addr) };
        let mut col = div()
            .h(px(96.0))
            .mt(px(8.0))
            .flex_none()
            .pl(px(19.0))
            .pr(px(20.0))
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .id("subject")
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(m.subject.clone())
                    .w(px(w))
                    .text_size(px(20.0))
                    .line_height(px(28.0))
                    .font_weight(semi(&m.subject))
                    .child(m.subject.clone()),
            )
            .child(
                // 18 px lines: GPUI's default line height for 13 px text overflows the 96 px
                // header (SPEC §4) and clipped the Cc line.
                hrow()
                    .mt(px(2.0))
                    .h(px(18.0))
                    .line_height(px(18.0))
                    .child(div().min_w_0().flex_1().truncate().text_size(px(13.0)).child(from))
                    .child(label(date, 12.0, p.muted).ml(px(12.0)).flex_none()),
            );
        for (l, list) in [(t!("header.to"), &m.to), (t!("header.cc"), &m.cc)] {
            if !list.is_empty() {
                col = col.child(label(people_line(window, &l, list, w), 13.0, p.muted).h(px(18.0)).line_height(px(18.0)));
            }
        }
        col
    }

    /// An earlier message of the thread: a 36 px row that expands in place (SPEC §4, §7).
    fn earlier(&self, s: &mail::Store, o: &Opened, t: usize, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let m = &s.msgs[t];
        let hover = p.hover;
        let head = hrow()
            .id(("earlier", t))
            .role(Role::Button)
            .aria_label(format!("{}, {}", m.from.shown(), mail::row_date(m.date, self.ja)))
            .aria_expanded(o.expanded.contains_key(&t))
            .h(px(36.0))
            .flex_none()
            .w_full()
            .px(px(8.0))
            .border_b_1()
            .border_color(p.border)
            .rounded(px(4.0))
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                this.expand(t, cx);
                cx.notify();
            }))
            .child(div().flex_none().max_w(px(180.0)).truncate().text_size(px(13.0)).font_weight(FontWeight::BOLD).child(m.from.shown().to_string()))
            .child(label("·", 12.0, p.muted).mx(px(7.0)))
            .child(label(mail::row_date(m.date, self.ja), 12.0, p.muted).flex_none())
            .child(label("·", 12.0, p.muted).mx(px(6.0)))
            .child(div().min_w_0().flex_1().truncate().text_size(px(12.0)).text_color(p.muted).child(m.snippet.clone()));
        let (Some(at), Some(v)) = (o.expanded.get(&t), o.views.get(&t)) else { return head.into_any_element() };
        let pr = self.t(*at, EXPAND_MS);
        let content = div().w(px(self.content_w())).flex_none().flex().flex_col().child(div().h(px(8.0))).child(self.message_body(v, o, p, ("earlier-body", t))).child(div().h(px(12.0)));
        let body = match o.heights.get(&t) {
            // Done: laid out at its own height.
            Some(_) if pr >= 1.0 => content.into_any_element(),
            // Reduced motion: no growing, only the fade.
            Some(_) if self.reduce => content.opacity(pr).into_any_element(),
            // Growing: a window onto the content, which was measured when first laid out.
            Some(&h) => div().h(px(h * ease_out(pr))).overflow_hidden().child(content).into_any_element(),
            None => {
                let weak = cx.entity().downgrade();
                div()
                    .h(px(0.0))
                    .overflow_hidden()
                    .on_children_prepainted(move |bounds, _window, cx| {
                        if let Some(b) = bounds.first() {
                            let h = f32::from(b.size.height);
                            let _ = weak.update(cx, |this, cx| {
                                if let Some(o) = &mut this.opened
                                    && !o.heights.contains_key(&t)
                                {
                                    o.heights.insert(t, h);
                                    cx.notify();
                                }
                            });
                        }
                    })
                    .child(content)
                    .into_any_element()
            }
        };
        div().flex().flex_col().child(head).child(body).into_any_element()
    }

    /// The message's body: the sanitised HTML on a white sheet, or the plain text.
    fn message_body(&self, v: &View, o: &Opened, p: &Pal, id: (&'static str, usize)) -> AnyElement {
        if o.plain || v.html.is_empty() {
            return plain(v, p, id.1);
        }
        let max = self.content_w() - 32.0 - 2.0;
        let mut col = div().w_full().p(px(16.0)).bg(sheet()).border_1().border_color(p.sheet_edge).rounded(px(4.0)).text_color(sheet_text()).flex().flex_col();
        for (k, line) in v.html.iter().enumerate() {
            col = col.child(match line {
                Line::Gap => div().h(px(10.0)).into_any_element(),
                Line::Text { level, rtl, spans } => {
                    let size = HEADING[(*level as usize).min(6)];
                    let heading = *level > 0;
                    let (text, hl, mono, links) = html_runs(spans, heading);
                    div()
                        .w_full()
                        .text_size(px(size))
                        .line_height(px((size * 1.45).round()))
                        // GPUI shapes right-to-left text but starts every line at the left.
                        .when(*rtl, |d| d.text_right())
                        .when(heading, |d| d.mb(px(4.0)))
                        .child(rich_line((id.0, id.1 * 100_000 + k), text, hl, mono, links))
                        .into_any_element()
                }
                Line::Image { src, w, h, alt } => {
                    let found = if let Some(cid) = src.strip_prefix("cid:") {
                        v.cid.get(cid)
                    } else if o.load_images && (src.starts_with("http://") || src.starts_with("https://")) {
                        self.remote.get(src)
                    } else {
                        None
                    };
                    match found {
                        Some(i) => {
                            let (iw, ih) = if *w > 0.0 && *h > 0.0 { (*w, *h) } else if *w > 0.0 { (*w, *w * i.h / i.w) } else { (i.w, i.h) };
                            let s = (max / iw).min(1.0);
                            gpui_kit::img(i.image.clone()).w(px(iw * s)).h(px(ih * s)).object_fit(ObjectFit::Fill).into_any_element()
                        }
                        None => {
                            let (bw, bh) = if *w > 0.0 && *h > 0.0 { (*w, *h) } else { (120.0, 60.0) };
                            let s = (max / bw).min(1.0);
                            div()
                                .w(px(bw * s))
                                .h(px(bh * s))
                                .border_1()
                                .border_color(rgb(200, 200, 200))
                                .flex()
                                .items_center()
                                .justify_center()
                                .px(px(4.0))
                                .child(div().min_w_0().truncate().text_size(px(12.0)).text_color(rgb(120, 120, 120)).child(alt.clone()))
                                .into_any_element()
                        }
                    }
                }
            });
        }
        col.into_any_element()
    }

    fn strip(&self, v: &View, p: &Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let mut cards = hrow().pl(px(3.0)).gap(px(8.0));
        for (k, a) in v.body.attachments.iter().enumerate() {
            let image = v.att[k].is_some();
            let pv = match &v.att[k] {
                Some(i) => gpui_kit::img(i.image.clone()).size(px(48.0)).rounded(px(4.0)).into_any_element(),
                None => div().size(px(48.0)).rounded(px(4.0)).bg(p.chip).flex().items_center().justify_center().child(ico(file_icon(&a.mime, &a.name), 16.0, p.text)).into_any_element(),
            };
            let kind = a.name.rsplit_once('.').map(|(_, e)| e.to_uppercase()).unwrap_or_else(|| a.mime.clone());
            let hover = p.hover;
            let small = |l: String, open: bool| {
                div()
                    .id(("file", k * 2 + usize::from(open)))
                    .role(Role::Button)
                    .aria_label(l.clone())
                    .w(px(42.0))
                    .h(px(20.0))
                    .rounded(px(4.0))
                    .bg(p.chip)
                    .hover(move |s| s.bg(hover))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(11.0))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _window, _cx| this.save_file(k, open)))
                    .child(l)
            };
            let mut info = div()
                .pt(px(9.0))
                .w(px(160.0 - 12.0 - 48.0 - 8.0 - 8.0))
                .flex()
                .flex_col()
                .child(div().h(px(18.0)).text_size(px(12.0)).whitespace_nowrap().overflow_hidden().text_ellipsis_middle().child(a.name.clone()))
                .child(label(format!("{kind} · {}", mail::size(a.size)), 11.0, p.muted).h(px(18.0)));
            if !image {
                info = info.child(hrow().gap(px(4.0)).child(small(t!("attachment.open").to_string(), true)).child(small(t!("attachment.save").to_string(), false)));
            }
            let focused = self.ring_on(Focus::Attach(k));
            cards = cards.child(
                hrow()
                    .id(("attach", k))
                    .role(if image { Role::Button } else { Role::Group })
                    .aria_label(a.name.clone())
                    .w(px(160.0))
                    .h(px(72.0))
                    .flex_none()
                    .pl(px(12.0))
                    .gap(px(8.0))
                    .rounded(px(6.0))
                    .bg(p.bg)
                    .border_color(if focused { p.accent } else { p.border })
                    .map(|d| if focused { d.border_2() } else { d.border_1() })
                    .when(image, |d| {
                        d.hover(move |s| s.bg(hover)).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.activate(Focus::Attach(k), window, cx)))
                    })
                    .child(pv)
                    .child(info),
            );
        }
        div()
            .h(px(96.0))
            .flex_none()
            .w_full()
            .bg(p.panel)
            .border_t_1()
            .border_color(p.border)
            .pt(px(7.0))
            .child(div().id("strip").h(px(84.0)).w_full().overflow_x_scroll().child(cards))
    }

    fn composer_view(&self, p: &Pal, cp: f32, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(c) = &self.composer else { return div() };
        let dy = if self.reduce { 0.0 } else { (1.0 - ease_out(cp)) * 24.0 };
        let check = self.check(cx);
        let (to_err, cc_err) = check.as_ref().map_or((None, None), |k| (k.to.clone(), k.cc.clone()));
        let subj_err = check.as_ref().is_some_and(|k| !k.subject).then(|| t!("err.subject.long").to_string());
        let body_err = check.as_ref().is_some_and(|k| !k.body).then(|| t!("err.body.long").to_string());
        let valid = check.as_ref().is_some_and(|k| k.ok());
        // The fields take the pane's content width, and the body takes the height the fields,
        // their error lines and the buttons leave: 508 at 800 high.
        let (cw, body_h) = (self.content_w(), self.win.1 - 292.0);
        let field = |name: String, input: Input, focused: bool, h: f32, err: bool| {
            div()
                .relative()
                .w(px(cw))
                .h(px(h))
                .flex_none()
                .rounded(px(6.0))
                .border_1()
                .border_color(if err { p.error } else if focused { p.accent } else { p.border })
                .bg(p.bg)
                .child(div().absolute().left(px(10.0)).top_0().bottom_0().flex().items_center().text_size(px(13.0)).text_color(p.muted).child(name.clone()))
                .child(div().absolute().left(px(72.0)).right(px(8.0)).top_0().bottom_0().flex().items_center().child(input.appearance(false).aria_label(name)))
        };
        let err_text = |e: &Option<String>, h: f32, top: f32| {
            div().h(px(h)).flex_none().pt(px(top)).text_size(px(12.0)).text_color(p.error).when_some(e.clone(), |d, e| d.child(e))
        };
        let focused = |h: FocusHandle| h.is_focused(window);
        let button = |id: &'static str, l: String, accent: bool, enabled: bool| {
            let hover = p.hover;
            div()
                .id(id)
                .role(Role::Button)
                .aria_label(l.clone())
                .w(px(100.0))
                .h(px(32.0))
                .rounded(px(6.0))
                .flex()
                .items_center()
                .justify_center()
                .text_color(if accent { p.on_accent } else { p.text })
                .bg(if accent { p.accent } else { p.chip })
                .when(!accent && enabled, |d| d.hover(move |s| s.bg(hover)))
                .child(l)
        };
        let body_focused = focused(c.body.read(cx).focus_handle(cx).clone());
        let main = div()
            .size_full()
            .pl(px(19.0))
            .pt(px(64.0 - 57.0 + dy))
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(field(t!("compose.cc").to_string(), Input::new(&c.cc), focused(c.cc.read(cx).focus_handle(cx).clone()), 32.0, cc_err.is_some()))
            .child(err_text(&cc_err, 16.0, 3.0))
            .child(field(t!("compose.to").to_string(), Input::new(&c.to), focused(c.to.read(cx).focus_handle(cx).clone()), 36.0, to_err.is_some()))
            .child(err_text(&to_err, 28.0, 3.0))
            .child(field(t!("compose.subject").to_string(), Input::new(&c.subject), focused(c.subject.read(cx).focus_handle(cx).clone()), 36.0, subj_err.is_some()))
            .child(err_text(&subj_err, 16.0, 3.0))
            .child(
                div()
                    .w(px(cw))
                    .h(px(body_h))
                    .flex_none()
                    .rounded(px(4.0))
                    .border_1()
                    .border_color(if body_err.is_some() { p.error } else if body_focused { p.accent } else { p.border })
                    .bg(p.bg)
                    .px(px(10.0))
                    .py(px(8.0))
                    .child(Textarea::new(&c.body).appearance(false).h_full().aria_label(t!("compose.body").to_string())),
            )
            .child(err_text(&body_err, 16.0, 8.0))
            .child(
                hrow()
                    .pl(px(cw - 220.0))
                    .gap(px(6.0))
                    .child(button("discard", t!("discard").to_string(), false, true).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.close_composer(window, cx);
                        cx.notify();
                    })))
                    .child(button("save", t!("save").to_string(), valid, valid).when(valid, |d| {
                        d.on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.save_draft(window, cx);
                            cx.notify();
                        }))
                    })),
            );
        main.opacity(cp)
    }

    fn dialog(&self, p: &Pal, cx: &mut Context<Self>) -> Option<AnyElement> {
        let o = self.settings?;
        let t = self.t(o.at, OVERLAY_MS);
        let a = if o.open { t } else { 1.0 - t };
        if a <= 0.0 {
            return None;
        }
        let c = move |c: Hsla| alpha(c, a);
        let hover = c(p.hover);
        let radio = |k: usize, on: bool, l: String, x: f32, y: f32| {
            ring(
                hrow()
                    .id(("dialog", k))
                    .role(Role::RadioButton)
                    .aria_label(l.clone())
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(96.0))
                    .h(px(24.0))
                    .pl(px(6.0))
                    .gap(px(8.0))
                    .rounded(px(4.0))
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.app_focus = Focus::Dialog(k);
                        this.activate(Focus::Dialog(k), window, cx);
                    }))
                    .child(
                        div()
                            .size(px(14.0))
                            .rounded_full()
                            .border_1()
                            .border_color(c(p.muted))
                            .bg(c(p.bg))
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(on, |d| d.child(div().size(px(6.0)).rounded_full().bg(c(p.accent)))),
                    )
                    .child(div().whitespace_nowrap().child(l)),
                self.ring_on(Focus::Dialog(k)),
                p,
            )
        };
        let title = t!("settings").to_string();
        let mut boxed = div()
            .id("settings-dialog")
            .role(Role::Dialog)
            .aria_label(title.clone())
            .relative()
            .bg(c(p.panel))
            .border_1()
            .border_color(c(p.border))
            .rounded(px(8.0))
            .text_color(c(p.text))
            .shadow(vec![BoxShadow { color: hsla(0.0, 0.0, 0.0, 0.25 * a), offset: point(px(0.0), px(8.0)), blur_radius: px(24.0), spread_radius: px(0.0), inset: false }])
            .child(div().absolute().left(px(24.0)).top(px(20.0)).text_size(px(18.0)).font_weight(semi(&title)).child(title))
            .child(label(t!("language").to_string(), 12.0, c(p.muted)).absolute().left(px(24.0)).top(px(62.0)))
            .child(radio(0, !self.ja, "English".into(), 12.0, 84.0))
            .child(radio(1, self.ja, "日本語".into(), 112.0, 84.0))
            .child(label(t!("theme").to_string(), 12.0, c(p.muted)).absolute().left(px(24.0)).top(px(134.0)));
        for (k, (pref, key)) in [(ThemePref::Light, "light"), (ThemePref::Dark, "dark"), (ThemePref::System, "system")].into_iter().enumerate() {
            boxed = boxed.child(radio(2 + k, self.pref == pref, t!(key).to_string(), 12.0 + 100.0 * k as f32, 156.0));
        }
        let on = self.reduce;
        boxed = boxed
            .child(ring(
                hrow()
                    .id(("dialog", 5usize))
                    .role(Role::CheckBox)
                    .aria_label(t!("reduce").to_string())
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .absolute()
                    .left(px(12.0))
                    .top(px(228.0))
                    .w(px(140.0))
                    .h(px(24.0))
                    .pl(px(6.0))
                    .gap(px(8.0))
                    .rounded(px(4.0))
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.app_focus = Focus::Dialog(5);
                        this.activate(Focus::Dialog(5), window, cx);
                    }))
                    .child(
                        div()
                            .size(px(14.0))
                            .rounded(px(3.0))
                            .border_1()
                            .border_color(c(p.muted))
                            .bg(c(p.bg))
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(on, |d| d.child(div().size(px(8.0)).bg(c(p.accent)))),
                    )
                    .child(div().whitespace_nowrap().child(t!("reduce").to_string())),
                self.ring_on(Focus::Dialog(5)),
                p,
            ))
            .child(ring(
                div()
                    .id(("dialog", 6usize))
                    .role(Role::Button)
                    .aria_label(t!("close").to_string())
                    .absolute()
                    .left(px(370.0))
                    .top(px(312.0))
                    .w(px(100.0))
                    .h(px(32.0))
                    .rounded(px(6.0))
                    .bg(c(p.chip))
                    .hover(move |s| s.bg(hover))
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                        this.close_settings();
                        cx.notify();
                    }))
                    .child(t!("close").to_string()),
                self.ring_on(Focus::Dialog(6)),
                p,
            ));
        // GPUI has no transform for a subtree, so the dialog grows its box from 96 % (SPEC §7).
        let s = if self.reduce { 1.0 } else { 0.96 + 0.04 * a };
        let layer = div()
            .id("scrim")
            .absolute()
            .inset_0()
            .bg(hsla(0.0, 0.0, 0.0, 110.0 / 255.0 * a))
            .flex()
            .items_center()
            .justify_center()
            .child(boxed.w(px(480.0 * s)).h(px(360.0 * s)));
        // While it closes the dialog takes no input: the next click reaches the window.
        Some(if o.open { layer.occlude().into_any_element() } else { layer.into_any_element() })
    }

    fn preview_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (k, o) = self.preview?;
        let t = self.t(o.at, OVERLAY_MS);
        let a = if o.open { t } else { 1.0 - t };
        if a <= 0.0 {
            return None;
        }
        let op = self.opened.as_ref()?;
        let i = op.views.get(&op.newest())?.att.get(k)?.as_ref()?;
        let fit = (1024.0 / i.w).min(640.0 / i.h).min(1.0);
        let s = if self.reduce { 1.0 } else { 0.96 + 0.04 * a };
        let pic = gpui_kit::img(i.image.clone()).w(px(i.w * fit * s)).h(px(i.h * fit * s)).opacity(a);
        let layer = div()
            .id("preview")
            .role(Role::Dialog)
            .aria_label(t!("preview").to_string())
            .absolute()
            .inset_0()
            .bg(hsla(0.0, 0.0, 0.0, 170.0 / 255.0 * a))
            .flex()
            .items_center()
            .justify_center()
            .child(pic);
        Some(if o.open {
            layer
                .occlude()
                .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                    this.close_preview();
                    cx.notify();
                }))
                .into_any_element()
        } else {
            layer.into_any_element()
        })
    }
}

/// Plain text: quote bars and indent per depth, quoted lines muted, URLs as links.
fn plain(v: &View, p: &Pal, id: usize) -> AnyElement {
    let lh = 20.0;
    let mut col = div().w_full().flex().flex_col().text_size(px(14.0)).line_height(px(lh));
    for (k, (depth, line, rtl)) in v.plain.iter().enumerate() {
        if line.trim().is_empty() {
            col = col.child(div().h(px((lh * 0.6f32).round())));
            continue;
        }
        let c = if *depth > 0 { p.muted } else { p.text };
        let (mut hl, mut links) = (Vec::new(), Vec::new());
        let mut at = 0;
        for word in line.split_inclusive(char::is_whitespace) {
            let w = word.trim_end();
            if is_url(w) {
                let url = w.trim_end_matches(['.', ',', ')', '>']);
                let r = at..at + url.len();
                hl.push((r.clone(), HighlightStyle { color: Some(p.accent), underline: Some(UnderlineStyle { thickness: px(1.0), color: Some(p.accent), wavy: false }), ..Default::default() }));
                links.push((r, url.to_string()));
            }
            at += word.len();
        }
        let mut r = div().w_full().flex().flex_row().text_color(c);
        for _ in 0..*depth {
            r = r.child(div().ml(px(3.0)).mr(px(7.0)).w(px(2.0)).flex_none().bg(p.border));
        }
        // Every line of a right-to-left paragraph ends at the right: GPUI shapes right-to-left text
        // (bidi inside the line) but starts each line at the left.
        col = col.child(r.child(div().flex_1().min_w_0().when(*rtl, |d| d.text_right()).child(rich_line(("plain", id * 100_000 + k), line.clone(), hl, Vec::new(), links))));
    }
    col.into_any_element()
}

/// Names that fit one line, then "+ n more".
fn people_line(window: &Window, l: &str, people: &[mail::Person], width: f32) -> String {
    let full = |k: usize| {
        let names: Vec<&str> = people[..k].iter().map(|x| x.shown()).collect();
        let more = if k < people.len() { format!(" {}", t!("more", n = people.len() - k)) } else { String::new() };
        format!("{l}: {}{more}", names.join(", "))
    };
    let mut k = people.len();
    loop {
        let s = full(k);
        if measure(window, &s, 13.0) <= width || k <= 1 {
            return s;
        }
        k -= 1;
    }
}
