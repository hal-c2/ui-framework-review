//! The web build's store reader (FAIRNESS B11), a dedicated worker that trunk builds as a worker
//! target (`data-type="worker"` in index.html): it fetches the four mbox files and flags.json
//! beside the page, parses and indexes them with the store's own code, and posts the index and
//! the mboxes as transferred buffers. The page's thread parses nothing.
//!
//! It takes `store.rs` by path rather than through the library, whose `web.rs` starts the app.
#[allow(dead_code)]
#[path = "../store.rs"]
mod store;

use wasm_bindgen::JsCast as _;

async fn fetch(path: String) -> Vec<u8> {
    match ehttp::fetch_async(ehttp::Request::get(path)).await {
        Ok(r) if r.ok => r.bytes,
        _ => Vec::new(),
    }
}

fn main() {
    console_error_panic_hook::set_once();
    wasm_bindgen_futures::spawn_local(async {
        let paths = store::FOLDERS.iter().map(|f| format!("store/{f}.mbox")).chain(["store/flags.json".to_string()]);
        let mut files = futures::future::join_all(paths.map(fetch)).await;
        let flags = String::from_utf8(files.pop().unwrap_or_default()).unwrap_or_default();
        let store = store::Store::from_mboxes(files, if flags.is_empty() { "{}" } else { &flags });
        let (index, mboxes) = store::wire::encode(store);
        let index = js_sys::Uint8Array::from(&index[..]);
        let (sent, transfer) = (js_sys::Array::of1(&index), js_sys::Array::of1(&index.buffer()));
        for m in mboxes {
            let m = js_sys::Uint8Array::from(&m[..]);
            transfer.push(&m.buffer());
            sent.push(&m);
        }
        let scope: web_sys::DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
        let _ = scope.post_message_with_transfer(&sent, &transfer);
    });
}
