//! The web build's store reader (FAIRNESS B11), a dedicated worker that trunk builds as a worker
//! target (`data-type="worker"` in index.html): it fetches the four mbox files and flags.json
//! beside the page, parses and indexes them with the same code as the page would, and posts the
//! index and every message's bytes as two transferred buffers. The page's thread parses nothing.
//! Only the wasm build has a worker; a native build of every feature gets a `main` that says so.

#[cfg(target_arch = "wasm32")]
#[allow(dead_code)]
#[path = "../mail.rs"]
mod mail;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast as _;

/// A file's bytes, or `None` when the request failed or did not answer 2xx. An empty 200 is an
/// empty folder, not a failure.
#[cfg(target_arch = "wasm32")]
async fn fetch(path: String) -> Option<Vec<u8>> {
    ehttp::fetch_async(ehttp::Request::get(path)).await.ok().filter(|r| r.ok).map(|r| r.bytes)
}

#[cfg(target_arch = "wasm32")]
fn main() {
    console_error_panic_hook::set_once();
    wasm_bindgen_futures::spawn_local(async {
        let scope: web_sys::DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
        let (mboxes, flags) = futures::join!(
            futures::future::join_all(mail::FOLDERS.map(|name| fetch(format!("store/{name}.mbox")))),
            fetch("store/flags.json".to_string()),
        );
        // A folder that could not be read fails the whole store: the page shows its read-failure
        // message instead of empty folders. flags.json stays optional, as the native reader
        // (`Store::open_dir`) has it.
        let Some(mboxes) = mboxes.into_iter().collect::<Option<Vec<_>>>().and_then(|m| <[Vec<u8>; 4]>::try_from(m).ok())
        else {
            let _ = scope.post_message(&"store files could not be read".into());
            return;
        };
        let store = mail::Store::open_mbox(&mboxes, &mail::parse_flags(&flags.unwrap_or_default()));
        drop(mboxes);
        let (index, blob) = mail::wire::encode(&store);
        drop(store);
        let (index, blob) = (js_sys::Uint8Array::from(&index[..]), js_sys::Uint8Array::from(&blob[..]));
        let sent = js_sys::Array::of2(&index, &blob);
        let _ = scope.post_message_with_transfer(&sent, &js_sys::Array::of2(&index.buffer(), &blob.buffer()));
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("store-worker is the web build's store reader; it runs only as wasm, in a browser worker");
    std::process::exit(2);
}
