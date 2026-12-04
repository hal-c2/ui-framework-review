//! The SPEC.md mail app on Iced 0.14: one crate for the native entry (`iced`) and the web entry
//! (`iced-web`, built by trunk).
mod app;
mod mail;
mod platform;
mod rich;
mod theme;
mod view;
mod widgets;

use std::collections::HashMap;
use std::sync::OnceLock;

use iced::widget::svg;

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

/// The corpus icon `name`, made once; the view tints it.
pub fn icon(name: &str) -> svg::Handle {
    static HANDLES: OnceLock<HashMap<&'static str, svg::Handle>> = OnceLock::new();
    let all = HANDLES.get_or_init(|| ICONS.iter().map(|(n, b)| (*n, svg::Handle::from_memory(*b))).collect());
    all.get(name).cloned().unwrap_or_else(|| all["file"].clone())
}

fn application() -> iced::Application<impl iced::Program<State = app::App, Message = app::Message, Theme = iced::Theme>> {
    iced::application(app::App::boot, app::App::update, app::App::view)
        .title(|_: &app::App| String::from("Mail"))
        .theme(|s: &app::App| theme::theme(s.dark()))
        .subscription(app::App::subscription)
        .default_font(view::SANS)
        .antialiasing(true)
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> iced::Result {
    let mut window = iced::window::Settings { size: iced::Size::new(1280.0, 800.0), ..Default::default() };
    window.platform_specific.application_id = String::from("mail-iced");
    application().window(window).run()
}

#[cfg(target_arch = "wasm32")]
fn main() -> iced::Result {
    console_error_panic_hook::set_once();
    // The browser has no system fonts for Iced: the subsets the page ships are embedded. Italic
    // spans take Noto Sans Italic and code spans `Font::MONOSPACE`, which cosmic-text names
    // Noto Sans Mono (FAIRNESS B28).
    application()
        .font(&include_bytes!("../web/fonts/NotoSans-mail.ttf")[..])
        .font(&include_bytes!("../web/fonts/NotoSans-SemiBold-mail.ttf")[..])
        .font(&include_bytes!("../web/fonts/NotoSans-Bold-mail.ttf")[..])
        .font(&include_bytes!("../web/fonts/NotoSans-Italic-mail.ttf")[..])
        .font(&include_bytes!("../web/fonts/NotoSansMono-mail.ttf")[..])
        .font(&include_bytes!("../web/fonts/NotoSansJP-mail.ttf")[..])
        .font(&include_bytes!("../web/fonts/NotoSansArabic-mail.ttf")[..])
        .run()
}
