use crate::api::auth_handlers::{check_admin, AppState};
use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};

const AUDIT_SCHEMA_VERSION: u64 = 1;
const MAX_AUDIT_EVENTS: usize = 5_000;
const MAX_AUDIT_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEvent {
    pub timestamp: String,
    pub request_id: String,
    pub actor: String,
    pub target: String,
    pub action: String,
    pub result: String,
    pub status: u16,
    pub source_ip: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuditDocument {
    schema_version: u64,
    events: Vec<AuditEvent>,
}

impl Default for AuditDocument {
    fn default() -> Self {
        Self {
            schema_version: AUDIT_SCHEMA_VERSION,
            events: Vec::new(),
        }
    }
}

fn audit_path(config_dir: &str) -> std::path::PathBuf {
    std::path::Path::new(config_dir).join("admin_audit.json")
}

async fn load_document(config_dir: &str) -> Result<AuditDocument, String> {
    let path = audit_path(config_dir);
    let content = match crate::storage::read_to_string_limited(&path, MAX_AUDIT_BYTES).await {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(AuditDocument::default());
        }
        Err(error) => return Err(format!("读取管理员审计日志失败: {error}")),
    };
    let document: AuditDocument = serde_json::from_str(&content)
        .map_err(|error| format!("管理员审计日志不是当前格式: {error}"))?;
    if document.schema_version != AUDIT_SCHEMA_VERSION {
        return Err("管理员审计日志 schemaVersion 不受支持".to_string());
    }
    Ok(document)
}

pub async fn record_event(state: &AppState, event: AuditEvent) -> Result<(), String> {
    let _guard = state.audit_lock.lock().await;
    let mut document = load_document(&state.config_dir).await?;
    document.events.push(event);
    if document.events.len() > MAX_AUDIT_EVENTS {
        let remove_count = document.events.len() - MAX_AUDIT_EVENTS;
        document.events.drain(..remove_count);
    }
    crate::storage::write_json_atomic(&audit_path(&state.config_dir), &document).await
}

pub async fn record_admin_action(
    state: &AppState,
    actor: &str,
    headers: &HeaderMap,
    peer_ip: Option<std::net::IpAddr>,
    action: &str,
    target: &str,
    result: &str,
    status: u16,
) {
    let source_ip =
        crate::security::extract_client_ip(peer_ip, headers, &state.client_ip).to_string();
    let event = AuditEvent {
        timestamp: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        request_id: format!("{:016x}", rand::random::<u64>()),
        actor: actor.to_string(),
        target: target.to_string(),
        action: action.to_string(),
        result: result.to_string(),
        status,
        source_ip,
    };
    if let Err(error) = record_event(state, event).await {
        tracing::warn!(%error, action, "写入管理员审计日志失败");
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditQuery {
    pub actor: Option<String>,
    pub action: Option<String>,
    pub result: Option<String>,
    pub limit: Option<usize>,
}

fn filter_events(document: AuditDocument, query: &AuditQuery) -> Vec<AuditEvent> {
    let limit = query.limit.unwrap_or(200).clamp(1, 500);
    document
        .events
        .into_iter()
        .rev()
        .filter(|event| {
            query
                .actor
                .as_ref()
                .is_none_or(|actor| event.actor.eq_ignore_ascii_case(actor))
                && query
                    .action
                    .as_ref()
                    .is_none_or(|action| event.action == *action)
                && query
                    .result
                    .as_ref()
                    .is_none_or(|result| event.result == *result)
        })
        .take(limit)
        .collect()
}

pub async fn get_audit_log_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AuditQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let _guard = state.audit_lock.lock().await;
    let document = load_document(&state.config_dir).await.map_err(|error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": error })),
        )
    })?;
    let events = filter_events(document, &query);
    Ok(Json(serde_json::json!({
        "success": true,
        "events": events
    })))
}

pub async fn export_audit_log_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let _guard = state.audit_lock.lock().await;
    let document = load_document(&state.config_dir).await.map_err(|error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": error })),
        )
    })?;
    let content = serde_json::to_vec_pretty(&document).map_err(|error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": error.to_string() })),
        )
    })?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"subhub-admin-audit.json\"",
            ),
        ],
        content,
    )
        .into_response())
}

pub async fn get_alias_usage_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let hits = state.alias_hits.read().await.clone();
    Ok(Json(serde_json::json!({
        "success": true,
        "sinceProcessStart": true,
        "hits": hits
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_newest_matching_events() {
        let event = |actor: &str, action: &str| AuditEvent {
            timestamp: "2026-09-04T00:00:00Z".into(),
            request_id: "request-1".into(),
            actor: actor.into(),
            target: "system".into(),
            action: action.into(),
            result: "success".into(),
            status: 200,
            source_ip: "127.0.0.1".into(),
        };
        let document = AuditDocument {
            schema_version: AUDIT_SCHEMA_VERSION,
            events: vec![event("alice", "first"), event("admin", "second")],
        };
        let result = filter_events(
            document,
            &AuditQuery {
                actor: Some("ADMIN".into()),
                action: None,
                result: Some("success".into()),
                limit: Some(1),
            },
        );
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].action, "second");
    }
}
