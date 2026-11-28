//! List, detail pane and settings dialog.
use eframe::egui::{
    self, Align2, Color32, EventFilter, FontId, Id, Key, Margin, Modal, Rect, Response, RichText,
    Sense, TextEdit, Ui, UiBuilder, WidgetInfo, WidgetType, accesskit, pos2, vec2,
};
use rust_i18n::t;

use crate::data::{Issue, NOW, fmt_n, relative};
use crate::theme::Pal;
use crate::{
    AnimKind, App, Edit, Filter, LIST_H, LIST_ID, ROW_H, RowAnim, ThemePref, chip, elided, name,
};

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}

/// One list row, painted into `rect` and clipped to its visible part while it grows or shrinks.
#[allow(clippy::too_many_arguments)]
fn draw_row(
    ui: &mut Ui,
    p: &Pal,
    issue: &Issue,
    uri: &str,
    rect: Rect,
    visible_h: f32,
    alpha: f32,
    selected: bool,
    pos: usize,
    n: usize,
) -> Response {
    let clip = Rect::from_min_size(rect.min, vec2(rect.width(), visible_h)).intersect(ui.clip_rect());
    let hit = Rect::from_min_size(rect.min, vec2(rect.width(), visible_h.max(1.0)));
    let id = ui.id().with(("row", issue.id));
    let resp = ui.interact(hit, id, Sense::click());
    let mut c = ui.new_child(UiBuilder::new().max_rect(rect));
    c.set_clip_rect(clip);
    let ptr = c.painter().clone();
    if selected {
        ptr.rect_filled(rect, 0.0, p.sel.gamma_multiply(alpha));
    } else if resp.hovered() {
        ptr.rect_filled(rect, 0.0, p.hover.gamma_multiply(alpha));
    }
    let bar = [p.error, p.star, p.accent, p.muted][issue.priority as usize];
    ptr.rect_filled(
        Rect::from_min_size(pos2(rect.left(), rect.top() + 10.0), vec2(3.0, 44.0)),
        0.0,
        bar.gamma_multiply(alpha),
    );
    egui::Image::from_uri(uri)
        .fit_to_exact_size(vec2(32.0, 32.0))
        .corner_radius(16.0)
        .tint(Color32::WHITE.gamma_multiply(alpha))
        .paint_at(&c, Rect::from_min_size(pos2(rect.left() + 16.0, rect.top() + 16.0), vec2(32.0, 32.0)));
    let g = elided(&c, &issue.title, FontId::proportional(14.0), p.text.gamma_multiply(alpha), rect.width() - 60.0 - 56.0);
    ptr.galley(pos2(rect.left() + 60.0, rect.top() + 12.0), g, p.text);
    let meta = format!("{} · {} · {}", issue.key, issue.author, relative(issue.updated_ts));
    let g = c.painter().layout_no_wrap(meta, FontId::proportional(12.0), p.muted.gamma_multiply(alpha));
    let mut x = rect.left() + 60.0 + g.size().x + 8.0;
    ptr.galley(pos2(rect.left() + 60.0, rect.top() + 36.0), g, p.muted);
    for tag in issue.tags.iter().take(3) {
        x += chip(&c, p, x, rect.top() + 43.0, tag, alpha);
    }
    if issue.starred {
        ptr.text(
            pos2(rect.right() - 52.0, rect.top() + 20.0),
            Align2::CENTER_CENTER,
            "★",
            FontId::proportional(14.0),
            p.star.gamma_multiply(alpha),
        );
    }
    ptr.text(
        pos2(rect.right() - 16.0, rect.top() + 43.0),
        Align2::RIGHT_CENTER,
        issue.comments.to_string(),
        FontId::proportional(12.0),
        p.muted.gamma_multiply(alpha),
    );
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, selected, issue.title.clone()));
    // egui's WidgetInfo has no list roles or positions: the AccessKit node is the documented escape hatch.
    ui.ctx().accesskit_node_builder(resp.id, |b| {
        b.set_role(accesskit::Role::ListItem);
        b.set_label(issue.title.clone());
        b.set_position_in_set(pos + 1);
        b.set_size_of_set(n);
        b.set_selected(selected);
    });
    resp
}

impl App {
    pub(crate) fn list(&mut self, ui: &mut Ui, rect: Rect, p: &Pal) {
        let ctx = ui.ctx().clone();
        let n = self.view.len();
        let header = if n == 1 {
            t!("count.one", n = fmt_n(n))
        } else {
            t!("count.many", n = fmt_n(n))
        };
        ui.painter().text(pos2(236.0, 72.0), Align2::LEFT_CENTER, header, FontId::proportional(12.0), p.muted);
        if !self.ja {
            let s = match self.sort {
                crate::Sort::Updated => t!("sort.updated"),
                crate::Sort::Created => t!("sort.created"),
                crate::Sort::Priority => t!("sort.priority"),
                crate::Sort::Title => t!("sort.title"),
            };
            ui.painter().text(pos2(684.0, 72.0), Align2::RIGHT_CENTER, s, FontId::proportional(12.0), p.muted);
        }

        let body = Rect::from_min_max(pos2(rect.left(), 88.0), rect.max);
        let viewport_h = body.height();
        let list_id = Id::new(LIST_ID);
        let lr = ui.interact(body, list_id, Sense::focusable_noninteractive());
        ctx.accesskit_node_builder(list_id, |b| {
            b.set_role(accesskit::Role::List);
            b.set_label("Issues");
            b.set_size_of_set(n);
        });
        if lr.has_focus() {
            ctx.memory_mut(|m| {
                m.set_focus_lock_filter(
                    list_id,
                    EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() },
                )
            });
            let (up, down, pgup, pgdn, home, end, enter) = ctx.input(|i| {
                (
                    i.key_pressed(Key::ArrowUp),
                    i.key_pressed(Key::ArrowDown),
                    i.key_pressed(Key::PageUp),
                    i.key_pressed(Key::PageDown),
                    i.key_pressed(Key::Home),
                    i.key_pressed(Key::End),
                    i.key_pressed(Key::Enter),
                )
            });
            let big = n as i64;
            for (hit, d) in [(up, -1), (down, 1), (pgup, -10), (pgdn, 10), (home, -big), (end, big)] {
                if hit {
                    self.move_selection(&ctx, d, viewport_h);
                }
            }
            if enter {
                let s = self.selected;
                self.set_opened(&ctx, s);
            }
            ui.painter().rect_stroke(body.shrink(1.0), 0.0, egui::Stroke::new(2.0, p.accent), egui::StrokeKind::Inside);
        }

        if n == 0 && self.anim.is_none() {
            ui.painter().text(body.center(), Align2::CENTER_CENTER, t!("empty"), FontId::proportional(14.0), p.muted);
            return;
        }

        // Animation state for this frame.
        let mut finished = false;
        let (anim_h, anim_alpha) = match &self.anim {
            Some(a) => {
                let pr = ctx.animate_value_with_time(Id::new(("row", a.serial)), 1.0, 0.2);
                finished = pr >= 1.0;
                let e = ease_out(pr);
                match (a.kind, self.reduce) {
                    (AnimKind::Insert, false) => (ROW_H * e, pr),
                    (AnimKind::Insert, true) => (ROW_H, pr),
                    (AnimKind::Remove, false) => (ROW_H * (1.0 - e), 1.0 - pr),
                    (AnimKind::Remove, true) => (ROW_H, 1.0 - pr),
                }
            }
            None => (ROW_H, 1.0),
        };

        let issues = &self.issues;
        let view = &self.view;
        let uris = &self.avatar_uris;
        let selected = self.selected;
        let anim = self.anim.as_ref().map(|a| (a.kind, a.at, a.ghost));
        let disp_len = view.len() + usize::from(matches!(anim, Some((AnimKind::Remove, _, Some(_)))));
        let disp = |k: usize| -> usize {
            match anim {
                Some((AnimKind::Remove, at, Some(g))) => {
                    if k < at {
                        view[k]
                    } else if k == at {
                        g
                    } else {
                        view[k - 1]
                    }
                }
                _ => view[k],
            }
        };
        let mut clicked: Option<u32> = None;

        let mut area = egui::ScrollArea::vertical().id_salt("rows").auto_shrink([false, false]);
        if let Some(y) = self.scroll_to.take() {
            area = area.vertical_scroll_offset(y);
        }
        let out = ui
            .scope_builder(UiBuilder::new().max_rect(body).accessibility_parent(list_id), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                if anim.is_none() {
                    // The usual case: egui's own virtual list, fixed row height.
                    area.show_rows(ui, ROW_H, disp_len, |ui, range| {
                        for k in range {
                            let issue = &issues[disp(k)];
                            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
                            let resp = draw_row(ui, p, issue, &uris[issue.avatar as usize], r, ROW_H, 1.0, selected == Some(issue.id), k, disp_len);
                            if resp.clicked() {
                                clicked = Some(issue.id);
                            }
                        }
                    })
                } else {
                    // While one row grows or shrinks the heights are no longer uniform, so
                    // the rows are laid out by hand with `show_viewport`.
                    let at = anim.map(|a| a.1).unwrap_or(0);
                    let total = disp_len as f32 * ROW_H + (anim_h - ROW_H);
                    area.show_viewport(ui, |ui, vp| {
                        ui.set_min_size(vec2(ui.available_width(), total));
                        let origin = ui.min_rect().min;
                        let first = ((vp.min.y / ROW_H) as usize).saturating_sub(2);
                        let last = (((vp.max.y / ROW_H) as usize) + 3).min(disp_len);
                        for k in first..last {
                            let shift = if k > at { anim_h - ROW_H } else { 0.0 };
                            let (h, a) = if k == at { (anim_h, anim_alpha) } else { (ROW_H, 1.0) };
                            let r = Rect::from_min_size(pos2(origin.x, origin.y + k as f32 * ROW_H + shift), vec2(ui.available_width().max(body.width() - 14.0), ROW_H));
                            let issue = &issues[disp(k)];
                            let resp = draw_row(ui, p, issue, &uris[issue.avatar as usize], r, h, a, selected == Some(issue.id), k, disp_len);
                            if resp.clicked() && k != at {
                                clicked = Some(issue.id);
                            }
                        }
                    })
                }
            })
            .inner;
        self.scroll_y = out.state.offset().y;
        if let Some(id) = clicked {
            self.selected = Some(id);
            self.set_opened(&ctx, Some(id));
            ctx.memory_mut(|m| m.request_focus(list_id));
        }
        if finished {
            self.anim = None;
            ctx.request_repaint();
        }
    }

    pub(crate) fn detail(&mut self, ui: &mut Ui, rect: Rect, p: &Pal) {
        let ctx = ui.ctx().clone();
        // tab strip
        for (i, key) in ["tab.conversation", "tab.edit", "tab.insights"].iter().enumerate() {
            let r = Rect::from_min_size(pos2(708.0 + 160.0 * i as f32, 60.0), vec2(160.0, 28.0));
            let label = t!(*key).to_string();
            let resp = ui.interact(r, Id::new(("tab-btn", i)), Sense::click());
            if self.tab == i {
                ui.painter().rect_filled(r, 6.0, p.sel);
            } else if resp.hovered() {
                ui.painter().rect_filled(r, 6.0, p.hover);
            }
            ui.painter().text(r.center(), Align2::CENTER_CENTER, &label, FontId::proportional(13.0), p.text);
            resp.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, self.tab == i, label.clone()));
            ctx.accesskit_node_builder(resp.id, |b| {
                b.set_role(accesskit::Role::Tab);
                b.set_label(label.clone());
                b.set_selected(self.tab == i);
            });
            if resp.clicked() && self.opened.is_some() {
                self.set_tab(&ctx, i);
            }
        }
        let Some(id) = self.opened else {
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, t!("select"), FontId::proportional(14.0), p.muted);
            return;
        };

        // Panel transition: slide 24 px from the tab's side and fade (180 ms); reduced motion keeps the fade.
        let tp = ctx.animate_value_with_time(Id::new(("tab", self.tab_serial)), 1.0, 0.18);
        let dir = if self.tab >= self.tab_prev { 1.0 } else { -1.0 };
        let dx = if self.reduce { 0.0 } else { (1.0 - ease_out(tp)) * 24.0 * dir };
        // Selecting another record fades the content in (120 ms).
        let sp = ctx.animate_value_with_time(Id::new(("open", self.open_serial)), 1.0, 0.12);
        let content = Rect::from_min_max(pos2(rect.left(), 100.0), rect.max);
        let mut c = ui.new_child(UiBuilder::new().max_rect(content.translate(vec2(dx, 0.0))));
        c.set_clip_rect(content.intersect(ui.clip_rect()));
        c.set_opacity(tp.min(sp));
        match self.tab {
            0 => self.conversation(&mut c, id, p),
            1 => self.edit_form(&mut c, p),
            _ => self.insights(&mut c, p),
        }
    }

    fn conversation(&mut self, ui: &mut Ui, id: u32, p: &Pal) {
        let ctx = ui.ctx().clone();
        let w = ui.max_rect().width();
        let issue = &self.issues[(id - 1) as usize];
        let closed = issue.closed;
        let mut toggle = false;
        let br = Rect::from_center_size(pos2(1196.0, 132.0), vec2(120.0, 32.0));
        let b = ui.put(br, egui::Button::new(if closed { t!("action.reopen") } else { t!("action.close") }.to_string()));
        toggle |= b.clicked();
        let top = ui.max_rect().min + vec2(20.0, 12.0);
        let mut col = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(top, pos2(top.x + w - 40.0, 790.0))));
        col.spacing_mut().item_spacing = vec2(8.0, 8.0);
        col.scope(|ui| {
            ui.set_max_width(400.0);
            ui.add(egui::Label::new(RichText::new(&issue.title).size(20.0).strong().color(p.text)).wrap());
        });
        col.set_min_height(0.0);
        col.horizontal(|ui| {
            ui.add(
                egui::Image::from_uri(&self.avatar_uris[issue.avatar as usize])
                    .fit_to_exact_size(vec2(48.0, 48.0))
                    .corner_radius(24.0),
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(RichText::new(&issue.author).size(14.0).color(p.text));
                ui.label(
                    RichText::new(format!("{} · {}", crate::data::fmt_date(issue.created_ts, self.ja), relative(issue.created_ts)))
                        .size(12.0)
                        .color(p.muted),
                );
            });
        });
        col.horizontal(|ui| {
            let (fill, fg) = if closed { (p.muted, p.bg) } else { (p.accent, p.on_accent) };
            egui::Frame::new().fill(fill).corner_radius(11).inner_margin(Margin::symmetric(10, 3)).show(ui, |ui| {
                let s = if closed { t!("status.closed") } else { t!("status.open") };
                ui.label(RichText::new(s.to_string()).size(12.0).strong().color(fg));
            });
            if !issue.assignee.is_empty() {
                ui.label(RichText::new(&issue.assignee).size(12.0).color(p.muted));
            }
            for tag in &issue.tags {
                egui::Frame::new().fill(p.chip).corner_radius(9).inner_margin(Margin::symmetric(7, 2)).show(ui, |ui| {
                    ui.label(RichText::new(tag).size(11.0).color(p.muted));
                });
            }
        });
        col.add_space(4.0);
        egui::ScrollArea::vertical().id_salt(("body", id)).auto_shrink([false, false]).show(&mut col, |ui| {
            ui.set_max_width(680.0f32.min(w - 40.0));
            for para in issue.body.split("\n\n") {
                ui.add(egui::Label::new(RichText::new(para).size(14.0).line_height(Some(14.0 * 1.4)).color(p.text)).wrap());
                ui.add_space(8.0);
            }
        });
        if toggle {
            self.toggle_closed(&ctx, id);
        }
    }

    fn edit_form(&mut self, ui: &mut Ui, p: &Pal) {
        let ctx = ui.ctx().clone();
        let Some(e) = self.edit.as_mut() else { return };
        let people = &self.people;
        let label = |ui: &mut Ui, y: f32, s: &str| -> Response {
            ui.put(Rect::from_min_size(pos2(720.0, y), vec2(300.0, 18.0)), egui::Label::new(RichText::new(s).size(12.0).strong().color(p.muted)))
        };
        let title_len = e.title.chars().count();
        let terr = if e.title.trim().is_empty() {
            Some(t!("err.title.required"))
        } else if title_len > 120 {
            Some(t!("err.title.long"))
        } else {
            None
        };
        let words: Vec<&str> = e.tags.split_whitespace().collect();
        let gerr = if words.iter().any(|w| w.is_empty() || !w.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')) {
            Some(t!("err.tags"))
        } else if words.len() > 6 {
            Some(t!("err.tags.many"))
        } else {
            None
        };
        let berr = if e.body.chars().count() > 10_000 { Some(t!("err.body.long")) } else { None };

        let field = |ui: &mut Ui, r: Rect, text: &mut String, err: &Option<std::borrow::Cow<str>>, lab: &Response| {
            let resp = ui.put(
                r,
                TextEdit::singleline(text).desired_width(r.width()).margin(Margin::symmetric(8, 9)).text_color(p.text),
            );
            let l = lab.id;
            let resp = resp.labelled_by(l);
            describe(&ctx, &resp, err);
            resp
        };
        let l1 = label(ui, 120.0, &t!("field.title"));
        field(ui, Rect::from_min_size(pos2(720.0, 140.0), vec2(540.0, 40.0)), &mut e.title, &terr, &l1);
        if let Some(m) = &terr {
            ui.painter().text(pos2(720.0, 194.0), Align2::LEFT_CENTER, m, FontId::proportional(12.0), p.error);
        }
        if title_len > 100 {
            ui.painter().text(pos2(1260.0, 194.0), Align2::RIGHT_CENTER, format!("{title_len}/120"), FontId::proportional(12.0), if title_len > 120 { p.error } else { p.muted });
        }
        let l2 = label(ui, 212.0, &t!("field.tags"));
        field(ui, Rect::from_min_size(pos2(720.0, 230.0), vec2(540.0, 40.0)), &mut e.tags, &gerr, &l2);
        if let Some(m) = &gerr {
            ui.painter().text(pos2(720.0, 284.0), Align2::LEFT_CENTER, m, FontId::proportional(12.0), p.error);
        }
        // body: a multiline TextEdit inside a fixed-height ScrollArea
        let br = Rect::from_min_size(pos2(720.0, 300.0), vec2(540.0, 320.0));
        ui.painter().rect(br, 4.0, ui.visuals().extreme_bg_color, egui::Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
        let l3 = ui.put(Rect::from_min_size(pos2(720.0, 622.0), vec2(1.0, 1.0)), egui::Label::new(""));
        let _ = l3;
        ui.scope_builder(UiBuilder::new().max_rect(br), |ui| {
            egui::ScrollArea::vertical().id_salt("body-edit").auto_shrink([false, false]).show(ui, |ui| {
                let resp = ui.add(
                    TextEdit::multiline(&mut e.body)
                        .desired_width(f32::INFINITY)
                        .desired_rows(18)
                        .min_size(vec2(br.width() - 12.0, br.height() - 4.0))
                        .frame(egui::Frame::NONE)
                        .margin(Margin::symmetric(8, 6))
                        .text_color(p.text),
                );
                name(&ctx, &resp, &t!("field.body"));
                describe(&ctx, &resp, &berr);
            });
        });
        if let Some(m) = &berr {
            ui.painter().text(pos2(720.0, 632.0), Align2::LEFT_CENTER, m, FontId::proportional(12.0), p.error);
        }
        // priority and assignee selectors
        ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_size(pos2(720.0, 644.0), vec2(120.0, 32.0))), |ui| {
            let r = egui::ComboBox::from_id_salt("prio")
                .width(110.0)
                .selected_text(t!(format!("priority.{}", e.priority)).to_string())
                .show_ui(ui, |ui| {
                    for k in 0..4u8 {
                        ui.selectable_value(&mut e.priority, k, t!(format!("priority.{k}")).to_string());
                    }
                });
            name(&ctx, &r.response, &t!("field.priority"));
        });
        ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_size(pos2(860.0, 644.0), vec2(160.0, 32.0))), |ui| {
            let shown = if e.assignee.is_empty() { t!("nobody").to_string() } else { e.assignee.clone() };
            let r = egui::ComboBox::from_id_salt("assignee").width(150.0).selected_text(shown).show_ui(ui, |ui| {
                ui.selectable_value(&mut e.assignee, String::new(), t!("nobody").to_string());
                for person in people {
                    ui.selectable_value(&mut e.assignee, person.clone(), person);
                }
            });
            name(&ctx, &r.response, &t!("field.assignee"));
        });
        let valid = terr.is_none() && gerr.is_none() && berr.is_none();
        let cancel = ui.put(Rect::from_center_size(pos2(1090.0, 660.0), vec2(100.0, 32.0)), egui::Button::new(t!("cancel").to_string()));
        let save = ui.put(
            Rect::from_center_size(pos2(1196.0, 660.0), vec2(100.0, 32.0)),
            egui::Button::new(RichText::new(t!("save").to_string()).color(if valid { p.on_accent } else { p.muted })).fill(if valid { p.accent } else { p.chip }),
        );
        let save_ok = valid && save.clicked();
        if !valid {
            ctx.accesskit_node_builder(save.id, |b| b.set_disabled());
        }
        // `e` borrows self.edit; apply the actions after the last use.
        if cancel.clicked() {
            self.edit = None;
            self.set_tab(&ctx, 0);
        } else if save_ok {
            self.save_edit(&ctx);
        }
    }

    fn insights(&mut self, ui: &mut Ui, p: &Pal) {
        let c = &self.chart;
        let right = ui.max_rect().right() - 20.0;
        let painter = ui.painter().clone();
        painter.text(pos2(720.0, 129.0), Align2::LEFT_CENTER, t!("chart.title"), FontId::proportional(18.0), p.text);
        let top = 164.0;
        let base = 424.0;
        let left = 756.0;
        // Drawn with egui's painter: egui_plot is an option but a bar chart this small does not need it.
        let max = c.weeks.iter().copied().max().unwrap_or(0).max(1);
        let ymax = crate::data::nice(max) as f32;
        for (frac, v) in [(1.0, ymax), (0.5, ymax / 2.0)] {
            let y = base - (base - top) * frac;
            painter.hline(left..=right, y, egui::Stroke::new(1.0, p.border));
            painter.text(pos2(left - 8.0, y), Align2::RIGHT_CENTER, fmt_n(v as usize), FontId::proportional(11.0), p.muted);
        }
        painter.hline(left..=right, base, egui::Stroke::new(1.0, p.muted));
        let slot = (right - left) / 12.0;
        let first = crate::data::first_week_start();
        for (k, &v) in c.weeks.iter().enumerate() {
            let x = left + slot * k as f32 + slot * 0.15;
            let h = (base - top) * v as f32 / ymax;
            painter.rect_filled(Rect::from_min_max(pos2(x, base - h), pos2(x + slot * 0.7, base)), 3.0, p.accent);
            painter.text(pos2(x + slot * 0.35, base - h - 9.0), Align2::CENTER_CENTER, v.to_string(), FontId::proportional(11.0), p.text);
            painter.text(
                pos2(x + slot * 0.35, base + 15.0),
                Align2::CENTER_CENTER,
                crate::data::fmt_md(first + k as i64 * 7 * 86400, self.ja),
                FontId::proportional(11.0),
                p.muted,
            );
        }
        let o = fmt_n(c.open as usize);
        let cl = fmt_n(c.closed as usize);
        painter.text(pos2(720.0, 490.0), Align2::LEFT_CENTER, format!("{} · {}", t!("open.count", n = o), t!("closed.count", n = cl)), FontId::proportional(13.0), p.muted);
        let pr: Vec<String> = (0..4).map(|k| format!("{}: {}", t!(format!("priority.{k}")), fmt_n(c.prio[k] as usize))).collect();
        painter.text(pos2(720.0, 515.0), Align2::LEFT_CENTER, pr.join(" · "), FontId::proportional(13.0), p.muted);
        let _ = NOW;
    }

    pub(crate) fn settings_dialog(&mut self, ctx: &egui::Context, p: &Pal) {
        // 150 ms fade of scrim and dialog; the scale 0.96 → 1 is applied as a layer transform.
        let open_p = ctx.animate_bool_with_time(Id::new("dialog-anim"), self.settings, 0.15);
        if open_p <= 0.0 && !self.settings {
            return;
        }
        let area = Modal::default_area(Id::new("settings-area")).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0));
        let layer = egui::LayerId::new(egui::Order::Foreground, Id::new("settings-area"));
        if !self.reduce {
            let c = ctx.content_rect().center();
            let s = 0.96 + 0.04 * open_p;
            ctx.set_transform_layer(layer, egui::emath::TSTransform::new(c.to_vec2() * (1.0 - s), s));
        } else {
            ctx.set_transform_layer(layer, egui::emath::TSTransform::IDENTITY);
        }
        let mut close = false;
        let modal = Modal::new(Id::new("settings-modal"))
            .area(area)
            .backdrop_color(Color32::from_black_alpha((110.0 * open_p) as u8))
            .frame(egui::Frame::window(&ctx.global_style()).inner_margin(0).fill(p.panel))
            .show(ctx, |ui| {
                ui.set_opacity(open_p);
                let (rect, _) = ui.allocate_exact_size(vec2(480.0, 360.0), Sense::hover());
                let o = rect.min;
                let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + vec2(x, y), vec2(w, h));
                let painter = ui.painter().clone();
                painter.text(o + vec2(24.0, 36.0), Align2::LEFT_CENTER, t!("settings"), FontId::proportional(18.0), p.text);
                painter.text(o + vec2(24.0, 74.0), Align2::LEFT_CENTER, t!("language"), FontId::proportional(12.0), p.muted);
                let ja_before = self.ja;
                ui.put(at(24.0, 84.0, 96.0, 24.0), egui::RadioButton::new(!self.ja, "English")).clicked().then(|| self.ja = false);
                ui.put(at(124.0, 84.0, 100.0, 24.0), egui::RadioButton::new(self.ja, "日本語")).clicked().then(|| self.ja = true);
                if ja_before != self.ja {
                    self.lang();
                }
                painter.text(o + vec2(24.0, 146.0), Align2::LEFT_CENTER, t!("theme"), FontId::proportional(12.0), p.muted);
                for (k, (pref, key)) in [(ThemePref::Light, "light"), (ThemePref::Dark, "dark"), (ThemePref::System, "system")].iter().enumerate() {
                    let r = ui.put(at(24.0 + 100.0 * k as f32, 156.0, 96.0, 24.0), egui::RadioButton::new(self.theme == *pref, t!(*key).to_string()));
                    if r.clicked() {
                        self.theme = *pref;
                        self.apply_theme(ctx);
                    }
                }
                painter.text(o + vec2(24.0, 218.0), Align2::LEFT_CENTER, t!("motion"), FontId::proportional(12.0), p.muted);
                ui.put(at(24.0, 228.0, 180.0, 24.0), egui::Checkbox::new(&mut self.reduce, t!("reduce").to_string()));
                let b = ui.put(at(370.0, 312.0, 100.0, 32.0), egui::Button::new(t!("close").to_string()));
                if self.settings_focus {
                    self.settings_focus = false;
                    b.request_focus();
                }
                if b.clicked() {
                    close = true;
                }
                ctx.accesskit_node_builder(ui.id(), |b| {
                    b.set_role(accesskit::Role::Dialog);
                    b.set_label(t!("settings").to_string());
                });
            });
        if (close || modal.should_close()) && self.settings {
            self.settings = false;
            self.return_focus = true;
            ctx.request_repaint();
        }
    }
}

/// Tie an error message to its field for AccessKit (`invalid` + description).
fn describe(ctx: &egui::Context, r: &Response, err: &Option<std::borrow::Cow<str>>) {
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

#[allow(unused)]
fn _unused(_: &Edit, _: &Filter, _: &RowAnim) {}
