//! The web build: the store comes from `store/*.mbox` next to the page (SPEC §1), read and
//! parsed by a web worker (`src/bin/store-worker.rs`).

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use crate::app::{self, Platform};
use crate::store::{self, Store};
use slint::ComponentHandle;
use wasm_bindgen::JsCast;

/// Starts the store worker (trunk's worker target, `index.html`) and answers with what it posts:
/// the index and the four mboxes, moved to this thread as transferred buffers (FAIRNESS B11).
async fn read_in_worker() -> Option<Store> {
    use wasm_bindgen::closure::Closure;
    let (tx, rx) = futures::channel::oneshot::channel::<Option<Store>>();
    let tx = Rc::new(Cell::new(Some(tx)));
    let worker = web_sys::Worker::new("./store-worker_loader.js").ok()?;
    let (w, t) = (worker.clone(), tx.clone());
    let on_message = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| {
        w.terminate();
        // The views the worker transferred, copied into wasm once. Anything but an array is the
        // worker saying a store file could not be read.
        let views: Option<Vec<js_sys::Uint8Array>> = e
            .data()
            .dyn_into::<js_sys::Array>()
            .ok()
            .and_then(|parts| parts.iter().map(|p| p.dyn_into().ok()).collect());
        if views.is_none() {
            web_sys::console::error_2(&"store worker failed".into(), &e.data());
        }
        let store = views.and_then(|views| {
            let (index, mboxes) = views.split_first()?;
            store::wire::decode(&index.to_vec(), mboxes.iter().map(|m| Arc::new(m.to_vec())).collect())
        });
        if let Some(tx) = t.take() {
            let _ = tx.send(store);
        }
    });
    let w = worker.clone();
    let on_error = Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(move |e: wasm_bindgen::JsValue| {
        web_sys::console::error_2(&"store worker failed".into(), &e);
        w.terminate();
        if let Some(tx) = tx.take() {
            let _ = tx.send(None);
        }
    });
    worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));
    // One store per page: the two handlers live as long as it.
    on_message.forget();
    on_error.forget();
    rx.await.ok().flatten()
}

/// Saved drafts are kept in the page's localStorage under this prefix and their id, so they
/// outlive a reload (FAIRNESS B12).
const DRAFTS: &str = "mail-draft:";

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// A draft's storage key and Message-ID part. The page's other tabs share its localStorage and
/// can count to the same file number, so the id is the time in ms (fixed-width hex, so keys sort
/// by it; drafts kept in one ms, or across a clock step back, sort by the random part) and 64
/// random bits.
pub fn draft_id() -> String {
    let r = || (js_sys::Math::random() * 4_294_967_296.0) as u32;
    format!("{:012x}-{:08x}{:08x}", js_sys::Date::now() as u64, r(), r())
}

/// Keeps the draft in localStorage; the error is the browser's (no storage, quota, refused).
pub fn keep_draft(id: &str, raw: &[u8]) -> Result<(), wasm_bindgen::JsValue> {
    let s = local_storage().ok_or_else(|| wasm_bindgen::JsValue::from_str("no localStorage"))?;
    s.set_item(&format!("{DRAFTS}{id}"), &String::from_utf8_lossy(raw))
}

/// The drafts this page's earlier visits and other tabs kept, by id (time in ms, then random).
fn kept_drafts() -> Vec<Vec<u8>> {
    let Some(s) = local_storage() else { return Vec::new() };
    let mut out: Vec<(String, Vec<u8>)> = (0..s.length().unwrap_or(0))
        .filter_map(|i| s.key(i).ok().flatten())
        .filter(|k| k.starts_with(DRAFTS))
        .filter_map(|k| {
            let raw = s.get_item(&k).ok().flatten()?.into_bytes();
            Some((k, raw))
        })
        .collect();
    out.sort();
    out.into_iter().map(|(_, raw)| raw).collect()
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
    // The window is built once the event loop is up: show() alone draws nothing until the loop
    // spins, and the loop has no window to keep it alive until then, hence `until_quit`. It
    // shows the empty store while the worker reads the real one, as the native build's thread does.
    slint::spawn_local(async {
        let ui = app::start(Store::empty(), Platform { drafts_dir: None, save, open, open_link, remote_url });
        // The embedded face (ui/web.slint) is the only one the web has. It holds Latin, kana,
        // kanji, Arabic and emoji in one font because Slint draws a Text in the one family it
        // names and falls back to no other (fonts/README.md).
        ui.global::<crate::Fonts>().set_family("Mail Sans".into());
        ui.show().expect("the window shows");
        // A canvas window opens at the root's preferred size, 1280 × 800, and nothing outside it
        // resizes it. The page is this window's frame, so the window takes the page's size and
        // follows it, as the desktop window follows the one the user drags.
        let weak = ui.as_weak();
        let fit = move || {
            let (Some(page), Some(ui)) = (web_sys::window(), weak.upgrade()) else { return };
            let px = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            ui.window().set_size(slint::LogicalSize::new(px(page.inner_width()), px(page.inner_height())));
        };
        fit();
        let on_resize = wasm_bindgen::closure::Closure::<dyn Fn()>::new(fit);
        if let Some(page) = web_sys::window() {
            let _ = page.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
        }
        on_resize.forget();
        let read = read_in_worker().await;
        ui.set_load_failed(read.is_none());
        let mut store = read.unwrap_or_else(Store::empty);
        // Numbered after the store's own drafts, in the order they were saved, in one pass.
        let first = app::next_draft_number(&store);
        store.add_drafts(store::DRAFTS, first, kept_drafts());
        app::set_store(store);
        // The window lives as long as the page.
        std::mem::forget(ui);
    })
    .expect("the event loop takes the loader");
    slint::run_event_loop_until_quit().expect("the event loop runs");
}
