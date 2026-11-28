//! The view half: widgets, palettes and the chart canvas.
use crate::data::{self, Issue};
use crate::{
    AnimKind, App, Filter, Lang, Message, Sort, Tab, ThemePref, LIST_H, LIST_ID, ROW_H, dark_of, progress,
};
use iced::widget::{
    Space, button, canvas, checkbox, column, container, image, mouse_area, opaque, pick_list, radio, row, scrollable, stack,
    text, text_editor, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Font, Length, Padding, Point, Rectangle, Size, Theme, font, mouse};

#[derive(Clone, Copy)]
pub struct Pal {
    pub bg: Color,
    pub panel: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub sel: Color,
    pub hover: Color,
    pub border: Color,
    pub chip: Color,
    pub error: Color,
    pub star: Color,
}

pub fn pal(dark: bool) -> Pal {
    let c = |r, g, b| Color::from_rgb8(r, g, b);
    if dark {
        Pal {
            bg: c(24, 26, 30),
            panel: c(31, 34, 39),
            text: c(232, 234, 238),
            muted: c(160, 168, 180),
            accent: c(90, 170, 225),
            on_accent: c(8, 18, 28),
            sel: c(44, 70, 92),
            hover: c(38, 42, 50),
            border: c(56, 60, 68),
            chip: c(48, 52, 60),
            error: c(255, 138, 128),
            star: c(255, 190, 80),
        }
    } else {
        Pal {
            bg: c(248, 249, 251),
            panel: c(239, 241, 244),
            text: c(30, 34, 40),
            muted: c(92, 100, 112),
            accent: c(0, 110, 170),
            on_accent: c(255, 255, 255),
            sel: c(200, 220, 234),
            hover: c(232, 236, 241),
            border: c(214, 219, 226),
            chip: c(228, 232, 237),
            error: c(176, 0, 32),
            star: c(150, 80, 0),
        }
    }
}

/// One theme definition: Iced's palette for its stock widgets, [`Pal`] for ours.
pub fn theme(dark: bool) -> Theme {
    let p = pal(dark);
    Theme::custom(
        if dark { "Inbox Dark" } else { "Inbox Light" }.to_string(),
        iced::theme::Palette {
            background: p.bg,
            text: p.text,
            primary: p.accent,
            success: p.accent,
            warning: p.star,
            danger: p.error,
        },
    )
}

fn tr(k: &str) -> String {
    rust_i18n::t!(k).to_string()
}

fn with_alpha(c: Color, a: f32) -> Color {
    Color { a: c.a * a.clamp(0.0, 1.0), ..c }
}

fn bg(c: Color) -> Option<Background> {
    Some(Background::Color(c))
}

fn semibold() -> Font {
    Font { weight: font::Weight::Semibold, ..Font::DEFAULT }
}

fn fixed<'a>(h: f32, el: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(el).height(Length::Fixed(h)).align_y(Alignment::Center).into()
}

/// Iced has no ellipsis: cut the title by an estimate of its width and add one.
fn elide(s: &str, max_px: f32, size: f32) -> String {
    let mut w = 0.0;
    for (k, c) in s.char_indices() {
        w += if c.is_ascii() { size * 0.52 } else { size * 1.0 };
        if w > max_px {
            return format!("{}…", s[..k].trim_end());
        }
    }
    s.to_string()
}

/// A flat button: filled when `on`, tinted when hovered.
fn flat<'a>(p: Pal, content: impl Into<Element<'a, Message>>, on: bool) -> button::Button<'a, Message> {
    button(content).padding(0).style(move |_: &Theme, st| {
        let fill = match (on, st) {
            (true, _) => Some(p.sel),
            (_, button::Status::Hovered) => Some(p.hover),
            _ => None,
        };
        button::Style {
            background: fill.map(Background::Color),
            text_color: p.text,
            border: Border { radius: 6.0.into(), ..Border::default() },
            ..button::Style::default()
        }
    })
}

fn filled<'a>(p: Pal, label: String, msg: Option<Message>, primary: bool) -> button::Button<'a, Message> {
    let b = button(container(text(label).size(14)).center_x(Length::Fill).center_y(Length::Fill)).padding(0);
    let b = b.style(move |_: &Theme, st| {
        let (base, fg) = if primary { (p.accent, p.on_accent) } else { (p.chip, p.text) };
        let fill = match st {
            button::Status::Disabled => with_alpha(base, 0.45),
            button::Status::Hovered => Color { r: base.r * 0.92, g: base.g * 0.92, b: base.b * 0.92, a: base.a },
            _ => base,
        };
        button::Style {
            background: bg(fill),
            text_color: if st == button::Status::Disabled { with_alpha(fg, 0.5) } else { fg },
            border: Border { radius: 6.0.into(), ..Border::default() },
            ..button::Style::default()
        }
    });
    match msg {
        Some(m) => b.on_press(m),
        None => b,
    }
}

fn chip<'a>(p: Pal, s: &str, size: f32) -> Element<'a, Message> {
    container(text(s.to_string()).size(size).color(p.muted))
        .padding(Padding { top: 1.0, bottom: 1.0, left: 8.0, right: 8.0 })
        .style(move |_: &Theme| container::Style {
            background: bg(p.chip),
            border: Border { radius: 9.0.into(), ..Border::default() },
            ..container::Style::default()
        })
        .into()
}

/// Draws `c` over `content` with the given opacity of the cover: the cheap way to fade a whole subtree.
fn cover<'a>(content: Element<'a, Message>, color: Color, alpha: f32) -> Element<'a, Message> {
    stack![
        content,
        container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_: &Theme| container::Style { background: bg(with_alpha(color, alpha)), ..Default::default() })
    ]
    .into()
}

#[derive(Clone, PartialEq)]
struct Opt<T> {
    v: T,
    label: String,
}

impl<T> std::fmt::Display for Opt<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let dark = dark_of(app);
    let p = pal(dark);
    let base = row![sidebar(app, p), column![top_bar(app, p), row![list(app, p), detail(app, p)]]].width(Length::Fill).height(Length::Fill);
    let base = container(base)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_: &Theme| container::Style { background: bg(p.bg), text_color: Some(p.text), ..Default::default() });
    stack![base, dialog_layer(app, p)].into()
}

fn sidebar(app: &App, p: Pal) -> Element<'_, Message> {
    let nav = |label: String, f: Filter| -> Element<'_, Message> {
        let on = app.filter == f;
        flat(p, container(text(label).size(14)).padding(Padding { left: 40.0, ..Padding::ZERO }).center_y(Length::Fill), on)
            .width(Length::Fill)
            .height(Length::Fixed(40.0))
            .on_press(Message::FilterPicked(f))
            .into()
    };
    let mut labels = column![].spacing(0);
    for (k, t) in app.tags.iter().enumerate() {
        labels = labels.push(nav(t.clone(), Filter::Tag(k)));
    }
    let top = container(text(tr("app.title")).size(20).font(semibold()))
        .padding(Padding { left: 16.0, ..Padding::ZERO })
        .height(Length::Fixed(56.0))
        .center_y(Length::Fixed(56.0));
    let gear = row![text("⚙").size(15).color(p.muted), Space::new().width(Length::Fixed(10.0)), text(tr("settings")).size(14)]
        .align_y(Alignment::Center);
    let settings = container(
        flat(p, container(gear).padding(Padding { left: 16.0, ..Padding::ZERO }).center_y(Length::Fill), false)
            .width(Length::Fixed(204.0))
            .height(Length::Fixed(40.0))
            .on_press(Message::OpenSettings),
    )
    .padding(Padding { left: 8.0, ..Padding::ZERO })
    .height(Length::Fixed(56.0));
    let col = column![
        top,
        Space::new().height(Length::Fixed(16.0)),
        container(
            column![
                nav(tr("nav.inbox"), Filter::Inbox),
                nav(tr("nav.assigned"), Filter::Assigned),
                nav(tr("nav.starred"), Filter::Starred),
                nav(tr("nav.closed"), Filter::Closed),
            ]
        )
        .padding(Padding { left: 8.0, right: 8.0, ..Padding::ZERO }),
        container(text(tr("nav.labels")).size(12).color(p.muted)).padding(Padding { left: 20.0, ..Padding::ZERO }).height(Length::Fixed(34.0)).center_y(Length::Fixed(34.0)),
        container(scrollable(container(labels).padding(Padding { left: 8.0, right: 8.0, ..Padding::ZERO })).height(Length::Fixed(478.0))),
        settings,
    ];
    container(col)
        .width(Length::Fixed(220.0))
        .height(Length::Fill)
        .style(move |_: &Theme| container::Style {
            background: bg(p.panel),
            border: Border { color: p.border, width: 0.0, radius: 0.0.into() },
            ..Default::default()
        })
        .into()
}

fn top_bar(app: &App, p: Pal) -> Element<'_, Message> {
    let sorts = [Sort::Updated, Sort::Created, Sort::Priority, Sort::Title].map(|s| Opt {
        v: s,
        label: tr(match s {
            Sort::Updated => "sort.updated",
            Sort::Created => "sort.created",
            Sort::Priority => "sort.priority",
            Sort::Title => "sort.title",
        }),
    });
    let cur = sorts.iter().find(|o| o.v == app.sort).cloned();
    let search = text_input(&tr("search.placeholder"), &app.search)
        .id(iced::widget::Id::new("search"))
        .on_input(Message::Search)
        .on_submit(Message::SearchSubmit)
        .size(14)
        .padding(Padding { top: 8.0, bottom: 8.0, left: 8.0, right: 8.0 })
        .width(Length::Fixed(400.0));
    let theme_glyph = if dark_of(app) { "☀" } else { "☾" };
    let r = row![
        Space::new().width(Length::Fixed(16.0)),
        search,
        Space::new().width(Length::Fixed(36.0)),
        pick_list(sorts.to_vec(), cur, |o: Opt<Sort>| Message::SortPicked(o.v)).width(Length::Fixed(120.0)).text_size(14),
        Space::new().width(Length::Fixed(26.0)),
        filled(p, format!("+  {}", tr("new")), Some(Message::NewIssue), true).width(Length::Fixed(140.0)).height(Length::Fixed(32.0)),
        Space::new().width(Length::Fill),
        flat(p, container(text(theme_glyph).size(18)).center_x(Length::Fill).center_y(Length::Fill), false)
            .width(Length::Fixed(32.0))
            .height(Length::Fixed(32.0))
            .on_press(Message::ToggleTheme),
        Space::new().width(Length::Fixed(22.0)),
    ]
    .align_y(Alignment::Center)
    .height(Length::Fixed(56.0));
    container(r)
        .width(Length::Fill)
        .style(move |_: &Theme| container::Style {
            border: Border { color: p.border, width: 0.0, radius: 0.0.into() },
            ..Default::default()
        })
        .into()
}

fn count_label(n: usize) -> String {
    let s = data::fmt_n(n);
    if n == 1 && &*rust_i18n::locale() == "en" { tr("count.one").replace("%{n}", &s) } else { tr("count.many").replace("%{n}", &s) }
}

fn list(app: &App, p: Pal) -> Element<'_, Message> {
    let sort_name = tr(match app.sort {
        Sort::Updated => "sort.updated",
        Sort::Created => "sort.created",
        Sort::Priority => "sort.priority",
        Sort::Title => "sort.title",
    });
    let header = container(
        row![text(count_label(app.view.len())).size(12).color(p.muted), Space::new().width(Length::Fill), text(sort_name).size(12).color(p.muted)]
            .padding(Padding { left: 16.0, right: 16.0, ..Padding::ZERO })
            .align_y(Alignment::Center),
    )
    .height(Length::Fixed(32.0))
    .width(Length::Fill)
    .center_y(Length::Fixed(32.0));

    let n = app.display_len();
    let body: Element<'_, Message> = if n == 0 {
        container(text(tr("empty")).size(14).color(p.muted)).width(Length::Fill).height(Length::Fixed(LIST_H)).center_x(Length::Fill).center_y(Length::Fixed(LIST_H)).into()
    } else {
        let first = app.first_visible(app.scroll_y);
        let last = (first + (LIST_H / ROW_H).ceil() as usize + 3).min(n);
        let mut col = column![];
        let top = app.geometry(first).0;
        col = col.push(Space::new().height(Length::Fixed(top)));
        let mut end = top;
        for i in first..last {
            let (idx, animated) = app.item(i);
            let (_, h) = app.geometry(i);
            end += h;
            let el = row_view(app, p, idx, animated);
            col = col.push(container(el).height(Length::Fixed(h)).width(Length::Fill).clip(true));
        }
        let rest = (app.content_h() - end).max(0.0);
        col = col.push(Space::new().height(Length::Fixed(rest)));
        scrollable(col.width(Length::Fill))
            .id(iced::widget::Id::new(LIST_ID))
            .on_scroll(|v| Message::Scrolled(v.absolute_offset().y))
            .height(Length::Fixed(LIST_H))
            .width(Length::Fill)
            .into()
    };
    container(column![header, body])
        .width(Length::Fixed(480.0))
        .height(Length::Fill)
        .style(move |_: &Theme| container::Style {
            border: Border { color: p.border, width: 1.0, radius: 0.0.into() },
            ..Default::default()
        })
        .into()
}

fn prio_color(prio: u8) -> Color {
    match prio {
        0 => Color::from_rgb8(235, 87, 87),
        1 => Color::from_rgb8(242, 153, 74),
        2 => Color::from_rgb8(56, 152, 236),
        _ => Color::from_rgb8(150, 156, 166),
    }
}

fn row_view<'a>(app: &'a App, p: Pal, idx: usize, animated: bool) -> Element<'a, Message> {
    let i: &Issue = &app.issues[idx];
    let on = app.selected == Some(i.id);
    let mut meta = row![text(format!("{} · {} · {}", i.key, i.author, data::relative(i.updated_ts))).size(12).color(p.muted)]
        .spacing(8)
        .align_y(Alignment::Center);
    for t in i.tags.iter().take(3) {
        meta = meta.push(chip(p, t, 11.0));
    }
    let text_col = column![text(elide(&i.title, 340.0, 15.0)).size(15), meta].spacing(4).width(Length::Fill);
    let avatar = image(app.avatars[i.avatar as usize % app.avatars.len()].clone()).width(32).height(32).border_radius(16.0);
    let star = text(if i.starred { "★" } else { "" }).size(15).color(p.star).width(Length::Fixed(24.0));
    let count = text(i.comments.to_string()).size(12).color(p.muted).width(Length::Fixed(28.0)).align_x(Alignment::End);
    let content = row![
        container(Space::new()).width(Length::Fixed(4.0)).height(Length::Fill).style({
            let c = prio_color(i.priority);
            move |_: &Theme| container::Style { background: bg(c), ..Default::default() }
        }),
        Space::new().width(Length::Fixed(12.0)),
        avatar,
        Space::new().width(Length::Fixed(12.0)),
        text_col,
        star,
        count,
        Space::new().width(Length::Fixed(12.0)),
    ]
    .align_y(Alignment::Center)
    .height(Length::Fixed(ROW_H));
    let b = flat(p, content, on).width(Length::Fill).height(Length::Fixed(ROW_H)).on_press(Message::Select(i.id));
    if animated && let Some(a) = &app.anim {
        let pr = app.anim_p(a);
        let alpha = if a.kind == AnimKind::Insert { 1.0 - pr } else { pr };
        return cover(b.into(), p.bg, alpha);
    }
    b.into()
}

fn detail(app: &App, p: Pal) -> Element<'_, Message> {
    let tab = |label: String, t: Tab| -> Element<'_, Message> {
        let on = app.tab == t;
        flat(p, container(text(label).size(14)).center_x(Length::Fill).center_y(Length::Fill), on)
            .width(Length::Fixed(160.0))
            .height(Length::Fixed(32.0))
            .on_press(Message::TabPicked(t))
            .into()
    };
    let strip = container(
        row![tab(tr("tab.conversation"), Tab::Conversation), tab(tr("tab.edit"), Tab::Edit), tab(tr("tab.insights"), Tab::Insights)]
            .padding(Padding { left: 8.0, ..Padding::ZERO }),
    )
    .height(Length::Fixed(44.0))
    .center_y(Length::Fixed(44.0));
    // The tab strip's tab centres are 780 / 940 / 1100: x 700 + 8 + 160 k + 80 → k·160 + 788; close enough to the
    // pinned 780 that every hit lands inside the button.
    let body: Element<'_, Message> = match app.selected.and_then(|id| app.issue(id)) {
        None => container(text(tr("select")).size(14).color(p.muted)).width(Length::Fill).height(Length::Fill).center_x(Length::Fill).center_y(Length::Fill).into(),
        Some(i) => {
            let inner = match app.tab {
                Tab::Conversation => conversation(app, p, i),
                Tab::Edit => edit_form(app, p),
                Tab::Insights => insights(app, p),
            };
            // Tab switch: the new panel slides in 24 px and fades in over 180 ms; with reduced motion, fade only.
            let tp = progress(app.tab_t0, app.now, 180);
            let sp = progress(app.sel_t0, app.now, 120);
            let dir = if (app.tab as u8) >= (app.tab_from as u8) { 1.0 } else { -1.0 };
            let off = if app.reduce { 0.0 } else { 24.0 * (1.0 - tp) };
            let pad = if dir > 0.0 { Padding { left: off, ..Padding::ZERO } } else { Padding { right: off, ..Padding::ZERO } };
            let moved = container(inner).padding(pad).width(Length::Fill).height(Length::Fill);
            cover(moved.into(), p.bg, 1.0 - tp.min(sp))
        }
    };
    container(column![strip, body])
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn conversation<'a>(app: &'a App, p: Pal, i: &'a Issue) -> Element<'a, Message> {
    let ja = app.lang == Lang::Ja;
    let close_label = tr(if i.closed { "action.reopen" } else { "action.close" });
    let head = row![
        text(i.title.clone()).size(20).font(semibold()).width(Length::Fill),
        Space::new().width(Length::Fixed(16.0)),
        filled(p, close_label, Some(Message::CloseIssue), false).width(Length::Fixed(120.0)).height(Length::Fixed(36.0)),
    ]
    .align_y(Alignment::Start);
    let avatar = image(app.avatars[i.avatar as usize % app.avatars.len()].clone()).width(48).height(48).border_radius(24.0);
    let who = row![
        avatar,
        Space::new().width(Length::Fixed(8.0)),
        column![
            text(i.author.clone()).size(14),
            text(format!("{} · {}", data::fmt_date(i.created_ts, ja), data::relative(i.created_ts))).size(12).color(p.muted),
        ]
        .spacing(2),
    ]
    .align_y(Alignment::Center);
    let pill_bg = if i.closed { p.chip } else { p.accent };
    let pill_fg = if i.closed { p.muted } else { p.on_accent };
    let pill = container(text(tr(if i.closed { "status.closed" } else { "status.open" })).size(12).color(pill_fg))
        .padding(Padding { top: 1.0, bottom: 1.0, left: 10.0, right: 10.0 })
        .style(move |_: &Theme| container::Style { background: bg(pill_bg), border: Border { radius: 10.0.into(), ..Default::default() }, ..Default::default() });
    let mut meta = row![pill].spacing(8).align_y(Alignment::Center);
    if !i.assignee.is_empty() {
        meta = meta.push(text(i.assignee.clone()).size(12).color(p.muted));
    }
    for t in &i.tags {
        meta = meta.push(chip(p, t, 12.0));
    }
    let mut body = column![].spacing(14).max_width(680);
    for para in i.body.split("\n\n") {
        body = body.push(text(para.to_string()).size(14).line_height(iced::widget::text::LineHeight::Relative(1.4)));
    }
    container(scrollable(column![head, who, meta, body].spacing(10).padding(Padding { top: 14.0, left: 20.0, right: 24.0, bottom: 20.0 }).width(Length::Fill)).height(Length::Fill)).into()
}

fn field_error<'a>(p: Pal, msg: Option<String>, h: f32) -> Element<'a, Message> {
    fixed(h, text(msg.unwrap_or_default()).size(12).color(p.error))
}

fn edit_form(app: &App, p: Pal) -> Element<'_, Message> {
    let Some(e) = &app.edit else { return Space::new().into() };
    let (te, ge, be) = app.errors();
    let any = te.is_some() || ge.is_some() || be.is_some();
    let tlen = e.title.chars().count();
    let title_msg = te.or_else(|| if tlen > 100 { Some(format!("{tlen}/120")) } else { None });
    let title_color_err = tlen <= 120 && e.title.trim().is_empty() || tlen > 120;
    let label = |k: &str| fixed(20.0, text(tr(k)).size(12).color(p.muted));
    let prios: Vec<Opt<u8>> = (0..4u8).map(|k| Opt { v: k, label: tr(["priority.0", "priority.1", "priority.2", "priority.3"][k as usize]) }).collect();
    let cur_p = prios.iter().find(|o| o.v == e.priority).cloned();
    let mut people: Vec<Opt<String>> = vec![Opt { v: String::new(), label: tr("nobody") }];
    people.extend(app.people.iter().map(|n| Opt { v: n.clone(), label: n.clone() }));
    let cur_a = people.iter().find(|o| o.v == e.assignee).cloned();
    let id = e.id;
    let body_len = e.body.text().chars().count();
    let _ = (id, body_len);
    let _ = title_color_err;
    let save = filled(p, tr("save"), if any { None } else { Some(Message::Save) }, true).width(Length::Fixed(100.0)).height(Length::Fixed(40.0));
    let col = column![
        Space::new().height(Length::Fixed(20.0)),
        label("field.title"),
        text_input("", &e.title).on_input(Message::Title).size(15).padding(Padding { top: 9.0, bottom: 9.0, left: 8.0, right: 8.0 }).width(Length::Fixed(540.0)),
        Space::new().height(Length::Fixed(4.0)),
        field_error(p, title_msg, 20.0),
        Space::new().height(Length::Fixed(8.0)),
        label("field.tags"),
        text_input("", &e.tags).on_input(Message::Tags).size(15).padding(Padding { top: 7.0, bottom: 7.0, left: 8.0, right: 8.0 }).width(Length::Fixed(540.0)),
        Space::new().height(Length::Fixed(4.0)),
        field_error(p, ge, 18.0),
        Space::new().height(Length::Fixed(6.0)),
        text_editor(&e.body).on_action(Message::Body).size(14).height(Length::Fixed(320.0)).padding(Padding { top: 4.0, bottom: 4.0, left: 0.0, right: 0.0 }),
        field_error(p, be, 20.0),
        container(
            row![
                pick_list(prios, cur_p, |o: Opt<u8>| Message::Priority(o.v)).width(Length::Fixed(110.0)).text_size(14),
                Space::new().width(Length::Fixed(30.0)),
                pick_list(people, cur_a, |o: Opt<String>| Message::Assignee(o.v)).width(Length::Fixed(150.0)).text_size(14),
                Space::new().width(Length::Fill),
                filled(p, tr("cancel"), Some(Message::Cancel), false).width(Length::Fixed(100.0)).height(Length::Fixed(40.0)),
                Space::new().width(Length::Fixed(6.0)),
                save,
            ]
            .align_y(Alignment::Center)
        )
        .width(Length::Fixed(526.0))
        .height(Length::Fixed(40.0)),
    ];
    container(col).padding(Padding { left: 20.0, ..Padding::ZERO }).into()
}

struct Chart {
    counts: [u32; 12],
    labels: [String; 12],
    p: Pal,
}

impl canvas::Program<Message> for Chart {
    type State = ();

    fn draw(&self, _s: &(), renderer: &iced::Renderer, _t: &Theme, bounds: Rectangle, _c: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut f = canvas::Frame::new(renderer, bounds.size());
        let (l, r, top, bot) = (36.0_f32, 8.0_f32, 24.0_f32, 28.0_f32);
        let w = bounds.width - l - r;
        let h = bounds.height - top - bot;
        let max = data::nice(*self.counts.iter().max().unwrap_or(&1)).max(1) as f32;
        for k in 0..=2 {
            let y = top + h - h * k as f32 / 2.0;
            f.fill_rectangle(Point::new(l, y), Size::new(w, 1.0), with_alpha(self.p.border, if k == 0 { 1.0 } else { 0.6 }));
            f.fill_text(canvas::Text {
                content: format!("{}", (max * k as f32 / 2.0) as u32),
                position: Point::new(l - 6.0, y),
                color: self.p.muted,
                size: 11.0.into(),
                align_x: iced::alignment::Horizontal::Right.into(),
                align_y: iced::alignment::Vertical::Center,
                ..Default::default()
            });
        }
        let slot = w / 12.0;
        for (k, &c) in self.counts.iter().enumerate() {
            let bh = h * c as f32 / max;
            let x = l + slot * k as f32 + slot * 0.18;
            f.fill_rectangle(Point::new(x, top + h - bh), Size::new(slot * 0.64, bh), self.p.accent);
            f.fill_text(canvas::Text {
                content: c.to_string(),
                position: Point::new(x + slot * 0.32, top + h - bh - 3.0),
                color: self.p.text,
                size: 11.0.into(),
                align_x: iced::alignment::Horizontal::Center.into(),
                align_y: iced::alignment::Vertical::Bottom,
                ..Default::default()
            });
            f.fill_text(canvas::Text {
                content: self.labels[k].clone(),
                position: Point::new(x + slot * 0.32, top + h + 8.0),
                color: self.p.muted,
                size: 11.0.into(),
                align_x: iced::alignment::Horizontal::Center.into(),
                align_y: iced::alignment::Vertical::Top,
                ..Default::default()
            });
        }
        vec![f.into_geometry()]
    }
}

fn insights(app: &App, p: Pal) -> Element<'_, Message> {
    let ja = app.lang == Lang::Ja;
    let first = data::first_week_start();
    let labels: [String; 12] = std::array::from_fn(|k| data::fmt_md(first + k as i64 * 7 * 86400, ja));
    let chart = Chart { counts: app.chart, labels, p };
    let prio = (0..4)
        .map(|k| format!("{}: {}", tr(["priority.0", "priority.1", "priority.2", "priority.3"][k]), data::fmt_n(app.prio_n[k])))
        .collect::<Vec<_>>()
        .join("   ");
    let col = column![
        text(tr("chart.title")).size(16).font(semibold()),
        canvas(chart).width(Length::Fixed(540.0)).height(Length::Fixed(320.0)),
        text(format!("{}   {}", tr("open.count").replace("%{n}", &data::fmt_n(app.open_n)), tr("closed.count").replace("%{n}", &data::fmt_n(app.closed_n)))).size(14),
        text(prio).size(14),
    ]
    .spacing(12)
    .padding(Padding { top: 16.0, left: 20.0, ..Padding::ZERO });
    col.into()
}

fn dialog_layer(app: &App, p: Pal) -> Element<'_, Message> {
    let pr = progress(app.dlg_t0, app.now, 150);
    let a = if app.dlg_open { pr } else { 1.0 - pr };
    if !app.dlg_open && app.dlg_t0.is_none() {
        return Space::new().into();
    }
    let ja = app.lang == Lang::Ja;
    let lang = row![
        radio("English", Lang::En, Some(app.lang), Message::SetLang).size(18).text_size(14),
        radio("日本語", Lang::Ja, Some(app.lang), Message::SetLang).size(18).text_size(14),
    ]
    .spacing(24);
    let theme_row = row![
        radio(tr("light"), ThemePref::Light, Some(app.pref), Message::SetTheme).size(18).text_size(14),
        radio(tr("dark"), ThemePref::Dark, Some(app.pref), Message::SetTheme).size(18).text_size(14),
        radio(tr("system"), ThemePref::System, Some(app.pref), Message::SetTheme).size(18).text_size(14),
    ]
    .spacing(24);
    let _ = ja;
    let card_col = column![
        fixed(28.0, text(tr("settings")).size(20).font(semibold())),
        Space::new().height(Length::Fixed(12.0)),
        fixed(16.0, text(tr("language")).size(12).color(p.muted)),
        Space::new().height(Length::Fixed(4.0)),
        fixed(24.0, lang),
        Space::new().height(Length::Fixed(22.0)),
        fixed(16.0, text(tr("theme")).size(12).color(p.muted)),
        Space::new().height(Length::Fixed(4.0)),
        fixed(24.0, theme_row),
        Space::new().height(Length::Fixed(20.0)),
        fixed(16.0, text(tr("motion")).size(12).color(p.muted)),
        Space::new().height(Length::Fixed(18.0)),
        fixed(24.0, checkbox(app.reduce).label(tr("reduce")).on_toggle(Message::SetReduce).size(18).text_size(14)),
        Space::new().height(Length::Fixed(58.0)),
        row![Space::new().width(Length::Fill), filled(p, tr("close"), Some(Message::CloseSettings), false).width(Length::Fixed(100.0)).height(Length::Fixed(36.0))],
    ];
    let card = container(card_col)
        .padding(Padding { top: 24.0, left: 24.0, right: 30.0, bottom: 0.0 })
        .width(Length::Fixed(480.0))
        .height(Length::Fixed(360.0))
        .style(move |_: &Theme| container::Style {
            background: bg(p.panel),
            border: Border { color: p.border, width: 1.0, radius: 8.0.into() },
            ..Default::default()
        });
    // Iced cannot scale a subtree, so the dialog rises 8 px and fades; reduced motion keeps the fade only.
    let rise = if app.reduce { 0.0 } else { 8.0 * (1.0 - a) };
    let faded = cover(card.into(), p.panel, 1.0 - a);
    let placed = container(container(faded).width(Length::Fixed(480.0)).height(Length::Fixed(360.0)))
        .padding(Padding { top: rise, ..Padding::ZERO })
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_: &Theme| container::Style { background: bg(Color { a: 0.45 * a, ..Color::BLACK }), ..Default::default() });
    opaque(mouse_area(placed))
}
