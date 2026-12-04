//! Everything drawn: the sidebar, the top bar, the list, the message view, the composer, the
//! preview overlay and the settings dialog. Each region is placed at the pinned rectangle of
//! SPEC §2 and returns the actions its widgets asked for.
use std::ops::Range;
use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{
    Align, Align2, Color32, EventFilter, FontFamily, FontId, Galley, Id, Key, Margin, Modal, Modifiers, Rect, Response,
    RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Role, WidgetInfo, accesskit, pos2, vec2,
};
use rust_i18n::t;

use crate::app::{Act, App, LIST_ID, Opened, ROW_H, ThemePref, View};
use crate::mail::{self, DRAFTS, Row, Store};
use crate::rich::{Line, Span};
use crate::theme::{self, Pal, SHEET, SHEET_LINK, SHEET_TEXT};

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

fn icon(ui: &Ui, name: &str, center: egui::Pos2, color: Color32) {
    egui::Image::from_uri(format!("bytes://icon/{name}.svg")).tint(color).paint_at(ui, Rect::from_center_size(center, vec2(16.0, 16.0)));
}

/// An accessible name for a widget AccessKit would otherwise know only by its glyph.
fn name(ctx: &egui::Context, r: &Response, label: &str) {
    ctx.accesskit_node_builder(r.id, |b| b.set_label(label));
}

/// Ties an error to its field for AccessKit: `invalid`, with the message as the description.
fn describe(ctx: &egui::Context, r: &Response, err: Option<&str>) {
    ctx.accesskit_node_builder(r.id, |b| match err {
        Some(m) => {
            b.set_invalid(accesskit::Invalid::True);
            b.set_description(m.to_string());
        }
        None => {
            b.clear_invalid();
            b.clear_description();
        }
    });
}

fn focus_ring(ui: &Ui, r: &Response, p: &Pal) {
    if r.has_focus() {
        ui.painter().rect_stroke(r.rect.shrink(1.0), 6.0, Stroke::new(2.0, p.accent), StrokeKind::Inside);
    }
}

/// Appends `text` to a job, with the search marks (byte ranges of the whole line, `base` being
/// where `text` starts in it) drawn on the highlight colour.
fn append(job: &mut LayoutJob, text: &str, base: usize, marks: &[Range<usize>], fmt: &TextFormat, mark: Color32) {
    let mut at = 0;
    for m in marks {
        let (s, e) = (m.start.saturating_sub(base).min(text.len()), m.end.saturating_sub(base).min(text.len()));
        if e <= at || s >= e {
            continue;
        }
        let s = s.max(at);
        if s > at {
            job.append(&text[at..s], 0.0, fmt.clone());
        }
        job.append(&text[s..e], 0.0, TextFormat { background: mark, ..fmt.clone() });
        at = e;
    }
    if at < text.len() {
        job.append(&text[at..], 0.0, fmt.clone());
    }
}

/// Words of a right-to-left line in reading order, for placing right to left: egui shapes each
/// run of one font (an Arabic word comes out right to left) but has no bidi between runs. A run
/// of left-to-right words keeps its own order. Each group is `(byte offset, text, glued)`: a glued
/// group follows the one before with no space. Punctuation that ends a word but is drawn by a
/// different font than the word is its own glued group, so it lands at the word's left: a
/// right-to-left word's `.` or `?`, a left-to-right word's `،`. Punctuation from the word's own
/// font is shaped with it and already lands there.
fn rtl_groups(text: &str) -> Vec<(usize, &str, bool)> {
    let mut groups: Vec<(usize, usize, bool, bool)> = Vec::new();
    let mut i = 0;
    for w in text.split(' ') {
        let letters = w.chars().any(char::is_alphanumeric);
        let rtl = mail::is_rtl(w) || !letters;
        let core = if !letters {
            w.len()
        } else if rtl {
            w.trim_end_matches(|c: char| c.is_ascii_punctuation()).len()
        } else {
            w.trim_end_matches(|c: char| !c.is_ascii() && !c.is_alphanumeric()).len()
        };
        match groups.last_mut() {
            Some(g) if !g.2 && !rtl => g.1 = i + core,
            _ => groups.push((i, i + core, rtl, false)),
        }
        if core < w.len() {
            groups.push((i + core, i + w.len(), true, true));
        }
        i += w.len() + 1;
    }
    groups.into_iter().filter(|g| g.1 > g.0).map(|(s, e, _, glued)| (s, &text[s..e], glued)).collect()
}

#[cfg(test)]
mod rtl_tests {
    use super::rtl_groups;

    #[test]
    fn punctuation_from_another_font_is_its_own_group() {
        let g: Vec<_> = rtl_groups("مرحبا Ada، أرسلت الملف. يوم الخميس؟").into_iter().map(|g| (g.1, g.2)).collect();
        assert_eq!(
            g,
            [("مرحبا", false), ("Ada", false), ("،", true), ("أرسلت", false), ("الملف", false), (".", true), ("يوم", false), ("الخميس؟", false)]
        );
    }
}

/// A right-to-left paragraph, laid out by hand. A row of word labels leaves gaps that do not
/// match the shaped words, so the words (`(word, a space in its style, glued)`, in reading order)
/// are broken into lines first, and each line is then one galley with its words placed right to
/// left, separated by the font's own space. Links in it are drawn but cannot be clicked.
fn rtl_paragraph(ui: &mut Ui, words: &[(RichText, RichText, bool)], size: f32) {
    let width = ui.available_width();
    let style = ui.style().clone();
    let job_of = |parts: &[&RichText]| {
        let mut job = LayoutJob::default();
        for part in parts {
            (*part).clone().append_to(&mut job, &style, egui::FontSelection::Default, Align::Center);
        }
        job
    };
    let mut lines: Vec<Vec<usize>> = vec![Vec::new()];
    let mut used = 0.0;
    for (k, (w, _, glued)) in words.iter().enumerate() {
        let wide = ui.painter().layout_job(job_of(&[w])).size().x;
        let n = lines.len() - 1;
        let gap = if lines[n].is_empty() || *glued { 0.0 } else { size * 0.28 };
        if !lines[n].is_empty() && !glued && used + gap + wide > width {
            lines.push(vec![k]);
            used = wide;
        } else {
            lines[n].push(k);
            used += gap + wide;
        }
    }
    for line in lines {
        let mut parts: Vec<&RichText> = Vec::new();
        for (j, &k) in line.iter().enumerate().rev() {
            parts.push(&words[k].0);
            if j > 0 && !words[k].2 {
                parts.push(&words[k].1);
            }
        }
        let g = ui.painter().layout_job(job_of(&parts));
        let (rect, _) = ui.allocate_exact_size(vec2(width, g.size().y), Sense::hover());
        ui.painter().galley(pos2(rect.right() - g.size().x, rect.top()), g, Color32::PLACEHOLDER);
    }
}

/// One line of a row, elided with "…" only when it does not fit (SPEC §2). Right-to-left text
/// keeps its first words and loses its last ones, at the visual left.
fn line_galley(ui: &Ui, text: &str, marks: &[Range<usize>], font: FontId, color: Color32, mark: Color32, width: f32) -> (Arc<Galley>, bool) {
    let fmt = TextFormat { font_id: font, color, ..Default::default() };
    let text = text.trim();
    if !mail::is_rtl(text) {
        let mut job = LayoutJob::default();
        append(&mut job, text, 0, marks, &fmt, mark);
        job.wrap = TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
        return (ui.painter().layout_job(job), false);
    }
    let groups = rtl_groups(text);
    let mut keep = groups.len();
    loop {
        let mut job = LayoutJob::default();
        if keep < groups.len() {
            job.append("… ", 0.0, fmt.clone());
        }
        for (k, (start, g, glued)) in groups[..keep].iter().enumerate().rev() {
            append(&mut job, g, *start, marks, &fmt, mark);
            if k > 0 && !glued {
                job.append(" ", 0.0, fmt.clone());
            }
        }
        let g = ui.painter().layout_job(job);
        if g.size().x <= width || keep <= 1 {
            return (g, true);
        }
        keep -= 1;
    }
}

fn plain_galley(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32) -> (Arc<Galley>, bool) {
    line_galley(ui, text, &[], font, color, Color32::TRANSPARENT, width)
}

/// Middle elision for file names, so the extension stays (SPEC §4).
fn middle_elide(ui: &Ui, name: &str, font: &FontId, width: f32) -> String {
    let w = |s: &str| ui.painter().layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE).size().x;
    if w(name) <= width {
        return name.to_string();
    }
    let chars: Vec<char> = name.chars().collect();
    let mut keep = chars.len();
    while keep > 2 {
        keep -= 1;
        let head = keep.div_ceil(2);
        let tail = keep - head;
        let s: String = chars[..head].iter().chain(['…'].iter()).chain(chars[chars.len() - tail..].iter()).collect();
        if w(&s) <= width {
            return s;
        }
    }
    "…".into()
}

/// Where the panes sit in a window of this size. The sidebar keeps 220 and the list 480, giving
/// way to 360 below 1280 wide; the message pane takes the rest. At 1280 × 800 every edge is
/// SPEC §2's.
#[derive(Clone, Copy)]
struct Lay {
    w: f32,
    h: f32,
    /// The message pane's left edge, which is the list's right edge.
    x: f32,
    /// Under 560 px the message pane's Reply and Archive close up to their icons.
    compact: bool,
}

fn lay(ctx: &egui::Context) -> Lay {
    let r = ctx.content_rect();
    let x = 220.0 + (r.width() - 800.0).clamp(360.0, 480.0);
    Lay { w: r.width(), h: r.height(), x, compact: r.width() - x < 560.0 }
}

impl App {
    /// One frame.
    pub fn frame(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        self.poll_store();
        rust_i18n::set_locale(if self.ja { "ja" } else { "en" });
        let p = theme::pal(ctx.theme() == egui::Theme::Dark);
        let mut acts = Vec::new();
        // The preview and the dialog take Escape before the views see it.
        self.preview_overlay(&ctx, &p, &mut acts);
        self.settings_dialog(&ctx, &p);
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(p.bg)).show(root, |ui| {
            let Lay { w, h, x, .. } = lay(ui.ctx());
            ui.painter().rect_filled(Rect::from_min_max(pos2(0.0, 0.0), pos2(220.0, h)), 0.0, p.panel);
            ui.painter().vline(220.0, 0.0..=h, Stroke::new(1.0, p.border));
            ui.painter().vline(x, 56.0..=h, Stroke::new(1.0, p.border));
            ui.painter().hline(220.0..=w, 56.0, Stroke::new(1.0, p.border));
            // Drawn in the Tab order of SPEC §3: search, theme, folders, list, toolbar, message.
            self.top_bar(ui, &p);
            self.sidebar(ui, &p, &mut acts);
            self.list(ui, &p, &mut acts);
            self.detail(ui, &p, &mut acts);
        });
        if !self.settings
            && self.preview.is_none()
            && self.composer.is_none()
            && !ctx.memory(|m| m.has_focus(Id::unique("search")))
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            // Escape in the message view hands the keyboard back to the list.
            ctx.memory_mut(|m| m.request_focus(Id::unique(LIST_ID)));
        }
        self.apply(&ctx, acts);
    }

    fn top_bar(&mut self, ui: &mut Ui, p: &Pal) {
        let ctx = ui.ctx().clone();
        let sr = Rect::from_min_max(pos2(236.0, 12.0), pos2(636.0, 44.0));
        let search_id = Id::unique("search");
        let focused = ctx.memory(|m| m.has_focus(search_id));
        let (esc, down) = if focused { ctx.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::ArrowDown))) } else { (false, false) };
        let resp = ui.put(
            sr,
            TextEdit::singleline(&mut self.search)
                .id(search_id)
                .hint_text(t!("search.placeholder"))
                .align(Align2::LEFT_CENTER)
                .margin(Margin { left: 32, right: 8, top: 6, bottom: 6 })
                .desired_width(sr.width()),
        );
        icon(ui, "search", pos2(254.0, 28.0), p.muted);
        name(&ctx, &resp, &t!("search.placeholder"));
        let mut changed = resp.changed();
        if esc && !self.search.is_empty() {
            self.search.clear();
            changed = true;
        }
        if changed {
            let s = self.search.clone();
            self.set_search(&s);
        }
        if down {
            // Down from the field lands on the list's first row, whatever was selected.
            ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown));
            ctx.memory_mut(|m| m.request_focus(Id::unique(LIST_ID)));
            self.selected = None;
            self.move_selection(1);
        }

        let tr = Rect::from_center_size(pos2(lay(&ctx).w - 38.0, 28.0), vec2(32.0, 32.0));
        let dark = ui.visuals().dark_mode;
        let b = ui.interact(tr, Id::unique("theme-toggle"), Sense::click());
        if b.hovered() {
            ui.painter().rect_filled(tr, 6.0, p.hover);
        }
        icon(ui, if dark { "sun" } else { "moon" }, tr.center(), p.text);
        focus_ring(ui, &b, p);
        b.widget_info(|| WidgetInfo::labeled(Role::Button, true, t!("theme").to_string()));
        if b.clicked() {
            self.theme = if dark { ThemePref::Light } else { ThemePref::Dark };
            self.apply_theme(&ctx);
        }
    }

    pub fn apply_theme(&self, ctx: &egui::Context) {
        ctx.set_theme(match self.theme {
            ThemePref::Light => egui::ThemePreference::Light,
            ThemePref::Dark => egui::ThemePreference::Dark,
            ThemePref::System => egui::ThemePreference::System,
        });
    }

    fn sidebar(&mut self, ui: &mut Ui, p: &Pal, acts: &mut Vec<Act>) {
        let ctx = ui.ctx().clone();
        ui.painter().text(pos2(20.0, 28.0), Align2::LEFT_CENTER, t!("app.title"), semibold(18.0), p.text);
        let names = [t!("folder.inbox"), t!("folder.sent"), t!("folder.archive"), t!("folder.drafts")];
        for (k, (label, ic)) in names.iter().zip(["inbox", "sent", "archive", "drafts"]).enumerate() {
            let r = Rect::from_min_size(pos2(8.0, 72.0 + 40.0 * k as f32), vec2(204.0, 40.0));
            let resp = ui.interact(r, Id::unique(("folder", k)), Sense::click());
            let active = self.folder == k;
            if active {
                ui.painter().rect_filled(r, 8.0, p.sel);
            } else if resp.hovered() {
                ui.painter().rect_filled(r, 8.0, p.hover);
            }
            focus_ring(ui, &resp, p);
            icon(ui, ic, pos2(r.left() + 20.0, r.center().y), p.text);
            ui.painter().text(pos2(r.left() + 40.0, r.center().y), Align2::LEFT_CENTER, label, FontId::proportional(14.0), p.text);
            let n = self.counts[k];
            if n > 0 {
                ui.painter().text(pos2(r.right() - 12.0, r.center().y), Align2::RIGHT_CENTER, mail::group(n), FontId::proportional(12.0), p.muted);
            }
            let spoken = if n > 0 && k != DRAFTS { format!("{label}, {n} {}", t!("unread")) } else { label.to_string() };
            resp.widget_info(|| WidgetInfo::selected(Role::Button, true, active, spoken.clone()));
            if resp.clicked() {
                acts.push(Act::Folder(k));
            }
        }
        // Settings sits at the sidebar's foot, whatever the window's height.
        let y = lay(&ctx).h - 36.0;
        let sr = Rect::from_center_size(pos2(110.0, y), vec2(204.0, 36.0));
        let b = ui.interact(sr, Id::unique("settings-button"), Sense::click());
        if b.hovered() {
            ui.painter().rect_filled(sr, 8.0, p.hover);
        }
        focus_ring(ui, &b, p);
        icon(ui, "settings", pos2(28.0, y), p.text);
        ui.painter().text(pos2(48.0, y), Align2::LEFT_CENTER, t!("settings"), FontId::proportional(14.0), p.text);
        b.widget_info(|| WidgetInfo::labeled(Role::Button, true, t!("settings").to_string()));
        if self.return_focus {
            self.return_focus = false;
            b.request_focus();
        }
        if b.clicked() {
            acts.push(Act::Settings);
        }
        let _ = ctx;
    }

    fn list(&mut self, ui: &mut Ui, p: &Pal, acts: &mut Vec<Act>) {
        let ctx = ui.ctx().clone();
        let n = self.rows.len();
        let count = if n == 1 { t!("count.one") } else { t!("count.other", n = mail::group(n)) };
        ui.painter().text(pos2(236.0, 72.0), Align2::LEFT_CENTER, count, FontId::proportional(12.0), p.muted);
        let order = if self.query.is_empty() { t!("order.newest") } else { t!("order.relevance") };
        let Lay { h, x, .. } = lay(&ctx);
        ui.painter().text(pos2(x - 16.0, 72.0), Align2::RIGHT_CENTER, order, FontId::proportional(12.0), p.muted);

        let body = Rect::from_min_max(pos2(221.0, 88.0), pos2(x, h));
        self.list_h = body.height();
        let list_id = Id::unique(LIST_ID);
        let lr = ui.interact(body, list_id, Sense::focusable_noninteractive());
        ctx.accesskit_node_builder(list_id, |b| {
            b.set_role(accesskit::Role::List);
            b.set_label(t!("list").to_string());
            b.set_size_of_set(n);
        });
        if lr.has_focus() {
            ctx.memory_mut(|m| m.set_focus_lock_filter(list_id, EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() }));
            let big = n as i64;
            let keys = [(Key::ArrowUp, -1), (Key::ArrowDown, 1), (Key::PageUp, -10), (Key::PageDown, 10), (Key::Home, -big), (Key::End, big)];
            for (key, d) in keys {
                let times = ctx.input(|i| i.num_presses(key));
                for _ in 0..times {
                    self.move_selection(d);
                }
            }
            let plain = |k: Key| ctx.input(|i| i.modifiers.is_none() && i.key_pressed(k));
            if let Some(sel) = self.selected {
                if plain(Key::Enter) {
                    acts.push(Act::Open(sel));
                }
                if plain(Key::U) {
                    acts.push(Act::Unread);
                }
                if plain(Key::S) {
                    acts.push(Act::Star);
                }
                if plain(Key::E) {
                    acts.push(Act::Archive);
                }
                if plain(Key::R) {
                    acts.push(Act::Open(sel));
                    acts.push(Act::Reply);
                }
            }
        }
        let Some(store) = &self.store else {
            ui.painter().text(body.center(), Align2::CENTER_CENTER, "…", FontId::proportional(14.0), p.muted);
            return;
        };
        if n == 0 && self.anim.is_none() {
            let say = if self.load_failed { t!("load.failed") } else { t!("empty") };
            ui.painter().text(body.center(), Align2::CENTER_CENTER, say, FontId::proportional(14.0), p.muted);
            return;
        }

        // The archived row leaves: it fades and its height goes 72 → 0 in 200 ms; with reduced
        // motion it fades and then the gap closes at once (SPEC §7).
        let mut finished = false;
        let (anim_h, anim_a) = match &self.anim {
            Some(a) => {
                let pr = ctx.animate_value_with_time(Id::unique(("row", a.serial)), 1.0, 0.2);
                finished = pr >= 1.0;
                if self.reduce { (if finished { 0.0 } else { ROW_H }, 1.0 - pr) } else { (ROW_H * (1.0 - ease_out(pr)), 1.0 - pr) }
            }
            None => (ROW_H, 1.0),
        };
        let rows = &self.rows;
        let anim = self.anim.as_ref().map(|a| (a.at, &a.ghost));
        let disp_len = rows.len() + usize::from(anim.is_some());
        let disp = |k: usize| -> &Row {
            match anim {
                Some((at, g)) if k == at => g,
                Some((at, _)) if k > at => &rows[k - 1],
                _ => &rows[k],
            }
        };
        let ctxr = RowCtx { store, folder: self.folder, query: &self.query, ja: self.ja, p, n: rows.len(), right: x - 16.0 };
        let selected = self.selected;
        let mut clicked = None;
        let mut area = egui::ScrollArea::vertical().id_salt("rows").auto_shrink([false, false]);
        if let Some(y) = self.scroll_to.take() {
            area = area.vertical_scroll_offset(y);
        }
        let out = ui
            .scope_builder(UiBuilder::new().max_rect(body).accessibility_parent(list_id), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                match anim {
                    // egui's own virtual list: only the rows in view are laid out.
                    None => area.show_rows(ui, ROW_H, disp_len, |ui, range| {
                        for k in range {
                            let row = disp(k);
                            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
                            let resp = draw_row(ui, &ctxr, row, r, ROW_H, 1.0, selected == Some(row.conv), k);
                            if resp.clicked() {
                                clicked = Some(row.conv);
                            }
                        }
                    }),
                    // While one row shrinks the heights differ, so the visible rows are placed by hand.
                    Some((at, _)) => {
                        let total = disp_len as f32 * ROW_H + (anim_h - ROW_H);
                        area.show_viewport(ui, |ui, vp| {
                            ui.set_min_size(vec2(ui.available_width(), total));
                            let origin = ui.min_rect().min;
                            let first = ((vp.min.y / ROW_H) as usize).saturating_sub(2);
                            let last = ((vp.max.y / ROW_H) as usize + 3).min(disp_len);
                            for k in first..last {
                                let shift = if k > at { anim_h - ROW_H } else { 0.0 };
                                let (rh, a) = if k == at { (anim_h, anim_a) } else { (ROW_H, 1.0) };
                                let r = Rect::from_min_size(pos2(origin.x, origin.y + k as f32 * ROW_H + shift), vec2(ui.available_width(), ROW_H));
                                let row = disp(k);
                                let resp = draw_row(ui, &ctxr, row, r, rh, a, k != at && selected == Some(row.conv), k);
                                if resp.clicked() && k != at {
                                    clicked = Some(row.conv);
                                }
                            }
                        })
                    }
                }
            })
            .inner;
        self.scroll_y = out.state.clamped_offset().y;
        if lr.has_focus() {
            ui.painter().rect_stroke(body.shrink(1.0), 0.0, Stroke::new(2.0, p.accent), StrokeKind::Inside);
        }
        if let Some(c) = clicked {
            acts.push(Act::Open(c));
            ctx.memory_mut(|m| m.request_focus(list_id));
        }
        if finished {
            self.anim = None;
            ctx.request_repaint();
        }
    }

    fn detail(&mut self, ui: &mut Ui, p: &Pal, acts: &mut Vec<Act>) {
        let ctx = ui.ctx().clone();
        let Lay { w, h, x, .. } = lay(&ctx);
        if self.composer.is_some() {
            self.composer_view(ui, p, acts);
            return;
        }
        self.toolbar(ui, p, acts);
        let (Some(o), Some(s)) = (&self.opened, &self.store) else {
            let r = Rect::from_min_max(pos2(x, 100.0), pos2(w, h));
            ui.painter().text(r.center(), Align2::CENTER_CENTER, t!("select"), FontId::proportional(14.0), p.muted);
            return;
        };
        // Opening fades the message in, 120 ms; closing the composer fades it back in, 180 ms.
        let op = ctx.animate_value_with_time(Id::unique(("open", o.serial)), 1.0, 0.12);
        let cp = ctx.animate_value_with_time(Id::unique(("composer", self.comp_serial)), 1.0, 0.18);
        let dy = if self.reduce || self.comp_serial == 0 { 0.0 } else { (1.0 - ease_out(cp)) * 24.0 };
        let region = Rect::from_min_max(pos2(x + 1.0, 100.0), pos2(w, h));
        let mut c = ui.new_child(UiBuilder::new().max_rect(region.translate(vec2(0.0, dy))));
        c.set_clip_rect(region);
        c.set_opacity(op.min(if self.comp_serial == 0 { 1.0 } else { cp }));
        let newest = o.newest();
        let Some(v) = o.views.get(&newest) else { return };
        let m = &s.msgs[newest];
        let dy = Rect::from_min_max(pos2(x + 20.0, 100.0 + dy), pos2(w - 20.0, 196.0 + dy));
        header(&mut c, dy, m, self.ja, p);
        let blocked = !o.load_images && o.thread.iter().any(|t| (*t == newest || o.expanded.contains(t)) && o.views.get(t).is_some_and(|v| v.remote > 0));
        let top = if blocked { 232.0 } else { 196.0 };
        if blocked {
            let bar = Rect::from_min_max(pos2(x + 1.0, 196.0), pos2(w, 232.0));
            c.painter().rect_filled(bar, 0.0, p.bar);
            c.painter().text(pos2(x + 20.0, 214.0), Align2::LEFT_CENTER, t!("remote.blocked"), FontId::proportional(13.0), p.text);
            let b = c.put(Rect::from_center_size(pos2(w - 80.0, 214.0), vec2(124.0, 28.0)), egui::Button::new(t!("remote.load").to_string()));
            if b.clicked() {
                acts.push(Act::LoadImages);
            }
        }
        let has_att = !v.body.attachments.is_empty();
        let bottom = if has_att { h - 96.0 } else { h };
        let body = Rect::from_min_max(pos2(x + 20.0, top), pos2(w - 8.0, bottom));
        let mut heights = Vec::new();
        c.scope_builder(UiBuilder::new().max_rect(body), |ui| {
            egui::ScrollArea::vertical().id_salt(("body", o.conv)).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_max_width(w - x - 40.0);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.add_space(8.0);
                for &t in &o.thread[..o.thread.len() - 1] {
                    earlier(ui, s, o, t, self.ja, self.reduce, p, acts, &mut heights);
                }
                if o.thread.len() > 1 {
                    ui.add_space(8.0);
                }
                message_body(ui, v, o, p, acts);
                ui.add_space(16.0);
            });
        });
        if has_att {
            strip(&mut c, v, p, acts);
        }
        if let Some(o) = &mut self.opened {
            o.heights.extend(heights);
        }
    }

    fn toolbar(&mut self, ui: &mut Ui, p: &Pal, acts: &mut Vec<Act>) {
        let open = self.opened.is_some();
        let starred = self.starred();
        let html = self.opened.as_ref().and_then(|o| o.views.get(&o.newest())).is_some_and(|v| !v.html.is_empty());
        let plain = self.opened.as_ref().is_some_and(|o| o.plain);
        let Lay { w, x, compact, .. } = lay(ui.ctx());
        let b = |ui: &mut Ui, x0: f32, x1: f32, ic: &str, label: Option<&str>, spoken: &str, enabled: bool| -> bool {
            let r = Rect::from_min_max(pos2(x + x0, 64.0), pos2(x + x1, 92.0));
            let resp = ui.interact(r, Id::unique(("tool", ic)), if enabled { Sense::click() } else { Sense::hover() });
            let col = if enabled { p.text } else { p.muted.gamma_multiply(0.6) };
            if enabled && resp.hovered() {
                ui.painter().rect_filled(r, 6.0, p.hover);
            }
            focus_ring(ui, &resp, p);
            match label {
                Some(l) => {
                    let g = ui.painter().layout_no_wrap(l.to_string(), FontId::proportional(13.0), col);
                    let w = 16.0 + 6.0 + g.size().x;
                    let x = r.center().x - w / 2.0;
                    icon(ui, ic, pos2(x + 8.0, r.center().y), col);
                    ui.painter().galley(pos2(x + 22.0, r.center().y - g.size().y / 2.0), g, col);
                }
                None => icon(ui, ic, r.center(), if ic == "star-filled" && enabled { p.star } else { col }),
            }
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, spoken));
            resp.clicked()
        };
        // Left edges from the pane's; a narrow pane drops Reply's and Archive's words, not their names.
        let xs: [f32; 8] = if compact { [12.0, 52.0, 56.0, 96.0, 100.0, 140.0, 144.0, 184.0] } else { [12.0, 92.0, 96.0, 184.0, 188.0, 236.0, 244.0, 324.0] };
        let words = |s: &str| (!compact).then(|| s.to_string());
        if b(ui, xs[0], xs[1], "reply", words(&t!("action.reply")).as_deref(), &t!("action.reply"), open) {
            acts.push(Act::Reply);
        }
        if b(ui, xs[2], xs[3], "archive", words(&t!("action.archive")).as_deref(), &t!("action.archive"), open && self.has_inbox()) {
            acts.push(Act::Archive);
        }
        let star = if starred { t!("action.unstar") } else { t!("action.star") };
        if b(ui, xs[4], xs[5], if starred { "star-filled" } else { "star" }, None, &star, open) {
            acts.push(Act::Star);
        }
        if b(ui, xs[6], xs[7], "mail", None, &t!("action.unread"), open) {
            acts.push(Act::Unread);
        }
        // HTML | Plain, a two-part toggle; disabled for plain-only mail.
        let enabled = open && html;
        for (x0, x1, label, is_plain) in [(w - 148.0, w - 84.0, t!("view.html"), false), (w - 84.0, w - 20.0, t!("view.plain"), true)] {
            let r = Rect::from_min_max(pos2(x0, 64.0), pos2(x1, 92.0));
            let resp = ui.interact(r, Id::unique(("part", is_plain)), if enabled { Sense::click() } else { Sense::hover() });
            let on = enabled && plain == is_plain;
            let radius = if is_plain { egui::CornerRadius { ne: 6, se: 6, ..Default::default() } } else { egui::CornerRadius { nw: 6, sw: 6, ..Default::default() } };
            ui.painter().rect(r, radius, if on { p.sel } else { p.chip }, Stroke::new(1.0, p.border), StrokeKind::Inside);
            focus_ring(ui, &resp, p);
            let col = if enabled { p.text } else { p.muted.gamma_multiply(0.6) };
            ui.painter().text(r.center(), Align2::CENTER_CENTER, &label, FontId::proportional(13.0), col);
            resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, on, label.to_string()));
            if resp.clicked() {
                acts.push(Act::Plain(is_plain));
            }
        }
    }

    fn composer_view(&mut self, ui: &mut Ui, p: &Pal, acts: &mut Vec<Act>) {
        let ctx = ui.ctx().clone();
        let cp = ctx.animate_value_with_time(Id::unique(("composer", self.comp_serial)), 1.0, 0.18);
        let dy = if self.reduce { 0.0 } else { (1.0 - ease_out(cp)) * 24.0 };
        let Lay { w, h, x, .. } = lay(&ctx);
        let region = Rect::from_min_max(pos2(x + 1.0, 57.0), pos2(w, h));
        let mut ui = ui.new_child(UiBuilder::new().max_rect(region));
        ui.set_clip_rect(region);
        ui.set_opacity(cp);
        let at = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(pos2(x0, y0 + dy), pos2(x1, y1 + dy));
        let Some(c) = self.composer.as_mut() else { return };
        let to_err = match mail::check_to(&c.to) {
            Ok(_) => None,
            Err(mail::ToError::Required) => Some(t!("err.to.required").to_string()),
            Err(mail::ToError::Invalid(e)) => Some(t!("err.to.invalid", entry = e).to_string()),
        };
        let cc_err = match mail::check_to(&c.cc) {
            Err(mail::ToError::Invalid(e)) => Some(t!("err.to.invalid", entry = e).to_string()),
            _ => None,
        };
        let subject_err = (!mail::check_subject(&c.subject)).then(|| t!("err.subject.long").to_string());
        let body_err = (!mail::check_body(&c.body)).then(|| t!("err.body.long").to_string());
        // Field labels sit inside the fields at the left; AccessKit gets them as names.
        let field = |ui: &mut Ui, r: Rect, text: &mut String, label: &str, err: &Option<String>, id: &str| {
            let resp = ui.put(
                r,
                TextEdit::singleline(text)
                    .id(Id::unique(id))
                    .margin(Margin { left: 72, right: 8, top: 9, bottom: 9 })
                    .align(Align2::LEFT_CENTER)
                    .desired_width(r.width())
                    .text_color(p.text),
            );
            if err.is_some() {
                ui.painter().rect_stroke(r, 4.0, Stroke::new(1.0, p.error), StrokeKind::Inside);
            }
            ui.painter().text(pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.0), p.muted);
            name(ui.ctx(), &resp, label);
            describe(ui.ctx(), &resp, err.as_deref());
            if let Some(e) = err {
                ui.painter().text(pos2(r.left(), r.bottom() + 11.0), Align2::LEFT_CENTER, e, FontId::proportional(12.0), p.error);
            }
            resp
        };
        // SPEC §2 places To, Subject and the body at 1280 × 800; Cc goes in the toolbar's band, which
        // the composer replaces. The fields span the pane and the body takes the height left.
        let (l, r) = (x + 20.0, w - 20.0);
        field(&mut ui, at(l, 64.0, r, 96.0), &mut c.cc, &t!("compose.cc"), &cc_err, "cc");
        field(&mut ui, at(l, 112.0, r, 148.0), &mut c.to, &t!("compose.to"), &to_err, "to");
        field(&mut ui, at(l, 176.0, r, 212.0), &mut c.subject, &t!("compose.subject"), &subject_err, "subject");
        let br = at(l, 228.0, r, h - 64.0);
        ui.painter().rect(br, 4.0, ui.visuals().extreme_bg_color, Stroke::new(1.0, if body_err.is_some() { p.error } else { p.border }), StrokeKind::Inside);
        ui.scope_builder(UiBuilder::new().max_rect(br.shrink(1.0)), |ui| {
            egui::ScrollArea::vertical().id_salt("compose-body").auto_shrink([false, false]).show(ui, |ui| {
                let resp = ui.add(
                    TextEdit::multiline(&mut c.body)
                        .id(Id::unique("compose-body"))
                        .desired_width(f32::INFINITY)
                        .min_size(vec2(br.width() - 14.0, br.height() - 4.0))
                        .frame(egui::Frame::NONE)
                        .margin(Margin::symmetric(10, 8))
                        .text_color(p.text),
                );
                name(ui.ctx(), &resp, &t!("compose.body"));
                describe(ui.ctx(), &resp, body_err.as_deref());
            });
        });
        if let Some(e) = &body_err {
            ui.painter().text(pos2(l, h - 48.0 + dy), Align2::LEFT_CENTER, e, FontId::proportional(12.0), p.error);
        }
        let valid = to_err.is_none() && cc_err.is_none() && subject_err.is_none() && body_err.is_none();
        if ui.put(Rect::from_center_size(pos2(w - 190.0, h - 32.0 + dy), vec2(100.0, 32.0)), egui::Button::new(t!("discard").to_string())).clicked() {
            acts.push(Act::Discard);
        }
        let save = ui.add_enabled_ui(valid, |ui| {
            ui.put(
                Rect::from_center_size(pos2(w - 84.0, h - 32.0 + dy), vec2(100.0, 32.0)),
                egui::Button::new(RichText::new(t!("save").to_string()).color(if valid { p.on_accent } else { p.muted })).fill(if valid { p.accent } else { p.chip }),
            )
        });
        if valid && save.inner.clicked() {
            acts.push(Act::SaveDraft);
        }
    }

    fn preview_overlay(&mut self, ctx: &egui::Context, p: &Pal, acts: &mut Vec<Act>) {
        let Some(k) = self.preview_shown else { return };
        let pr = ctx.animate_bool_with_time(Id::unique("preview-anim"), self.preview.is_some(), 0.15);
        if pr <= 0.0 && self.preview.is_none() {
            self.preview_shown = None;
            return;
        }
        let Some(uri) = self.opened.as_ref().and_then(|o| o.views.get(&o.newest())).and_then(|v| v.att.get(k)).filter(|u| !u.is_empty()).cloned() else {
            return;
        };
        if self.preview.is_some() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            acts.push(Act::ClosePreview);
        }
        let screen = ctx.content_rect();
        let layer = egui::LayerId::new(egui::Order::Foreground, Id::unique("preview"));
        let s = if self.reduce { 1.0 } else { 0.96 + 0.04 * pr };
        ctx.set_transform_layer(layer, egui::emath::TSTransform::new(screen.center().to_vec2() * (1.0 - s), s));
        // While it fades out the overlay is click-through, so a click behind it lands at once.
        let open = self.preview.is_some();
        egui::Area::new(Id::unique("preview")).order(egui::Order::Foreground).fixed_pos(screen.min).interactable(open).show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, if open { Sense::click() } else { Sense::hover() });
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha((170.0 * pr) as u8));
            let fit = Rect::from_center_size(screen.center(), screen.size() * 0.8);
            ui.set_opacity(pr);
            let img = egui::Image::from_uri(uri).max_size(fit.size()).maintain_aspect_ratio(true);
            let size = match img.load_and_calc_size(ui, fit.size()) {
                Some(sz) => sz,
                None => fit.size(),
            };
            img.paint_at(ui, Rect::from_center_size(fit.center(), size));
            ctx.accesskit_node_builder(resp.id, |b| {
                b.set_role(accesskit::Role::Dialog);
                b.set_label(t!("preview").to_string());
            });
            if resp.clicked() && self.preview.is_some() {
                acts.push(Act::ClosePreview);
            }
        });
        let _ = p;
    }

    fn settings_dialog(&mut self, ctx: &egui::Context, p: &Pal) {
        // Scrim and dialog fade in 150 ms; the dialog scales 0.96 → 1 as a layer transform.
        let open_p = ctx.animate_bool_with_time(Id::unique("dialog-anim"), self.settings, 0.15);
        if open_p <= 0.0 && !self.settings {
            return;
        }
        let area = Modal::default_area(Id::unique("settings-area")).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0));
        let layer = egui::LayerId::new(egui::Order::Foreground, Id::unique("settings-area"));
        let s = if self.reduce { 1.0 } else { 0.96 + 0.04 * open_p };
        ctx.set_transform_layer(layer, egui::emath::TSTransform::new(ctx.content_rect().center().to_vec2() * (1.0 - s), s));
        let backdrop = Color32::from_black_alpha((110.0 * open_p) as u8);
        let frame = egui::Frame::window(&ctx.global_style()).inner_margin(0).fill(p.panel);
        if self.settings {
            let mut close = false;
            let modal = Modal::new(Id::unique("settings-modal")).area(area).backdrop_color(backdrop).frame(frame).show(ctx, |ui| close = self.settings_body(ui, ctx, p, open_p));
            if close || modal.should_close() {
                self.settings = false;
                self.return_focus = true;
                ctx.request_repaint();
            }
        } else {
            // Closing: the same dialog fades out in the same layer, but click-through. A Modal
            // would hold the input for its 150 ms, and a click on the window behind it in that
            // time (SPEC's session sends the next one 80 ms later) must reach the window.
            let screen = ctx.content_rect();
            area.interactable(false).show(ctx, |ui| {
                ui.painter().with_clip_rect(screen.expand(64.0)).rect_filled(screen.expand(64.0), 0.0, backdrop);
                frame.show(ui, |ui| self.settings_body(ui, ctx, p, open_p));
            });
        }
    }

    fn settings_body(&mut self, ui: &mut Ui, ctx: &egui::Context, p: &Pal, open_p: f32) -> bool {
        ui.set_opacity(open_p);
        // The radios and the checkbox are drawn with the inactive widget's fill, which is
        // close to the dialog's: an outline keeps them visible in both themes.
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.bg_stroke = Stroke::new(1.0, p.muted);
        w.inactive.bg_fill = p.bg;
        w.hovered.bg_stroke = Stroke::new(1.0, p.text);
        let (rect, _) = ui.allocate_exact_size(vec2(480.0, 360.0), Sense::hover());
        let o = rect.min;
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + vec2(x, y), vec2(w, h));
        let painter = ui.painter().clone();
        painter.text(o + vec2(24.0, 32.0), Align2::LEFT_CENTER, t!("settings"), semibold(18.0), p.text);
        painter.text(o + vec2(24.0, 70.0), Align2::LEFT_CENTER, t!("language"), FontId::proportional(12.0), p.muted);
        if ui.put(at(12.0, 84.0, 96.0, 24.0), egui::RadioButton::new(!self.ja, "English")).clicked() {
            self.ja = false;
        }
        if ui.put(at(112.0, 84.0, 96.0, 24.0), egui::RadioButton::new(self.ja, "日本語")).clicked() {
            self.ja = true;
        }
        rust_i18n::set_locale(if self.ja { "ja" } else { "en" });
        painter.text(o + vec2(24.0, 142.0), Align2::LEFT_CENTER, t!("theme"), FontId::proportional(12.0), p.muted);
        for (k, (pref, key)) in [(ThemePref::Light, "light"), (ThemePref::Dark, "dark"), (ThemePref::System, "system")].iter().enumerate() {
            if ui.put(at(12.0 + 100.0 * k as f32, 156.0, 96.0, 24.0), egui::RadioButton::new(self.theme == *pref, t!(*key).to_string())).clicked() {
                self.theme = *pref;
                self.apply_theme(ctx);
            }
        }
        ui.put(at(0.0, 228.0, 140.0, 24.0), egui::Checkbox::new(&mut self.reduce, t!("reduce").to_string()));
        let b = ui.put(at(370.0, 312.0, 100.0, 32.0), egui::Button::new(t!("close").to_string()));
        if self.settings_focus {
            self.settings_focus = false;
            b.request_focus();
        }
        let close = b.clicked();
        ctx.accesskit_node_builder(ui.scope_id(), |b| {
            b.set_role(accesskit::Role::Dialog);
            b.set_label(t!("settings").to_string());
        });
        close
    }
}

struct RowCtx<'a> {
    store: &'a Store,
    folder: usize,
    query: &'a mail::Query,
    ja: bool,
    p: &'a Pal,
    n: usize,
    /// Where the row's text ends: 16 in from the list's right edge.
    right: f32,
}

/// One list row (SPEC §2), painted into `rect` and clipped to `visible_h` while it leaves.
#[allow(clippy::too_many_arguments)]
fn draw_row(ui: &mut Ui, c: &RowCtx, row: &Row, rect: Rect, visible_h: f32, alpha: f32, selected: bool, pos: usize) -> Response {
    let p = c.p;
    let s = c.store;
    let m = &s.msgs[row.newest];
    let hit = Rect::from_min_size(rect.min, vec2(rect.width(), visible_h.max(1.0)));
    let resp = ui.interact(hit, Id::unique(("row", row.conv)), Sense::click());
    let mut ui = ui.new_child(UiBuilder::new().max_rect(rect));
    ui.set_clip_rect(Rect::from_min_size(rect.min, vec2(rect.width(), visible_h)).intersect(ui.clip_rect()));
    ui.set_opacity(alpha);
    let ptr = ui.painter().clone();
    if selected {
        ptr.rect_filled(rect, 0.0, p.sel);
    } else if resp.hovered() {
        ptr.rect_filled(rect, 0.0, p.hover);
    }
    let unread = s.row_unread(row, c.folder);
    if unread {
        ptr.rect_filled(Rect::from_min_size(rect.min, vec2(3.0, ROW_H)), 0.0, p.accent);
    }
    let [r, g, b] = mail::avatar_rgb(&m.from.addr);
    let av = pos2(252.0, rect.top() + 36.0);
    ptr.circle_filled(av, 16.0, Color32::from_rgb(r, g, b));
    ptr.text(av, Align2::CENTER_CENTER, mail::initials(&m.from), bold(12.0), Color32::WHITE);

    let (x0, x1) = (280.0, c.right);
    let date = ptr.layout_no_wrap(mail::row_date(m.date, c.ja), FontId::proportional(12.0), p.muted);
    let count = s.convs[row.conv].msgs.len();
    let count = (count > 1).then(|| ptr.layout_no_wrap(format!("({count})"), FontId::proportional(12.0), p.muted));
    let cw = count.as_ref().map_or(0.0, |g| g.size().x + 6.0);
    let sender = m.from.shown();
    let font = if unread { bold(14.0) } else { FontId::proportional(14.0) };
    let (g, rtl) = line_galley(&ui, sender, &c.query.marks(sender), font, p.text, p.mark, x1 - x0 - date.size().x - cw - 12.0);
    let y1 = rect.top() + 16.0;
    let sx = if rtl { x1 - date.size().x - cw - 12.0 - g.size().x } else { x0 };
    let sw = g.size().x;
    ptr.galley(pos2(sx, y1 - g.size().y / 2.0), g, p.text);
    if let Some(cg) = count {
        ptr.galley(pos2(sx + sw + 6.0, y1 - cg.size().y / 2.0), cg, p.muted);
    }
    ptr.galley(pos2(x1 - date.size().x, y1 - date.size().y / 2.0), date, p.muted);

    let y2 = rect.top() + 36.0;
    let starred = s.row_starred(row, c.folder);
    let clip = s.row_attachment(row);
    let icons_w = 20.0 * (usize::from(starred) + usize::from(clip)) as f32;
    let subject = mail::strip_prefix(&m.subject);
    let (g, rtl) = line_galley(&ui, subject, &c.query.marks(subject), FontId::proportional(14.0), p.text, p.mark, x1 - x0 - icons_w - 4.0);
    let gx = if rtl { x1 - icons_w - 4.0 - g.size().x } else { x0 };
    ptr.galley(pos2(gx, y2 - g.size().y / 2.0), g, p.text);
    let mut ix = x1 - 8.0;
    if starred {
        icon(&ui, "star-filled", pos2(ix, y2), p.star);
        ix -= 20.0;
    }
    if clip {
        icon(&ui, "paperclip", pos2(ix, y2), p.muted);
    }
    let (g, rtl) = plain_galley(&ui, &m.snippet, FontId::proportional(12.0), p.muted, x1 - x0);
    let gx = if rtl { x1 - g.size().x } else { x0 };
    ptr.galley(pos2(gx, rect.top() + 56.0 - g.size().y / 2.0), g, p.muted);

    let label = format!("{sender}: {subject}{}", if unread { format!(", {}", t!("unread")) } else { String::new() });
    resp.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, label.clone()));
    // egui's WidgetInfo has no list roles or positions: the AccessKit node is the documented hook.
    ui.ctx().accesskit_node_builder(resp.id, |b| {
        b.set_role(accesskit::Role::ListItem);
        b.set_label(label.clone());
        b.set_position_in_set(pos + 1);
        b.set_size_of_set(c.n);
        b.set_selected(selected);
    });
    resp
}

/// Names that fit one line, then "+ n more".
fn people_line(ui: &Ui, label: &str, people: &[mail::Person], width: f32, p: &Pal) -> Arc<Galley> {
    let font = FontId::proportional(13.0);
    let full = |k: usize| {
        let names: Vec<&str> = people[..k].iter().map(|x| x.shown()).collect();
        let more = if k < people.len() { format!(" {}", t!("more", n = people.len() - k)) } else { String::new() };
        format!("{label}: {}{more}", names.join(", "))
    };
    let mut k = people.len();
    loop {
        let g = ui.painter().layout_no_wrap(full(k), font.clone(), p.muted);
        if g.size().x <= width || k <= 1 {
            return g;
        }
        k -= 1;
    }
}

fn header(ui: &mut Ui, r: Rect, m: &mail::Msg, ja: bool, p: &Pal) {
    let mut c = ui.new_child(UiBuilder::new().max_rect(r));
    c.set_clip_rect(r.intersect(ui.clip_rect()));
    c.set_max_width(r.width());
    c.spacing_mut().item_spacing.y = 4.0;
    c.add(egui::Label::new(RichText::new(&m.subject).font(semibold(20.0)).color(p.text)).wrap());
    let y = c.min_rect().bottom() + 6.0;
    let date = c.painter().layout_no_wrap(mail::long_date(m.date, ja), FontId::proportional(12.0), p.muted);
    let from = if m.from.name.is_empty() { m.from.addr.clone() } else { format!("{} <{}>", m.from.name, m.from.addr) };
    let (g, _) = plain_galley(&c, &from, FontId::proportional(13.0), p.text, r.width() - date.size().x - 12.0);
    let gh = g.size().y;
    c.painter().galley(pos2(r.left(), y), g, p.text);
    c.painter().galley(pos2(r.right() - date.size().x, y + (gh - date.size().y) / 2.0), date, p.muted);
    let mut y = y + gh + 4.0;
    for (label, list) in [(t!("header.to"), &m.to), (t!("header.cc"), &m.cc)] {
        if list.is_empty() {
            continue;
        }
        let g = people_line(&c, &label, list, r.width(), p);
        let h = g.size().y;
        c.painter().galley(pos2(r.left(), y), g, p.muted);
        y += h + 2.0;
    }
    // Readers get the header too: the painted text has no widget.
    let all = format!("{}. {}. {}", m.subject, from, mail::long_date(m.date, ja));
    let resp = c.interact(r, Id::unique(("header", &m.mid)), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, all.clone()));
}

/// An earlier message of the thread: a 36 px row that expands in place (SPEC §4, §7).
#[allow(clippy::too_many_arguments)]
fn earlier(ui: &mut Ui, s: &Store, o: &Opened, t: usize, ja: bool, reduce: bool, p: &Pal, acts: &mut Vec<Act>, heights: &mut Vec<(usize, f32)>) {
    let m = &s.msgs[t];
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 4.0, p.hover);
    }
    focus_ring(ui, &resp, p);
    let date = ui.painter().layout_no_wrap(mail::row_date(m.date, ja), FontId::proportional(12.0), p.muted);
    let sender = ui.painter().layout_no_wrap(m.from.shown().to_string(), bold(13.0), p.text);
    let sw = sender.size().x.min(180.0);
    let rest = r.width() - sw - date.size().x - 40.0;
    let (sn, _) = plain_galley(ui, &m.snippet, FontId::proportional(12.0), p.muted, rest.max(0.0));
    let cy = r.center().y;
    let (sender, _) = plain_galley(ui, m.from.shown(), bold(13.0), p.text, 180.0);
    ui.painter().galley(pos2(r.left() + 8.0, cy - sender.size().y / 2.0), sender, p.text);
    ui.painter().text(pos2(r.left() + 16.0 + sw, cy), Align2::LEFT_CENTER, "·", FontId::proportional(12.0), p.muted);
    let dx = r.left() + 26.0 + sw;
    let dw = date.size().x;
    ui.painter().galley(pos2(dx, cy - date.size().y / 2.0), date, p.muted);
    ui.painter().text(pos2(dx + dw + 6.0, cy), Align2::LEFT_CENTER, "·", FontId::proportional(12.0), p.muted);
    ui.painter().galley(pos2(dx + dw + 16.0, cy - sn.size().y / 2.0), sn, p.muted);
    ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, p.border));
    let label = format!("{} · {} · {}", m.from.shown(), mail::row_date(m.date, ja), m.snippet);
    resp.widget_info(|| WidgetInfo::selected(Role::Button, true, o.expanded.contains(&t), label.clone()));
    if resp.clicked() {
        acts.push(Act::Expand(t));
    }
    let pr = ui.ctx().animate_bool_with_time(Id::unique(("expand", o.conv, t)), o.expanded.contains(&t), 0.18);
    let Some(v) = o.views.get(&t) else { return };
    if pr <= 0.0 {
        return;
    }
    // Height grows to fit, ease-out; with reduced motion the message fades in at full height.
    let full = o.heights.get(&t).copied();
    let shown = if reduce { full.unwrap_or(0.0) } else { full.map_or(0.0, |h| h * ease_out(pr)) };
    let top = ui.cursor().min;
    let mut c = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(top, vec2(w, f32::INFINITY))));
    c.set_clip_rect(Rect::from_min_size(top, vec2(w, shown)).intersect(ui.clip_rect()));
    if reduce {
        c.set_opacity(pr);
    }
    c.add_space(8.0);
    message_body(&mut c, v, o, p, acts);
    c.add_space(12.0);
    heights.push((t, c.min_rect().height()));
    // A resize reflows the body; draw again whenever the measured height is not the one this frame used.
    if full.is_none_or(|h| (h - c.min_rect().height()).abs() > 0.5) {
        ui.ctx().request_repaint();
    }
    ui.allocate_exact_size(vec2(w, shown), Sense::hover());
}

/// The message's body: the sanitised HTML on a white sheet, or the plain text.
fn message_body(ui: &mut Ui, v: &View, o: &Opened, p: &Pal, acts: &mut Vec<Act>) {
    let _ = acts;
    if !o.plain && !v.html.is_empty() {
        egui::Frame::new()
            .fill(SHEET)
            .stroke(Stroke::new(1.0, p.sheet_edge))
            .corner_radius(4)
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.style_mut().visuals.override_text_color = Some(SHEET_TEXT);
                ui.style_mut().visuals.hyperlink_color = SHEET_LINK;
                for line in &v.html {
                    html_line(ui, line, v, o.load_images);
                }
            });
    } else {
        plain(ui, v, p);
    }
}

const HEADING: [f32; 7] = [14.0, 24.0, 20.0, 17.0, 15.0, 14.0, 13.0];

fn span_text(sp: &Span, text: &str, size: f32, heading: bool) -> RichText {
    let fam = if sp.bold || heading { FontFamily::Name(if heading { "semibold" } else { "bold" }.into()) } else { FontFamily::Proportional };
    let mut rt = RichText::new(text).size(size).family(fam).line_height(Some((size * 1.45).round()));
    let [r, g, b] = sp.color.unwrap_or([34, 34, 34]);
    rt = rt.color(if sp.link.is_some() && sp.color.is_none() { SHEET_LINK } else { Color32::from_rgb(r, g, b) });
    if let Some([r, g, b]) = sp.bg {
        rt = rt.background_color(Color32::from_rgb(r, g, b));
    }
    if sp.italic {
        rt = rt.italics();
    }
    if sp.code {
        rt = rt.family(FontFamily::Monospace).size(size - 1.0);
    }
    if sp.strike {
        rt = rt.strikethrough();
    }
    if sp.link.is_some() {
        rt = rt.underline();
    }
    rt
}

fn add_span(ui: &mut Ui, sp: &Span, text: &str, size: f32, heading: bool) {
    let rt = span_text(sp, text, size, heading);
    match &sp.link {
        Some(url) => {
            ui.add(egui::Hyperlink::from_label_and_url(rt, url).open_in_new_tab(true));
        }
        None => {
            ui.add(egui::Label::new(rt).wrap());
        }
    }
}

fn html_line(ui: &mut Ui, line: &Line, v: &View, load: bool) {
    match line {
        Line::Gap => ui.add_space(10.0),
        Line::Text { level, rtl, spans } => {
            let size = HEADING[*level as usize];
            let heading = *level > 0;
            if *rtl {
                // egui has no bidi of its own: the words are placed right to left by hand.
                let words: Vec<_> = spans
                    .iter()
                    .flat_map(|sp| {
                        rtl_groups(&sp.text)
                            .into_iter()
                            .map(move |(_, w, glued)| (span_text(sp, w, size, heading), span_text(sp, " ", size, heading), glued))
                    })
                    .collect();
                ui.vertical(|ui| rtl_paragraph(ui, &words, size));
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    for sp in spans {
                        add_span(ui, sp, &sp.text, size, heading);
                    }
                });
            }
            if heading {
                ui.add_space(4.0);
            }
        }
        Line::Image { src, w, h, alt } => {
            let max_w = ui.available_width();
            let scale = if *w > max_w { max_w / w } else { 1.0 };
            let declared = (*w > 0.0 && *h > 0.0).then(|| vec2(w * scale, h * scale));
            let uri = if let Some(id) = src.strip_prefix("cid:") {
                v.cid.get(id).cloned()
            } else if load {
                Some(crate::platform::remote_url(src))
            } else {
                None
            };
            match uri {
                Some(uri) => {
                    let img = egui::Image::from_uri(uri).max_width(max_w).alt_text(alt);
                    let img = match declared {
                        Some(sz) => img.fit_to_exact_size(sz),
                        None => img,
                    };
                    ui.add(img);
                }
                None => {
                    // A blocked remote image: an empty box of its declared size.
                    let sz = declared.unwrap_or(vec2(120.0, 60.0));
                    let (r, _) = ui.allocate_exact_size(sz, Sense::hover());
                    ui.painter().rect_stroke(r, 2.0, Stroke::new(1.0, Color32::from_gray(200)), StrokeKind::Inside);
                    if !alt.is_empty() {
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, alt, FontId::proportional(12.0), Color32::from_gray(120));
                    }
                }
            }
        }
    }
}

/// Words that are links, so the plain text's URLs can be clicked.
fn is_url(w: &str) -> bool {
    w.starts_with("http://") || w.starts_with("https://") || w.starts_with("mailto:")
}

fn plain(ui: &mut Ui, v: &View, p: &Pal) {
    let lh = (14.0f32 * 1.45).round();
    for (depth, text, rtl) in &v.plain {
        if text.trim().is_empty() {
            ui.add_space(lh * 0.6);
            continue;
        }
        let color = if *depth > 0 { p.muted } else { p.text };
        let indent = 12.0 * *depth as f32;
        let top = ui.cursor().min.y;
        let left = ui.cursor().min.x;
        let body = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            if !text.split(' ').any(is_url) {
                ui.add(egui::Label::new(RichText::new(text).size(14.0).line_height(Some(lh)).color(color)).wrap());
                return;
            }
            for (j, w) in text.split(' ').enumerate() {
                let w = if j > 0 { format!(" {w}") } else { w.to_string() };
                let url = w.trim().trim_end_matches(['.', ',', ')', '>']);
                if is_url(url) {
                    ui.add(egui::Hyperlink::from_label_and_url(RichText::new(&w).size(14.0).line_height(Some(lh)).color(p.accent), url).open_in_new_tab(true));
                } else {
                    ui.add(egui::Label::new(RichText::new(w).size(14.0).line_height(Some(lh)).color(color)).wrap());
                }
            }
        };
        ui.horizontal(|ui| {
            ui.add_space(indent);
            if *rtl {
                // egui has no bidi of its own: the words are placed right to left by hand.
                let rt = |w: &str| RichText::new(w).size(14.0).line_height(Some(lh)).color(color);
                let words: Vec<_> = rtl_groups(text).into_iter().map(|(_, w, glued)| (rt(w), rt(" "), glued)).collect();
                ui.vertical(|ui| rtl_paragraph(ui, &words, 14.0));
            } else {
                ui.horizontal_wrapped(body);
            }
        });
        let bottom = ui.min_rect().bottom();
        for k in 0..*depth {
            let x = left + 3.0 + 12.0 * k as f32;
            ui.painter().vline(x, top..=bottom, Stroke::new(2.0, p.border));
        }
    }
}

fn file_icon(mime: &str, name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match (mime, ext.as_str()) {
        (m, _) if m.starts_with("image/") => "file-image",
        ("application/pdf", _) | (_, "pdf") => "file-pdf",
        ("text/calendar", _) | (_, "ics") => "file-calendar",
        ("text/csv", _) | (_, "csv" | "xlsx" | "ods") => "file-table",
        ("application/zip", _) | (_, "zip") => "file-zip",
        (m, _) if m.starts_with("text/") => "file-text",
        _ => "file",
    }
}

/// The attachment strip: 160 × 72 cards that scroll sideways (SPEC §4).
fn strip(ui: &mut Ui, v: &View, p: &Pal, acts: &mut Vec<Act>) {
    let Lay { w, h, x, .. } = lay(ui.ctx());
    let r = Rect::from_min_max(pos2(x + 1.0, h - 96.0), pos2(w, h));
    ui.painter().rect_filled(r, 0.0, p.panel);
    ui.painter().hline(r.x_range(), h - 96.0, Stroke::new(1.0, p.border));
    ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_max(pos2(x + 1.0, h - 88.0), pos2(w, h - 4.0))), |ui| {
        egui::ScrollArea::horizontal().id_salt("strip").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                ui.add_space(3.0);
                for (k, a) in v.body.attachments.iter().enumerate() {
                    let (cr, resp) = ui.allocate_exact_size(vec2(160.0, 72.0), if a.is_image() { Sense::click() } else { Sense::hover() });
                    ui.painter().rect(cr, 6.0, p.bg, Stroke::new(1.0, p.border), StrokeKind::Inside);
                    if resp.hovered() && a.is_image() {
                        ui.painter().rect_filled(cr, 6.0, p.hover);
                    }
                    focus_ring(ui, &resp, p);
                    let pv = Rect::from_min_size(pos2(cr.left() + 12.0, cr.center().y - 24.0), vec2(48.0, 48.0));
                    if a.is_image() && !v.att[k].is_empty() {
                        egui::Image::from_uri(v.att[k].clone()).fit_to_exact_size(vec2(48.0, 48.0)).maintain_aspect_ratio(true).corner_radius(4).paint_at(ui, pv);
                    } else {
                        ui.painter().rect_filled(pv, 4.0, p.chip);
                        icon(ui, file_icon(&a.mime, &a.name), pv.center(), p.text);
                    }
                    let tx = pv.right() + 8.0;
                    let font = FontId::proportional(12.0);
                    let shown = middle_elide(ui, &a.name, &font, cr.right() - tx - 8.0);
                    ui.painter().text(pos2(tx, cr.top() + 18.0), Align2::LEFT_CENTER, shown, font, p.text);
                    let kind = a.name.rsplit_once('.').map(|(_, e)| e.to_uppercase()).unwrap_or_else(|| a.mime.clone());
                    ui.painter().text(pos2(tx, cr.top() + 36.0), Align2::LEFT_CENTER, format!("{kind} · {}", mail::size(a.size)), FontId::proportional(11.0), p.muted);
                    let label = format!("{}, {}", a.name, mail::size(a.size));
                    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label.clone()));
                    if a.is_image() {
                        if resp.clicked() {
                            acts.push(Act::Preview(k));
                        }
                    } else {
                        let open = ui.put(Rect::from_min_size(pos2(tx - 4.0, cr.top() + 46.0), vec2(42.0, 20.0)), egui::Button::new(RichText::new(t!("attachment.open")).size(11.0)).small());
                        let save = ui.put(Rect::from_min_size(pos2(tx + 42.0, cr.top() + 46.0), vec2(42.0, 20.0)), egui::Button::new(RichText::new(t!("attachment.save")).size(11.0)).small());
                        name(ui.ctx(), &open, &format!("{} {}", t!("attachment.open"), a.name));
                        name(ui.ctx(), &save, &format!("{} {}", t!("attachment.save"), a.name));
                        if open.clicked() {
                            acts.push(Act::OpenFile(k));
                        }
                        if save.clicked() {
                            acts.push(Act::SaveFile(k));
                        }
                    }
                }
            });
        });
    });
}
