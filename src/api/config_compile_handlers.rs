use crate::api::auth_handlers::AppState;
use crate::api::config_auth::get_authenticated_user;
use crate::api::config_loader::load_user_config;
use crate::engine::compiler::compile_config_to_js;
use crate::models::UserConfig;
use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
};
use serde::Deserialize;

// ── Transient JS Compilation & Previews ──────────────────────────────────────

pub async fn compile_transient_handler(
    headers: HeaderMap,
    Json(payload): Json<UserConfig>,
) -> Json<serde_json::Value> {
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let js = compile_config_to_js(&payload, ua);
    Json(serde_json::json!({ "success": true, "js": js }))
}

pub async fn preview_config_handler(
    headers: HeaderMap,
    Json(payload): Json<UserConfig>,
) -> Json<serde_json::Value> {
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let js = compile_config_to_js(&payload, ua);
    Json(serde_json::json!({ "success": true, "js": js }))
}

#[derive(Deserialize)]
pub struct RulesQuery {
    pub token: Option<String>,
}

pub async fn serve_rules_js_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Query(query): axum::extract::Query<RulesQuery>,
) -> Response {
    let mut resolved_uname = None;

    // 1. Try bearer session token
    if let Some(auth_header) = headers.get("authorization").and_then(|v| v.to_str().ok()) {
        let token = auth_header
            .strip_prefix("Bearer ")
            .unwrap_or(auth_header)
            .trim();
        let sessions = state.sessions.read().await;
        if let Some(sess) = sessions.get(token) {
            let now = chrono::Utc::now().timestamp() as u64;
            if now <= sess.expires_at {
                resolved_uname = Some(sess.username.clone());
            }
        }
    }

    // 2. Try subscription token in query
    if resolved_uname.is_none() {
        if let Some(sub_token) = &query.token {
            let users = state.users.read().await;
            for u in users.iter() {
                let cfg = load_user_config(&state.config_dir, &u.username, &u.password_hash).await;
                if cfg.subscription_token == *sub_token {
                    resolved_uname = Some(u.username.clone());
                    break;
                }
            }
        }
    }

    let uname = match resolved_uname {
        Some(u) => u,
        None => {
            return Response::builder()
                .status(StatusCode::UNAUTHORIZED)
                .header(header::CONTENT_TYPE, "application/javascript; charset=utf-8")
                .body(axum::body::Body::from("// Error: Unauthorized. Please provide a valid subscription token via ?token=xxx or Bearer token in header."))
                .unwrap();
        }
    };

    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let cfg = load_user_config(
        &state.config_dir,
        &uname,
        "subhub_master_secret_fallback_v1",
    )
    .await;
    let js = compile_config_to_js(&cfg, ua);

    Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )
        .body(axum::body::Body::from(js))
        .unwrap()
}

// Backup handlers live in config_backup_handlers.rs
