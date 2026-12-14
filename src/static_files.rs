use axum::{
    body::Body,
    http::{header, HeaderValue, StatusCode},
    response::Response,
};
use rust_embed::RustEmbed;
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(RustEmbed)]
#[folder = "public/"]
pub struct EmbeddedAssets;

fn cache_control_for(path: &str) -> &'static str {
    if path.ends_with(".html") {
        "no-cache"
    } else if path == "panel.js" || path == "panel.css" {
        // Unhashed panel bundles: revalidate every load so upgrades are not stuck behind immutable cache.
        "public, max-age=0, must-revalidate"
    } else if path.starts_with("vendor/") {
        // Vendored third-party files are pinned by filename; allow daily cache with revalidation.
        "public, max-age=86400, must-revalidate"
    } else {
        "public, max-age=3600, must-revalidate"
    }
}

fn etag_for(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    format!("\"{}\"", hex::encode(&digest[..8]))
}

fn build_asset_response(path: &str, bytes: Vec<u8>) -> Response {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let etag = etag_for(&bytes);
    Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            HeaderValue::from_str(mime.as_ref()).unwrap(),
        )
        .header(header::CACHE_CONTROL, cache_control_for(path))
        .header(header::ETAG, etag)
        .body(Body::from(bytes))
        .unwrap()
}

fn not_found_response() -> Response {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(Body::from("404 Not Found"))
        .unwrap()
}

/// Missing paths with a file extension are real assets and must not fall back to HTML.
fn should_spa_fallback(path: &str) -> bool {
    path.is_empty() || path == "index.html" || !path.contains('.')
}

pub async fn static_handler(uri: axum::http::Uri) -> Response {
    let mut path = uri.path().trim_start_matches('/').to_string();
    if path.is_empty() {
        path = "index.html".to_string();
    }

    // 1. Try embedded binary assets (single binary deployment takes priority)
    if let Some(file) = EmbeddedAssets::get(&path) {
        return build_asset_response(&path, file.data.into_owned());
    }

    // 2. Fallback to local filesystem
    let local_file = Path::new("public").join(&path);
    if local_file.exists() && local_file.is_file() {
        if let Ok(bytes) = tokio::fs::read(&local_file).await {
            return build_asset_response(&path, bytes);
        }
    }

    if should_spa_fallback(&path) {
        if let Some(index) = EmbeddedAssets::get("index.html") {
            return build_asset_response("index.html", index.data.into_owned());
        }
    }

    not_found_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    async fn response_bytes(uri: &str) -> (StatusCode, String, Vec<u8>, Option<String>, String) {
        let response = static_handler(uri.parse().unwrap()).await;
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let etag = response
            .headers()
            .get(header::ETAG)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let cache_control = response
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        (status, content_type, body.to_vec(), etag, cache_control)
    }

    #[tokio::test]
    async fn embedded_panel_css_is_served_with_css_content_type() {
        let (status, content_type, body, etag, cache) = response_bytes("/panel.css").await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            content_type.contains("text/css"),
            "unexpected content-type: {content_type}"
        );
        assert!(etag.is_some(), "panel.css should have an ETag");
        assert!(
            cache.contains("must-revalidate") && !cache.contains("immutable"),
            "panel.css cache should revalidate, got: {cache}"
        );
        let embedded = EmbeddedAssets::get("panel.css").expect("panel.css embedded");
        assert_eq!(body, embedded.data.as_ref());
    }

    #[tokio::test]
    async fn embedded_panel_js_is_served_with_javascript_content_type() {
        let (status, content_type, body, etag, cache) = response_bytes("/panel.js").await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            content_type.contains("javascript") || content_type.contains("text/js"),
            "unexpected content-type: {content_type}"
        );
        assert!(etag.is_some(), "panel.js should have an ETag");
        assert!(
            cache.contains("must-revalidate") && !cache.contains("immutable"),
            "panel.js cache policy should revalidate, got: {cache}"
        );
        let embedded = EmbeddedAssets::get("panel.js").expect("panel.js embedded");
        assert_eq!(body, embedded.data.as_ref());
    }

    #[tokio::test]
    async fn missing_panel_js_returns_404_not_html() {
        let (status, content_type, body, _, _) = response_bytes("/panel.js.missing").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(
            !content_type.contains("html"),
            "missing .js must not return HTML: {content_type}"
        );
        assert!(
            !body.starts_with(b"<!DOCTYPE"),
            "missing asset must not be index.html body"
        );
    }

    #[tokio::test]
    async fn index_html_references_extracted_assets() {
        let index = EmbeddedAssets::get("index.html")
            .expect("index.html embedded")
            .data;
        let html = std::str::from_utf8(index.as_ref()).expect("utf-8 index.html");
        assert!(
            html.contains(r#"<link rel="stylesheet" href="/panel.css">"#),
            "index.html must link panel.css"
        );
        assert!(
            html.contains(r#"<script src="/panel.js"></script>"#),
            "index.html must load panel.js"
        );
        assert!(
            !html.contains("<style>"),
            "inline panel <style> should be removed from index.html"
        );
        assert!(
            !html.contains("app.mount('#app')"),
            "panel Vue bootstrap should live in panel.js, not index.html"
        );
    }

    #[tokio::test]
    async fn index_html_loads_vendored_dependencies() {
        let index = EmbeddedAssets::get("index.html")
            .expect("index.html embedded")
            .data;
        let html = std::str::from_utf8(index.as_ref()).expect("utf-8 index.html");
        assert!(
            html.contains("/vendor/vue.global.prod.js"),
            "Vue should load from embedded vendor bundle"
        );
        assert!(
            html.contains("/vendor/tailwind.min.js"),
            "Tailwind should load from embedded vendor bundle"
        );
        assert!(
            !html.contains("unpkg.com"),
            "panel should not depend on unpkg CDN"
        );
    }

    #[tokio::test]
    async fn embedded_assets_include_favicon_and_index() {
        assert!(EmbeddedAssets::get("favicon.svg").is_some());
        assert!(EmbeddedAssets::get("index.html").is_some());
        assert!(EmbeddedAssets::get("vendor/vue.global.prod.js").is_some());
    }

    #[test]
    fn panel_assets_are_nonempty_extracted_files() {
        let css = EmbeddedAssets::get("panel.css")
            .expect("panel.css")
            .data
            .to_vec();
        let js = EmbeddedAssets::get("panel.js")
            .expect("panel.js")
            .data
            .to_vec();
        assert!(
            css.len() > 500,
            "panel.css should contain substantive styles"
        );
        assert!(
            js.len() > 10_000,
            "panel.js should contain the Vue panel app"
        );
        let css_text = std::str::from_utf8(&css).expect("utf-8 css");
        let js_text = std::str::from_utf8(&js).expect("utf-8 js");
        assert!(
            css_text.contains(".app-login-card") || css_text.contains("traffic"),
            "panel.css should include known panel rules"
        );
        assert!(
            js_text.contains("createApp") && js_text.contains("totalTrafficStats"),
            "panel.js should bootstrap Vue and expose traffic stats"
        );
    }
}
