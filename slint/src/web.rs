//! The web build: the store comes from `store/*.mbox` next to the page (SPEC §1).

use crate::app::{self, Platform};
use crate::store::{FOLDERS, Store};
use slint::ComponentHandle;
use wasm_bindgen::JsCast;

async fn fetch(path: String) -> Vec<u8> {
    match ehttp::fetch_async(ehttp::Request::get(path)).await {
        Ok(r) if r.ok => r.bytes,
        _ => Vec::new(),
    }
}

fn blob_url(mime: &str, data: &[u8]) -> Option<String> {
    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(data));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts).ok()?;
    web_sys::Url::create_object_url_with_blob(&blob).ok()
}

fn save(name: &str, data: &[u8]) {
    let Some(url) = blob_url("application/octet-stream", data) else { return };
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
    if let Ok(a) = doc.create_element("a") {
        let a: web_sys::HtmlAnchorElement = a.unchecked_into();
        a.set_href(&url);
        a.set_download(name);
        a.click();
    }
}

fn open(_name: &str, mime: &str, data: &[u8]) {
    if let (Some(url), Some(w)) = (blob_url(mime, data), web_sys::window()) {
        let _ = w.open_with_url_and_target_and_features(&url, "_blank", "noopener");
    }
}

fn open_link(url: &str) {
    if let Some(w) = web_sys::window() {
        let _ = w.open_with_url_and_target_and_features(url, "_blank", "noopener");
    }
}

/// `http://localhost:8737/remote/<name>` is served as `store/remote/<name>` (SPEC §1).
fn remote_url(url: &str) -> String {
    match url.split_once("/remote/") {
        Some((_, name)) => format!("store/remote/{name}"),
        None => url.to_string(),
    }
}

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    // The store arrives after the event loop is up: show() alone draws nothing until the loop
    // spins, and the loop has no window to keep it alive until then, hence `until_quit`.
    slint::spawn_local(async {
        let mboxes = futures::future::join_all(FOLDERS.iter().map(|f| fetch(format!("store/{f}.mbox")))).await;
        let flags = String::from_utf8(fetch("store/flags.json".into()).await).unwrap_or_default();
        let store = Store::from_mboxes(mboxes, if flags.is_empty() { "{}" } else { &flags });
        let ui = app::start(store, Platform { drafts_dir: None, save, open, open_link, remote_url });
        // The embedded face (ui/web.slint) is the only one the web has. It holds Latin, kana,
        // kanji, Arabic and emoji in one font because Slint draws a Text in the one family it
        // names and falls back to no other (fonts/README.md).
        ui.global::<crate::Fonts>().set_family("Mail Sans".into());
        ui.show().expect("the window shows");
        // The window lives as long as the page.
        std::mem::forget(ui);
    })
    .expect("the event loop takes the loader");
    slint::run_event_loop_until_quit().expect("the event loop runs");
}
