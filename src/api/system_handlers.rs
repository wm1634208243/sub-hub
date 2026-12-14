use crate::api::auth_handlers::{is_account_disabled, AppState};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
};

pub async fn health_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "success": true,
        "status": "healthy"
    }))
}

async fn writable_directory(path: &std::path::Path) -> bool {
    let Ok(metadata) = tokio::fs::metadata(path).await else {
        return false;
    };
    if !metadata.is_dir() {
        return false;
    }
    tokio::fs::read_dir(path).await.is_ok()
}

pub async fn readiness_handler(State(state): State<AppState>) -> Response {
    let root = std::path::Path::new(&state.config_dir);
    let users_loaded = {
        let users = state.users.read().await;
        !users.is_empty()
            && users
                .iter()
                .any(|user| user.role == "admin" && !is_account_disabled(user))
    };
    let ready = users_loaded
        && writable_directory(root).await
        && writable_directory(&root.join("configs")).await;
    let status = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(serde_json::json!({
            "success": ready,
            "status": if ready { "ready" } else { "not_ready" }
        })),
    )
        .into_response()
}

pub async fn service_health_handler(State(state): State<AppState>) -> Response {
    let config_dir_ready = tokio::fs::metadata(&state.config_dir)
        .await
        .map(|meta| meta.is_dir())
        .unwrap_or(false);
    let status_label = if config_dir_ready { "ok" } else { "degraded" };
    let code = if config_dir_ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        code,
        Json(serde_json::json!({
            "status": status_label,
            "version": env!("CARGO_PKG_VERSION"),
            "checkedAt": chrono::Utc::now().to_rfc3339(),
            "checks": { "configStorage": if config_dir_ready { "ready" } else { "unavailable" } }
        })),
    )
        .into_response()
}

pub async fn get_system_settings_handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let settings = crate::models::load_system_settings(&state.config_dir).await;
    Json(crate::api::auth_handlers::public_settings_view(&settings))
}

pub fn normalize_test_domain(raw: &str) -> Result<String, String> {
    let raw = raw.trim().trim_end_matches('.');
    let domain = if let Some((host, port)) = raw.rsplit_once(':') {
        if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) {
            host
        } else {
            raw
        }
    } else {
        raw
    };
    let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    if domain.is_empty() {
        return Err("域名不能为空".into());
    }
    if domain.len() > 253
        || !domain
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        || domain.starts_with('-')
        || domain.starts_with('.')
        || domain.ends_with('-')
        || domain.contains("..")
    {
        return Err("域名格式无效".into());
    }
    Ok(domain)
}

pub async fn domain_test_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let raw = payload
        .get("domain")
        .and_then(|value| value.as_str())
        .unwrap_or_default();
    let domain = match normalize_test_domain(raw) {
        Ok(domain) => domain,
        Err(error) => {
            return Ok(Json(serde_json::json!({
                "success": false,
                "error": error
            })));
        }
    };

    let addr = format!("{domain}:80");
    let mut resolved_ips = Vec::new();
    match tokio::net::lookup_host(addr).await {
        Ok(addrs) => {
            for sa in addrs {
                resolved_ips.push(sa.ip().to_string());
            }
            if !resolved_ips.is_empty() {
                Ok(Json(serde_json::json!({
                    "success": true,
                    "domain": domain,
                    "resolved": true,
                    "ips": resolved_ips,
                    "message": format!("域名 DNS 解析有效，解析到 IP: {}", resolved_ips.join(", "))
                })))
            } else {
                Ok(Json(serde_json::json!({
                    "success": false,
                    "domain": domain,
                    "resolved": false,
                    "error": "未能解析到任何有效 IP"
                })))
            }
        }
        Err(error) => Ok(Json(serde_json::json!({
            "success": false,
            "domain": domain,
            "resolved": false,
            "error": format!("DNS 解析失败: {}", error)
        }))),
    }
}

pub async fn ssl_provision_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    Err((
        StatusCode::NOT_IMPLEMENTED,
        Json(serde_json::json!({
            "success": false,
            "error": "SSL 证书自动签发尚未实现。请在反向代理（Caddy 或 Nginx）上配置 TLS；此接口不会再返回虚假的成功结果。"
        })),
    ))
}
