//! The mail app of SPEC.md in egui + eframe. Native (wgpu, Wayland) and web (wasm32, glow on
//! WebGL2) are one crate; `platform.rs` holds what differs.
mod app;
mod mail;
mod platform;
mod rich;
mod theme;
mod views;

use std::sync::{Arc, Mutex};

rust_i18n::i18n!("locales", fallback = "en");

const ICONS: [(&str, &[u8]); 21] = [
    ("archive", include_bytes!("../../corpus/icons/archive.svg")),
    ("close", include_bytes!("../../corpus/icons/close.svg")),
    ("drafts", include_bytes!("../../corpus/icons/drafts.svg")),
    ("file-calendar", include_bytes!("../../corpus/icons/file-calendar.svg")),
    ("file-image", include_bytes!("../../corpus/icons/file-image.svg")),
    ("file-pdf", include_bytes!("../../corpus/icons/file-pdf.svg")),
    ("file", include_bytes!("../../corpus/icons/file.svg")),
    ("file-table", include_bytes!("../../corpus/icons/file-table.svg")),
    ("file-text", include_bytes!("../../corpus/icons/file-text.svg")),
    ("file-zip", include_bytes!("../../corpus/icons/file-zip.svg")),
    ("inbox", include_bytes!("../../corpus/icons/inbox.svg")),
    ("mail", include_bytes!("../../corpus/icons/mail.svg")),
    ("moon", include_bytes!("../../corpus/icons/moon.svg")),
    ("paperclip", include_bytes!("../../corpus/icons/paperclip.svg")),
    ("reply", include_bytes!("../../corpus/icons/reply.svg")),
    ("search", include_bytes!("../../corpus/icons/search.svg")),
    ("sent", include_bytes!("../../corpus/icons/sent.svg")),
    ("settings", include_bytes!("../../corpus/icons/settings.svg")),
    ("star-filled", include_bytes!("../../corpus/icons/star-filled.svg")),
    ("star", include_bytes!("../../corpus/icons/star.svg")),
    ("sun", include_bytes!("../../corpus/icons/sun.svg")),
];

/// The icons are stroked in `currentColor`: drawn white here, then tinted per use.
fn install_icons(ctx: &egui::Context) {
    for (name, svg) in ICONS {
        let white = String::from_utf8_lossy(svg).replace("currentColor", "#ffffff");
        ctx.include_bytes(format!("bytes://icon/{name}.svg"), white.into_bytes());
    }
}

/// Fonts: Noto Sans for Latin, Noto Sans Arabic and Noto Sans CJK JP behind it, then egui's own
/// fonts (emoji among them). "bold" and "semibold" are families of their own: egui has no
/// font weights, and `RichText::strong` only changes the colour.
fn fonts(data: Vec<(&'static str, Vec<u8>, u32)>) -> egui::FontDefinitions {
    use egui::{FontData, FontFamily};
    let mut f = egui::FontDefinitions::default();
    let defaults = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mut have = std::collections::HashSet::new();
    for (name, bytes, index) in data {
        let mut fd = FontData::from_owned(bytes);
        fd.index = index;
        f.font_data.insert(name.into(), Arc::new(fd));
        have.insert(name);
    }
    let fam = |names: &[&str]| -> Vec<String> {
        let mut v: Vec<String> = names.iter().filter(|n| have.contains(*n)).map(|n| n.to_string()).collect();
        v.extend(defaults.iter().cloned());
        v
    };
    f.families.insert(FontFamily::Proportional, fam(&["sans", "arabic", "cjk"]));
    f.families.insert(FontFamily::Name("bold".into()), fam(&["sans-bold", "arabic", "cjk-bold", "cjk"]));
    f.families.insert(FontFamily::Name("semibold".into()), fam(&["sans-semibold", "arabic", "cjk-bold", "cjk"]));
    let mono = f.families.entry(FontFamily::Monospace).or_default();
    for n in ["arabic", "cjk"] {
        if have.contains(n) {
            mono.push(n.into());
        }
    }
    f
}

struct Shell {
    app: app::App,
}

impl Shell {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        egui_extras::install_image_loaders(ctx);
        install_icons(ctx);
        theme::install(ctx);
        load_fonts(ctx);
        let slot = Arc::new(Mutex::new(None));
        platform::load(ctx, slot.clone());
        let app = app::App::new(slot, platform::reduce_motion());
        app.apply_theme(ctx);
        Shell { app }
    }
}

impl eframe::App for Shell {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        #[cfg(target_arch = "wasm32")]
        web_fonts::receive(root.ctx());
        self.app.frame(root);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn load_fonts(ctx: &egui::Context) {
    let dirs = ["/usr/share/fonts/noto", "/usr/share/fonts/truetype/noto", "/usr/share/fonts/noto-cjk", "/usr/share/fonts/opentype/noto"];
    let find = |file: &str| dirs.iter().find_map(|d| std::fs::read(format!("{d}/{file}")).ok());
    let mut data = Vec::new();
    for (name, file) in [
        ("sans", "NotoSans-Regular.ttf"),
        ("sans-bold", "NotoSans-Bold.ttf"),
        ("sans-semibold", "NotoSans-SemiBold.ttf"),
        ("arabic", "NotoSansArabic-Regular.ttf"),
        // Index 0 of the collection is Noto Sans CJK JP.
        ("cjk", "NotoSansCJK-Regular.ttc"),
    ] {
        match find(file) {
            Some(b) => data.push((name, b, 0)),
            None => eprintln!("font {file} not found; egui's own fonts stand in"),
        }
    }
    ctx.set_fonts(fonts(data));
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]).with_min_inner_size([924.0, 480.0]).with_title("Mail").with_app_id("mail-egui"),
        ..Default::default()
    };
    eframe::run_native("Mail", options, Box::new(|cc| Ok(Box::new(Shell::new(cc)))))
}

/// A canvas has no system fonts: subsets of the Noto fonts the corpus needs are fetched beside
/// the page and installed when they arrive.
#[cfg(target_arch = "wasm32")]
mod web_fonts {
    use super::*;

    const FILES: [(&str, &str); 5] = [
        ("sans", "fonts/NotoSans-mail.ttf"),
        ("sans-bold", "fonts/NotoSans-Bold-mail.ttf"),
        ("sans-semibold", "fonts/NotoSans-SemiBold-mail.ttf"),
        ("arabic", "fonts/NotoSansArabic-mail.ttf"),
        ("cjk", "fonts/NotoSansJP-mail.ttf"),
    ];

    static INCOMING: Mutex<(usize, Vec<(&'static str, Vec<u8>, u32)>)> = Mutex::new((0, Vec::new()));

    pub fn start(ctx: &egui::Context) {
        for (name, path) in FILES {
            let ctx = ctx.clone();
            ehttp::fetch(ehttp::Request::get(path), move |r| {
                let mut inc = INCOMING.lock().unwrap();
                inc.0 += 1;
                if let Ok(r) = r
                    && r.ok
                {
                    inc.1.push((name, r.bytes, 0));
                }
                ctx.request_repaint();
            });
        }
    }

    /// Installs the fonts once every fetch has answered, in one `set_fonts`.
    pub fn receive(ctx: &egui::Context) {
        let mut inc = INCOMING.lock().unwrap();
        if inc.0 == FILES.len() {
            inc.0 += 1;
            ctx.set_fonts(fonts(std::mem::take(&mut inc.1)));
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn load_fonts(ctx: &egui::Context) {
    web_fonts::start(ctx);
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast as _;
    console_error_panic_hook::set_once();
    let canvas = web_sys::window().unwrap().document().unwrap().get_element_by_id("mail").unwrap().dyn_into::<web_sys::HtmlCanvasElement>().unwrap();
    wasm_bindgen_futures::spawn_local(async move {
        eframe::WebRunner::new()
            .start(canvas, eframe::WebOptions::default(), Box::new(|cc| Ok(Box::new(Shell::new(cc)))))
            .await
            .expect("start eframe");
    });
}
