use crate::api::auth_handlers::AppState;
use crate::api::config_auth::get_authenticated_user;
use axum::{
    extract::{ConnectInfo, State},
    http::{HeaderMap, StatusCode},
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::Path as FilePath;

lazy_static::lazy_static! {
    static ref ACCESS_LOG_LOCKS: tokio::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<tokio::sync::Mutex<()>>>> = tokio::sync::Mutex::new(std::collections::HashMap::new());
}

// ── Access Logs ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessLogEntry {
    pub id: String,
    pub time: String,
    pub ip: String,
    pub ua: String,
    #[serde(rename = "type")]
    pub log_type: String,
    pub status: u16,
    pub detail: String,
}

pub async fn record_access_log(
    config_dir: &str,
    username: &str,
    ip: &str,
    ua: &str,
    log_type: &str,
    status: u16,
    detail: &str,
) {
    let _guard = access_log_lock(config_dir).await;
    let file = std::path::Path::new(config_dir).join("access_logs.json");
    let mut all_logs: std::collections::HashMap<String, Vec<AccessLogEntry>> =
        match tokio::fs::read_to_string(&file).await {
            Ok(content) => match serde_json::from_str(&content) {
                Ok(logs) => logs,
                Err(error) => {
                    tracing::error!("访问日志 JSON 格式损坏，拒绝覆盖原文件: {}", error);
                    return;
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                std::collections::HashMap::new()
            }
            Err(error) => {
                tracing::error!("读取访问日志失败: {}", error);
                return;
            }
        };

    let user_list = all_logs.entry(username.to_string()).or_default();
    let entry = AccessLogEntry {
        id: format!(
            "log_{}_{:x}",
            chrono::Utc::now().timestamp_millis(),
            rand::random::<u32>()
        ),
        time: chrono::Utc::now().to_rfc3339(),
        ip: if ip.is_empty() {
            "127.0.0.1".to_string()
        } else {
            ip.to_string()
        },
        ua: if ua.is_empty() {
            "Direct / Unknown UA".to_string()
        } else {
            ua.to_string()
        },
        log_type: log_type.to_string(),
        status,
        detail: detail.to_string(),
    };
    user_list.insert(0, entry);
    if user_list.len() > 100 {
        user_list.truncate(100);
    }

    match serde_json::to_vec_pretty(&all_logs) {
        Ok(json) => {
            if let Err(error) = atomic_write_log_file(&file, &json).await {
                tracing::error!("写入访问日志失败: {}", error);
            }
        }
        Err(error) => tracing::error!("序列化访问日志失败: {}", error),
    }
}

async fn access_log_lock(config_dir: &str) -> tokio::sync::OwnedMutexGuard<()> {
    let mut locks = ACCESS_LOG_LOCKS.lock().await;
    let lock = locks
        .entry(config_dir.to_string())
        .or_insert_with(|| std::sync::Arc::new(tokio::sync::Mutex::new(())))
        .clone();
    drop(locks);
    lock.lock_owned().await
}

async fn atomic_write_log_file(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("access_logs.json");
    let temp = path.with_file_name(format!(".{}.{}.tmp", name, rand::random::<u64>()));
    tokio::fs::write(&temp, bytes).await?;
    if let Err(error) = tokio::fs::rename(&temp, path).await {
        let _ = tokio::fs::remove_file(&temp).await;
        return Err(error);
    }
    Ok(())
}

pub async fn get_access_logs_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, _) = get_authenticated_user(&state, &headers).await?;
    let file = FilePath::new(&state.config_dir).join("access_logs.json");
    if file.exists() {
        if let Ok(content) = tokio::fs::read_to_string(&file).await {
            if let Ok(all_logs) = serde_json::from_str::<
                std::collections::HashMap<String, serde_json::Value>,
            >(&content)
            {
                if let Some(list) = all_logs.get(&uname) {
                    return Ok(Json(list.clone()));
                }
            }
        }
    }
    Ok(Json(serde_json::json!([])))
}

pub async fn clear_access_logs_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, _) = get_authenticated_user(&state, &headers).await?;
    let _guard = access_log_lock(&state.config_dir).await;
    let file = FilePath::new(&state.config_dir).join("access_logs.json");
    if file.exists() {
        if let Ok(content) = tokio::fs::read_to_string(&file).await {
            if let Ok(mut all_logs) = serde_json::from_str::<
                std::collections::HashMap<String, serde_json::Value>,
            >(&content)
            {
                all_logs.insert(uname, serde_json::json!([]));
                if let Ok(json) = serde_json::to_string_pretty(&all_logs) {
                    let _ = atomic_write_log_file(&file, json.as_bytes()).await;
                }
            }
        }
    }
    Ok(Json(
        serde_json::json!({ "success": true, "message": "日志已清空" }),
    ))
}
