//! The desktop half: where the store comes from, where drafts and saved attachments go, and
//! remote images. The slow parts are called from GPUI's background executor.
use std::path::PathBuf;
use std::sync::Arc;

use crate::mail::{Raw, Store};

/// GETs `url`; the caller runs it on GPUI's background executor. `None` when it fails.
pub fn fetch(url: &str) -> Option<Vec<u8>> {
    ehttp::fetch_blocking(&ehttp::Request::get(url)).ok().filter(|r| r.ok).map(|r| r.bytes)
}

fn store_dir() -> PathBuf {
    std::env::var_os("MAIL_STORE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

/// Reads `$MAIL_STORE`; the caller runs it off the main thread.
pub fn load() -> Store {
    Store::open_dir(&store_dir())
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

/// Save writes into `$MAIL_SAVE_DIR` (default the working directory); Open hands a copy to the
/// system's handler.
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
