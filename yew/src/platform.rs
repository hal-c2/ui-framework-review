//! The browser's side: fetching the store beside the page, timers, object URLs for attachment
//! bytes, downloads and the system's appearance settings.

use gloo_net::http::Request;
use mail_core::Store;
use wasm_bindgen::JsCast;

pub async fn sleep(ms: u32) {
    gloo_timers::future::TimeoutFuture::new(ms).await
}

async fn fetch(url: &str) -> Result<Vec<u8>, String> {
    let r = Request::get(url)
        .send()
        .await
        .map_err(|e| format!("{url}: {e}"))?;
    if !r.ok() {
        return Err(format!("{url}: HTTP {}", r.status()));
    }
    r.binary().await.map_err(|e| format!("{url}: {e}"))
}

/// The absolute URL `store/remote/` resolves to inside the message frame (a
/// srcdoc frame resolves against the page's URL, the page having no
/// `<base>`): the one place its policy lets loaded images come from.
pub fn image_proxy() -> Option<String> {
    let base = web_sys::window()?.document()?.url().ok()?;
    web_sys::Url::new_with_base("store/remote/", &base).ok().map(|u| u.href())
}

/// The store as the web entries read it (SPEC §1): every folder's mbox and the flags sidecar.
pub async fn load() -> Result<Store, String> {
    let (flags, inbox, sent, archive, drafts) = futures::join!(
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

/// A blob URL for bytes taken from a message part, revoked when dropped.
#[derive(PartialEq)]
pub struct ObjUrl(pub String);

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

impl Drop for ObjUrl {
    fn drop(&mut self) {
        let _ = web_sys::Url::revoke_object_url(&self.0);
    }
}

/// Save is a download of the decoded bytes.
pub fn save(name: &str, mime: &str, bytes: &[u8]) {
    let url = ObjUrl::new(mime, bytes);
    let a = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.create_element("a").ok())
        .and_then(|e| e.dyn_into::<web_sys::HtmlAnchorElement>().ok());
    if let Some(a) = a {
        a.set_href(&url.0);
        a.set_download(name);
        a.click();
    }
    // The download reads the blob after this returns; it is freed with the page.
    std::mem::forget(url);
}

/// Open hands the bytes to the browser in a new tab.
pub fn open(mime: &str, bytes: &[u8]) {
    let url = ObjUrl::new(mime, bytes);
    if let Some(w) = web_sys::window() {
        let _ = w.open_with_url_and_target(&url.0, "_blank");
    }
    std::mem::forget(url);
}

fn media(q: &str) -> bool {
    web_sys::window()
        .and_then(|w| w.match_media(q).ok().flatten())
        .is_some_and(|m| m.matches())
}

pub fn system_dark() -> bool {
    media("(prefers-color-scheme: dark)")
}

pub fn system_reduce() -> bool {
    media("(prefers-reduced-motion: reduce)")
}

pub fn set_title(title: &str) {
    if let Some(d) = web_sys::window().and_then(|w| w.document()) {
        d.set_title(title);
    }
}

pub fn focus(r: &yew::NodeRef) {
    if let Some(el) = r.cast::<web_sys::HtmlElement>() {
        let _ = el.focus();
    }
}
