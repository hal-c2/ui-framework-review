//! Remote images for "Load images", fetched by the app itself.
//!
//! Qt 6.12's rich `Text` fetches the remote images of its HTML but does not
//! repaint once they arrive, so the boxes stay empty. A `data:` URL is
//! decoded while the text is laid out and shows at once, so the Rust entries
//! fetch each image here and hand the `data:` URL to
//! [`crate::sanitize_remote`].
//!
//! Only plain `http://` is fetched (the corpus serves its images from
//! `http://localhost:8737`); anything else returns None and stays a
//! placeholder box. Each URL is fetched once per process.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(2);
const MAX_BYTES: usize = 16 << 20;

/// The image at `url` as a `data:` URL, or None when it cannot be fetched or
/// is not an image.
pub fn data_url(url: &str) -> Option<String> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(hit) = cache.lock().ok()?.get(url) {
        return hit.clone();
    }
    let got = fetch(url).map(|(mime, body)| format!("data:{mime};base64,{}", base64(&body)));
    if let Ok(mut c) = cache.lock() {
        c.insert(url.to_owned(), got.clone());
    }
    got
}

fn fetch(url: &str) -> Option<(String, Vec<u8>)> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.get(..7).filter(|p| p.eq_ignore_ascii_case("http://")).map(|_| &url[7..]))?;
    let (authority, path) = match rest.find(['/', '?', '#']) {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let path = path.split('#').next().unwrap_or("/");
    let path = if path.starts_with('/') { path.to_owned() } else { format!("/{path}") };
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let target = if authority.contains(':') { authority.to_owned() } else { format!("{authority}:80") };
    let mut stream = target.to_socket_addrs().ok()?.find_map(|addr| TcpStream::connect_timeout(&addr, TIMEOUT).ok())?;
    stream.set_read_timeout(Some(TIMEOUT)).ok()?;
    stream.set_write_timeout(Some(TIMEOUT)).ok()?;
    let request = format!("GET {path} HTTP/1.0\r\nHost: {authority}\r\nAccept: image/*\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).ok()?;
    let mut raw = Vec::new();
    stream.take(MAX_BYTES as u64 + 64 * 1024).read_to_end(&mut raw).ok()?;
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = std::str::from_utf8(&raw[..split]).ok()?;
    let body = raw[split + 4..].to_vec();
    let mut lines = head.split("\r\n");
    let status = lines.next()?.split_whitespace().nth(1)?;
    if status != "200" || body.is_empty() || body.len() > MAX_BYTES {
        return None;
    }
    let declared = lines
        .filter_map(|l| l.split_once(':'))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("content-type"))
        .map(|(_, v)| v.split(';').next().unwrap_or("").trim().to_ascii_lowercase())
        .filter(|m| m.starts_with("image/"));
    let mime = declared.or_else(|| sniff(&body).map(str::to_owned))?;
    Some((mime, body))
}

fn sniff(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if b.starts_with(b"\xff\xd8\xff") {
        Some("image/jpeg")
    } else if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        let head = String::from_utf8_lossy(&b[..b.len().min(512)]).to_ascii_lowercase();
        head.contains("<svg").then_some("image/svg+xml")
    }
}

fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(A[(n >> 18) as usize & 63] as char);
        out.push(A[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { A[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { A[n as usize & 63] as char } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest-of-a-png";

    fn serve(status: &'static str, ctype: &'static str, body: &'static [u8]) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf);
            let head = format!("HTTP/1.0 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\n\r\n", body.len());
            s.write_all(head.as_bytes()).unwrap();
            s.write_all(body).unwrap();
        });
        format!("http://127.0.0.1:{port}/remote/a.png")
    }

    #[test]
    fn base64_pads() {
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn fetches_an_image_as_a_data_url() {
        let url = serve("200 OK", "application/octet-stream", PNG);
        assert_eq!(data_url(&url), Some(format!("data:image/png;base64,{}", base64(PNG))));
    }

    #[test]
    fn a_missing_image_or_https_is_none() {
        assert_eq!(data_url(&serve("404 Not Found", "text/html", b"gone")), None);
        assert_eq!(data_url("https://127.0.0.1:1/x.png"), None);
    }

    #[test]
    fn sanitize_remote_uses_the_fetched_copy_once_loaded() {
        let url = serve("200 OK", "image/png", PNG);
        let html = format!(r#"<p>x</p><img src="{url}" width="10" height="5">"#);
        let none = |_: &str| None;
        let box_ = |w: u32, h: u32| format!("image://box/{w}x{h}");
        let blocked = crate::sanitize_remote(&html, false, &none, &box_, &data_url);
        assert_eq!(blocked.blocked, 1);
        assert!(blocked.html.contains("image://box/10x5"), "{}", blocked.html);
        let loaded = crate::sanitize_remote(&html, true, &none, &box_, &data_url);
        assert!(loaded.html.contains("data:image/png;base64,"), "{}", loaded.html);
        let gone = crate::sanitize_remote(r#"<img src="https://x.invalid/a.png">"#, true, &none, &box_, &data_url);
        assert!(gone.html.contains("image://box/1x1"), "{}", gone.html);
    }
}
