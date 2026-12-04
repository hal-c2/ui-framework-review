//! What differs between the desktop and the browser: where the store comes from, where drafts
//! and saved attachments go, the system's reduced-motion setting and remote image URLs.
use std::sync::Arc;

use iced::futures::channel::oneshot;

use crate::mail::{Raw, Store};

/// GETs `url`; `None` when it fails. ehttp answers on its own thread natively and through
/// `fetch` in the browser; the answer comes back over a channel either way.
pub async fn fetch(url: String) -> Option<Vec<u8>> {
    let (tx, rx) = oneshot::channel();
    ehttp::fetch(ehttp::Request::get(url), move |r| {
        let _ = tx.send(r.ok().filter(|r| r.ok).map(|r| r.bytes));
    });
    rx.await.ok().flatten()
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::*;
    use std::path::PathBuf;

    fn store_dir() -> PathBuf {
        std::env::var_os("MAIL_STORE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
    }

    /// Reads `$MAIL_STORE` on a thread; the first frames show the empty list meanwhile.
    pub async fn load() -> Option<Store> {
        let (tx, rx) = oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(Store::open_dir(&store_dir()));
        });
        rx.await.ok()
    }

    /// Writes the draft as `NNNNN.eml` into `$MAIL_DRAFTS_DIR`, past any file already there.
    pub fn write_draft(n: usize, bytes: &Arc<[u8]>) -> (String, Raw) {
        let dir = std::env::var_os("MAIL_DRAFTS_DIR").map(PathBuf::from).unwrap_or_else(|| store_dir().join("Drafts"));
        let _ = std::fs::create_dir_all(&dir);
        let mut n = n;
        while dir.join(format!("{n:05}.eml")).exists() {
            n += 1;
        }
        let path = dir.join(format!("{n:05}.eml"));
        if let Err(e) = std::fs::write(&path, bytes) {
            eprintln!("draft not written to {}: {e}", path.display());
        }
        (format!("Drafts/{n:05}.eml"), Raw::Bytes(bytes.clone()))
    }

    /// Save writes into `$MAIL_SAVE_DIR` (default the working directory); Open hands a copy
    /// to the system's handler.
    pub fn save_file(name: &str, data: &[u8], open: bool) {
        let safe: String = name.chars().map(|c| if c == '/' || c == '\\' || c.is_control() { '_' } else { c }).collect();
        let dir = if open {
            std::env::temp_dir()
        } else {
            std::env::var_os("MAIL_SAVE_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
        };
        let path = dir.join(safe);
        if let Err(e) = std::fs::write(&path, data) {
            eprintln!("{} not written: {e}", path.display());
            return;
        }
        if open {
            let _ = std::process::Command::new("xdg-open").arg(&path).spawn();
        }
    }

    pub fn open_url(url: &str) {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }

    /// Iced and winit read no system reduced-motion setting on Linux.
    pub fn reduce_motion() -> bool {
        false
    }

    pub fn remote_url(src: &str) -> String {
        src.to_string()
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::*;
    use std::{cell::Cell, rc::Rc};
    use wasm_bindgen::{JsCast as _, JsValue};

    /// Reads the store in a dedicated worker (`src/bin/store-worker.rs`, a trunk worker target):
    /// it fetches the four mbox files and flags.json beside the page, parses and indexes them, and
    /// posts the index and the message bytes, so the page's thread only copies one buffer in
    /// (FAIRNESS B11). The answer comes back over a channel, as `fetch`'s does.
    pub async fn load() -> Option<Store> {
        let (tx, rx) = oneshot::channel();
        read_in_worker(move |s| {
            let _ = tx.send(s);
        });
        rx.await.ok().flatten()
    }

    fn read_in_worker(done: impl 'static + FnOnce(Option<Store>)) {
        use wasm_bindgen::closure::Closure;
        let done = Rc::new(Cell::new(Some(done)));
        let Ok(worker) = web_sys::Worker::new("./store-worker_loader.js") else {
            return (done.take().unwrap())(None);
        };
        let (w, d) = (worker.clone(), done.clone());
        let on_message = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| {
            w.terminate();
            // The views the worker transferred, copied into wasm once. Anything but an array is
            // the worker saying a store file could not be read.
            let parts = e.data().dyn_into::<js_sys::Array>().unwrap_or_else(|data| {
                web_sys::console::error_2(&"store worker failed".into(), &data);
                js_sys::Array::new()
            });
            let (Ok(index), Ok(blob)) =
                (parts.get(0).dyn_into::<js_sys::Uint8Array>(), parts.get(1).dyn_into::<js_sys::Uint8Array>())
            else {
                if let Some(done) = d.take() {
                    done(None);
                }
                return;
            };
            if let Some(done) = d.take() {
                done(crate::mail::wire::decode(&index.to_vec(), Arc::new(blob.to_vec())));
            }
        });
        let w = worker.clone();
        let on_error = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
            web_sys::console::error_2(&"store worker failed".into(), &e);
            w.terminate();
            if let Some(done) = done.take() {
                done(None);
            }
        });
        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        // One store per page: the two handlers live as long as it.
        on_message.forget();
        on_error.forget();
    }

    /// A draft saved in the browser stays in memory (SPEC §1).
    pub fn write_draft(n: usize, bytes: &Arc<[u8]>) -> (String, Raw) {
        (format!("Drafts/{n:05}.eml"), Raw::Bytes(bytes.clone()))
    }

    /// Save is a download; Open shows the file in a new tab.
    pub fn save_file(name: &str, data: &[u8], open: bool) {
        let Some(win) = web_sys::window() else { return };
        let arr = js_sys::Array::new();
        arr.push(&js_sys::Uint8Array::from(data).into());
        let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence(&arr) else { return };
        let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else { return };
        if open {
            let _ = win.open_with_url_and_target(&url, "_blank");
            return;
        }
        let Some(doc) = win.document() else { return };
        if let Some(a) = doc.create_element("a").ok().and_then(|e| e.dyn_into::<web_sys::HtmlAnchorElement>().ok()) {
            a.set_href(&url);
            a.set_download(name);
            a.click();
        }
        let _ = web_sys::Url::revoke_object_url(&url);
    }

    pub fn open_url(url: &str) {
        if let Some(win) = web_sys::window() {
            let _ = win.open_with_url_and_target(url, "_blank");
        }
    }

    pub fn reduce_motion() -> bool {
        web_sys::window()
            .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
            .is_some_and(|m| m.matches())
    }

    /// The store's remote images are served beside the page: `store/remote/<name>`.
    pub fn remote_url(src: &str) -> String {
        match src.strip_prefix("http://localhost:8737/remote/") {
            Some(name) => format!("store/remote/{name}"),
            None => src.to_string(),
        }
    }
}

pub use imp::*;
