//! The web build's store reader (FAIRNESS B11), a dedicated worker that trunk builds as a worker
//! target (`data-type="worker"` in index.html): it fetches the four mbox files and flags.json
//! beside the page, parses and indexes them with the store's own code, and posts the index and
//! the mboxes as transferred buffers. The page's thread parses none of the store's mail, only
//! the drafts kept in localStorage, which a worker cannot read.
//!
//! It takes `store.rs` by path rather than through the library, whose `web.rs` starts the app.
//! Only the wasm build has a worker; a native build of every feature gets a `main` that says so.

#[cfg(target_arch = "wasm32")]
#[allow(dead_code)]
#[path = "../store.rs"]
mod store;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast as _;

/// How long a read may wait for its next bytes: for the response to a request, then for each
/// part of its body. A server that stops sending fails the read, and with it a required folder
/// fails the store, as a 404 does; a body that keeps moving is read however long it takes in
/// all. It is longer than flags.json's 5 s grace because firing here fails the whole store
/// rather than dropping optional flags, and an honest server can be quiet for seconds: the
/// harness's server.mjs gzips each mbox on its first request in one synchronous call, serving
/// nothing else meanwhile (1.7 s for the large store's three big mboxes at load 19), and a
/// lossy network's retransmission backs off 1 + 2 + 4 + 8 s.
#[cfg(target_arch = "wasm32")]
const STALL_MS: i32 = 30_000;

/// `what`'s output, or `None` when `ms` pass first.
#[cfg(target_arch = "wasm32")]
async fn within<T>(ms: i32, what: impl std::future::Future<Output = T>) -> Option<T> {
    use futures::future::{Either, select};
    match select(std::pin::pin!(what), std::pin::pin!(sleep(ms))).await {
        Either::Left((v, _)) => Some(v),
        Either::Right(_) => None,
    }
}

/// A file's bytes, or `None` when the request failed, did not answer 2xx, or stalled for
/// STALL_MS. An empty 200 is an empty folder, not a failure. The status decides before the body
/// is read, so a failed folder is reported without waiting for a body that may never finish.
#[cfg(target_arch = "wasm32")]
async fn fetch(path: String) -> Option<Vec<u8>> {
    use wasm_bindgen_futures::JsFuture;
    let scope: web_sys::WorkerGlobalScope = js_sys::global().unchecked_into();
    let abort = web_sys::AbortController::new().ok()?;
    let init = web_sys::RequestInit::new();
    init.set_signal(Some(&abort.signal()));
    let read = async {
        let resp = within(STALL_MS, JsFuture::from(scope.fetch_with_str_and_init(&path, &init))).await?.ok()?;
        let resp: web_sys::Response = resp.unchecked_into();
        if !resp.ok() {
            return None;
        }
        let Some(body) = resp.body() else { return Some(Vec::new()) };
        // The parts stay in JS until the body is complete, then are copied into wasm once, at
        // its exact size, as `array_buffer()` and one copy did.
        let reader: web_sys::ReadableStreamDefaultReader = body.get_reader().unchecked_into();
        let (parts, mut len) = (js_sys::Array::new(), 0);
        loop {
            let next = within(STALL_MS, JsFuture::from(reader.read())).await?.ok()?;
            if js_sys::Reflect::get(&next, &"done".into()).ok()?.is_truthy() {
                break;
            }
            let part: js_sys::Uint8Array = js_sys::Reflect::get(&next, &"value".into()).ok()?.dyn_into().ok()?;
            len += part.length() as usize;
            parts.push(&part);
        }
        let mut bytes = vec![0; len];
        let mut at = 0;
        for part in parts.iter() {
            let part: js_sys::Uint8Array = part.unchecked_into();
            let n = part.length() as usize;
            part.copy_to(&mut bytes[at..at + n]);
            at += n;
        }
        Some(bytes)
    };
    let bytes = read.await;
    if bytes.is_none() {
        // Lets go of a request that stalled, so its connection is not held for nothing.
        abort.abort();
    }
    bytes
}

/// How long flags.json may still take once the four mboxes are in. It is requested with them and
/// is a fraction of their size, so it is normally in first; the bound is for a server that never
/// finishes it, which would otherwise hold back a store that has everything it needs.
#[cfg(target_arch = "wasm32")]
const FLAGS_GRACE_MS: i32 = 5_000;

/// Resolves after `ms`, on the worker's own timer. A wait dropped first clears its timer and lets
/// go of the callback, so a race the other side wins leaves nothing behind: `within` runs one per
/// body chunk. The timer signals a Rust channel rather than settling a JS promise, because a
/// `JsFuture` keeps its callbacks, and itself, until its promise settles, and a cleared timer's
/// promise never would.
#[cfg(target_arch = "wasm32")]
async fn sleep(ms: i32) {
    use wasm_bindgen::closure::Closure;
    struct Timer {
        id: i32,
        _fire: Closure<dyn FnMut()>,
    }
    impl Drop for Timer {
        // Runs before the fields drop: the timer is cleared before its callback is let go of,
        // so it can never call one that is gone.
        fn drop(&mut self) {
            let scope: web_sys::WorkerGlobalScope = js_sys::global().unchecked_into();
            scope.clear_timeout_with_handle(self.id);
        }
    }
    let scope: web_sys::WorkerGlobalScope = js_sys::global().unchecked_into();
    let (fired, done) = futures::channel::oneshot::channel::<()>();
    let fire = Closure::once(move || {
        let _ = fired.send(());
    });
    let id = scope.set_timeout_with_callback_and_timeout_and_arguments_0(fire.as_ref().unchecked_ref(), ms).unwrap_or(0);
    let _timer = Timer { id, _fire: fire };
    let _ = done.await;
}

#[cfg(target_arch = "wasm32")]
fn main() {
    console_error_panic_hook::set_once();
    wasm_bindgen_futures::spawn_local(async {
        let scope: web_sys::DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
        // A folder that could not be read fails the whole store, as soon as it fails or stalls
        // for STALL_MS: the page shows its read-failure message instead of empty folders.
        // flags.json stays optional, as the native reader (`Store::open_dir`) has it: it is
        // fetched beside the mboxes, and once they are in it gets FLAGS_GRACE_MS more, headers
        // and body, before the store goes without it.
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
