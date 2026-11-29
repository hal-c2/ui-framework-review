//! One theme definition: two palettes. Iced's `Theme` carries six colours, so the widgets that
//! are styled by hand read the rest from `Pal`.
use iced::theme::Palette;
use iced::{Color, Theme};

#[derive(Clone, Copy)]
pub struct Pal {
    pub dark: bool,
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
    /// Search marks: light yellow in light, dark amber in dark (SPEC §3).
    pub mark: Color,
    /// HTML mail is shown on a white sheet in both themes, with a visible edge (SPEC §6).
    pub sheet_edge: Color,
    pub bar: Color,
}

/// What HTML mail is drawn with on its sheet, the same in both themes.
pub const SHEET: Color = Color::WHITE;
pub const SHEET_TEXT: Color = rgb(34, 34, 34);
pub const SHEET_LINK: Color = rgb(0, 92, 178);

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb8(r, g, b)
}

pub fn pal(dark: bool) -> Pal {
    if dark {
        Pal {
            dark,
            bg: rgb(24, 26, 30),
            panel: rgb(31, 34, 39),
            text: rgb(232, 234, 238),
            muted: rgb(160, 168, 180),
            accent: rgb(90, 170, 225),
            on_accent: rgb(8, 18, 28),
            sel: rgb(44, 70, 92),
            hover: rgb(38, 42, 50),
            border: rgb(56, 60, 68),
            chip: rgb(48, 52, 60),
            error: rgb(255, 138, 128),
            star: rgb(255, 190, 80),
            mark: rgb(122, 86, 0),
            sheet_edge: rgb(120, 126, 136),
            bar: rgb(44, 48, 56),
        }
    } else {
        Pal {
            dark,
            bg: rgb(248, 249, 251),
            panel: rgb(239, 241, 244),
            text: rgb(30, 34, 40),
            muted: rgb(92, 100, 112),
            accent: rgb(0, 110, 170),
            on_accent: Color::WHITE,
            sel: rgb(200, 220, 234),
            hover: rgb(232, 236, 241),
            border: rgb(214, 219, 226),
            chip: rgb(228, 232, 237),
            error: rgb(176, 0, 32),
            star: rgb(150, 80, 0),
            mark: rgb(255, 236, 140),
            sheet_edge: rgb(214, 219, 226),
            bar: rgb(255, 244, 214),
        }
    }
}

/// Iced's theme for the stock widgets (scrollbars, text fields, the text editor), from the same
/// palette.
pub fn theme(dark: bool) -> Theme {
    let p = pal(dark);
    Theme::custom(
        if dark { "Mail dark" } else { "Mail light" },
        Palette { background: p.bg, text: p.text, primary: p.accent, success: p.accent, warning: p.star, danger: p.error },
    )
}

/// `c` with its alpha multiplied by `a`, for fades.
pub fn alpha(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}
