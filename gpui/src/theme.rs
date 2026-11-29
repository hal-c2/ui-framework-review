//! One theme definition: two palettes. gpui-component's `Theme` styles its own widgets (the
//! text fields, the scrollbars); everything this app draws reads `Pal`.
use gpui_kit::{Hsla, Rgba};

#[derive(Clone, Copy)]
pub struct Pal {
    pub bg: Hsla,
    pub panel: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub sel: Hsla,
    pub hover: Hsla,
    pub border: Hsla,
    pub chip: Hsla,
    pub error: Hsla,
    pub star: Hsla,
    /// Search marks: light yellow in light, dark amber in dark (SPEC §3).
    pub mark: Hsla,
    /// HTML mail is shown on a white sheet in both themes, with a visible edge (SPEC §6).
    pub sheet_edge: Hsla,
    pub bar: Hsla,
}

pub fn rgb(r: u8, g: u8, b: u8) -> Hsla {
    Rgba { r: r as f32 / 255.0, g: g as f32 / 255.0, b: b as f32 / 255.0, a: 1.0 }.into()
}

/// What HTML mail is drawn with on its sheet, the same in both themes.
pub fn sheet() -> Hsla {
    rgb(255, 255, 255)
}
pub fn sheet_text() -> Hsla {
    rgb(34, 34, 34)
}
pub fn sheet_link() -> Hsla {
    rgb(0, 92, 178)
}

pub fn pal(dark: bool) -> Pal {
    if dark {
        Pal {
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
            bg: rgb(248, 249, 251),
            panel: rgb(239, 241, 244),
            text: rgb(30, 34, 40),
            muted: rgb(92, 100, 112),
            accent: rgb(0, 110, 170),
            on_accent: rgb(255, 255, 255),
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

/// `c` with its alpha multiplied by `a`, for fades.
pub fn alpha(c: Hsla, a: f32) -> Hsla {
    Hsla { a: c.a * a, ..c }
}
