//! The web build's store reader (FAIRNESS B11), a dedicated worker that trunk builds as a worker
//! target (`data-type="worker"` in index.html): it fetches the four mbox files and flags.json
//! beside the page, parses and indexes them with the store's own code, and posts the index and
//! the mboxes as transferred buffers. The page's thread parses nothing.
//!
//! It takes `store.rs` by path rather than through the library, whose `web.rs` starts the app.
//! Only the wasm build has a worker; a native build of every feature gets a `main` that says so.

#[cfg(target_arch = "wasm32")]
#[allow(dead_code)]
#[path = "../store.rs"]
mod store;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast as _;

/// A file's bytes, or `None` when the request failed or did not answer 2xx. An empty 200 is an
/// empty folder, not a failure. The status decides before the body is read, so a failed folder
/// is reported without waiting for a body that may never finish.
#[cfg(target_arch = "wasm32")]
async fn fetch(path: String) -> Option<Vec<u8>> {
    use wasm_bindgen_futures::JsFuture;
    let scope: web_sys::WorkerGlobalScope = js_sys::global().unchecked_into();
    let resp: web_sys::Response = JsFuture::from(scope.fetch_with_str(&path)).await.ok()?.unchecked_into();
    if !resp.ok() {
        return None;
    }
    let body = JsFuture::from(resp.array_buffer().ok()?).await.ok()?;
    Some(js_sys::Uint8Array::new(&body).to_vec())
}

/// How long flags.json may still take once the four mboxes are in. It is requested with them and
/// is a fraction of their size, so it is normally in first; the bound is for a server that never
/// finishes it, which would otherwise hold back a store that has everything it needs.
#[cfg(target_arch = "wasm32")]
const FLAGS_GRACE_MS: i32 = 5_000;

/// Resolves after `ms`, on the worker's own timer.
#[cfg(target_arch = "wasm32")]
async fn sleep(ms: i32) {
    let scope: web_sys::WorkerGlobalScope = js_sys::global().unchecked_into();
    let timer = js_sys::Promise::new(&mut |resolve, _| {
        let _ = scope.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(timer).await;
}

#[cfg(target_arch = "wasm32")]
fn main() {
    console_error_panic_hook::set_once();
    wasm_bindgen_futures::spawn_local(async {
        let scope: web_sys::DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
        // A folder that could not be read fails the whole store, as soon as it fails: the page
        // shows its read-failure message instead of empty folders. flags.json stays optional, as
        // the native reader (`Store::open_dir`) has it: it is fetched beside the mboxes, and once
        // they are in it gets FLAGS_GRACE_MS more, headers and body, before the store goes
        // without it.
        use futures::future::{Either, select, try_join_all};
        let mboxes = store::FOLDERS.iter().map(|f| async move { fetch(format!("store/{f}.mbox")).await.ok_or(()) });
        let mboxes = std::pin::pin!(try_join_all(mboxes));
        let flags = std::pin::pin!(fetch("store/flags.json".to_string()));
        let (files, flags) = match select(mboxes, flags).await {
            Either::Left((Ok(files), flags)) => match select(flags, std::pin::pin!(sleep(FLAGS_GRACE_MS))).await {
                Either::Left((flags, _)) => (Ok(files), flags),
                Either::Right(_) => {
                    web_sys::console::warn_1(&"store/flags.json did not arrive with the mboxes: the store has no flags".into());
                    (Ok(files), None)
                }
            },
            Either::Left((Err(()), _)) => (Err(()), None),
            Either::Right((flags, mboxes)) => (mboxes.await, flags),
        };
        let Ok(files) = files else {
            let _ = scope.post_message(&"store files could not be read".into());
            return;
        };
        let flags = flags.and_then(|f| String::from_utf8(f).ok()).unwrap_or_default();
        let store = store::Store::from_mboxes(files, if flags.is_empty() { "{}" } else { &flags });
        let (index, mboxes) = store::wire::encode(store);
        let index = js_sys::Uint8Array::from(&index[..]);
        let (sent, transfer) = (js_sys::Array::of1(&index), js_sys::Array::of1(&index.buffer()));
        for m in mboxes {
            let m = js_sys::Uint8Array::from(&m[..]);
            transfer.push(&m.buffer());
            sent.push(&m);
        }
        let _ = scope.post_message_with_transfer(&sent, &transfer);
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("store-worker is the web build's store reader; it runs only as wasm, in a browser worker");
    std::process::exit(2);
}
