//! Files and links on the desktop.

use crate::app::Platform;
use std::path::{Path, PathBuf};

fn save(name: &str, data: &[u8]) {
    let dir = std::env::var("MAIL_SAVE_DIR").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."));
    // The name came from the mail: keep only its last component.
    let name = Path::new(name).file_name().map(|n| n.to_owned()).unwrap_or_else(|| "attachment".into());
    if let Err(e) = std::fs::write(dir.join(name), data) {
        eprintln!("mail: could not save: {e}");
    }
}

fn open(name: &str, _mime: &str, data: &[u8]) {
    let name = Path::new(name).file_name().map(|n| n.to_owned()).unwrap_or_else(|| "attachment".into());
    let path = std::env::temp_dir().join(format!("mail-{}", std::process::id())).join(name);
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    if std::fs::write(&path, data).is_ok() {
        let _ = std::process::Command::new("xdg-open").arg(&path).spawn();
    }
}

fn open_link(url: &str) {
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn remote_url(url: &str) -> String {
    url.to_string()
}

pub fn platform(drafts: PathBuf) -> Platform {
    Platform { drafts_dir: Some(drafts), save, open, open_link, remote_url }
}
