//! Mail in GPUI (through gpui-kit 0.11: gpui-pre 0.3, gpui-component 0.11). The mail core
//! (`mail.rs`, `rich.rs`) is the egui entry's, copied; `app.rs` is the state and what each action
//! does, `view.rs` draws it.
mod app;
mod mail;
mod platform;
mod rich;
mod theme;
mod view;

use std::borrow::Cow;
use std::time::Duration;

use gpui_kit::component::Theme;
use gpui_kit::*;

rust_i18n::i18n!("locales", fallback = "en");

/// The corpus's own icons (stroke `currentColor`, tinted by GPUI's `svg` mask), served at
/// `icons/<name>.svg`; everything else is gpui-kit's.
struct Assets;

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        fn icon(path: &str) -> Option<&'static [u8]> {
            match path {
                $(concat!("icons/", $name, ".svg") => Some(include_bytes!(concat!("../../corpus/icons/", $name, ".svg"))),)*
                _ => None,
            }
        }
    };
}

icons!(
    "archive", "close", "drafts", "file-calendar", "file-image", "file-pdf", "file", "file-table", "file-text",
    "file-zip", "inbox", "mail", "moon", "paperclip", "reply", "search", "sent", "settings", "star-filled", "star",
    "sun",
);

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(bytes) = icon(path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit::assets::Assets.list(path)
    }
}

fn main() {
    gpui_kit::application().with_assets(Assets).run(move |cx| {
        gpui_kit::init(cx);
        // The caret blinks, then rests after 3 s, so an idle composer draws nothing (SPEC §8).
        Theme::update(cx, |t| {
            t.cursor_blink = gpui_kit::base::input::CursorBlink::default().with_idle_timeout(Duration::from_secs(3));
        });
        // The app keeps its own reduce-motion setting (SPEC §7), so GPUI's own stays off.
        cx.set_reduce_motion(false);
        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(924.), px(480.))),
            titlebar: None,
            app_id: Some("mail-gpui".into()),
            ..Default::default()
        };
        gpui_kit::open_window(opts, cx, move |window, cx| {
            let view = cx.new(|cx| app::App::new(window, cx));
            let focus = view.read(cx).focus.clone();
            window.focus(&focus, cx);
            view
        })
        .expect("window");
        cx.activate(true);
    });
}
