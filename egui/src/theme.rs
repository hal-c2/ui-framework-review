//! One theme definition: two palettes, applied to egui's Visuals once and read by the painter code.
use eframe::egui::{self, Color32, Theme};

#[derive(Clone, Copy)]
pub struct Pal {
    pub bg: Color32,
    pub panel: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub sel: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub chip: Color32,
    pub error: Color32,
    pub star: Color32,
}

pub fn pal(dark: bool) -> Pal {
    let c = |r, g, b| Color32::from_rgb(r, g, b);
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

fn visuals(theme: Theme) -> egui::Visuals {
    let dark = theme == Theme::Dark;
    let p = pal(dark);
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.bg;
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = p.sel;
    v.selection.stroke.color = p.text;
    v.widgets.noninteractive.bg_stroke.color = p.border;
    v.widgets.inactive.weak_bg_fill = p.chip;
    v.widgets.inactive.bg_fill = p.chip;
    v.widgets.hovered.weak_bg_fill = p.hover;
    v.widgets.hovered.bg_fill = p.hover;
    v
}

pub fn install(ctx: &egui::Context) {
    ctx.set_visuals_of(Theme::Light, visuals(Theme::Light));
    ctx.set_visuals_of(Theme::Dark, visuals(Theme::Dark));
    ctx.all_styles_mut(|s| {
        use egui::{FontId, TextStyle::*};
        s.text_styles.insert(Body, FontId::proportional(14.0));
        s.text_styles.insert(Button, FontId::proportional(14.0));
        s.text_styles.insert(Small, FontId::proportional(12.0));
        s.text_styles.insert(Heading, FontId::proportional(20.0));
    });
}
