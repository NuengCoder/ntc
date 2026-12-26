//! Embedded React build for `serve editor`.
//!
//! The frontend lives in `ntc_editor_web/` and is compiled to
//! `ntc_editor_web/dist` before `cargo build` (enforced by `build.rs`).
//! Only non-API GET routes fall back to `index.html` so a typo in an API
//! path can never be mistaken for a page load.

#[cfg(test)]
use std::collections::HashMap;

use rust_embed::RustEmbed;

use super::api::send_bytes;
use super::state::ApiError;

#[derive(RustEmbed)]
#[folder = "ntc_editor_web/dist"]
struct Frontend;

fn content_type(path: &str) -> String {
    mime_guess::from_path(path)
        .first_raw()
        .unwrap_or("application/octet-stream")
        .to_string()
}

/// Resolve a URL path to embedded bytes plus its content type.
pub fn lookup(url_path: &str) -> Option<(String, Vec<u8>)> {
    let clean = url_path.trim_start_matches('/');
    if clean.is_empty() || clean == "index.html" {
        let file = Frontend::get("index.html")?;
        return Some(("text/html; charset=utf-8".to_string(), file.data.into_owned()));
    }
    if let Some(file) = Frontend::get(clean) {
        return Some((
            content_type(clean),
            file.data.into_owned(),
        ));
    }
    // Missing bundled assets must 404 rather than pretend to be the SPA.
    if clean.starts_with("assets/") {
        return None;
    }
    // SPA fallback for client-side routes (no router today, but harmless and
    // keeps non-API GETs from leaking into the API plane).
    let file = Frontend::get("index.html")?;
    Some(("text/html; charset=utf-8".to_string(), file.data.into_owned()))
}

pub fn serve(
    stream: &mut std::net::TcpStream,
    url_path: &str,
    extra_headers: &[(String, String)],
) -> Result<(), ApiError> {
    match lookup(url_path) {
        Some((ct, bytes)) => {
            let mut headers = extra_headers.to_vec();
            headers.extend(security_headers());
            send_bytes(stream, 200, &ct, &bytes, &headers);
            Ok(())
        }
        None => {
            let mut headers = extra_headers.to_vec();
            headers.extend(security_headers());
            send_bytes(
                stream,
                404,
                "text/plain; charset=utf-8",
                b"not found",
                &headers,
            );
            Err(ApiError::not_found("not found"))
        }
    }
}

/// Headers attached to static responses and HTML so the page cannot be
/// framed or sniffed into something else.
pub fn security_headers() -> Vec<(String, String)> {
    vec![
        ("X-Content-Type-Options".into(), "nosniff".into()),
        ("X-Frame-Options".into(), "DENY".into()),
        ("Referrer-Policy".into(), "no-referrer".into()),
        (
            "Content-Security-Policy".into(),
            "default-src 'self'; script-src 'self' 'unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' ws: wss:; worker-src 'self' blob:".into(),
        ),
    ]
}

/// Expose the embedded file map for tests (path -> content type).
#[cfg(test)]
pub fn embedded_paths() -> HashMap<String, String> {
    Frontend::iter()
        .map(|p| {
            let p = p.into_owned();
            let ct = content_type(&p);
            (p, ct)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dist_contains_index_and_referenced_assets() {
        let paths = embedded_paths();
        assert!(paths.contains_key("index.html"), "missing index.html");
        let (ct, index) = lookup("/").expect("index lookup");
        assert_eq!(ct, "text/html; charset=utf-8");
        let html = String::from_utf8(index).unwrap();
        assert!(html.contains("<div id=\"root\">"), "missing app root");
        // Every `/assets/...` reference in index.html must be embedded.
        for part in html.split('"').filter(|p| p.starts_with("/assets/")) {
            let rel = part.trim_start_matches('/');
            assert!(paths.contains_key(rel), "missing asset {rel}");
        }
        assert!(
            paths.keys().any(|p| p.ends_with(".js")),
            "no JS bundle embedded"
        );
        assert!(
            paths.keys().any(|p| p.ends_with(".css")),
            "no CSS bundle embedded"
        );
        assert_eq!(paths.get("index.html").map(String::as_str), Some("text/html"));
    }

    #[test]
    fn missing_asset_404s_but_spa_routes_fall_back() {
        assert!(lookup("/assets/does-not-exist.js").is_none());
        assert!(lookup("/some/client/route").is_some());
        let headers = security_headers();
        assert!(headers
            .iter()
            .any(|(k, v)| k == "Content-Security-Policy" && v.contains("default-src 'self'")));
        assert!(headers.iter().any(|(k, _)| k == "X-Frame-Options"));
    }
}
