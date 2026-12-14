use axum::{
    body::Body,
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;
use std::path::Path;

#[derive(RustEmbed)]
#[folder = "public/"]
pub struct EmbeddedAssets;

pub async fn static_handler(uri: axum::http::Uri) -> Response {
    let mut path = uri.path().trim_start_matches('/').to_string();
    if path.is_empty() {
        path = "index.html".to_string();
    }

    // 1. Try embedded binary assets (single binary deployment takes priority)
    if let Some(file) = EmbeddedAssets::get(&path) {
        let mime = mime_guess::from_path(&path).first_or_octet_stream();
        return Response::builder()
            .status(StatusCode::OK)
            .header(
                header::CONTENT_TYPE,
                HeaderValue::from_str(mime.as_ref()).unwrap(),
            )
            .body(Body::from(file.data))
            .unwrap();
    }

    // 2. Fallback to local filesystem
    let local_file = Path::new("public").join(&path);
    if local_file.exists() && local_file.is_file() {
        if let Ok(bytes) = tokio::fs::read(&local_file).await {
            let mime = mime_guess::from_path(&path).first_or_octet_stream();
            return Response::builder()
                .status(StatusCode::OK)
                .header(
                    header::CONTENT_TYPE,
                    HeaderValue::from_str(mime.as_ref()).unwrap(),
                )
                .body(Body::from(bytes))
                .unwrap();
        }
    }
    if let Some(index) = EmbeddedAssets::get("index.html") {
        Response::builder()
            .status(StatusCode::OK)
            .header(
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/html; charset=utf-8"),
            )
            .body(Body::from(index.data))
            .unwrap()
    } else {
        Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from("404 Not Found"))
            .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use std::process::Command;

    async fn response_bytes(uri: &str) -> (StatusCode, String, Vec<u8>) {
        let response = static_handler(uri.parse().unwrap()).await;
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        (status, content_type, body.to_vec())
    }

    #[tokio::test]
    async fn embedded_panel_css_is_served_with_css_content_type() {
        let (status, content_type, body) = response_bytes("/panel.css").await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            content_type.contains("text/css"),
            "unexpected content-type: {content_type}"
        );
        let embedded = EmbeddedAssets::get("panel.css").expect("panel.css embedded");
        assert_eq!(body, embedded.data.as_ref());
    }

    #[tokio::test]
    async fn embedded_panel_js_is_served_with_javascript_content_type() {
        let (status, content_type, body) = response_bytes("/panel.js").await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            content_type.contains("javascript") || content_type.contains("text/js"),
            "unexpected content-type: {content_type}"
        );
        let embedded = EmbeddedAssets::get("panel.js").expect("panel.js embedded");
        assert_eq!(body, embedded.data.as_ref());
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
    async fn embedded_assets_include_favicon_and_index() {
        assert!(EmbeddedAssets::get("favicon.svg").is_some());
        assert!(EmbeddedAssets::get("index.html").is_some());
    }

    fn trim_optional_trailing_newline(bytes: &[u8]) -> &[u8] {
        if bytes.ends_with(b"\n") {
            &bytes[..bytes.len() - 1]
        } else {
            bytes
        }
    }

    fn lines_from_main_html(main_html: &str, start_line: usize, end_line: usize) -> Vec<u8> {
        main_html
            .lines()
            .skip(start_line - 1)
            .take(end_line - start_line + 1)
            .collect::<Vec<_>>()
            .join("\n")
            .into_bytes()
    }

    /// Proves extracted files match the inline blocks from the last release before the split.
    #[test]
    fn panel_assets_match_pre_split_inline_blocks() {
        let output = Command::new("git")
            .args(["show", "v2.6.15:public/index.html"])
            .output();
        let Ok(output) = output else {
            eprintln!("skip: git not available");
            return;
        };
        if !output.status.success() {
            eprintln!(
                "skip: could not read v2.6.15:public/index.html: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }
        let main_html = String::from_utf8_lossy(&output.stdout);
        let main_lines: Vec<_> = main_html.lines().collect();

        let style_open = main_lines
            .iter()
            .position(|l| l.trim() == "<style>")
            .expect("v2.6.15 index.html <style>");
        let style_close = main_lines
            .iter()
            .position(|l| l.trim() == "</style>")
            .expect("v2.6.15 index.html </style>");
        let script_open = main_lines
            .iter()
            .rposition(|l| l.trim() == "<script>")
            .expect("v2.6.15 index.html panel <script>");
        let script_close = main_lines
            .iter()
            .rposition(|l| l.trim() == "</script>")
            .expect("v2.6.15 index.html panel </script>");
        assert!(style_open < style_close);
        assert!(script_open < script_close);

        // Line numbers in `lines_from_main_html` are 1-based inclusive.
        let expected_css = lines_from_main_html(&main_html, style_open + 2, style_close);
        let expected_js = lines_from_main_html(&main_html, script_open + 2, script_close);

        let css = EmbeddedAssets::get("panel.css")
            .expect("panel.css")
            .data
            .to_vec();
        let js = EmbeddedAssets::get("panel.js")
            .expect("panel.js")
            .data
            .to_vec();

        assert_eq!(
            trim_optional_trailing_newline(&css),
            trim_optional_trailing_newline(&expected_css),
            "panel.css must match inline CSS from v2.6.15 index.html"
        );
        assert_eq!(
            trim_optional_trailing_newline(&js),
            trim_optional_trailing_newline(&expected_js),
            "panel.js must match inline JS from v2.6.15 index.html"
        );
    }
}
