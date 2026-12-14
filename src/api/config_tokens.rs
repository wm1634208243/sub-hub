use crate::api::auth_handlers::{save_user_config_to_disk, AppState};
use crate::api::config_auth::get_authenticated_user;
use crate::api::config_loader::load_user_config;
use crate::api::record_access_log;
use axum::extract::ConnectInfo;
use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
};
use serde::Deserialize;
use std::net::SocketAddr;

// ── Token Management ─────────────────────────────────────────────────────────

pub async fn regenerate_token_handler(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let mut cfg = load_user_config(&state.config_dir, &uname, &secret).await;

    use rand::Rng;
    let hex_suffix: String = (0..8)
        .map(|_| format!("{:02x}", rand::thread_rng().gen::<u8>()))
        .collect();
    let new_token = format!("rulehub_{}", hex_suffix);
    cfg.subscription_token = new_token.clone();

    save_user_config_to_disk(&state.config_dir, &uname, &cfg)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let ip = crate::security::extract_client_ip(Some(addr.ip()), &headers, &state.client_ip);

    record_access_log(
        &state.config_dir,
        &uname,
        &ip,
        ua,
        "🔄 重置直链 Token",
        200,
        "重新生成专属订阅 Token",
    )
    .await;

    Ok(Json(
        serde_json::json!({ "success": true, "token": new_token }),
    ))
}

#[derive(Deserialize)]
pub struct ShareTokenPayload {
    #[serde(default)]
    pub revoke: bool,
    #[serde(default = "default_share_hours")]
    pub hours: u32,
}

fn default_share_hours() -> u32 {
    24
}

pub async fn issue_share_token_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<ShareTokenPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let mut cfg = load_user_config(&state.config_dir, &uname, &secret).await;
    if payload.revoke {
        cfg.share_token = None;
        cfg.share_token_expires_at = None;
    } else {
        use rand::Rng;
        let hours = payload.hours.clamp(1, 24 * 30);
        let hex_suffix: String = (0..8)
            .map(|_| format!("{:02x}", rand::thread_rng().gen::<u8>()))
            .collect();
        let expires = chrono::Utc::now() + chrono::Duration::hours(hours as i64);
        cfg.share_token = Some(format!("share_{hex_suffix}"));
        cfg.share_token_expires_at = Some(expires.to_rfc3339());
    }
    save_user_config_to_disk(&state.config_dir, &uname, &cfg)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;
    Ok(Json(serde_json::json!({
        "success": true,
        "token": cfg.share_token,
        "expiresAt": cfg.share_token_expires_at
    })))
}

#[derive(Deserialize)]
pub struct ShareQrPayload {
    pub origin: String,
}

fn panel_origin(raw: &str) -> Result<String, &'static str> {
    let parsed = url::Url::parse(raw.trim()).map_err(|_| "面板地址无效")?;
    match parsed.origin() {
        url::Origin::Tuple(scheme, host, port) if scheme == "https" || scheme == "http" => {
            let host = host.to_string();
            if crate::security::is_ssrf_forbidden_host(&host) {
                return Err("二维码不能使用本机或内网地址");
            }
            let default_port =
                (scheme == "https" && port == 443) || (scheme == "http" && port == 80);
            if default_port {
                Ok(format!("{scheme}://{host}"))
            } else {
                Ok(format!("{scheme}://{host}:{port}"))
            }
        }
        _ => Err("二维码需要 http 或 https 面板地址"),
    }
}

pub async fn share_qr_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<ShareQrPayload>,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    use qrcode::render::svg;
    use qrcode::QrCode;

    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let cfg = load_user_config(&state.config_dir, &uname, &secret).await;
    let token = cfg
        .share_token
        .as_deref()
        .filter(|token| !token.is_empty())
        .ok_or((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "还没有只读分享链接" })),
        ))?;
    if !cfg.share_link_matches(token) || !cfg.share_link_active_at(chrono::Utc::now()) {
        return Err((
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "error": "只读分享链接已到期" })),
        ));
    }
    let origin = panel_origin(&payload.origin).map_err(|error| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": error })),
        )
    })?;
    let link = format!("{origin}/api/sub?token={token}");
    let code = QrCode::new(link.as_bytes()).map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "分享链接无法生成二维码" })),
        )
    })?;
    let svg = code.render::<svg::Color>().min_dimensions(220, 220).build();
    Ok((
        [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
        svg,
    )
        .into_response())
}

#[derive(Deserialize)]
pub struct WebhookTestPayload {
    #[serde(default)]
    pub url: String,
}

pub async fn test_alert_webhook_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<WebhookTestPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let cfg = load_user_config(&state.config_dir, &uname, &secret).await;
    let url = if payload.url.trim().is_empty() {
        cfg.alert_webhook_url.clone()
    } else {
        payload.url
    };
    crate::engine::alerts::send_test_webhook(&url)
        .await
        .map_err(|error| {
            (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({ "error": error })),
            )
        })?;
    Ok(Json(serde_json::json!({ "success": true })))
}

#[derive(Deserialize)]
pub struct SetExpiryPayload {
    #[serde(alias = "expiresAt", alias = "expires_at")]
    pub expires_at: Option<String>,
}

pub async fn set_token_expiry_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<SetExpiryPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let mut cfg = load_user_config(&state.config_dir, &uname, &secret).await;

    cfg.token_expires_at = payload.expires_at.clone();
    save_user_config_to_disk(&state.config_dir, &uname, &cfg)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    Ok(Json(
        serde_json::json!({ "success": true, "tokenExpiresAt": payload.expires_at }),
    ))
}
