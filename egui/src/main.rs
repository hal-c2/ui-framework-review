//! The inbox (SPEC.md) in egui + eframe: immediate mode, one `update` per frame.
mod data;
mod theme;
mod views;

use std::sync::Arc;

use eframe::egui::{
    self, Align, Align2, Color32, FontId, Id, Key, Layout, Modifiers, Rect, Response, RichText,
    Sense, TextEdit, Ui, UiBuilder, WidgetInfo, WidgetType, pos2, vec2,
};
use rust_i18n::t;

use data::{Issue, NOW, fmt_n};
use theme::{Pal, pal};

rust_i18n::i18n!("locales", fallback = "en");

#[derive(Clone, PartialEq)]
enum Filter {
    Inbox,
    Assigned,
    Starred,
    Closed,
    Tag(String),
}

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Updated,
    Created,
    Priority,
    Title,
}

#[derive(Clone, Copy, PartialEq)]
enum ThemePref {
    Light,
    Dark,
    System,
}

#[derive(Clone, Copy, PartialEq)]
enum AnimKind {
    Insert,
    Remove,
}

/// One row animation at a time (insert or remove), keyed by `serial` for egui's animation manager.
struct RowAnim {
    kind: AnimKind,
    /// Display index of the animated row (for a removal, where the ghost row sits).
    at: usize,
    /// Issue index of the row that is gone from `view` but still drawn while it fades.
    ghost: Option<usize>,
    serial: u32,
}

struct Edit {
    id: u32,
    title: String,
    tags: String,
    body: String,
    priority: u8,
    assignee: String,
}

#[derive(Default)]
struct Chart {
    weeks: [u32; 12],
    open: u32,
    closed: u32,
    prio: [u32; 4],
}

struct App {
    issues: Vec<Issue>,
    view: Vec<usize>,
    people: Vec<String>,
    tags: Vec<String>,
    filter: Filter,
    sort: Sort,
    search: String,
    selected: Option<u32>,
    opened: Option<u32>,
    tab: usize,
    tab_prev: usize,
    tab_serial: u32,
    open_serial: u32,
    edit: Option<Edit>,
    ja: bool,
    theme: ThemePref,
    reduce: bool,
    settings: bool,
    settings_focus: bool,
    return_focus: bool,
    scroll_y: f32,
    scroll_to: Option<f32>,
    anim: Option<RowAnim>,
    anim_serial: u32,
    chart: Chart,
    avatar_uris: Vec<String>,
}

const ME: &str = "Ada Okafor";
const LIST_ID: &str = "list";

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("Inbox")
            .with_app_id("inbox-egui"),
        ..Default::default()
    };
    eframe::run_native(
        "Inbox",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        install_fonts(&cc.egui_ctx);
        theme::install(&cc.egui_ctx);
        let data_dir = data::data_dir();
        let issues = data::load(&data_dir.join("issues.json"));
        let mut tags: Vec<String> = issues.iter().flat_map(|i| i.tags.clone()).collect();
        tags.sort();
        tags.dedup();
        let mut people: Vec<String> = issues
            .iter()
            .flat_map(|i| [i.author.clone(), i.assignee.clone()])
            .filter(|p| !p.is_empty())
            .collect();
        people.sort();
        people.dedup();
        let mut app = App {
            issues,
            view: vec![],
            people,
            tags,
            filter: Filter::Inbox,
            sort: Sort::Updated,
            search: String::new(),
            selected: None,
            opened: None,
            tab: 0,
            tab_prev: 0,
            tab_serial: 0,
            open_serial: 0,
            edit: None,
            ja: false,
            theme: ThemePref::System,
            reduce: false,
            settings: false,
            settings_focus: false,
            return_focus: false,
            scroll_y: 0.0,
            scroll_to: None,
            anim: None,
            anim_serial: 0,
            chart: Chart::default(),
            avatar_uris: (0..24).map(|k| format!("file://{}/avatars/{k:02}.png", data_dir.display())).collect(),
        };
        app.refresh_view();
        app
    }

    fn issue(&self, id: u32) -> &Issue {
        &self.issues[(id - 1) as usize]
    }

    /// Filter, search and sort 10 000 records: cheap enough to redo on every key.
    fn refresh_view(&mut self) {
        let words: Vec<String> = self
            .search
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .collect();
        let mut v: Vec<usize> = (0..self.issues.len())
            .filter(|&k| {
                let i = &self.issues[k];
                let pass = match &self.filter {
                    Filter::Inbox => !i.closed,
                    Filter::Assigned => !i.closed && i.assignee == ME,
                    Filter::Starred => i.starred,
                    Filter::Closed => i.closed,
                    Filter::Tag(t) => !i.closed && i.tags.contains(t),
                };
                pass && words.iter().all(|w| i.hay.contains(w.as_str()))
            })
            .collect();
        let is = &self.issues;
        match self.sort {
            Sort::Updated => v.sort_by(|&a, &b| is[b].updated_ts.cmp(&is[a].updated_ts).then(is[b].id.cmp(&is[a].id))),
            Sort::Created => v.sort_by(|&a, &b| is[b].created_ts.cmp(&is[a].created_ts).then(is[b].id.cmp(&is[a].id))),
            Sort::Priority => v.sort_by(|&a, &b| {
                is[a]
                    .priority
                    .cmp(&is[b].priority)
                    .then(is[b].updated_ts.cmp(&is[a].updated_ts))
                    .then(is[b].id.cmp(&is[a].id))
            }),
            // DECISION: plain Unicode lower-case compare; locale-aware collation would be icu_collator.
            Sort::Title => v.sort_by(|&a, &b| is[a].title_lc.cmp(&is[b].title_lc).then(is[b].id.cmp(&is[a].id))),
        }
        // The insights are computed here, once per change, never per frame.
        let mut c = Chart::default();
        let week = 7 * 86400;
        let first = data::first_week_start();
        for &k in &v {
            let i = &is[k];
            if i.closed {
                c.closed += 1;
            } else {
                c.open += 1;
            }
            c.prio[i.priority as usize] += 1;
            let w = (i.created_ts - first).div_euclid(week);
            if (0..12).contains(&w) {
                c.weeks[w as usize] += 1;
            }
        }
        self.chart = c;
        self.view = v;
    }

    fn pos_of(&self, id: u32) -> Option<usize> {
        self.view.iter().position(|&k| self.issues[k].id == id)
    }

    fn lang(&self) {
        rust_i18n::set_locale(if self.ja { "ja" } else { "en" });
    }

    fn set_opened(&mut self, ctx: &egui::Context, id: Option<u32>) {
        if self.opened != id {
            self.opened = id;
            self.open_serial += 1;
            // egui's animation helper starts a tween when the target changes.
            ctx.animate_value_with_time(Id::new(("open", self.open_serial)), 0.0, 0.0);
            if self.tab == 1 {
                self.start_edit();
            }
        }
    }

    fn set_tab(&mut self, ctx: &egui::Context, tab: usize) {
        if tab == self.tab {
            return;
        }
        self.tab_prev = self.tab;
        self.tab = tab;
        self.tab_serial += 1;
        ctx.animate_value_with_time(Id::new(("tab", self.tab_serial)), 0.0, 0.0);
        if tab == 1 {
            self.start_edit();
        }
    }

    fn start_edit(&mut self) {
        self.edit = self.opened.map(|id| {
            let i = self.issue(id);
            Edit {
                id,
                title: i.title.clone(),
                tags: i.tags.join(" "),
                body: i.body.clone(),
                priority: i.priority,
                assignee: i.assignee.clone(),
            }
        });
    }

    fn start_row_anim(&mut self, ctx: &egui::Context, kind: AnimKind, at: usize, ghost: Option<usize>) {
        self.anim_serial += 1;
        ctx.animate_value_with_time(Id::new(("row", self.anim_serial)), 0.0, 0.0);
        self.anim = Some(RowAnim { kind, at, ghost, serial: self.anim_serial });
    }

    fn scroll_row_into_view(&mut self, pos: usize, viewport_h: f32) {
        let top = pos as f32 * ROW_H;
        let bottom = top + ROW_H;
        if top < self.scroll_y {
            self.scroll_to = Some(top);
        } else if bottom > self.scroll_y + viewport_h {
            self.scroll_to = Some(bottom - viewport_h);
        }
    }

    fn move_selection(&mut self, ctx: &egui::Context, delta: i64, viewport_h: f32) {
        if self.view.is_empty() {
            return;
        }
        let last = self.view.len() as i64 - 1;
        // No selection yet: Down starts at the first row, Up at the last.
        let cur = match self.selected.and_then(|id| self.pos_of(id)) {
            Some(c) => c as i64,
            None if delta < 0 => last + 1,
            None => -1,
        };
        let next = (cur + delta).clamp(0, last) as usize;
        self.selected = Some(self.issues[self.view[next]].id);
        self.scroll_row_into_view(next, viewport_h);
        ctx.request_repaint();
    }

    fn save_edit(&mut self, ctx: &egui::Context) {
        let Some(e) = self.edit.take() else { return };
        let k = (e.id - 1) as usize;
        {
            let i = &mut self.issues[k];
            i.title = e.title.trim().to_string();
            i.tags = e.tags.split_whitespace().map(str::to_string).collect();
            i.body = e.body;
            i.priority = e.priority;
            i.assignee = e.assignee;
            i.updated_ts = NOW;
            i.reindex();
        }
        self.refresh_view();
        self.set_tab(ctx, 0);
        if let Some(p) = self.pos_of(e.id) {
            self.selected = Some(e.id);
            self.scroll_row_into_view(p, LIST_H);
        }
    }

    fn new_issue(&mut self, ctx: &egui::Context) {
        let id = self.issues.len() as u32 + 1;
        self.issues.push(Issue::new_blank(id, ME));
        self.refresh_view();
        self.selected = Some(id);
        self.set_opened(ctx, Some(id));
        self.set_tab(ctx, 1);
        self.start_edit();
        if let Some(p) = self.pos_of(id) {
            self.start_row_anim(ctx, AnimKind::Insert, p, None);
            self.scroll_row_into_view(p, LIST_H);
        }
    }

    fn toggle_closed(&mut self, ctx: &egui::Context, id: u32) {
        let at = self.pos_of(id);
        let k = (id - 1) as usize;
        self.issues[k].closed = !self.issues[k].closed;
        self.refresh_view();
        if let Some(a) = at {
            if self.pos_of(id).is_none() {
                // The record left the view: select the next row and fade the old one out.
                let next = self.view.get(a).or(self.view.last()).map(|&k| self.issues[k].id);
                self.selected = next;
                self.set_opened(ctx, next);
                self.start_row_anim(ctx, AnimKind::Remove, a, Some(k));
            }
        }
        if self.tab == 1 {
            self.start_edit();
        }
    }
}

const ROW_H: f32 = 64.0;
const LIST_H: f32 = 712.0;

fn install_fonts(ctx: &egui::Context) {
    // egui ships no CJK font: load Noto Sans CJK JP from the system as a fallback of the
    // proportional family. A shipped app would bundle a subset with `include_bytes!`.
    let mut fonts = egui::FontDefinitions::default();
    for path in [
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("cjk".into(), Arc::new(egui::FontData::from_owned(bytes)));
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .push("cjk".into());
            break;
        }
    }
    ctx.set_fonts(fonts);
}

/// Give a widget an accessible name AccessKit exposes (icon buttons have only a glyph).
fn name(ctx: &egui::Context, r: &Response, label: &str) {
    ctx.accesskit_node_builder(r.id, |b| b.set_label(label));
}

fn elided(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping {
        max_width: width,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    ui.painter().layout_job(job)
}

fn chip(ui: &Ui, p: &Pal, x: f32, cy: f32, text: &str, alpha: f32) -> f32 {
    let g = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(11.0), p.muted.gamma_multiply(alpha));
    let r = Rect::from_min_size(pos2(x, cy - 9.0), vec2(g.size().x + 14.0, 18.0));
    ui.painter().rect_filled(r, 9.0, p.chip.gamma_multiply(alpha));
    ui.painter().galley(pos2(x + 7.0, cy - g.size().y / 2.0), g, p.muted);
    r.width() + 6.0
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        let ctx = &ctx;
        self.lang();
        let dark = ctx.theme() == egui::Theme::Dark;
        let p = pal(dark);
        let screen = ctx.content_rect();
        let w = screen.width();
        let h = screen.height();

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(p.bg))
            .show_inside(root, |ui| {
                let top = Rect::from_min_max(pos2(220.0, 0.0), pos2(w, 56.0));
                let side = Rect::from_min_max(pos2(0.0, 0.0), pos2(220.0, h));
                let list = Rect::from_min_max(pos2(220.0, 56.0), pos2(700.0, h));
                let detail = Rect::from_min_max(pos2(700.0, 56.0), pos2(w, h));
                // Panels are drawn as flat fills; each region is a child Ui at an exact rect.
                ui.painter().rect_filled(side, 0.0, p.panel);
                ui.painter().rect_filled(Rect::from_min_max(pos2(220.0, 0.0), pos2(w, 56.0)), 0.0, p.panel);
                ui.painter().vline(220.0, 0.0..=h, egui::Stroke::new(1.0, p.border));
                ui.painter().vline(700.0, 56.0..=h, egui::Stroke::new(1.0, p.border));
                ui.painter().hline(0.0..=w, 56.0, egui::Stroke::new(1.0, p.border));

                self.top_bar(ui, top, &p);
                self.sidebar(ui, side, &p);
                self.list(ui, list, &p);
                self.detail(ui, detail, &p);
            });

        self.settings_dialog(ctx, &p);
    }
}

impl App {
    fn top_bar(&mut self, ui: &mut Ui, rect: Rect, p: &Pal) {
        let ctx = ui.ctx().clone();
        // search
        let sr = Rect::from_min_size(pos2(236.0, 12.0), vec2(400.0, 32.0));
        let search_id = Id::new("search");
        let focused = ctx.memory(|m| m.has_focus(search_id));
        let (esc, down, enter) = if focused {
            ctx.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::Enter)))
        } else {
            (false, false, false)
        };
        let resp = ui.put(
            sr,
            TextEdit::singleline(&mut self.search)
                .id(search_id)
                .hint_text(t!("search.placeholder"))
                .vertical_align(Align::Center)
                .margin(egui::Margin::symmetric(8, 6))
                .desired_width(400.0),
        );
        name(&ctx, &resp, &t!("search.placeholder"));
        let mut changed = resp.changed();
        if esc && !self.search.is_empty() {
            self.search.clear();
            changed = true;
        }
        if changed {
            self.refresh_view();
            self.scroll_to = Some(0.0);
        }
        if down || enter {
            // Down from the field hands the keyboard to the list.
            ctx.memory_mut(|m| m.request_focus(Id::new(LIST_ID)));
            if down {
                // Down from the field lands on the first result, whatever was selected.
                self.selected = None;
                self.move_selection(&ctx, 1, LIST_H);
            }
        }

        // sort selector
        let sort_rect = Rect::from_center_size(pos2(732.0, 28.0), vec2(120.0, 32.0));
        ui.scope_builder(UiBuilder::new().max_rect(sort_rect), |ui| {
            let label = |s: Sort| match s {
                Sort::Updated => t!("sort.updated"),
                Sort::Created => t!("sort.created"),
                Sort::Priority => t!("sort.priority"),
                Sort::Title => t!("sort.title"),
            };
            let before = self.sort;
            let r = egui::ComboBox::from_id_salt("sort")
                .width(112.0)
                .selected_text(label(self.sort).to_string())
                .show_ui(ui, |ui| {
                    for s in [Sort::Updated, Sort::Created, Sort::Priority, Sort::Title] {
                        ui.selectable_value(&mut self.sort, s, label(s).to_string());
                    }
                });
            name(&ctx, &r.response, &label(self.sort));
            if before != self.sort {
                self.refresh_view();
                self.scroll_to = Some(0.0);
            }
        });

        // new issue
        let nr = Rect::from_center_size(pos2(888.0, 28.0), vec2(140.0, 32.0));
        let b = ui.put(
            nr,
            egui::Button::new(RichText::new(format!("+  {}", t!("new"))).color(p.on_accent))
                .fill(p.accent),
        );
        if b.clicked() {
            self.new_issue(&ctx);
        }

        // theme toggle: Light <-> Dark
        let tr = Rect::from_center_size(pos2(1242.0, 28.0), vec2(32.0, 32.0));
        let dark = ui.visuals().dark_mode;
        let b = ui.put(tr, egui::Button::new(if dark { "☀" } else { "🌙" }).frame(false));
        name(&ctx, &b, &t!("theme"));
        if b.clicked() {
            self.theme = if dark { ThemePref::Light } else { ThemePref::Dark };
            self.apply_theme(&ctx);
        }
        let _ = rect;
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        ctx.set_theme(match self.theme {
            ThemePref::Light => egui::ThemePreference::Light,
            ThemePref::Dark => egui::ThemePreference::Dark,
            ThemePref::System => egui::ThemePreference::System,
        });
    }

    fn sidebar(&mut self, ui: &mut Ui, rect: Rect, p: &Pal) {
        let ctx = ui.ctx().clone();
        ui.painter().text(
            pos2(16.0, 28.0),
            Align2::LEFT_CENTER,
            t!("app.title"),
            FontId::proportional(18.0),
            p.text,
        );
        let items = [
            (Filter::Inbox, t!("nav.inbox").to_string()),
            (Filter::Assigned, t!("nav.assigned").to_string()),
            (Filter::Starred, t!("nav.starred").to_string()),
            (Filter::Closed, t!("nav.closed").to_string()),
        ];
        let mut pick: Option<Filter> = None;
        for (k, (f, label)) in items.iter().enumerate() {
            let r = Rect::from_min_size(pos2(8.0, 72.0 + 40.0 * k as f32), vec2(204.0, 40.0));
            if nav_row(ui, r, label, self.filter == *f, p).clicked() {
                pick = Some(f.clone());
            }
        }
        ui.painter().text(
            pos2(20.0, 252.0),
            Align2::LEFT_CENTER,
            t!("nav.labels"),
            FontId::proportional(12.0),
            p.muted,
        );
        // 18 label rows do not fit above Settings: they scroll.
        let tags_rect = Rect::from_min_max(pos2(0.0, 266.0), pos2(220.0, 744.0));
        ui.scope_builder(UiBuilder::new().max_rect(tags_rect), |ui| {
            egui::ScrollArea::vertical().id_salt("tags").auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                for tag in &self.tags {
                    let (r, _) = ui.allocate_exact_size(vec2(220.0, 28.0), Sense::hover());
                    let r = r.shrink2(vec2(8.0, 0.0));
                    let f = Filter::Tag(tag.clone());
                    if nav_row(ui, r, tag, self.filter == f, p).clicked() {
                        pick = Some(f);
                    }
                }
            });
        });
        // settings
        let sr = Rect::from_center_size(pos2(110.0, 764.0), vec2(204.0, 36.0));
        let sid = Id::new("settings-button");
        let b = ui.interact(sr, sid, Sense::click());
        if b.hovered() {
            ui.painter().rect_filled(sr, 6.0, p.hover);
        }
        ui.painter().text(
            pos2(24.0, 764.0),
            Align2::LEFT_CENTER,
            format!("⚙  {}", t!("settings")),
            FontId::proportional(14.0),
            p.text,
        );
        b.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, t!("settings").to_string()));
        name(&ctx, &b, &t!("settings"));
        if self.return_focus {
            self.return_focus = false;
            b.request_focus();
        }
        if b.clicked() {
            self.settings = true;
            self.settings_focus = true;
        }
        if let Some(f) = pick {
            self.filter = f;
            self.refresh_view();
            self.scroll_to = Some(0.0);
        }
        let _ = rect;
    }
}

fn nav_row(ui: &mut Ui, r: Rect, label: &str, active: bool, p: &Pal) -> Response {
    let resp = ui.interact(r, ui.id().with(("nav", label)), Sense::click());
    if active {
        ui.painter().rect_filled(r, 8.0, p.sel);
    } else if resp.hovered() {
        ui.painter().rect_filled(r, 8.0, p.hover);
    }
    ui.painter().text(
        pos2(r.left() + 40.0, r.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.0),
        p.text,
    );
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, active, label.to_string()));
    resp
}
