//! Every picture the QML shows that is not a remote URL, as a `data:` URL:
//! qtbridge has no image provider, and Qt Quick's Image and rich Text both
//! read `data:` URLs (SPEC §2 "Icons", §4).

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", STANDARD.encode(bytes))
}

/// An empty box of an image's declared size (SPEC §4), the qt entry's
/// #eeeeee with a #c8c8c8 edge.
pub fn blank(w: u32, h: u32) -> String {
    let (w, h) = (w.clamp(1, 4096), h.clamp(1, 4096));
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\">\
         <rect x=\"0.5\" y=\"0.5\" width=\"{}\" height=\"{}\" fill=\"#eeeeee\" stroke=\"#c8c8c8\"/></svg>",
        w as f32 - 1.0,
        h as f32 - 1.0
    );
    data_url("image/svg+xml", svg.as_bytes())
}

/// A corpus/icons SVG drawn in `#rrggbb`: the icons draw in currentColor.
pub fn icon(name: &str, hex: &str) -> String {
    let Some((_, svg)) = ICONS.iter().find(|(n, _)| *n == name) else { return String::new() };
    let hex: String = hex.chars().filter(char::is_ascii_hexdigit).take(6).collect();
    data_url("image/svg+xml", svg.replace("currentColor", &format!("#{hex}")).as_bytes())
}

macro_rules! icons {
    ($($name:literal),*) => {
        &[$(($name, include_str!(concat!("../../corpus/icons/", $name, ".svg")))),*]
    };
}

const ICONS: &[(&str, &str)] = icons!(
    "archive", "close", "drafts", "file-calendar", "file-image", "file-pdf", "file", "file-table", "file-text",
    "file-zip", "inbox", "mail", "moon", "paperclip", "reply", "search", "sent", "settings", "star-filled", "star",
    "sun"
);
