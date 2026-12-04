//! The web build's store reader (FAIRNESS B11), a dedicated worker that trunk builds as a worker
//! target (`data-type="worker"` in index.html): it fetches the four mbox files and flags.json
//! beside the page, parses and indexes them with the same code as the page would, and posts the
//! index and every message's bytes as two transferred buffers. The page's thread parses nothing.
#[allow(dead_code)]
#[path = "../mail.rs"]
mod mail;

use wasm_bindgen::JsCast as _;

async fn fetch(path: String) -> Vec<u8> {
    ehttp::fetch_async(ehttp::Request::get(path)).await.ok().filter(|r| r.ok).map(|r| r.bytes).unwrap_or_default()
}

fn main() {
    console_error_panic_hook::set_once();
    wasm_bindgen_futures::spawn_local(async {
        let (mboxes, flags) = futures::join!(
            futures::future::join_all(mail::FOLDERS.map(|name| fetch(format!("store/{name}.mbox")))),
            fetch("store/flags.json".to_string()),
        );
        let mboxes: [Vec<u8>; 4] = mboxes.try_into().unwrap_or_default();
        let store = mail::Store::open_mbox(&mboxes, &mail::parse_flags(&flags));
        drop(mboxes);
        let (index, blob) = mail::wire::encode(&store);
        drop(store);
        let (index, blob) = (js_sys::Uint8Array::from(&index[..]), js_sys::Uint8Array::from(&blob[..]));
        let scope: web_sys::DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
        let sent = js_sys::Array::of2(&index, &blob);
        let _ = scope.post_message_with_transfer(&sent, &js_sys::Array::of2(&index.buffer(), &blob.buffer()));
    });
}
