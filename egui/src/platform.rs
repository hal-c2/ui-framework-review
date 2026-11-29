//! What differs between the desktop and the browser: where the store comes from, where drafts
//! and saved attachments go, the system's reduced-motion setting and remote image URLs.
use std::sync::{Arc, Mutex};

use crate::mail::{Raw, Store};

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::*;
    use std::path::PathBuf;

    fn store_dir() -> PathBuf {
        std::env::var_os("MAIL_STORE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
    }

    /// Reads `$MAIL_STORE` on a thread; the first frames show the empty list meanwhile.
    pub fn load(ctx: &egui::Context, slot: Arc<Mutex<Option<Store>>>) {
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let s = Store::open_dir(&store_dir());
            *slot.lock().unwrap() = Some(s);
            ctx.request_repaint();
        });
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

    /// egui and winit read no system reduced-motion setting on Linux.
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
    use wasm_bindgen::JsCast as _;

    fn fetch(path: String, done: impl 'static + Send + FnOnce(Vec<u8>)) {
        ehttp::fetch(ehttp::Request::get(path), move |r| done(r.ok().filter(|r| r.ok).map(|r| r.bytes).unwrap_or_default()));
    }

    /// Fetches the four mbox files and flags.json beside the page, then parses them.
    pub fn load(ctx: &egui::Context, slot: Arc<Mutex<Option<Store>>>) {
        let parts: Arc<Mutex<(Vec<Option<Vec<u8>>>, Option<Vec<u8>>)>> = Arc::new(Mutex::new((vec![None, None, None, None], None)));
        let finish = {
            let ctx = ctx.clone();
            let parts = parts.clone();
            move || {
                let mut p = parts.lock().unwrap();
                if p.1.is_none() || p.0.iter().any(Option::is_none) {
                    return;
                }
                let mboxes: [Vec<u8>; 4] = std::array::from_fn(|k| p.0[k].take().unwrap());
                let flags = crate::mail::parse_flags(&p.1.take().unwrap());
                *slot.lock().unwrap() = Some(Store::open_mbox(&mboxes, &flags));
                ctx.request_repaint();
            }
        };
        let finish = Arc::new(finish);
        for (k, name) in crate::mail::FOLDERS.iter().enumerate() {
            let (parts, finish) = (parts.clone(), finish.clone());
            fetch(format!("store/{name}.mbox"), move |b| {
                parts.lock().unwrap().0[k] = Some(b);
                finish();
            });
        }
        let (parts, finish) = (parts.clone(), finish.clone());
        fetch("store/flags.json".into(), move |b| {
            parts.lock().unwrap().1 = Some(b);
            finish();
        });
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

    pub fn reduce_motion() -> bool {
        web_sys::window()
            .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
            .is_some_and(|m| m.matches())
    }

    /// The store's remote images are served beside the page: `store/remote/<name>`. egui's
    /// loader needs an absolute URL.
    pub fn remote_url(src: &str) -> String {
        let base = web_sys::window().and_then(|w| w.location().href().ok()).unwrap_or_default();
        let base = &base[..base.rfind('/').map_or(base.len(), |i| i + 1)];
        match src.strip_prefix("http://localhost:8737/remote/") {
            Some(name) => format!("{base}store/remote/{name}"),
            None => src.to_string(),
        }
    }
}

pub use imp::*;
