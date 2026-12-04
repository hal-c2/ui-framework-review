//! The window at SPEC §2's coordinates, as Iced widgets: fixed-width rows and columns for the
//! panes, `stack` and `pin` where things sit on top of each other (the composer, the dialog).
//! Iced has no ellipsis, so lines that must end in "…" are measured with its own paragraph
//! type and cut before they are laid out.
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

use iced::advanced::text::{self as atext, Paragraph as _};
use iced::alignment::{Horizontal, Vertical};
use iced::font::{Style as FontStyle, Weight};
use iced::widget::text::{LineHeight, Shaping, Span, Wrapping};
use iced::widget::{
    button, column, container, image, mouse_area, opaque, pin, rich_text, row, scrollable, sensor, span, space, stack, svg, text,
    text_editor, text_input,
};
use iced::{Background, Border, Color, Element, Fill, Font, Length, Padding, Pixels, Shadow, Size, Theme};
use rust_i18n::t;

use crate::app::*;
use crate::mail::{self, Row};
use crate::rich::{Line, Span as RSpan};
use crate::theme::{Pal, SHEET, SHEET_LINK, SHEET_TEXT, alpha, pal};
use crate::widgets::scaled;

type El<'a> = Element<'a, Message>;

pub const SANS: Font = Font::with_name("Noto Sans");
pub const BOLD: Font = Font { weight: Weight::Bold, ..SANS };
pub const SEMI: Font = Font { weight: Weight::Semibold, ..SANS };

/// SemiBold for a heading, but Bold for one with CJK in it: Noto Sans CJK has no 600 weight,
/// and the font fallback then takes Noto Serif CJK's SemiBold, a serif face in a sans UI.
pub fn semi(s: &str) -> Font {
    let cjk = s.chars().any(|c| matches!(c as u32, 0x3000..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF | 0xFF00..=0xFFEF));
    if cjk { BOLD } else { SEMI }
}
const HEADING: [f32; 7] = [14.0, 24.0, 20.0, 17.0, 15.0, 14.0, 13.0];

type Para = <iced::Renderer as atext::Renderer>::Paragraph;

fn font_key(f: Font) -> u8 {
    match (f.weight, f.style) {
        (Weight::Bold, _) => 1,
        (Weight::Semibold, _) => 2,
        (_, FontStyle::Italic) => 3,
        _ => 0,
    }
}

thread_local! {
    static WIDTHS: RefCell<HashMap<(String, u32, u8), f32>> = RefCell::new(HashMap::new());
    static CUTS: RefCell<HashMap<(String, u32, u8, u32, bool), String>> = RefCell::new(HashMap::new());
}

/// The width `s` takes on one line.
pub fn measure(s: &str, size: f32, font: Font) -> f32 {
    let key = (s.to_string(), size.to_bits(), font_key(font));
    if let Some(w) = WIDTHS.with(|c| c.borrow().get(&key).copied()) {
        return w;
    }
    let p = Para::with_text(atext::Text {
        content: s,
        bounds: Size::INFINITE,
        size: Pixels(size),
        line_height: LineHeight::default(),
        font,
        align_x: atext::Alignment::Default,
        align_y: Vertical::Top,
        shaping: Shaping::Advanced,
        wrapping: Wrapping::None,
    });
    let w = p.min_width();
    WIDTHS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 50_000 {
            c.clear();
        }
        c.insert(key, w);
    });
    w
}

/// `s` cut to fit `width` with "…": at the end, or in the middle (file names keep their
/// extension).
pub fn elide(s: &str, size: f32, font: Font, width: f32, middle: bool) -> String {
    let key = (s.to_string(), size.to_bits(), font_key(font), width.to_bits(), middle);
    if let Some(v) = CUTS.with(|c| c.borrow().get(&key).cloned()) {
        return v;
    }
    let out = if measure(s, size, font) <= width {
        s.to_string()
    } else {
        let chars: Vec<char> = s.chars().collect();
        let cut = |keep: usize| -> String {
            if middle {
                let head = keep.div_ceil(2);
                let tail = keep - head;
                format!("{}…{}", chars[..head].iter().collect::<String>(), chars[chars.len() - tail..].iter().collect::<String>())
            } else {
                format!("{}…", chars[..keep].iter().collect::<String>().trim_end())
            }
        };
        let (mut lo, mut hi) = (0, chars.len());
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            if measure(&cut(mid), size, font) <= width { lo = mid } else { hi = mid - 1 }
        }
        cut(lo)
    };
    CUTS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 50_000 {
            c.clear();
        }
        c.insert(key, out.clone());
    });
    out
}

fn fill(c: Color) -> container::Style {
    container::Style { background: Some(c.into()), ..Default::default() }
}

fn bx<'a>(w: impl Into<Length>, h: impl Into<Length>, c: Color) -> El<'a> {
    container(space()).width(w).height(h).style(move |_| fill(c)).into()
}

/// Iced's rows and columns drop a child with a `Fixed(0)` side as void, so the
/// unused side stays `Shrink` (zero anyway) and the gap keeps its length.
fn gap<'a>(w: f32, h: f32) -> El<'a> {
    let s = space();
    let s = if w > 0.0 { s.width(w) } else { s };
    let s = if h > 0.0 { s.height(h) } else { s };
    s.into()
}

fn ico<'a>(name: &str, size: f32, c: Color) -> El<'a> {
    svg(crate::icon(name)).width(size).height(size).style(move |_, _| svg::Style { color: Some(c) }).into()
}

fn label<'a>(s: impl text::IntoFragment<'a>, size: f32, font: Font, c: Color) -> text::Text<'a> {
    text(s).size(size).font(font).color(c).wrapping(Wrapping::None).shaping(Shaping::Advanced)
}

/// A line with its search marks on the highlight colour.
fn marked<'a>(s: String, marks: &[Range<usize>], size: f32, font: Font, c: Color, mark: Color) -> El<'a> {
    let mut spans: Vec<Span<'a, (), Font>> = Vec::new();
    let mut at = 0;
    for r in marks {
        let (a, b) = (r.start.min(s.len()), r.end.min(s.len()));
        if a < at || !s.is_char_boundary(a) || !s.is_char_boundary(b) {
            continue;
        }
        if a > at {
            spans.push(span(s[at..a].to_string()).font(font).color(c));
        }
        spans.push(span(s[a..b].to_string()).font(font).color(c).background(mark));
        at = b;
    }
    if at < s.len() {
        spans.push(span(s[at..].to_string()).font(font).color(c));
    }
    rich_text(spans).size(size).wrapping(Wrapping::None).into()
}

/// A button drawn entirely by this app: no padding, colours from `style`.
fn plain_button<'a>(content: impl Into<El<'a>>, msg: Option<Message>, style: impl Fn(button::Status) -> button::Style + 'a) -> button::Button<'a, Message> {
    let b = button(content).padding(0).style(move |_: &Theme, s| style(s));
    match msg {
        Some(m) => b.on_press(m),
        None => b,
    }
}

fn bstyle(bg: Option<Color>, text: Color, radius: f32, ring: Option<Color>) -> button::Style {
    button::Style {
        background: bg.map(Background::Color),
        text_color: text,
        border: match ring {
            Some(c) => Border { color: c, width: 2.0, radius: radius.into() },
            None => Border { radius: radius.into(), ..Default::default() },
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

impl App {
    pub fn view(&self) -> El<'_> {
        let p = pal(self.dark());
        let right = column![self.top_bar(&p), bx(Fill, 1, p.border), row![self.list(&p), bx(1, Fill, p.border), self.detail(&p)]];
        let base: El<'_> = container(row![self.sidebar(&p), bx(1, Fill, p.border), right]).style(move |_| fill(p.bg)).width(Fill).height(Fill).into();
        let mut layers = vec![base];
        if let Some(d) = self.dialog(&p) {
            layers.push(d);
        }
        if let Some(v) = self.preview_layer() {
            layers.push(v);
        }
        stack(layers).width(Fill).height(Fill).into()
    }

    fn ring(&self, f: Focus, p: &Pal) -> Option<Color> {
        (self.focus == f).then_some(p.accent)
    }

    fn top_bar(&self, p: &Pal) -> El<'_> {
        let p = *p;
        let field = text_input(&t!("search.placeholder"), &self.search)
            .id(SEARCH)
            .on_input(Message::Search)
            .font(SANS)
            .size(14)
            .line_height(LineHeight::Absolute(Pixels(18.0)))
            .padding(Padding { top: 7.0, right: 8.0, bottom: 7.0, left: 32.0 })
            .width(400)
            .style(move |_, s| field_style(&p, s, false));
        let search = stack![field, pin(ico("search", 16.0, p.muted)).x(10).y(8)].width(400).height(32);
        let dark = self.dark();
        let theme = plain_button(
            container(ico(if dark { "sun" } else { "moon" }, 16.0, p.text)).center(32),
            Some(Message::ToggleTheme),
            {
                let ring = self.ring(Focus::Theme, &p);
                move |s| bstyle((s == button::Status::Hovered).then_some(p.hover), p.text, 6.0, ring)
            },
        )
        .width(32)
        .height(32);
        container(row![gap(15.0, 0.0), search, space().width(Fill), theme, gap(22.0, 0.0)].align_y(Vertical::Center)).height(56).center_y(56).into()
    }

    fn sidebar(&self, p: &Pal) -> El<'_> {
        let p = *p;
        let names = ["folder.inbox", "folder.sent", "folder.archive", "folder.drafts"];
        let icons = ["inbox", "sent", "archive", "drafts"];
        let mut col = column![container(label(t!("app.title"), 18.0, semi(&t!("app.title")), p.text)).height(56).center_y(56).padding(Padding { left: 20.0, ..Default::default() }), gap(0.0, 16.0)];
        for k in 0..4 {
            let sel = self.folder == k;
            let unread = self.counts[k];
            let mut r = row![gap(12.0, 0.0), ico(icons[k], 16.0, p.text), gap(12.0, 0.0), label(t!(names[k]), 14.0, SANS, p.text), space().width(Fill)].align_y(Vertical::Center);
            if unread > 0 {
                r = r.push(label(mail::group(unread), 12.0, SANS, p.muted));
            }
            r = r.push(gap(12.0, 0.0));
            let ring = self.ring(Focus::Folder(k), &p);
            let b = plain_button(container(r).height(40).center_y(40), Some(Message::Folder(k)), move |s| {
                bstyle(if sel { Some(p.sel) } else { (s == button::Status::Hovered).then_some(p.hover) }, p.text, 8.0, ring)
            })
            .width(204)
            .height(40);
            col = col.push(container(b).padding(Padding { left: 8.0, right: 8.0, ..Default::default() }));
        }
        let ring = self.ring(Focus::Settings, &p);
        let settings = plain_button(
            container(row![gap(12.0, 0.0), ico("settings", 16.0, p.text), gap(12.0, 0.0), label(t!("settings"), 14.0, SANS, p.text)].align_y(Vertical::Center)).height(36).center_y(36),
            Some(Message::Settings),
            move |s| bstyle((s == button::Status::Hovered).then_some(p.hover), p.text, 8.0, ring),
        )
        .width(204)
        .height(36);
        col = col.push(space().height(Fill)).push(container(settings).padding(Padding { left: 8.0, ..Default::default() })).push(gap(0.0, 18.0));
        container(col).width(220).height(Fill).style(move |_| fill(p.panel)).into()
    }

    fn list(&self, p: &Pal) -> El<'_> {
        let p = *p;
        let n = self.rows.len();
        let count = if n == 1 { t!("count.one").to_string() } else { t!("count.other", n = mail::group(n)).to_string() };
        let order = if self.query.is_empty() { t!("order.newest") } else { t!("order.relevance") };
        let header = container(row![label(count, 12.0, SANS, p.muted), space().width(Fill), label(order, 12.0, SANS, p.muted)].align_y(Vertical::Center))
            .height(31)
            .center_y(31)
            .padding(Padding { left: 15.0, right: 16.0, ..Default::default() });
        let body: El<'_> = match &self.store {
            None => container(label("…", 14.0, SANS, p.muted)).center_x(Fill).padding(24).into(),
            Some(_) if n == 0 && self.anim.is_none() => {
                let say = if self.load_failed { t!("load.failed") } else { t!("empty") };
                container(label(say, 14.0, SANS, p.muted)).center_x(Fill).padding(24).into()
            }
            Some(s) => self.rows_view(s, &p),
        };
        let ring = self.focus == Focus::List;
        let body = container(body).width(Fill).height(Fill).style(move |_| container::Style {
            border: if ring { Border { color: p.accent, width: 2.0, radius: 0.0.into() } } else { Border::default() },
            ..Default::default()
        });
        column![header, body].width(479).height(Fill).into()
    }

    fn rows_view<'a>(&'a self, s: &'a mail::Store, p: &Pal) -> El<'a> {
        let p = *p;
        let n = self.rows.len();
        // The archived row closes its gap (or, with reduced motion, fades and then goes).
        let ghost = self.anim.as_ref().filter(|a| self.t(a.start, ROW_MS) < 1.0).map(|a| {
            let e = ease_out(self.t(a.start, ROW_MS));
            let h = if self.reduce { ROW_H } else { ROW_H * (1.0 - e) };
            let fade = if self.reduce { 1.0 - self.t(a.start, ROW_MS) } else { 1.0 - e };
            (a.at.min(n), h, fade, &a.ghost)
        });
        let gh = ghost.map_or(0.0, |g| g.1);
        let off = |i: usize| i as f32 * ROW_H + ghost.filter(|g| i >= g.0).map_or(0.0, |g| g.1);
        let lo = ((self.scroll_y / ROW_H) as usize).saturating_sub(1).min(n);
        let hi = (lo + (LIST_H / ROW_H) as usize + 3).min(n);
        let mut col = column![gap(0.0, off(lo))];
        for i in lo..hi {
            if let Some((at, h, fade, row)) = ghost
                && at == i
            {
                col = col.push(container(self.row_view(s, row, &p, fade, false)).height(h).clip(true));
            }
            let r = &self.rows[i];
            col = col.push(self.row_view(s, r, &p, 1.0, self.selected == Some(r.conv)));
        }
        if let Some((at, h, fade, row)) = ghost
            && at == hi
            && hi == n
        {
            col = col.push(container(self.row_view(s, row, &p, fade, false)).height(h).clip(true));
        }
        col = col.push(gap(0.0, n as f32 * ROW_H + gh - off(hi)));
        scrollable(col.width(Fill)).id(LIST).on_scroll(|v| Message::Scrolled(v.absolute_offset().y)).width(Fill).height(Fill).into()
    }

    fn row_view<'a>(&'a self, s: &'a mail::Store, row: &Row, p: &Pal, a: f32, selected: bool) -> El<'a> {
        let p = *p;
        let m = &s.msgs[row.newest];
        let unread = s.row_unread(row, self.folder);
        let c = |c: Color| alpha(c, a);
        let [r, g, b] = mail::avatar_rgb(&m.from.addr);
        let av = container(label(mail::initials(&m.from), 12.0, BOLD, c(Color::WHITE)))
            .center(32)
            .style(move |_| container::Style { background: Some(alpha(Color::from_rgb8(r, g, b), a).into()), border: Border { radius: 16.0.into(), ..Default::default() }, ..Default::default() });
        let w = 404.0;
        let date = mail::row_date(m.date, self.ja);
        let dw = measure(&date, 12.0, SANS);
        let n = s.convs[row.conv].msgs.len();
        let count = (n > 1).then(|| format!("({n})"));
        let cw = count.as_ref().map_or(0.0, |t| measure(t, 12.0, SANS) + 6.0);
        let sfont = if unread { BOLD } else { SANS };
        let sender = elide(m.from.shown(), 14.0, sfont, w - dw - cw - 12.0, false);
        let marks = self.query.marks(&sender);
        let rtl = mail::is_rtl(&sender);
        let mut l1 = row![].align_y(Vertical::Center).height(20);
        if rtl {
            l1 = l1.push(space().width(Fill));
        }
        l1 = l1.push(marked(sender, &marks, 14.0, sfont, c(p.text), c(p.mark)));
        if let Some(t) = count {
            l1 = l1.push(gap(6.0, 0.0)).push(label(t, 12.0, SANS, c(p.muted)));
        }
        if !rtl {
            l1 = l1.push(space().width(Fill));
        }
        l1 = l1.push(gap(12.0, 0.0)).push(label(date, 12.0, SANS, c(p.muted)));

        let starred = s.row_starred(row, self.folder);
        let clip = s.row_attachment(row);
        let iw = 20.0 * (usize::from(starred) + usize::from(clip)) as f32;
        let subject = elide(mail::strip_prefix(&m.subject), 14.0, SANS, w - iw - 4.0, false);
        let marks = self.query.marks(&subject);
        let rtl = mail::is_rtl(&subject);
        let mut l2 = row![].align_y(Vertical::Center).height(20);
        if rtl {
            l2 = l2.push(space().width(Fill));
        }
        l2 = l2.push(marked(subject, &marks, 14.0, SANS, c(p.text), c(p.mark)));
        if !rtl {
            l2 = l2.push(space().width(Fill));
        }
        if clip {
            l2 = l2.push(gap(4.0, 0.0)).push(ico("paperclip", 16.0, c(p.muted)));
        }
        if starred {
            l2 = l2.push(gap(4.0, 0.0)).push(ico("star-filled", 16.0, c(p.star)));
        }
        if iw > 0.0 {
            l2 = l2.push(gap(0.0, 0.0));
        }
        let snippet = elide(&m.snippet, 12.0, SANS, w, false);
        let rtl = mail::is_rtl(&snippet);
        let l3 = container(label(snippet, 12.0, SANS, c(p.muted))).width(Fill).height(20).center_y(20).align_x(if rtl { Horizontal::Right } else { Horizontal::Left });
        let lines = column![l1, l2, l3].width(w).padding(Padding { top: 6.0, ..Default::default() });
        let content = row![gap(15.0, 0.0), av, gap(12.0, 0.0), lines, gap(16.0, 0.0)].align_y(Vertical::Center).height(ROW_H);
        let bar: El<'_> = if unread { bx(3, ROW_H, c(p.accent)) } else { gap(0.0, 0.0) };
        let conv = row.conv;
        plain_button(stack![content, bar], (a >= 1.0).then_some(Message::Open(conv)), move |st| {
            let bg = if selected { Some(p.sel) } else { (st == button::Status::Hovered).then_some(p.hover) };
            bstyle(bg.map(|b| alpha(b, a)), p.text, 0.0, None)
        })
        .width(Fill)
        .height(ROW_H)
        .into()
    }

    fn detail(&self, p: &Pal) -> El<'_> {
        let p = *p;
        // The composer slides in over the message; closing it brings the message back with a
        // fade (SPEC §7).
        let cp = self.comp_at.map_or(1.0, |a| self.t(a, COMPOSE_MS));
        if self.composer.is_some() {
            return self.composer_view(&p, cp);
        }
        let Some(o) = &self.opened else {
            return column![gap(0.0, 7.0), self.toolbar(&p), container(label(t!("select"), 14.0, SANS, p.muted)).center(Fill)].width(Fill).into();
        };
        let Some(s) = &self.store else { return space().into() };
        let newest = o.newest();
        let m = &s.msgs[newest];
        let Some(v) = o.views.get(&newest) else { return space().into() };
        let mut col = column![gap(0.0, 7.0), self.toolbar(&p), gap(0.0, 8.0), self.header(m, &p)];
        let remote = !o.remote_none(v) && !o.load_images;
        if remote {
            let load = plain_button(container(label(t!("remote.load"), 13.0, SANS, p.text)).center_x(124).center_y(28), Some(Message::LoadImages), move |st| {
                bstyle(Some(if st == button::Status::Hovered { p.hover } else { p.chip }), p.text, 6.0, None)
            })
            .width(124)
            .height(28);
            col = col.push(
                container(row![gap(19.0, 0.0), label(t!("remote.blocked"), 13.0, SANS, p.text), space().width(Fill), load, gap(18.0, 0.0)].align_y(Vertical::Center))
                    .width(Fill)
                    .height(36)
                    .center_y(36)
                    .style(move |_| fill(p.bar)),
            );
        }
        let mut body = column![].width(540);
        for &t in &o.thread[..o.thread.len() - 1] {
            body = body.push(self.earlier(s, o, t, &p));
        }
        body = body.push(gap(0.0, 8.0)).push(self.message_body(v, o, &p)).push(gap(0.0, 16.0));
        let ring = self.focus == Focus::Message;
        let scroll = scrollable(body).width(Fill).height(Fill);
        col = col.push(
            container(scroll)
                .padding(Padding { left: 19.0, right: 8.0, ..Default::default() })
                .width(Fill)
                .height(Fill)
                .style(move |_| container::Style { border: if ring { Border { color: p.accent, width: 2.0, radius: 0.0.into() } } else { Border::default() }, ..Default::default() }),
        );
        if !v.body.attachments.is_empty() {
            col = col.push(self.strip(v, &p));
        }
        // A newly opened message fades in (120 ms), as does the message after the composer.
        let fade = (1.0 - self.t(o.at, OPEN_MS)).max(1.0 - cp);
        // The veil stays in the tree once faded (fully clear): swapping the stack for its content
        // would make Iced rebuild the content's widget state, and a scroll made during the fade
        // would be lost.
        let main: El<'_> = col.width(Fill).height(Fill).into();
        stack![main, container(space()).width(Fill).height(Fill).style(move |_| if fade > 0.0 { fill(alpha(p.bg, fade)) } else { container::Style::default() })].into()
    }

    fn toolbar(&self, p: &Pal) -> El<'_> {
        let p = *p;
        let starred = self.starred();
        let plain = self.opened.as_ref().is_some_and(|o| o.plain);
        let tool = |k: usize, w: f32, ic: &'static str, text_label: Option<String>, msg: Message| -> El<'_> {
            let enabled = self.tool_enabled(k);
            let col = if enabled { p.text } else { alpha(p.muted, 0.6) };
            let icol = if ic == "star-filled" && enabled { p.star } else { col };
            let mut r = row![ico(ic, 16.0, icol)].align_y(Vertical::Center);
            if let Some(l) = text_label {
                r = r.push(gap(6.0, 0.0)).push(label(l, 13.0, SANS, col));
            }
            let ring = self.ring(Focus::Tool(k), &p);
            plain_button(container(r).center_x(w).center_y(28), enabled.then_some(msg), move |st| {
                bstyle((enabled && st == button::Status::Hovered).then_some(p.hover), col, 6.0, ring)
            })
            .width(w)
            .height(28)
            .into()
        };
        let html_on = self.tool_enabled(4);
        let part = |k: usize, l: String, is_plain: bool| -> El<'_> {
            let on = html_on && plain == is_plain;
            let col = if html_on { p.text } else { alpha(p.muted, 0.6) };
            let ring = self.ring(Focus::Tool(k), &p);
            let radius = if is_plain { iced::border::Radius { top_right: 6.0, bottom_right: 6.0, ..Default::default() } } else { iced::border::Radius { top_left: 6.0, bottom_left: 6.0, ..Default::default() } };
            plain_button(container(label(l, 13.0, SANS, col)).center_x(64).center_y(28), html_on.then_some(Message::Plain(is_plain)), move |_| button::Style {
                background: Some(if on { p.sel } else { p.chip }.into()),
                text_color: col,
                border: Border { color: ring.unwrap_or(p.border), width: if ring.is_some() { 2.0 } else { 1.0 }, radius },
                shadow: Shadow::default(),
                snap: true,
            })
            .width(64)
            .height(28)
            .into()
        };
        row![
            gap(11.0, 0.0),
            tool(0, 80.0, "reply", Some(t!("action.reply").to_string()), Message::Reply),
            gap(4.0, 0.0),
            tool(1, 88.0, "archive", Some(t!("action.archive").to_string()), Message::Archive),
            gap(4.0, 0.0),
            tool(2, 48.0, if starred { "star-filled" } else { "star" }, None, Message::Star),
            gap(8.0, 0.0),
            tool(3, 80.0, "mail", None, Message::Unread),
            space().width(Fill),
            part(4, t!("view.html").to_string(), false),
            part(5, t!("view.plain").to_string(), true),
            gap(20.0, 0.0),
        ]
        .height(28)
        .into()
    }

    fn header<'a>(&'a self, m: &'a mail::Msg, p: &Pal) -> El<'a> {
        let p = *p;
        let w = 540.0;
        let date = mail::long_date(m.date, self.ja);
        let dw = measure(&date, 12.0, SANS);
        let from = if m.from.name.is_empty() { m.from.addr.clone() } else { format!("{} <{}>", m.from.name, m.from.addr) };
        let from = elide(&from, 13.0, SANS, w - dw - 12.0, false);
        let mut col = column![
            text(&m.subject).size(20).font(semi(&m.subject)).color(p.text).shaping(Shaping::Advanced).width(w),
            gap(0.0, 2.0),
            row![label(from, 13.0, SANS, p.text), space().width(Fill), label(date, 12.0, SANS, p.muted)].align_y(Vertical::Center),
        ]
        .spacing(4);
        for (l, list) in [(t!("header.to"), &m.to), (t!("header.cc"), &m.cc)] {
            if !list.is_empty() {
                col = col.push(label(people_line(&l, list, w), 13.0, SANS, p.muted));
            }
        }
        container(col).padding(Padding { left: 19.0, right: 20.0, ..Default::default() }).width(Fill).height(96).clip(true).into()
    }

    /// An earlier message of the thread: a 36 px row that expands in place (SPEC §4, §7).
    fn earlier<'a>(&'a self, s: &'a mail::Store, o: &'a Opened, t: usize, p: &Pal) -> El<'a> {
        let p = *p;
        let m = &s.msgs[t];
        let date = mail::row_date(m.date, self.ja);
        let sender = elide(m.from.shown(), 13.0, BOLD, 180.0, false);
        let sw = measure(&sender, 13.0, BOLD);
        let dw = measure(&date, 12.0, SANS);
        let rest = (540.0 - sw - dw - 40.0).max(0.0);
        let snippet = elide(&m.snippet, 12.0, SANS, rest, false);
        let r = row![
            gap(8.0, 0.0),
            label(sender, 13.0, BOLD, p.text),
            gap(8.0, 0.0),
            label("·", 12.0, SANS, p.muted),
            gap(6.0, 0.0),
            label(date, 12.0, SANS, p.muted),
            gap(6.0, 0.0),
            label("·", 12.0, SANS, p.muted),
            gap(6.0, 0.0),
            label(snippet, 12.0, SANS, p.muted),
        ]
        .align_y(Vertical::Center);
        let b = plain_button(column![container(r).height(35).center_y(35).width(Fill), bx(Fill, 1, p.border)], Some(Message::Expand(t)), move |st| {
            bstyle((st == button::Status::Hovered).then_some(p.hover), p.text, 4.0, None)
        })
        .width(Fill)
        .height(36);
        let Some(at) = o.expanded.get(&t) else { return b.into() };
        let Some(v) = o.views.get(&t) else { return b.into() };
        let pr = self.t(*at, EXPAND_MS);
        let content = column![gap(0.0, 8.0), self.message_body(v, o, &p), gap(0.0, 12.0)].width(540);
        let body: El<'a> = match o.heights.get(&t) {
            // Done, or reduced motion: laid out at its own height, fading in with reduced motion.
            Some(_) if pr >= 1.0 => content.into(),
            Some(_) if self.reduce => stack![content, container(space()).width(Fill).height(Fill).style(move |_| fill(alpha(p.bg, 1.0 - pr)))].into(),
            // Growing: a window onto the content, which is measured the first time it is laid out.
            Some(&h) => container(content).height(h * ease_out(pr)).clip(true).into(),
            None => scrollable(sensor(content).on_show(move |sz| Message::Measured(t, sz.height)))
                .direction(scrollable::Direction::Vertical(scrollable::Scrollbar::hidden()))
                .height(1)
                .into(),
        };
        column![b, body].into()
    }

    /// The message's body: the sanitised HTML on a white sheet, or the plain text.
    fn message_body<'a>(&'a self, v: &'a View, o: &'a Opened, p: &Pal) -> El<'a> {
        let p = *p;
        if !o.plain && !v.html.is_empty() {
            let mut col = column![].width(Fill);
            for line in &v.html {
                col = col.push(self.html_line(line, v, o.load_images));
            }
            container(col).padding(16).width(Fill).style(move |_| container::Style {
                background: Some(SHEET.into()),
                border: Border { color: p.sheet_edge, width: 1.0, radius: 4.0.into() },
                text_color: Some(SHEET_TEXT),
                ..Default::default()
            })
            .into()
        } else {
            plain(v, &p)
        }
    }

    fn html_line<'a>(&'a self, line: &'a Line, v: &'a View, load: bool) -> El<'a> {
        match line {
            Line::Gap => gap(0.0, 10.0),
            Line::Text { level, rtl, spans } => {
                let size = HEADING[(*level as usize).min(6)];
                let heading = *level > 0;
                let spans: Vec<Span<'a, String, Font>> = spans.iter().map(|sp| html_span(sp, heading, size)).collect();
                let t = rich_text(spans)
                    .size(size)
                    .line_height(LineHeight::Absolute(Pixels((size * 1.45).round())))
                    .on_link_click(Message::OpenUrl);
                let t = to_end(t, *rtl);
                if heading { column![t, gap(0.0, 4.0)].into() } else { t.into() }
            }
            Line::Image { src, w, h, alt } => {
                let max = 540.0 - 32.0 - 2.0;
                let found = if let Some(id) = src.strip_prefix("cid:") {
                    v.cid.get(id)
                } else if load && (src.starts_with("http://") || src.starts_with("https://")) {
                    self.remote.get(src)
                } else {
                    None
                };
                match found {
                    Some(i) => {
                        let (iw, ih) = if *w > 0.0 && *h > 0.0 { (*w, *h) } else if *w > 0.0 { (*w, *w * i.h / i.w) } else { (i.w, i.h) };
                        let s = (max / iw).min(1.0);
                        image(i.handle.clone()).width(iw * s).height(ih * s).into()
                    }
                    None => {
                        let (bw, bh) = if *w > 0.0 && *h > 0.0 { (*w, *h) } else { (120.0, 60.0) };
                        let s = (max / bw).min(1.0);
                        container(label(elide(alt, 12.0, SANS, (bw * s - 8.0).max(0.0), false), 12.0, SANS, Color::from_rgb8(120, 120, 120)))
                            .center_x(bw * s)
                            .center_y(bh * s)
                            .style(|_| container::Style { border: Border { color: Color::from_rgb8(200, 200, 200), width: 1.0, radius: 0.0.into() }, ..Default::default() })
                            .into()
                    }
                }
            }
        }
    }

    fn strip<'a>(&'a self, v: &'a View, p: &Pal) -> El<'a> {
        let p = *p;
        let mut cards = row![gap(3.0, 0.0)].spacing(8);
        for (k, a) in v.body.attachments.iter().enumerate() {
            let pv: El<'a> = match &v.att[k] {
                Some(i) => image(i.handle.clone()).width(48).height(48).content_fit(iced::ContentFit::Contain).border_radius(4).into(),
                None => container(ico(file_icon(&a.mime, &a.name), 16.0, p.text)).center(48).style(move |_| container::Style { background: Some(p.chip.into()), border: Border { radius: 4.0.into(), ..Default::default() }, ..Default::default() }).into(),
            };
            let tw = 160.0 - 12.0 - 48.0 - 8.0 - 8.0;
            let kind = a.name.rsplit_once('.').map(|(_, e)| e.to_uppercase()).unwrap_or_else(|| a.mime.clone());
            let mut info = column![
                container(label(elide(&a.name, 12.0, SANS, tw, true), 12.0, SANS, p.text)).height(18).center_y(18),
                container(label(format!("{kind} · {}", mail::size(a.size)), 11.0, SANS, p.muted)).height(18).center_y(18),
            ]
            .padding(Padding { top: 9.0, ..Default::default() });
            let image = v.att[k].is_some();
            if !image {
                let small = |l: String, m: Message| -> El<'a> {
                    plain_button(container(label(l, 11.0, SANS, p.text)).center_x(42).center_y(20), Some(m), move |st| {
                        bstyle(Some(if st == button::Status::Hovered { p.hover } else { p.chip }), p.text, 4.0, None)
                    })
                    .width(42)
                    .height(20)
                    .into()
                };
                info = info.push(row![gap(0.0, 0.0), small(t!("attachment.open").to_string(), Message::OpenFile(k)), gap(4.0, 0.0), small(t!("attachment.save").to_string(), Message::SaveFile(k))]);
            }
            let ring = self.ring(Focus::Attach(k), &p);
            let card = row![gap(12.0, 0.0), container(pv).height(72).center_y(72), gap(8.0, 0.0), info].width(160).height(72);
            cards = cards.push(
                plain_button(card, image.then_some(Message::Preview(k)), move |st| button::Style {
                    background: Some(if image && st == button::Status::Hovered { p.hover } else { p.bg }.into()),
                    text_color: p.text,
                    border: Border { color: ring.unwrap_or(p.border), width: if ring.is_some() { 2.0 } else { 1.0 }, radius: 6.0.into() },
                    shadow: Shadow::default(),
                    snap: true,
                })
                .width(160)
                .height(72),
            );
        }
        let scroll = scrollable(cards).direction(scrollable::Direction::Horizontal(scrollable::Scrollbar::new().width(6).scroller_width(6))).width(Fill).height(84);
        container(column![bx(Fill, 1, p.border), gap(0.0, 7.0), scroll]).width(Fill).height(96).style(move |_| fill(p.panel)).into()
    }

    fn composer_view(&self, p: &Pal, cp: f32) -> El<'_> {
        let p = *p;
        let Some(c) = &self.composer else { return space().into() };
        let dy = if self.reduce { 0.0 } else { (1.0 - ease_out(cp)) * 24.0 };
        let to_err = match mail::check_to(&c.to) {
            Ok(_) => None,
            Err(mail::ToError::Required) => Some(t!("err.to.required").to_string()),
            Err(mail::ToError::Invalid(e)) => Some(t!("err.to.invalid", entry = e).to_string()),
        };
        let cc_err = match mail::check_to(&c.cc) {
            Err(mail::ToError::Invalid(e)) => Some(t!("err.to.invalid", entry = e).to_string()),
            _ => None,
        };
        let subj_err = (!mail::check_subject(&c.subject)).then(|| t!("err.subject.long").to_string());
        let body = c.body.text();
        let body_err = (!mail::check_body(&body)).then(|| t!("err.body.long").to_string());
        let valid = to_err.is_none() && cc_err.is_none() && subj_err.is_none() && body_err.is_none();
        let field = |id: &'static str, name: String, value: &str, h: f32, err: bool, msg: fn(String) -> Message| -> El<'_> {
            let input = text_input("", value)
                .id(id)
                .on_input(msg)
                .font(SANS)
                .size(14)
                .line_height(LineHeight::Absolute(Pixels(18.0)))
                .padding(Padding { top: (h - 18.0) / 2.0, right: 8.0, bottom: (h - 18.0) / 2.0, left: 72.0 })
                .width(540)
                .style(move |_, s| field_style(&p, s, err));
            stack![input, pin(label(name, 13.0, SANS, p.muted)).x(10).y((h - 18.0) / 2.0)].width(540).height(h).into()
        };
        let err_text = |e: &Option<String>| -> El<'_> {
            match e {
                Some(e) => label(e.clone(), 12.0, SANS, p.error).into(),
                None => space().into(),
            }
        };
        let editor = text_editor(&c.body)
            .id("body")
            .on_action(Message::Body)
            .font(SANS)
            .size(14)
            .padding(Padding { top: 8.0, right: 10.0, bottom: 8.0, left: 10.0 })
            .height(508)
            .style({
                let err = body_err.is_some();
                move |_, s| {
                    let focused = matches!(s, text_editor::Status::Focused { .. });
                    text_editor::Style {
                        background: p.bg.into(),
                        border: Border { color: if err { p.error } else if focused { p.accent } else { p.border }, width: 1.0, radius: 4.0.into() },
                        placeholder: p.muted,
                        value: p.text,
                        selection: p.sel,
                    }
                }
            });
        let button = |l: String, m: Option<Message>, accent: bool| -> El<'_> {
            plain_button(container(label(l, 14.0, SANS, if accent { p.on_accent } else { p.text })).center_x(100).center_y(32), m, move |st| {
                let bg = if accent { p.accent } else if st == button::Status::Hovered { p.hover } else { p.chip };
                bstyle(Some(bg), p.text, 6.0, None)
            })
            .width(100)
            .height(32)
            .into()
        };
        // One column, not pinned layers: a Stack hands a press to its top layer first and stops
        // once that layer captures it, so a field under the body editor never heard the click
        // that should unfocus it, and two carets blinked at once.
        fn slot(e: El<'_>, h: f32, top: f32) -> El<'_> {
            container(e).height(h).padding(Padding::ZERO.top(top)).into()
        }
        let layers = column![
            gap(0.0, 64.0 - 57.0 + dy),
            field("cc", t!("compose.cc").to_string(), &c.cc, 32.0, cc_err.is_some(), Message::Cc),
            slot(err_text(&cc_err), 16.0, 3.0),
            field(TO, t!("compose.to").to_string(), &c.to, 36.0, to_err.is_some(), Message::To),
            slot(err_text(&to_err), 28.0, 3.0),
            field("subject", t!("compose.subject").to_string(), &c.subject, 36.0, subj_err.is_some(), Message::Subject),
            slot(err_text(&subj_err), 16.0, 3.0),
            container(editor).width(540),
            slot(err_text(&body_err), 16.0, 8.0),
            row![
                gap(1040.0 - 701.0 - 19.0, 0.0),
                button(t!("discard").to_string(), Some(Message::Discard), false),
                gap(6.0, 0.0),
                button(t!("save").to_string(), valid.then_some(Message::SaveDraft), valid),
            ],
        ]
        .padding(Padding::ZERO.left(19.0))
        .width(579);
        // The veil stays in the tree once faded (fully clear): swapping the stack for its content
        // when the fade ends would make Iced rebuild the fields' widget state, and the field being
        // typed in would lose focus (and the keys after it) 180 ms after Reply.
        let main: El<'_> = container(layers).width(Fill).height(Fill).clip(true).into();
        stack![main, container(space()).width(Fill).height(Fill).style(move |_| if cp < 1.0 { fill(alpha(p.bg, 1.0 - cp)) } else { container::Style::default() })].into()
    }

    fn dialog(&self, p: &Pal) -> Option<El<'_>> {
        let p = *p;
        let o = self.settings?;
        let t = self.t(o.at, OVERLAY_MS);
        let a = if o.open { t } else { 1.0 - t };
        if a <= 0.0 {
            return None;
        }
        let c = move |c: Color| alpha(c, a);
        let radio = |k: usize, on: bool, l: String, m: Message| -> El<'_> {
            let ring = self.ring(Focus::Dialog(k), &p);
            let dot: El<'_> = container(if on { bx(6, 6, c(p.accent)) } else { gap(6.0, 6.0) }).center(14).style(move |_| container::Style {
                background: Some(c(p.bg).into()),
                border: Border { color: c(p.muted), width: 1.0, radius: 7.0.into() },
                ..Default::default()
            }).into();
            let dot = container(dot).style(|_| container::Style::default());
            plain_button(container(row![gap(6.0, 0.0), dot, gap(8.0, 0.0), label(l, 14.0, SANS, c(p.text))].align_y(Vertical::Center)).height(24).center_y(24), Some(m), move |st| {
                bstyle((st == button::Status::Hovered).then_some(c(p.hover)), c(p.text), 4.0, ring.map(c))
            })
            .width(96)
            .height(24)
            .into()
        };
        let check = {
            let ring = self.ring(Focus::Dialog(5), &p);
            let on = self.reduce;
            let boxed = container(if on { bx(8, 8, c(p.accent)) } else { gap(8.0, 8.0) }).center(14).style(move |_| container::Style {
                background: Some(c(p.bg).into()),
                border: Border { color: c(p.muted), width: 1.0, radius: 3.0.into() },
                ..Default::default()
            });
            plain_button(container(row![gap(6.0, 0.0), boxed, gap(8.0, 0.0), label(t!("reduce"), 14.0, SANS, c(p.text))].align_y(Vertical::Center)).height(24).center_y(24), Some(Message::Reduce(!on)), move |st| {
                bstyle((st == button::Status::Hovered).then_some(c(p.hover)), c(p.text), 4.0, ring.map(c))
            })
            .width(140)
            .height(24)
        };
        let close = {
            let ring = self.ring(Focus::Dialog(6), &p);
            plain_button(container(label(t!("close"), 14.0, SANS, c(p.text))).center_x(100).center_y(32), Some(Message::CloseSettings), move |st| {
                bstyle(Some(c(if st == button::Status::Hovered { p.hover } else { p.chip })), c(p.text), 6.0, ring.map(c))
            })
            .width(100)
            .height(32)
        };
        let prefs = [(ThemePref::Light, "light"), (ThemePref::Dark, "dark"), (ThemePref::System, "system")];
        let mut body = stack![
            space().width(480).height(360),
            pin(label(t!("settings"), 18.0, semi(&t!("settings")), c(p.text))).x(24).y(20),
            pin(label(t!("language"), 12.0, SANS, c(p.muted))).x(24).y(62),
            pin(radio(0, !self.ja, "English".into(), Message::Lang(false))).x(12).y(84),
            pin(radio(1, self.ja, "日本語".into(), Message::Lang(true))).x(112).y(84),
            pin(label(t!("theme"), 12.0, SANS, c(p.muted))).x(24).y(134),
            pin(check).x(12).y(228),
            pin(close).x(370).y(312),
        ];
        for (k, (pref, key)) in prefs.iter().enumerate() {
            body = body.push(pin(radio(2 + k, self.pref == *pref, t!(*key).to_string(), Message::ThemeSet(*pref))).x(12.0 + 100.0 * k as f32).y(156));
        }
        let boxed = container(body).width(480).height(360).style(move |_| container::Style {
            background: Some(c(p.panel).into()),
            border: Border { color: c(p.border), width: 1.0, radius: 8.0.into() },
            shadow: Shadow { color: Color::from_rgba(0.0, 0.0, 0.0, 0.25 * a), offset: iced::Vector::new(0.0, 8.0), blur_radius: 24.0 },
            ..Default::default()
        });
        let s = if self.reduce { 1.0 } else { 0.96 + 0.04 * a };
        let layer = container(scaled(boxed, s)).center(Fill).style(move |_| fill(Color::from_rgba8(0, 0, 0, 110.0 / 255.0 * a)));
        // While it closes the dialog takes no input: the next click reaches the window.
        Some(if o.open { opaque(layer) } else { layer.into() })
    }

    fn preview_layer(&self) -> Option<El<'_>> {
        let (k, o) = self.preview?;
        let t = self.t(o.at, OVERLAY_MS);
        let a = if o.open { t } else { 1.0 - t };
        if a <= 0.0 {
            return None;
        }
        let op = self.opened.as_ref()?;
        let i = op.views.get(&op.newest())?.att.get(k)?.as_ref()?;
        let fit = (1024.0 / i.w).min(640.0 / i.h).min(1.0);
        let pic = image(i.handle.clone()).width(i.w * fit).height(i.h * fit).opacity(a);
        let s = if self.reduce { 1.0 } else { 0.96 + 0.04 * a };
        let layer = container(scaled(pic, s)).center(Fill).style(move |_| fill(Color::from_rgba8(0, 0, 0, 170.0 / 255.0 * a)));
        Some(if o.open { opaque(mouse_area(layer).on_press(Message::ClosePreview)) } else { layer.into() })
    }
}

impl Opened {
    /// Whether nothing shown has a remote image: the newest message, and any expanded one.
    fn remote_none(&self, newest: &View) -> bool {
        newest.remote.is_empty() && self.expanded.keys().all(|m| self.views.get(m).is_none_or(|v| v.remote.is_empty()))
    }
}

fn field_style(p: &Pal, s: text_input::Status, err: bool) -> text_input::Style {
    let focused = matches!(s, text_input::Status::Focused { .. });
    text_input::Style {
        background: p.bg.into(),
        border: Border { color: if err { p.error } else if focused { p.accent } else { p.border }, width: 1.0, radius: 6.0.into() },
        icon: p.muted,
        placeholder: p.muted,
        value: p.text,
        selection: p.sel,
    }
}

fn html_span<'a>(sp: &'a RSpan, heading: bool, size: f32) -> Span<'a, String, Font> {
    let mut font = if sp.bold || heading { if heading { semi(&sp.text) } else { BOLD } } else { SANS };
    if sp.italic {
        font.style = FontStyle::Italic;
    }
    let mut s = span(sp.text.as_str()).font(font);
    if sp.code {
        s = s.font(Font::MONOSPACE).size(size - 1.0);
    }
    let color = sp.color.map(|[r, g, b]| Color::from_rgb8(r, g, b));
    s = s.color(color.unwrap_or(if sp.link.is_some() { SHEET_LINK } else { SHEET_TEXT }));
    if let Some([r, g, b]) = sp.bg {
        s = s.background(Color::from_rgb8(r, g, b));
    }
    if sp.strike {
        s = s.strikethrough(true);
    }
    if let Some(l) = &sp.link {
        s = s.link(l.clone()).underline(true);
    }
    s
}

fn is_url(w: &str) -> bool {
    w.starts_with("http://") || w.starts_with("https://") || w.starts_with("mailto:")
}

/// A line of a message at the full width, or, when `push` (a right-to-left line, or any line of
/// a right-to-left message), shrunk to its text and placed at the right edge. Not
/// `align_x(Right)`: for a one-line paragraph iced 0.14's `text::align` then skips the relayout
/// it gives right-to-left text, so cosmic-text right-aligns the line in the full width and iced
/// anchors it at the right again, which pushed Arabic lines past the edge. With the default
/// alignment iced lays right-to-left text out at its own width, so a shrunk paragraph keeps
/// cosmic-text's right-to-left line order and its wrapped lines end at the right.
fn to_end<'a>(t: iced::widget::text::Rich<'a, String, Message>, push: bool) -> El<'a> {
    if push {
        container(t.width(Length::Shrink)).width(Fill).align_x(Horizontal::Right).into()
    } else {
        t.width(Fill).into()
    }
}

/// Plain text: quote bars and indent per depth, quoted lines muted, URLs as links.
fn plain<'a>(v: &'a View, p: &Pal) -> El<'a> {
    let p = *p;
    let lh = 20.0;
    let mut col = column![].width(Fill);
    for (depth, line, rtl) in &v.plain {
        if line.trim().is_empty() {
            col = col.push(gap(0.0, (lh * 0.6f32).round()));
            continue;
        }
        let c = if *depth > 0 { p.muted } else { p.text };
        let mut spans: Vec<Span<'a, String, Font>> = Vec::new();
        let mut rest = line.as_str();
        while !rest.is_empty() {
            let ws = rest.find(|ch: char| !ch.is_whitespace()).unwrap_or(rest.len());
            if ws > 0 {
                spans.push(span(&rest[..ws]).font(SANS).color(c));
                rest = &rest[ws..];
                continue;
            }
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            let word = &rest[..end];
            if is_url(word) {
                let url = word.trim_end_matches(['.', ',', ')', '>']);
                spans.push(span(url).font(SANS).color(p.accent).link(url.to_string()).underline(true));
                if url.len() < word.len() {
                    spans.push(span(&word[url.len()..]).font(SANS).color(c));
                }
            } else {
                spans.push(span(word).font(SANS).color(c));
            }
            rest = &rest[end..];
        }
        let t = rich_text(spans).size(14).line_height(LineHeight::Absolute(Pixels(lh))).on_link_click(Message::OpenUrl);
        let t = to_end(t, *rtl);
        let mut r = row![];
        for _ in 0..*depth {
            r = r.push(gap(3.0, 0.0)).push(bx(2, Fill, p.border)).push(gap(7.0, 0.0));
        }
        col = col.push(r.push(t).height(Length::Shrink));
    }
    col.into()
}

/// Names that fit one line, then "+ n more".
fn people_line(l: &str, people: &[mail::Person], width: f32) -> String {
    let full = |k: usize| {
        let names: Vec<&str> = people[..k].iter().map(|x| x.shown()).collect();
        let more = if k < people.len() { format!(" {}", t!("more", n = people.len() - k)) } else { String::new() };
        format!("{l}: {}{more}", names.join(", "))
    };
    let mut k = people.len();
    loop {
        let s = full(k);
        if measure(&s, 13.0, SANS) <= width || k <= 1 {
            return s;
        }
        k -= 1;
    }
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
