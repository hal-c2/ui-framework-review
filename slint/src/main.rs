// The inbox, in Slint: .slint for the interface, this file for the data.
// The list is a ListView over `RowsModel`, a hand-written `Model` that builds a
// row only when the ListView asks for it, so 10 000 issues cost one Vec of indices.
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use icu_collator::options::CollatorOptions;
use icu_collator::{Collator, CollatorPreferences};
use icu_locale_core::locale;
use serde::Deserialize;
use slint::{ComponentHandle, Image, Model, ModelNotify, ModelRc, SharedString, Timer, VecModel, Weak};

slint::include_modules!();

const NOW: i64 = 1_795_867_200; // 2026-11-27T12:00:00Z, the fixture's "now"
const ME: &str = "Ada Okafor";
const ROW_H: f32 = 64.0;

#[derive(Deserialize, Clone)]
struct Issue {
    id: i32,
    key: String,
    title: String,
    author: String,
    avatar: String,
    assignee: String,
    status: String,
    priority: i32,
    tags: Vec<String>,
    starred: bool,
    comments: i32,
    created: String,
    updated: String,
    body: String,
    #[serde(skip)]
    created_s: i64,
    #[serde(skip)]
    updated_s: i64,
    #[serde(skip)]
    avatar_ix: usize,
}

// Days since 1970-01-01 of a civil date (the well-known days-from-civil algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn parse_iso(s: &str) -> i64 {
    let n = |a: usize, b: usize| s[a..b].parse::<i64>().unwrap_or(0);
    days_from_civil(n(0, 4), n(5, 7), n(8, 10)) * 86_400 + n(11, 13) * 3600 + n(14, 16) * 60 + n(17, 19)
}

fn group(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

fn date_text(secs: i64, lang: i32) -> String {
    let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
    if lang == 1 {
        format!("{y}年{m}月{d}日")
    } else {
        format!("{} {d}, {y}", MONTHS[(m - 1) as usize])
    }
}

fn relative(secs: i64) -> (i32, i32) {
    let diff = (NOW - secs).max(0);
    if diff < 3600 {
        (0, 0)
    } else if diff < 86_400 {
        (1, (diff / 3600) as i32)
    } else {
        (2, (diff / 86_400) as i32)
    }
}

fn nice(max: i32) -> i32 {
    if max <= 5 {
        return 5;
    }
    let mut step = 1;
    while step * 10 < max {
        step *= 10;
    }
    for m in [1, 2, 5, 10] {
        if step * m >= max {
            return step * m;
        }
    }
    step * 10
}

struct App {
    issues: Vec<Issue>,
    hay: Vec<String>, // lowercase "title author tags", for the search
    view: Vec<usize>, // indices into `issues`, in list order
    avatars: Vec<Image>,
    tags: Vec<String>,
    people: Vec<String>,
    filter: usize,
    sort: usize,
    query: String,
    selected: Option<i32>,
    lang: i32,
    fading: Option<i32>,
    fresh: Option<i32>,
}

impl App {
    fn matches(&self, i: usize) -> bool {
        let it = &self.issues[i];
        let open = it.status == "open";
        let ok = match self.filter {
            0 => open,
            1 => open && it.assignee == ME,
            2 => it.starred,
            3 => !open,
            n => open && it.tags.iter().any(|t| *t == self.tags[n - 4]),
        };
        ok && self.query.split_whitespace().all(|w| self.hay[i].contains(w))
    }

    fn rebuild(&mut self) {
        let mut v: Vec<usize> = (0..self.issues.len()).filter(|&i| self.matches(i)).collect();
        let is = &self.issues;
        match self.sort {
            0 => v.sort_by(|&a, &b| is[b].updated_s.cmp(&is[a].updated_s).then(is[a].id.cmp(&is[b].id))),
            1 => v.sort_by(|&a, &b| is[b].created_s.cmp(&is[a].created_s).then(is[a].id.cmp(&is[b].id))),
            2 => v.sort_by(|&a, &b| {
                is[a].priority.cmp(&is[b].priority).then(is[b].updated_s.cmp(&is[a].updated_s)).then(is[a].id.cmp(&is[b].id))
            }),
            _ => {
                let prefs = if self.lang == 1 { CollatorPreferences::from(&locale!("ja")) } else { CollatorPreferences::from(&locale!("en")) };
                let c = Collator::try_new(prefs, CollatorOptions::default()).expect("collator data is compiled in");
                v.sort_by(|&a, &b| c.compare(&is[a].title, &is[b].title).then(is[a].id.cmp(&is[b].id)));
            }
        }
        self.view = v;
    }

    fn pos_of(&self, id: i32) -> Option<usize> {
        self.view.iter().position(|&i| self.issues[i].id == id)
    }

    fn index_of_id(&self, id: i32) -> usize {
        self.issues.iter().position(|x| x.id == id).unwrap()
    }

    fn selected_index(&self) -> Option<usize> {
        self.selected.and_then(|id| self.pos_of(id))
    }
}

struct RowsModel {
    app: Rc<RefCell<App>>,
    notify: ModelNotify,
}

impl Model for RowsModel {
    type Data = RowData;
    fn row_count(&self) -> usize {
        self.app.borrow().view.len()
    }
    fn row_data(&self, row: usize) -> Option<RowData> {
        let app = self.app.borrow();
        let it = &app.issues[*app.view.get(row)?];
        let (rel_kind, rel_n) = relative(it.updated_s);
        let tag = |n: usize| it.tags.get(n).map(|t| SharedString::from(t.as_str())).unwrap_or_default();
        Some(RowData {
            id: it.id,
            key: it.key.as_str().into(),
            title: it.title.as_str().into(),
            author: it.author.as_str().into(),
            rel_kind,
            rel_n,
            avatar: app.avatars[it.avatar_ix].clone(),
            priority: it.priority,
            tag0: tag(0),
            tag1: tag(1),
            tag2: tag(2),
            starred: it.starred,
            comments: it.comments,
            fading: app.fading == Some(it.id),
            fresh: app.fresh == Some(it.id),
        })
    }
    fn model_tracker(&self) -> &dyn slint::ModelTracker {
        &self.notify
    }
}

#[derive(Clone)]
struct Ctx {
    app: Rc<RefCell<App>>,
    model: Rc<RowsModel>,
    ui: Weak<Inbox>,
}

fn split_tags(s: &str) -> Vec<String> {
    let mut v: Vec<String> = s.split_whitespace().map(str::to_string).collect();
    v.sort();
    v.dedup();
    v
}

fn validate(title: &str, tags: &str, body: &str) -> FormErrors {
    let title_len = title.chars().count() as i32;
    let t = if title.trim().is_empty() { 1 } else if title_len > 120 { 2 } else { 0 };
    let words: Vec<&str> = tags.split_whitespace().collect();
    let ok = |w: &&str| w.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let g = if !words.iter().all(ok) { 1 } else if words.len() > 6 { 2 } else { 0 };
    let b = if body.chars().count() > 10_000 { 1 } else { 0 };
    FormErrors { title: t, title_len, tags: g, body: b }
}

impl Ctx {
    fn ui(&self) -> Inbox {
        self.ui.upgrade().expect("the window outlives its callbacks")
    }

    // Everything the window shows about the view: counts, chart, selection position.
    fn push_view(&self) {
        let ui = self.ui();
        let app = self.app.borrow();
        let n = app.view.len();
        ui.set_count(n as i32);
        ui.set_count_text(group(n as i64).into());
        let now_day = NOW.div_euclid(86_400);
        let week0 = now_day - (now_day + 3).rem_euclid(7); // the Monday of NOW's week
        let mut bins = [0i32; 12];
        let (mut open, mut closed) = (0, 0);
        let mut prio = [0i32; 4];
        for &i in &app.view {
            let it = &app.issues[i];
            if it.status == "open" {
                open += 1;
            } else {
                closed += 1;
            }
            prio[it.priority as usize] += 1;
            let day = it.created_s.div_euclid(86_400);
            // whole weeks back from this week's Monday; later days count as this week
            let back = if day >= week0 { 0 } else { (week0 - day + 6) / 7 };
            if back < 12 {
                bins[(11 - back) as usize] += 1;
            }
        }
        let bars: Vec<Bar> = (0..12)
            .map(|k| {
                let (_, m, d) = civil_from_days(week0 - 7 * (11 - k as i64));
                Bar { month: m as i32, day: d as i32, value: bins[k] }
            })
            .collect();
        ui.set_chart(ModelRc::new(VecModel::from(bars)));
        ui.set_chart_max(nice(*bins.iter().max().unwrap()));
        ui.set_status_open(open);
        ui.set_status_closed(closed);
        ui.set_prio_counts(ModelRc::new(VecModel::from(prio.to_vec())));
        ui.set_selected_index(app.selected_index().map(|p| p as i32).unwrap_or(-1));
        ui.set_selected_id(app.selected.unwrap_or(-1));
    }

    fn push_detail(&self) {
        let ui = self.ui();
        let app = self.app.borrow();
        let Some(id) = app.selected else {
            ui.set_has_detail(false);
            return;
        };
        let it = &app.issues[app.index_of_id(id)];
        let (rel_kind, rel_n) = relative(it.created_s);
        let strs = |v: Vec<String>| ModelRc::new(VecModel::from(v.into_iter().map(SharedString::from).collect::<Vec<_>>()));
        ui.set_detail(DetailData {
            id: it.id,
            key: it.key.as_str().into(),
            title: it.title.as_str().into(),
            author: it.author.as_str().into(),
            avatar: app.avatars[it.avatar_ix].clone(),
            date: date_text(it.created_s, app.lang).into(),
            rel_kind,
            rel_n,
            open: it.status == "open",
            assignee: it.assignee.as_str().into(),
            tags: strs(it.tags.clone()),
            paragraphs: strs(it.body.split("\n\n").map(str::to_string).collect()),
        });
        ui.set_has_detail(true);
    }

    fn load_edit(&self) {
        let ui = self.ui();
        let app = self.app.borrow();
        let Some(id) = app.selected else { return };
        let it = &app.issues[app.index_of_id(id)];
        ui.set_edit_title(it.title.as_str().into());
        ui.set_edit_tags(it.tags.join(" ").into());
        ui.set_edit_body(it.body.as_str().into());
        ui.set_edit_priority(it.priority);
        let a = app.people.iter().position(|p| *p == it.assignee).map(|p| p as i32 + 1).unwrap_or(0);
        ui.set_edit_assignee(a);
    }

    // The detail pane fades in (120 ms) when another record shows: it starts
    // transparent for one frame, then the state's `out` transition runs.
    fn show_selected(&self) {
        let ui = self.ui();
        ui.set_detail_pre(true);
        self.push_detail();
        if ui.get_tab() == 1 {
            self.load_edit();
        }
        let weak = self.ui.clone();
        Timer::single_shot(Duration::from_millis(30), move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_detail_pre(false);
            }
        });
    }

    fn select_pos(&self, pos: usize) {
        {
            let mut app = self.app.borrow_mut();
            let Some(&i) = app.view.get(pos) else { return };
            app.selected = Some(app.issues[i].id);
        }
        let ui = self.ui();
        ui.set_selected_index(pos as i32);
        ui.set_selected_id(self.app.borrow().selected.unwrap_or(-1));
        self.show_selected();
    }

    // The list's content changed in a way that is not one insert or one remove.
    fn refresh(&self, scroll_to_selection: bool) {
        self.app.borrow_mut().rebuild();
        self.model.notify.reset();
        self.push_view();
        let ui = self.ui();
        if scroll_to_selection && ui.get_selected_index() >= 0 {
            ui.set_ensure_tick(ui.get_ensure_tick() + 1);
        } else {
            ui.set_top_tick(ui.get_top_tick() + 1);
        }
    }

    fn slide(&self, from: usize, dy: f32) {
        let ui = self.ui();
        let m = ui.global::<Motion>();
        if m.get_reduced() {
            return;
        }
        m.set_slide_from(from as i32);
        m.set_slide_dy(dy);
        m.set_slide_pre(true);
        let weak = self.ui.clone();
        Timer::single_shot(Duration::from_millis(30), move || {
            if let Some(ui) = weak.upgrade() {
                ui.global::<Motion>().set_slide_pre(false);
            }
        });
    }

    fn remove_animated(&self, id: i32) {
        let Some(pos) = self.app.borrow().pos_of(id) else { return };
        self.app.borrow_mut().fading = Some(id);
        self.model.notify.row_changed(pos);
        let ctx = self.clone();
        Timer::single_shot(Duration::from_millis(200), move || {
            let pos = {
                let mut app = ctx.app.borrow_mut();
                app.fading = None;
                let Some(pos) = app.pos_of(id) else { return };
                app.view.remove(pos);
                pos
            };
            ctx.model.notify.row_removed(pos, 1);
            ctx.slide(pos, ROW_H);
            ctx.push_view();
        });
    }
}

fn load(dir: &PathBuf) -> (Vec<Issue>, Vec<Image>) {
    let text = std::fs::read_to_string(dir.join("issues.json")).expect("issues.json next to the avatars");
    let mut issues: Vec<Issue> = serde_json::from_str(&text).expect("issues.json parses");
    let mut avatars = Vec::new();
    for n in 0..24 {
        avatars.push(Image::load_from_path(&dir.join(format!("avatars/{n:02}.png"))).unwrap_or_default());
    }
    for it in &mut issues {
        it.created_s = parse_iso(&it.created);
        it.updated_s = parse_iso(&it.updated);
        it.avatar_ix = it.avatar.trim_end_matches(".png").rsplit('/').next().and_then(|n| n.parse().ok()).unwrap_or(0);
    }
    (issues, avatars)
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("INBOX_DATA").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/data")));
    let (issues, avatars) = load(&dir);

    let hay = issues.iter().map(|i| format!("{} {} {}", i.title, i.author, i.tags.join(" ")).to_lowercase()).collect();
    let mut tags: Vec<String> = issues.iter().flat_map(|i| i.tags.iter().cloned()).collect();
    tags.sort();
    tags.dedup();
    let mut people: Vec<String> = issues.iter().map(|i| i.author.clone()).chain(issues.iter().map(|i| i.assignee.clone())).filter(|p| !p.is_empty()).collect();
    people.sort();
    people.dedup();

    let app = Rc::new(RefCell::new(App {
        issues,
        hay,
        view: vec![],
        avatars,
        tags: tags.clone(),
        people: people.clone(),
        filter: 0,
        sort: 0,
        query: String::new(),
        selected: None,
        lang: 0,
        fading: None,
        fresh: None,
    }));
    app.borrow_mut().rebuild();

    slint::select_bundled_translation("en").ok();
    let ui = Inbox::new().unwrap();
    let model = Rc::new(RowsModel { app: app.clone(), notify: ModelNotify::default() });
    let ctx = Ctx { app: app.clone(), model: model.clone(), ui: ui.as_weak() };

    ui.set_rows(ModelRc::from(model.clone()));
    ui.set_tags(ModelRc::new(VecModel::from(tags.iter().map(|t| SharedString::from(t.as_str())).collect::<Vec<_>>())));
    let mut ppl = vec![SharedString::from(ui.get_nobody())];
    ppl.extend(people.iter().map(|p| SharedString::from(p.as_str())));
    ui.set_people(ModelRc::new(VecModel::from(ppl)));
    ctx.push_view();

    ui.on_validate(|t, g, b| validate(&t, &g, &b));

    let c = ctx.clone();
    ui.on_select_index(move |i| {
        let n = c.app.borrow().view.len() as i32;
        if n > 0 {
            c.select_pos(i.clamp(0, n - 1) as usize);
        }
    });
    let c = ctx.clone();
    ui.on_move_selection(move |d| {
        let n = c.app.borrow().view.len() as i32;
        if n == 0 {
            return;
        }
        let cur = c.app.borrow().selected_index().map(|p| p as i32).unwrap_or(-1);
        let next = (cur + d).clamp(0, n - 1);
        if next != cur {
            c.select_pos(next as usize);
        }
    });
    let c = ctx.clone();
    ui.on_set_filter(move |f| {
        c.app.borrow_mut().filter = f as usize;
        c.ui().set_filter_index(f);
        c.refresh(true);
    });
    let c = ctx.clone();
    ui.on_set_sort(move |s| {
        c.app.borrow_mut().sort = s as usize;
        c.ui().set_sort_index(s);
        c.refresh(true);
    });
    let c = ctx.clone();
    ui.on_search(move |q| {
        c.app.borrow_mut().query = q.to_lowercase();
        c.refresh(true);
    });
    let c = ctx.clone();
    ui.on_load_edit(move || c.load_edit());

    let c = ctx.clone();
    ui.on_save(move |title, tags, prio, assignee, body| {
        {
            let mut app = c.app.borrow_mut();
            let Some(id) = app.selected else { return };
            let ix = app.index_of_id(id);
            let who = if assignee <= 0 { String::new() } else { app.people[assignee as usize - 1].clone() };
            let it = &mut app.issues[ix];
            it.title = title.trim().to_string();
            it.tags = split_tags(&tags);
            it.priority = prio;
            it.assignee = who;
            it.body = body.to_string();
            it.updated_s = NOW;
            let h = format!("{} {} {}", it.title, it.author, it.tags.join(" ")).to_lowercase();
            app.hay[ix] = h;
        }
        let ui = c.ui();
        ui.set_tab(0);
        c.refresh(true);
        c.show_selected();
    });

    let c = ctx.clone();
    ui.on_toggle_closed(move || {
        let id;
        {
            let mut app = c.app.borrow_mut();
            let Some(sel) = app.selected else { return };
            id = sel;
            let ix = app.index_of_id(sel);
            let it = &mut app.issues[ix];
            it.status = if it.status == "open" { "closed".into() } else { "open".into() };
        }
        let (still, pos) = {
            let app = c.app.borrow();
            (app.matches(app.index_of_id(id)), app.pos_of(id))
        };
        if still || pos.is_none() {
            c.show_selected();
            c.push_view();
            return;
        }
        // The row leaves this view: select its neighbour now, animate the removal.
        let next = {
            let app = c.app.borrow();
            let p = pos.unwrap();
            app.view.get(p + 1).or_else(|| p.checked_sub(1).and_then(|q| app.view.get(q))).map(|&i| app.issues[i].id)
        };
        c.app.borrow_mut().selected = next;
        c.show_selected();
        c.push_view();
        c.remove_animated(id);
    });

    let c = ctx.clone();
    ui.on_new_issue(move || {
        let id;
        {
            let mut app = c.app.borrow_mut();
            id = app.issues.iter().map(|i| i.id).max().unwrap_or(0) + 1;
            let it = Issue {
                id,
                key: format!("INB-{id}"),
                title: "Untitled issue".into(),
                author: ME.into(),
                avatar: "avatars/00.png".into(),
                assignee: String::new(),
                status: "open".into(),
                priority: 2,
                tags: vec![],
                starred: false,
                comments: 0,
                created: String::new(),
                updated: String::new(),
                body: String::new(),
                created_s: NOW,
                updated_s: NOW,
                avatar_ix: 0,
            };
            app.hay.push(format!("{} {} ", it.title, it.author).to_lowercase());
            app.issues.push(it);
            let ix = app.issues.len() - 1;
            if !app.matches(ix) {
                // A new issue the view would hide: show the plain inbox so it is seen.
                app.filter = 0;
                app.query.clear();
            }
        }
        let ui = c.ui();
        ui.set_filter_index(c.app.borrow().filter as i32);
        ui.set_search_text("".into());
        c.app.borrow_mut().rebuild();
        let pos = c.app.borrow().pos_of(id);
        {
            let mut app = c.app.borrow_mut();
            app.selected = Some(id);
            app.fresh = Some(id);
        }
        c.model.notify.reset();
        if let Some(p) = pos {
            c.slide(p + 1, -ROW_H);
        }
        c.push_view();
        ui.set_tab(1);
        c.show_selected();
        ui.set_ensure_tick(ui.get_ensure_tick() + 1);
        let cc = c.clone();
        Timer::single_shot(Duration::from_millis(30), move || {
            cc.app.borrow_mut().fresh = None;
            if let Some(p) = cc.app.borrow().pos_of(id) {
                cc.model.notify.row_changed(p);
            }
        });
    });

    let c = ctx.clone();
    ui.on_set_language(move |l| {
        let ok = slint::select_bundled_translation(if l == 1 { "ja" } else { "en" }).is_ok();
        if !ok {
            return;
        }
        let ui = c.ui();
        ui.set_lang(l);
        {
            let mut app = c.app.borrow_mut();
            app.lang = l;
        }
        // "Nobody" is a translated string the selector shows: refresh its entry.
        let nobody = ui.get_nobody();
        let people = ui.get_people();
        if let Some(vm) = people.as_any().downcast_ref::<VecModel<SharedString>>() {
            vm.set_row_data(0, nobody);
        }
        let sorted_by_title = c.app.borrow().sort == 3;
        if sorted_by_title {
            c.refresh(true);
        } else {
            c.push_view();
        }
        c.push_detail();
    });

    ui.run().unwrap();
}
