use axum::{
    body::Body,
    http::{header, HeaderValue, StatusCode},
    response::Response,
};
use rust_embed::RustEmbed;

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
            .header(header::CACHE_CONTROL, "no-cache")
            .header(
                header::CONTENT_TYPE,
                HeaderValue::from_str(mime.as_ref()).unwrap(),
            )
            .body(Body::from(file.data))
            .unwrap();
    }

    if let Some(index) = EmbeddedAssets::get("index.html") {
        if path == "api" || path.starts_with("api/") {
            return Response::builder()
                .status(StatusCode::NOT_FOUND)
                .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
                .body(Body::from(r#"{"error":"API 路径不存在"}"#))
                .unwrap();
        }
        if std::path::Path::new(&path).extension().is_some() {
            return Response::builder()
                .status(StatusCode::NOT_FOUND)
                .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
                .body(Body::from("404 Not Found"))
                .unwrap();
        }
        Response::builder()
            .status(StatusCode::OK)
            .header(header::CACHE_CONTROL, "no-cache")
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

    #[tokio::test]
    async fn missing_assets_and_api_paths_do_not_fall_back_to_the_spa() {
        let missing_asset =
            static_handler(axum::http::Uri::from_static("/vendor/missing.js")).await;
        assert_eq!(missing_asset.status(), StatusCode::NOT_FOUND);

        let missing_api = static_handler(axum::http::Uri::from_static("/api")).await;
        assert_eq!(missing_api.status(), StatusCode::NOT_FOUND);

        let spa_route = static_handler(axum::http::Uri::from_static("/settings")).await;
        assert_eq!(spa_route.status(), StatusCode::OK);
    }
}
