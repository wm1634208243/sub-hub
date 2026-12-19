use crate::api::config_handlers::{
    config_history_lock, enforce_config_revision_on_save, next_config_revision,
    parse_optional_config_revision, save_config_history_snapshot,
};
use crate::api::config_loader::load_user_config;
use crate::api::config_validation::validate_generated_config;
use crate::api::{get_authenticated_user, record_access_log};
use crate::engine::alerts;
use crate::engine::rule_assistant::{
    analyze_rule_assistant, apply_assistant_action, AnalyzeInput, AssistantAction,
};
use crate::models::UserConfig;
use axum::extract::ConnectInfo;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Json,
};
use serde::Deserialize;
use std::net::SocketAddr;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RulesAssistantAnalyzePayload {
    pub input: String,
    #[serde(default)]
    pub as_type: Option<String>,
    #[serde(default)]
    pub config: Option<UserConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RulesAssistantApplyPayload {
    pub action: AssistantAction,
    #[serde(default)]
    pub config: Option<UserConfig>,
    #[serde(default)]
    pub revision: Option<u64>,
}

/// POST /api/rules/assistant/analyze — local rule assistant (no external API).
pub async fn rules_assistant_analyze_handler(
    State(state): State<crate::api::auth_handlers::AppState>,
    headers: HeaderMap,
    Json(payload): Json<RulesAssistantAnalyzePayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let config = if let Some(cfg) = payload.config {
        cfg
    } else {
        let (uname, secret) = get_authenticated_user(&state, &headers).await?;
        load_user_config(&state.config_dir, &uname, &secret).await
    };

    let input = AnalyzeInput {
        input: payload.input,
        as_type: payload.as_type,
    };
    let result = analyze_rule_assistant(&config, &input);
    Ok(Json(serde_json::json!({
        "success": true,
        "result": result
    })))
}

/// POST /api/rules/assistant/apply — apply one assistant action; persists when session is valid.
pub async fn rules_assistant_apply_handler(
    State(state): State<crate::api::auth_handlers::AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<RulesAssistantApplyPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let auth_user = get_authenticated_user(&state, &headers).await.ok();

    let previous = if let Some(ref cfg) = payload.config {
        cfg.clone()
    } else if let Some((uname, secret)) = auth_user.clone() {
        load_user_config(&state.config_dir, &uname, &secret).await
    } else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "success": false,
                "error": "请提供 config 或登录后会话以应用规则"
            })),
        ));
    };

    let mut updated = apply_assistant_action(&previous, &payload.action).map_err(|error| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "success": false, "error": error })),
        )
    })?;

    let mut persisted = false;
    if let Some((uname, secret)) = auth_user {
        let revision_check = if payload.config.is_some() {
            Some(payload.revision.unwrap_or(previous.revision))
        } else {
            payload.revision
        };
        persist_assistant_config(
            &state,
            &headers,
            addr,
            &uname,
            &secret,
            &previous,
            &mut updated,
            revision_check,
        )
        .await?;
        persisted = true;
    }

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "规则已更新",
        "config": updated,
        "undoConfig": previous,
        "persisted": persisted
    })))
}

async fn persist_assistant_config(
    state: &crate::api::auth_handlers::AppState,
    headers: &HeaderMap,
    addr: SocketAddr,
    uname: &str,
    secret: &str,
    previous: &UserConfig,
    payload: &mut UserConfig,
    explicit_revision: Option<u64>,
) -> Result<(), (StatusCode, Json<serde_json::Value>)> {
    let _history_guard = config_history_lock(&state.config_dir, uname).await;
    payload.subscription_token = previous.subscription_token.clone();
    payload.token_expires_at = previous.token_expires_at.clone();
    payload.share_token = previous.share_token.clone();
    payload.share_token_expires_at = previous.share_token_expires_at.clone();
    payload.alert_webhook_url =
        alerts::normalize_webhook_url(&payload.alert_webhook_url).map_err(|error| {
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(serde_json::json!({ "error": error })),
            )
        })?;
    validate_generated_config(
        payload,
        &state.fetcher,
        Some(std::path::Path::new(&state.config_dir)),
    )
    .await
    .map_err(|error| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({ "error": error })),
        )
    })?;

    let revision_in_body = explicit_revision.is_some();
    let body_revision = explicit_revision.unwrap_or(payload.revision);
    enforce_config_revision_on_save(
        revision_in_body,
        body_revision,
        parse_optional_config_revision(headers),
        previous.revision,
    )?;
    payload.revision = next_config_revision(previous.revision)?;

    if serde_json::to_value(previous).ok() != serde_json::to_value(&payload).ok() {
        save_config_history_snapshot(&state.config_dir, uname, secret, previous)
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": e })),
                )
            })?;
    }

    crate::api::auth_handlers::save_user_config_to_disk(&state.config_dir, uname, payload)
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
    let ip = crate::security::extract_client_ip(Some(addr.ip()), headers, &state.client_ip);
    record_access_log(
        &state.config_dir,
        uname,
        &ip,
        ua,
        "🧭 规则助手应用",
        200,
        "规则助手一键写入自定义分流",
    )
    .await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_payload_deserializes_camel_case() {
        let raw = r#"{"action":{"kind":"setPolicy","policy":"direct","targetType":"domain","value":"a.com","matchMode":"suffix","cleanupConflicts":true}}"#;
        let p: RulesAssistantApplyPayload = serde_json::from_str(raw).unwrap();
        assert!(matches!(
            p.action,
            AssistantAction::SetPolicy {
                policy,
                target_type,
                ..
            } if policy == "direct" && target_type == "domain"
        ));
    }
}
