//! What differs between the renderers: where the store comes from, timers, object URLs for
//! attachment bytes, saving files and the system's appearance settings. The web build fetches the
//! mbox copies beside the page; desktop and native read the `.eml` files under `MAIL_STORE`.

use mail_core::{Remote, Store};

#[cfg(feature = "web")]
pub const REMOTE: Remote = Remote::StoreProxy;
#[cfg(not(feature = "web"))]
pub const REMOTE: Remote = Remote::Direct;

#[cfg(feature = "web")]
/// The absolute URL `store/remote/` resolves to inside the message frame (a
/// srcdoc frame resolves against the page's URL, the page having no
/// `<base>`): the one place its policy lets loaded images come from.
pub fn image_proxy() -> Option<String> {
    let base = web_sys::window()?.document()?.url().ok()?;
    web_sys::Url::new_with_base("store/remote/", &base).ok().map(|u| u.href())
}

/// Desktop loads remote images straight from their hosts ([`Remote::Direct`]).
#[cfg(not(feature = "web"))]
pub fn image_proxy() -> Option<String> {
    None
}

#[cfg(feature = "web")]
pub async fn sleep(ms: u32) {
    gloo_timers::future::TimeoutFuture::new(ms).await
}

#[cfg(not(feature = "web"))]
pub async fn sleep(ms: u32) {
    tokio::time::sleep(std::time::Duration::from_millis(ms as u64)).await
}

#[cfg(feature = "web")]
pub async fn load() -> Result<Store, String> {
    use gloo_net::http::Request;
    async fn fetch(url: &str) -> Result<Vec<u8>, String> {
        let r = Request::get(url).send().await.map_err(|e| format!("{url}: {e}"))?;
        if !r.ok() {
            return Err(format!("{url}: HTTP {}", r.status()));
        }
        r.binary().await.map_err(|e| format!("{url}: {e}"))
    }
    let (flags, inbox, sent, archive, drafts) = futures_util::join!(
        fetch("store/flags.json"),
        fetch("store/Inbox.mbox"),
        fetch("store/Sent.mbox"),
        fetch("store/Archive.mbox"),
        fetch("store/Drafts.mbox"),
    );
    let flags = mail_core::parse_flags(&String::from_utf8_lossy(&flags?));
    let mut store = Store::default();
    for (folder, mbox) in [inbox, sent, archive, drafts].into_iter().enumerate() {
        store.add_mbox(folder as u8, &mbox?, &flags);
    }
    Ok(store)
}

/// Reads the store on a thread of its own, so the first frame does not wait for 12 000 files.
#[cfg(not(feature = "web"))]
pub async fn load() -> Result<Store, String> {
    let dir = std::env::var_os("MAIL_STORE").ok_or("MAIL_STORE is not set")?;
    let dir = std::path::PathBuf::from(dir);
    let (tx, rx) = futures_channel::oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(Store::load_dir(&dir).map_err(|e| format!("{}: {e}", dir.display())));
    });
    rx.await.map_err(|e| e.to_string())?
}

/// A URL for bytes taken from a message part: a blob URL on the web (revoked when dropped), a
/// data URL in the desktop and native renderers, whose pages cannot see blobs made elsewhere.
#[derive(PartialEq)]
pub struct ObjUrl(pub String);

#[cfg(feature = "web")]
impl ObjUrl {
    pub fn new(mime: &str, bytes: &[u8]) -> ObjUrl {
        let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
        let opts = web_sys::BlobPropertyBag::new();
        opts.set_type(mime);
        let url = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts)
            .and_then(|b| web_sys::Url::create_object_url_with_blob(&b))
            .unwrap_or_default();
        ObjUrl(url)
    }
}

#[cfg(feature = "web")]
impl Drop for ObjUrl {
    fn drop(&mut self) {
        let _ = web_sys::Url::revoke_object_url(&self.0);
    }
}

#[cfg(not(feature = "web"))]
impl ObjUrl {
    pub fn new(mime: &str, bytes: &[u8]) -> ObjUrl {
        ObjUrl(mail_core::data_url(mime, bytes))
    }
}

/// Save writes the decoded bytes: a download on the web, a file in `$MAIL_SAVE_DIR` elsewhere.
#[cfg(feature = "web")]
pub fn save(name: &str, mime: &str, bytes: &[u8]) {
    use wasm_bindgen::JsCast;
    let url = ObjUrl::new(mime, bytes);
    let doc = web_sys::window().and_then(|w| w.document());
    if let Some(a) = doc
        .and_then(|d| d.create_element("a").ok())
        .and_then(|e| e.dyn_into::<web_sys::HtmlAnchorElement>().ok())
    {
        a.set_href(&url.0);
        a.set_download(name);
        a.click();
    }
    // The download reads the blob after this returns; it is freed with the page.
    std::mem::forget(url);
}

#[cfg(not(feature = "web"))]
pub fn save(name: &str, _mime: &str, bytes: &[u8]) {
    let dir = std::env::var_os("MAIL_SAVE_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| ".".into());
    let _ = std::fs::write(dir.join(safe_name(name)), bytes);
}

/// Open hands the bytes to the system: a new tab on the web, the desktop's handler elsewhere.
#[cfg(feature = "web")]
pub fn open(_name: &str, mime: &str, bytes: &[u8]) {
    let url = ObjUrl::new(mime, bytes);
    if let Some(w) = web_sys::window() {
        let _ = w.open_with_url_and_target(&url.0, "_blank");
    }
    std::mem::forget(url);
}

#[cfg(not(feature = "web"))]
pub fn open(name: &str, _mime: &str, bytes: &[u8]) {
    let path = std::env::temp_dir().join(safe_name(name));
    if std::fs::write(&path, bytes).is_ok() {
        let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
        let _ = std::process::Command::new(opener).arg(path).spawn();
    }
}

#[cfg(not(feature = "web"))]
fn safe_name(name: &str) -> String {
    name.replace(['/', '\\'], "_")
}

/// A saved draft: the web keeps it in memory; elsewhere it is written to `$MAIL_DRAFTS_DIR`
/// (default `$MAIL_STORE/Drafts`). Returns the name the store files it under.
#[cfg(feature = "web")]
pub fn save_draft(n: usize, _bytes: &[u8]) -> String {
    format!("Drafts/draft-{n}.eml")
}

#[cfg(not(feature = "web"))]
pub fn save_draft(n: usize, bytes: &[u8]) -> String {
    let dir = std::env::var_os("MAIL_DRAFTS_DIR")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("MAIL_STORE").map(|s| std::path::PathBuf::from(s).join("Drafts")));
    if let Some(dir) = dir {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join(format!("draft-{n}.eml")), bytes);
    }
    format!("Drafts/draft-{n}.eml")
}

#[cfg(feature = "web")]
fn media(q: &str) -> bool {
    web_sys::window().and_then(|w| w.match_media(q).ok().flatten()).map(|m| m.matches()).unwrap_or(false)
}

#[cfg(feature = "web")]
pub fn system_dark() -> bool {
    media("(prefers-color-scheme: dark)")
}

#[cfg(feature = "web")]
pub fn system_reduce() -> bool {
    media("(prefers-reduced-motion: reduce)")
}

// The desktop and native renderers have no synchronous way to ask; the stylesheet's
// `prefers-color-scheme` query still follows the system for the System theme.
#[cfg(not(feature = "web"))]
pub fn system_dark() -> bool {
    false
}

#[cfg(not(feature = "web"))]
pub fn system_reduce() -> bool {
    false
}
