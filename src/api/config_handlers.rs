use crate::api::auth_handlers::{save_user_config_to_disk, AppState};
use crate::engine::geosite::{self, ensure_geosite_db};
use crate::engine::renamer::format_node_name;
use crate::engine::ruleset::{
    builtin_rules_view, detect_custom_rule_conflicts, preview_rule_hit_with_geosite,
};
use crate::models::UserConfig;
use axum::extract::ConnectInfo;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Json,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::Path as FilePath;

lazy_static::lazy_static! {
    static ref CONFIG_HISTORY_LOCKS: tokio::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<tokio::sync::Mutex<()>>>> = tokio::sync::Mutex::new(std::collections::HashMap::new());
}

pub use crate::api::config_auth::get_authenticated_user;
pub use crate::api::config_loader::load_user_config;
pub use crate::api::config_validation::{summarize_proxy_groups, validate_generated_config};

use crate::api::record_access_log;

pub(crate) fn parse_optional_config_revision(headers: &HeaderMap) -> Option<u64> {
    headers
        .get("x-config-revision")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
}

fn ensure_config_revision_match(
    expected: u64,
    current: u64,
) -> Result<(), (StatusCode, Json<serde_json::Value>)> {
    if expected == current {
        Ok(())
    } else {
        Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "error": "配置已在其他设备更新，请重新加载后再保存",
                "currentRevision": current
            })),
        ))
    }
}

pub(crate) fn next_config_revision(
    current: u64,
) -> Result<u64, (StatusCode, Json<serde_json::Value>)> {
    current.checked_add(1).ok_or_else(|| {
        (
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "error": "配置 revision 已达到上限，无法继续修改"
            })),
        )
    })
}

fn revision_key_present_in_body(raw: &serde_json::Value) -> bool {
    raw.as_object()
        .is_some_and(|obj| obj.contains_key("revision"))
}

/// Optimistic-lock checks only when the client explicitly sent revision (body key or header).
pub(crate) fn enforce_config_revision_on_save(
    revision_in_body: bool,
    body_revision: u64,
    header_revision: Option<u64>,
    current_revision: u64,
) -> Result<(), (StatusCode, Json<serde_json::Value>)> {
    if revision_in_body {
        ensure_config_revision_match(body_revision, current_revision)?;
    }
    if let Some(header_revision) = header_revision {
        ensure_config_revision_match(header_revision, current_revision)?;
    }
    Ok(())
}

// ── Config Handlers ──────────────────────────────────────────────────────────
// 配置历史仅保存加密快照，并限制为最近 10 个版本。
pub(crate) async fn save_config_history_snapshot(
    config_dir: &str,
    username: &str,
    secret: &str,
    config: &UserConfig,
) -> Result<(), String> {
    let history_dir = FilePath::new(config_dir).join("config_history");
    crate::storage::ensure_private_directory(&history_dir)
        .await
        .map_err(|e| format!("创建配置历史目录失败: {e}"))?;
    let file = history_dir.join(format!("{}.json", username.to_lowercase()));
    let existing = match tokio::fs::read_to_string(&file).await {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "[]".to_string(),
        Err(error) => return Err(format!("读取配置历史失败: {error}")),
    };
    let mut entries: Vec<serde_json::Value> =
        serde_json::from_str(&existing).map_err(|e| format!("配置历史文件格式损坏: {e}"))?;
    let config_value =
        serde_json::to_value(config).map_err(|e| format!("序列化配置历史失败: {e}"))?;
    let encrypted = crate::engine::crypto::encrypt_user_config_bundle(
        &config_value,
        secret,
        &username.to_lowercase(),
    )?;
    entries.push(serde_json::json!({
        "savedAt": chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Nanos, true),
        "config": encrypted
    }));
    if entries.len() > 10 {
        entries.drain(0..entries.len() - 10);
    }
    let content =
        serde_json::to_vec_pretty(&entries).map_err(|e| format!("序列化配置历史失败: {e}"))?;
    atomic_write_history_file(&file, &content)
        .await
        .map_err(|e| format!("保存配置历史失败: {e}"))
}

pub(crate) async fn config_history_lock(
    config_dir: &str,
    username: &str,
) -> tokio::sync::OwnedMutexGuard<()> {
    let key = format!("{}:{}", config_dir, username.to_lowercase());
    let mut locks = CONFIG_HISTORY_LOCKS.lock().await;
    let lock = locks
        .entry(key)
        .or_insert_with(|| std::sync::Arc::new(tokio::sync::Mutex::new(())))
        .clone();
    drop(locks);
    lock.lock_owned().await
}

async fn atomic_write_history_file(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("history.json");
    let temp = path.with_file_name(format!(".{}.{}.tmp", name, rand::random::<u64>()));
    let mut options = tokio::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options.open(&temp).await?;
    use tokio::io::AsyncWriteExt;
    let result = async {
        file.write_all(bytes).await?;
        file.sync_all().await?;
        drop(file);
        tokio::fs::rename(&temp, path).await
    }
    .await;
    if result.is_err() {
        let _ = tokio::fs::remove_file(&temp).await;
    }
    result
}

pub async fn get_config_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserConfig>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let cfg = load_user_config(&state.config_dir, &uname, &secret).await;
    Ok(Json(cfg))
}

pub async fn save_config_handler(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(raw): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let revision_in_body = revision_key_present_in_body(&raw);
    let mut payload: UserConfig = serde_json::from_value(raw).map_err(|error| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": format!("配置 JSON 无效: {error}") })),
        )
    })?;
    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let _history_guard = config_history_lock(&state.config_dir, &uname).await;
    let previous = load_user_config(&state.config_dir, &uname, &secret).await;
    payload.subscription_token = previous.subscription_token.clone();
    payload.token_expires_at = previous.token_expires_at.clone();
    payload.share_token = previous.share_token.clone();
    payload.share_token_expires_at = previous.share_token_expires_at.clone();
    payload.alert_webhook_url = crate::engine::alerts::normalize_webhook_url(
        &payload.alert_webhook_url,
    )
    .map_err(|error| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({ "error": error })),
        )
    })?;
    let _ = validate_generated_config(
        &payload,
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
    enforce_config_revision_on_save(
        revision_in_body,
        payload.revision,
        parse_optional_config_revision(&headers),
        previous.revision,
    )?;
    payload.revision = next_config_revision(previous.revision)?;
    if serde_json::to_value(&previous).ok() != serde_json::to_value(&payload).ok() {
        save_config_history_snapshot(&state.config_dir, &uname, &secret, &previous)
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": e })),
                )
            })?;
    }

    save_user_config_to_disk(&state.config_dir, &uname, &payload)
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
        "⚙️ 配置保存发布",
        200,
        "保存并即刻热重载分流规则",
    )
    .await;

    // Clear fetcher cache for any modified sub URLs
    for sub in &payload.subscriptions {
        state.fetcher.clear_cache(Some(&sub.url)).await;
    }

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "配置保存成功",
        "revision": payload.revision
    })))
}

pub async fn get_config_history_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, _) = get_authenticated_user(&state, &headers).await?;
    let file = FilePath::new(&state.config_dir)
        .join("config_history")
        .join(format!("{}.json", uname.to_lowercase()));
    let entries: Vec<serde_json::Value> = match tokio::fs::read_to_string(file).await {
        Ok(text) => serde_json::from_str(&text).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("配置历史文件格式损坏: {}", e) })),
            )
        })?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("读取配置历史失败: {}", error) })),
            ))
        }
    };
    let history: Vec<serde_json::Value> = entries
        .iter()
        .rev()
        .filter_map(|entry| {
            entry
                .get("savedAt")
                .cloned()
                .map(|saved_at| serde_json::json!({ "savedAt": saved_at }))
        })
        .collect();
    Ok(Json(
        serde_json::json!({ "success": true, "history": history, "retention": 10 }),
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreConfigPayload {
    pub saved_at: String,
}

pub async fn restore_config_history_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<RestoreConfigPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let _history_guard = config_history_lock(&state.config_dir, &uname).await;
    let current = load_user_config(&state.config_dir, &uname, &secret).await;
    let file = FilePath::new(&state.config_dir)
        .join("config_history")
        .join(format!("{}.json", uname.to_lowercase()));
    let history_content = tokio::fs::read_to_string(&file).await.map_err(|error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("读取配置历史失败: {}", error) })),
        )
    })?;
    let entries: Vec<serde_json::Value> =
        serde_json::from_str(&history_content).map_err(|error| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("配置历史文件格式损坏: {}", error) })),
            )
        })?;
    let Some(index) = entries.iter().position(|entry| {
        entry.get("savedAt").and_then(|v| v.as_str()) == Some(payload.saved_at.as_str())
    }) else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "配置历史版本不存在" })),
        ));
    };
    let encrypted = entries[index]
        .get("config")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    let restored_value = crate::engine::crypto::decrypt_user_config_bundle(
        &encrypted,
        &secret,
        &uname.to_lowercase(),
    )
    .map_err(|e| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({ "error": format!("历史配置解密失败: {}", e) })),
        )
    })?;
    let restored: UserConfig = serde_json::from_value(restored_value).map_err(|e| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({ "error": format!("历史配置格式无效: {}", e) })),
        )
    })?;

    save_config_history_snapshot(&state.config_dir, &uname, &secret, &current)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;
    save_user_config_to_disk(&state.config_dir, &uname, &restored)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;
    let mut urls: Vec<&str> = current
        .subscriptions
        .iter()
        .map(|item| item.url.as_str())
        .collect();
    urls.extend(restored.subscriptions.iter().map(|item| item.url.as_str()));
    state.fetcher.clear_cache_urls(&urls).await;
    let mut updated_entries: Vec<serde_json::Value> = tokio::fs::read_to_string(&file)
        .await
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    if let Some(restored_index) = updated_entries.iter().position(|entry| {
        entry.get("savedAt").and_then(|value| value.as_str()) == Some(payload.saved_at.as_str())
    }) {
        updated_entries.remove(restored_index);
    }
    let updated_content = serde_json::to_vec_pretty(&updated_entries).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("序列化配置历史失败: {}", e) })),
        )
    })?;
    atomic_write_history_file(&file, &updated_content)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("更新配置历史失败: {}", e) })),
            )
        })?;
    Ok(Json(
        serde_json::json!({ "success": true, "message": "配置已回滚", "config": restored }),
    ))
}

pub async fn validate_config_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<UserConfig>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let saved_cfg = load_user_config(&state.config_dir, &uname, &secret).await;
    let mut candidate = payload;
    // Preserve server-managed token fields; validation must not become a token update path.
    candidate.subscription_token = saved_cfg.subscription_token;
    candidate.token_expires_at = saved_cfg.token_expires_at;
    candidate.share_token = saved_cfg.share_token;
    candidate.share_token_expires_at = saved_cfg.share_token_expires_at;

    let (yaml, duplicate_audit) = validate_generated_config(
        &candidate,
        &state.fetcher,
        Some(std::path::Path::new(&state.config_dir)),
    )
    .await
    .map_err(|e| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({ "error": e })),
        )
    })?;
    let proxies = yaml
        .get("proxies")
        .and_then(serde_yaml::Value::as_sequence)
        .cloned()
        .unwrap_or_default();
    let proxy_count = proxies.len();
    let proxy_total = proxies
        .iter()
        .filter(|proxy| {
            proxy
                .get("name")
                .and_then(serde_yaml::Value::as_str)
                .is_some_and(|name| {
                    !name.starts_with("📊") && !name.starts_with("📅") && !name.starts_with("⏰")
                })
        })
        .count();
    let group_count = yaml
        .get("proxy-groups")
        .and_then(serde_yaml::Value::as_sequence)
        .map_or(0, Vec::len);
    let rule_count = yaml
        .get("rules")
        .and_then(serde_yaml::Value::as_sequence)
        .map_or(0, Vec::len);
    let (policy_groups, region_groups) = summarize_proxy_groups(&yaml);
    let enabled_subscriptions = candidate
        .subscriptions
        .iter()
        .filter(|s| s.enabled && !s.url.trim().is_empty())
        .count();
    let mut warnings = if enabled_subscriptions == 0 {
        vec!["没有启用的订阅源；生成结果将不包含上游节点。".to_string()]
    } else if proxy_total == 0 {
        vec!["启用的订阅源未提供有效节点，请检查订阅地址及刷新状态。".to_string()]
    } else {
        Vec::<String>::new()
    };
    let rule_conflicts = detect_custom_rule_conflicts(&candidate);
    for hint in rule_conflicts
        .iter()
        .filter(|hint| hint.severity == "error" || hint.severity == "warn")
        .take(5)
    {
        warnings.push(hint.message.clone());
    }

    Ok(Json(serde_json::json!({
        "success": true,
        "valid": true,
        "summary": {
            "enabledSubscriptions": enabled_subscriptions,
            "nodes": proxy_total,
            "proxyEntries": proxy_count,
            "proxyGroups": group_count,
            "proxyGroupNames": policy_groups,
            "regionGroups": region_groups,
            "rules": rule_count
        },
        "warnings": warnings,
        "ruleConflicts": rule_conflicts,
        "duplicateAudit": duplicate_audit
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RulesPreviewPayload {
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub config: Option<UserConfig>,
}

fn rules_cache_dir(config_dir: &str) -> std::path::PathBuf {
    FilePath::new(config_dir).join("cache")
}

/// POST /api/rules/preview — rule-hit sandbox + custom vs GEOSITE conflict hints.
pub async fn rules_preview_handler(
    State(state): State<AppState>,
    Json(payload): Json<RulesPreviewPayload>,
) -> Json<serde_json::Value> {
    let config = payload.config.unwrap_or_default();
    let cache_dir = rules_cache_dir(&state.config_dir);
    let geosite_db = ensure_geosite_db(&cache_dir, true).await;
    let geosite_loaded = geosite_db.is_some();
    let geosite_path = geosite::geosite_path(&cache_dir);
    let hit = preview_rule_hit_with_geosite(&config, &payload.query, geosite_db.as_deref());
    let conflicts = detect_custom_rule_conflicts(&config);
    Json(serde_json::json!({
        "success": true,
        "hit": hit,
        "conflicts": conflicts,
        "geositeLoaded": geosite_loaded,
        "geositeCachePath": geosite_path.to_string_lossy(),
    }))
}

/// POST /api/rules/builtin — read-only built-in rule metadata for the panel.
pub async fn rules_builtin_handler(
    Json(payload): Json<RulesPreviewPayload>,
) -> Json<serde_json::Value> {
    let config = payload.config.unwrap_or_default();
    let view = builtin_rules_view(&config);
    Json(serde_json::json!({
        "success": true,
        "builtin": view,
    }))
}

/// POST /api/rules/geosite/refresh — re-download geosite.dat into cache.
pub async fn rules_geosite_refresh_handler(
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    let cache_dir = rules_cache_dir(&state.config_dir);
    match geosite::refresh_geosite_db(&cache_dir).await {
        Ok(db) => Json(serde_json::json!({
            "success": true,
            "categories": db.categories.len(),
            "path": geosite::geosite_path(&cache_dir).to_string_lossy(),
        })),
        Err(err) => Json(serde_json::json!({
            "success": false,
            "error": err,
        })),
    }
}

pub async fn purge_config_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let current = load_user_config(&state.config_dir, &uname, &secret).await;
    if let Some(expected) = parse_optional_config_revision(&headers) {
        ensure_config_revision_match(expected, current.revision)?;
    }

    let history_file = FilePath::new(&state.config_dir)
        .join("config_history")
        .join(format!("{}.json", uname.to_lowercase()));
    let _ = tokio::fs::remove_file(history_file).await;
    let cfg_file =
        FilePath::new(&state.config_dir).join(format!("user_{}.json", uname.to_lowercase()));
    let _ = tokio::fs::remove_file(cfg_file).await;

    let configs_file = FilePath::new(&state.config_dir)
        .join("configs")
        .join(format!("{uname}.json"));
    let _ = tokio::fs::remove_file(configs_file).await;

    Ok(Json(
        serde_json::json!({ "success": true, "message": "云端配置数据已彻底物理抹除！" }),
    ))
}

// ── Node Renaming Preview & Health Checks ─────────────────────────────────────

#[derive(Deserialize)]
pub struct PreviewRenamePayload {
    #[serde(default, alias = "sampleNodes")]
    pub sample_nodes: Vec<serde_json::Value>,
    #[serde(default, alias = "sampleNames")]
    pub sample_names: Vec<String>,
    #[serde(default, alias = "sampleServers")]
    pub sample_servers: Vec<String>,
    #[serde(default = "default_true", alias = "enableAutoFlags")]
    pub enable_auto_flags: bool,
    #[serde(default = "default_true", alias = "enableCleanAdAndRate")]
    pub enable_clean_ad_and_rate: bool,
    #[serde(default = "default_true", alias = "enableGeoIpLookup")]
    pub enable_geo_ip_lookup: bool,
    #[serde(default, alias = "customRenameRules")]
    pub custom_rename_rules: Vec<crate::models::CustomRenameRule>,
    #[serde(default, alias = "defaultRegion")]
    pub default_region: String,
}

fn default_true() -> bool {
    true
}

pub async fn preview_rename_handler(
    State(state): State<AppState>,
    Json(payload): Json<PreviewRenamePayload>,
) -> Json<serde_json::Value> {
    let mut samples: Vec<(String, String)> = Vec::new();
    if !payload.sample_names.is_empty() {
        for (idx, name) in payload.sample_names.iter().enumerate() {
            let server = payload.sample_servers.get(idx).cloned().unwrap_or_default();
            samples.push((name.clone(), server));
        }
    } else {
        for node in &payload.sample_nodes {
            let name = node
                .get("name")
                .and_then(|s| s.as_str())
                .unwrap_or_default()
                .to_string();
            if name.is_empty() {
                continue;
            }
            let server = node
                .get("server")
                .and_then(|s| s.as_str())
                .unwrap_or_default()
                .to_string();
            samples.push((name, server));
        }
    }

    let geoip_map = crate::engine::geoip::resolve_server_countries(
        Some(std::path::Path::new(&state.config_dir)),
        samples.iter().map(|(_, server)| server.clone()),
        payload.enable_geo_ip_lookup,
    )
    .await;

    let mut results = Vec::new();
    for (name, server) in samples {
        let geoip_country = geoip_map.get(&server).map(|s| s.as_str());
        let formatted = format_node_name(
            &name,
            &server,
            payload.enable_auto_flags,
            payload.enable_clean_ad_and_rate,
            &payload.custom_rename_rules,
            if payload.default_region.is_empty() {
                None
            } else {
                Some(&payload.default_region)
            },
            geoip_country,
        );
        results.push(serde_json::json!({
            "original": name,
            "server": server,
            "formatted": formatted
        }));
    }

    Json(serde_json::json!({ "success": true, "results": results }))
}

#[derive(Deserialize)]
pub struct HealthTestPayload {
    #[serde(default = "default_timeout", alias = "timeoutMs")]
    pub timeout_ms: u64,
    #[serde(default, alias = "forceRefresh")]
    pub force_refresh: bool,
    #[serde(default, alias = "probeLayer")]
    pub probe_layer: Option<String>,
    #[serde(default, alias = "probeUrl")]
    pub probe_url: Option<String>,
}

fn default_timeout() -> u64 {
    2000
}

pub async fn nodes_health_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<HealthTestPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    use futures::stream::StreamExt;

    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let cfg = load_user_config(&state.config_dir, &uname, &secret).await;
    let enabled_subs: Vec<(usize, crate::models::SubscriptionItem)> = cfg
        .subscriptions
        .iter()
        .cloned()
        .enumerate()
        .filter(|(_, sub)| sub.enabled && !sub.url.is_empty())
        .collect();
    let fetcher = state.fetcher.clone();
    let mut fetched = futures::stream::iter(enabled_subs.into_iter().map(|(index, sub)| {
        let fetcher = fetcher.clone();
        async move {
            let prefix = sub.prefix.as_deref().unwrap_or(&sub.name);
            let result = fetcher.fetch(&sub.url, prefix, payload.force_refresh).await;
            (index, sub, result)
        }
    }))
    .buffer_unordered(4)
    .collect::<Vec<_>>()
    .await;
    fetched.sort_by_key(|(index, _, _)| *index);

    let mut all_proxies = Vec::new();
    let mut proxy_sources = Vec::new();
    let mut source_results = Vec::new();
    let mut source_result_indexes = HashMap::new();
    for (source_index, sub, result) in fetched {
        let mut source_error = None;
        let mut source_status = "online";
        let start = all_proxies.len();
        match result {
            Ok(result) => {
                all_proxies.extend(result.nodes);
                if let Some(error) = result.refresh_error {
                    source_status = "stale";
                    source_error = Some(error);
                }
            }
            Err(error) => {
                source_status = "error";
                source_error = Some(error);
            }
        }
        let end = all_proxies.len();
        proxy_sources.extend(std::iter::repeat_n(source_index, end - start));
        source_result_indexes.insert(source_index, source_results.len());
        source_results.push(serde_json::json!({
            "subscriptionId": sub.id,
            "name": sub.name,
            "status": source_status,
            "nodesCount": end - start,
            "error": source_error,
            "aliveCount": 0,
            "deadCount": 0,
            "skippedCount": end - start,
            "avgLatency": 0
        }));
    }

    let timeout_ms = payload.timeout_ms.clamp(250, 10_000);
    let mut probe_config = cfg.clone();
    if let Some(layer) = payload.probe_layer.as_deref() {
        probe_config.health_probe_layer = layer.to_string();
    }
    if let Some(url) = payload.probe_url.as_deref() {
        probe_config.url_test_url = url.to_string();
    }
    let layer = if probe_config.probe_layer_is_http() {
        crate::engine::aggregator::ProbeLayer::Http
    } else {
        crate::engine::aggregator::ProbeLayer::Tcp
    };
    let profile = probe_config.url_test_profile();
    let results = crate::engine::aggregator::batch_test_proxies_health_layered(
        &all_proxies,
        timeout_ms,
        layer,
        &profile,
    )
    .await;
    state
        .fetcher
        .update_latency_scores(&all_proxies, &results)
        .await;
    let mut source_stats: HashMap<usize, (usize, usize, u64, usize)> = HashMap::new();
    for result in &results {
        let Some(source_index) = proxy_sources.get(result.proxy_index).copied() else {
            continue;
        };
        let stats = source_stats.entry(source_index).or_default();
        stats.3 += 1;
        if result.alive {
            stats.0 += 1;
            stats.2 = stats.2.saturating_add(result.latency);
        } else {
            stats.1 += 1;
        }
    }
    for (source_index, stats) in source_stats {
        if let Some(source) = source_result_indexes
            .get(&source_index)
            .and_then(|index| source_results.get_mut(*index))
        {
            let total_nodes = source
                .get("nodesCount")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0) as usize;
            if let Some(object) = source.as_object_mut() {
                object.insert("aliveCount".into(), serde_json::json!(stats.0));
                object.insert("deadCount".into(), serde_json::json!(stats.1));
                object.insert(
                    "avgLatency".into(),
                    serde_json::json!(if stats.3 == 0 {
                        0
                    } else {
                        stats.2 / stats.3 as u64
                    }),
                );
                object.insert(
                    "skippedCount".into(),
                    serde_json::json!(total_nodes.saturating_sub(stats.3)),
                );
            }
        }
    }

    let alive_count = results.iter().filter(|r| r.tcp_alive).count();
    let dead_count = results.len().saturating_sub(alive_count);
    let usable_count = results.iter().filter(|r| r.usable == Some(true)).count();
    let unusable_count = results.iter().filter(|r| r.usable == Some(false)).count();
    let client_only_count = results
        .iter()
        .filter(|r| r.usability == "client-only" || r.usability == "not-tested")
        .count();
    let average_latency = if alive_count == 0 {
        0
    } else {
        results
            .iter()
            .filter(|r| r.alive)
            .map(|r| r.latency)
            .sum::<u64>()
            / alive_count as u64
    };
    let tested_at = chrono::Utc::now().to_rfc3339();

    Ok(Json(serde_json::json!({
        "success": true,
        "testedAt": tested_at,
        "testMethod": if layer == crate::engine::aggregator::ProbeLayer::Http {
            "TCP port, then an HTTP/SOCKS tunnel to the probe URL when the node type supports it"
        } else {
            "TCP connect to proxy server (not end-to-end proxy latency)"
        },
        "probeLayer": if layer == crate::engine::aggregator::ProbeLayer::Http { "http" } else { "tcp" },
        "probeUrl": profile.url,
        "usableCount": usable_count,
        "unusableCount": unusable_count,
        "clientOnlyCount": client_only_count,
        "total": results.len(),
        "totalNodes": results.len(),
        "aliveCount": alive_count,
        "deadCount": dead_count,
        "avgLatency": average_latency,
        "subscriptionResults": source_results,
        "results": results.clone(),
        "proxies": results
    })))
}

// ── Multi-Path User Config Loader ─────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::config_access_logs::AccessLogEntry;
    use crate::api::config_subscriptions::auto_refresh_interval_seconds;
    use crate::models::User;

    #[test]
    fn omitted_revision_does_not_enforce_conflict_when_stored_revision_is_nonzero() {
        enforce_config_revision_on_save(false, 0, None, 5)
            .expect("legacy clients without revision field");
    }

    #[test]
    fn explicit_body_revision_must_match_current() {
        assert!(enforce_config_revision_on_save(true, 0, None, 5).is_err());
        enforce_config_revision_on_save(true, 5, None, 5).expect("matching revision");
    }

    #[test]
    fn header_revision_is_optional_but_enforced_when_present() {
        enforce_config_revision_on_save(false, 0, Some(3), 3).expect("header only");
        assert!(enforce_config_revision_on_save(false, 0, Some(2), 3).is_err());
    }

    #[test]
    fn revision_key_detection_requires_explicit_json_field() {
        assert!(!revision_key_present_in_body(
            &serde_json::json!({ "mode": "gui" })
        ));
        assert!(revision_key_present_in_body(
            &serde_json::json!({ "revision": 0 })
        ));
    }

    #[test]
    fn new_configs_default_to_exact_duplicate_removal_but_explicit_opt_out_is_kept() {
        assert!(UserConfig::default().deduplicate_nodes);
        let missing = serde_json::from_value::<UserConfig>(serde_json::json!({})).unwrap();
        assert!(missing.deduplicate_nodes);
        let opted_out =
            serde_json::from_value::<UserConfig>(serde_json::json!({ "deduplicateNodes": false }))
                .unwrap();
        assert!(!opted_out.deduplicate_nodes);
        assert_eq!(missing.quota_alert_percent, 80);
        assert_eq!(missing.expire_alert_days, 7);
        let custom = serde_json::from_value::<UserConfig>(
            serde_json::json!({ "quotaAlertPercent": 90, "expireAlertDays": 3 }),
        )
        .unwrap();
        assert_eq!(custom.quota_alert_percent, 90);
        assert_eq!(custom.expire_alert_days, 3);
    }

    #[test]
    fn auto_refresh_interval_is_bounded_and_zero_disables_it() {
        assert_eq!(auto_refresh_interval_seconds(0), None);
        assert_eq!(auto_refresh_interval_seconds(30), Some(1800));
        assert_eq!(auto_refresh_interval_seconds(60), Some(3600));
        assert_eq!(auto_refresh_interval_seconds(u32::MAX), Some(86400));
    }

    #[tokio::test]
    async fn generated_default_config_passes_yaml_and_rule_reference_validation() {
        let fetcher = crate::engine::fetcher::SubscriptionFetcher::new();
        let (yaml, duplicate_audit) =
            validate_generated_config(&UserConfig::default(), &fetcher, None)
                .await
                .expect("default generated config should be structurally valid");
        assert_eq!(duplicate_audit.exact_duplicate_count, 0);
        assert!(yaml
            .get("proxy-groups")
            .and_then(serde_yaml::Value::as_sequence)
            .is_some());
        assert!(yaml
            .get("rules")
            .and_then(serde_yaml::Value::as_sequence)
            .is_some());
        let (policy_groups, region_groups) = summarize_proxy_groups(&yaml);
        assert!(policy_groups.iter().any(|name| name == "🚀 节点选择"));
        assert!(region_groups.is_empty());
    }

    #[test]
    fn summarize_proxy_groups_splits_region_groups_and_skips_hidden() {
        let yaml: serde_yaml::Value = serde_yaml::from_str(
            r#"
proxy-groups:
  - name: "🚀 节点选择"
    type: select
  - name: "⚡ 自动优选 · 自动切换"
    type: url-test
    hidden: true
  - name: "[内置] 香港 · 自动切换"
    type: url-test
    hidden: true
  - name: "🇭🇰 香港 · 自动切换"
    type: url-test
  - name: "🌐 未识别 · 自动切换"
    type: url-test
"#,
        )
        .unwrap();
        let (policy_groups, region_groups) = summarize_proxy_groups(&yaml);
        assert_eq!(policy_groups, vec!["🚀 节点选择".to_string()]);
        assert_eq!(
            region_groups,
            vec![
                "🇭🇰 香港 · 自动切换".to_string(),
                "🌐 未识别 · 自动切换".to_string()
            ]
        );
    }

    #[tokio::test]
    async fn config_history_retains_only_ten_encrypted_versions() {
        let temp_dir =
            std::env::temp_dir().join(format!("subhub_test_history_{}", rand::random::<u64>()));
        tokio::fs::create_dir_all(&temp_dir).await.unwrap();
        let config_dir = temp_dir.to_str().unwrap();
        let config = UserConfig::default();
        for _ in 0..12 {
            save_config_history_snapshot(config_dir, "admin", "test-secret", &config)
                .await
                .unwrap();
        }
        let content = tokio::fs::read_to_string(temp_dir.join("config_history/admin.json"))
            .await
            .unwrap();
        let entries: Vec<serde_json::Value> = serde_json::from_str(&content).unwrap();
        assert_eq!(entries.len(), 10);
        assert_eq!(entries[0]["config"]["_encrypted"], true);
        let _ = tokio::fs::remove_dir_all(temp_dir).await;
    }

    #[tokio::test]
    async fn concurrent_access_log_writes_preserve_all_recent_entries() {
        let temp_dir =
            std::env::temp_dir().join(format!("subhub_test_logs_{}", rand::random::<u64>()));
        tokio::fs::create_dir_all(&temp_dir).await.unwrap();
        let config_dir = temp_dir.to_str().unwrap().to_string();
        let tasks = (0..32).map(|index| {
            let config_dir = config_dir.clone();
            tokio::spawn(async move {
                record_access_log(
                    &config_dir,
                    "admin",
                    "127.0.0.1",
                    "test",
                    "test",
                    200,
                    &format!("entry-{index}"),
                )
                .await;
            })
        });
        for result in futures::future::join_all(tasks).await {
            result.unwrap();
        }
        let content = tokio::fs::read_to_string(temp_dir.join("access_logs.json"))
            .await
            .unwrap();
        let logs: std::collections::HashMap<String, Vec<AccessLogEntry>> =
            serde_json::from_str(&content).unwrap();
        assert_eq!(logs.get("admin").map(Vec::len), Some(32));
        let _ = tokio::fs::remove_dir_all(temp_dir).await;
    }

    #[tokio::test]
    async fn config_persistence_refuses_plaintext_without_user_key() {
        let temp_dir =
            std::env::temp_dir().join(format!("subhub_test_no_key_{}", rand::random::<u64>()));
        tokio::fs::create_dir_all(&temp_dir).await.unwrap();
        let result = crate::api::auth_handlers::save_user_config_to_disk(
            temp_dir.to_str().unwrap(),
            "admin",
            &UserConfig::default(),
        )
        .await;
        assert!(result.is_err());
        assert!(!temp_dir.join("user_admin.json").exists());
        let _ = tokio::fs::remove_dir_all(temp_dir).await;
    }

    #[tokio::test]
    async fn test_user_config_isolation() {
        let temp_dir =
            std::env::temp_dir().join(format!("subhub_test_isolation_{}", rand::random::<u64>()));
        let _ = tokio::fs::create_dir_all(&temp_dir).await;
        let config_dir_str = temp_dir.to_str().unwrap();
        let test_users = vec![
            User {
                username: "admin".into(),
                password_hash: "admin_hash".into(),
                role: "admin".into(),
                created_at: None,
                disabled: Some(false),
                disabled_until: None,
                disabled_reason: None,
            },
            User {
                username: "test".into(),
                password_hash: "test_hash".into(),
                role: "user".into(),
                created_at: None,
                disabled: Some(false),
                disabled_until: None,
                disabled_reason: None,
            },
        ];
        tokio::fs::write(
            temp_dir.join("users.json"),
            serde_json::to_vec(&test_users).unwrap(),
        )
        .await
        .unwrap();

        // 1. Create admin config with 1 subscription
        let mut admin_cfg = UserConfig::default();
        admin_cfg
            .subscriptions
            .push(crate::models::SubscriptionItem {
                id: "sub-1".into(),
                name: "Admin Sub".into(),
                url: "https://example.com/admin.yaml".into(),
                prefix: None,
                default_region: None,
                custom_expire: None,
                enabled: true,
                auto_refresh_interval: 60,
                status: None,
                error: None,
                nodes_count: None,
                source_type: None,
                user_info: None,
                updated_at: None,
                import_dropped: None,
                import_notes: Vec::new(),
            });
        crate::api::auth_handlers::save_user_config_to_disk(config_dir_str, "admin", &admin_cfg)
            .await
            .expect("admin config save should succeed");
        let persisted = tokio::fs::read(temp_dir.join("user_admin.json"))
            .await
            .unwrap();
        let persisted: serde_json::Value = serde_json::from_slice(&persisted).unwrap();
        assert_eq!(
            persisted
                .get("_encrypted")
                .and_then(serde_json::Value::as_bool),
            Some(true)
        );

        // 2. Load config for non-admin user 'test'
        let test_cfg = load_user_config(config_dir_str, "test", "test_hash").await;

        // 3. Verify 'test' user gets 0 subscriptions (isolated from admin)
        assert_eq!(
            test_cfg.subscriptions.len(),
            0,
            "Non-admin user 'test' must not inherit admin subscriptions"
        );

        // 4. Clean up
        let _ = tokio::fs::remove_dir_all(temp_dir).await;
    }

    #[tokio::test]
    async fn test_auto_heal_contaminated_user_config() {
        let temp_dir =
            std::env::temp_dir().join(format!("subhub_test_heal_{}", rand::random::<u64>()));
        let _ = tokio::fs::create_dir_all(&temp_dir).await;
        let config_dir_str = temp_dir.to_str().unwrap();
        let test_users = vec![
            User {
                username: "admin".into(),
                password_hash: "admin_hash".into(),
                role: "admin".into(),
                created_at: None,
                disabled: Some(false),
                disabled_until: None,
                disabled_reason: None,
            },
            User {
                username: "test".into(),
                password_hash: "test_hash".into(),
                role: "user".into(),
                created_at: None,
                disabled: Some(false),
                disabled_until: None,
                disabled_reason: None,
            },
        ];
        tokio::fs::write(
            temp_dir.join("users.json"),
            serde_json::to_vec(&test_users).unwrap(),
        )
        .await
        .unwrap();

        // 1. Create admin config with token
        let mut admin_cfg = UserConfig::default();
        admin_cfg.subscription_token = "rulehub_admin_secret_token_123".into();
        admin_cfg
            .subscriptions
            .push(crate::models::SubscriptionItem {
                id: "sub-1".into(),
                name: "Admin Sub".into(),
                url: "https://example.com/admin.yaml".into(),
                prefix: None,
                default_region: None,
                custom_expire: None,
                enabled: true,
                auto_refresh_interval: 60,
                status: None,
                error: None,
                nodes_count: None,
                source_type: None,
                user_info: None,
                updated_at: None,
                import_dropped: None,
                import_notes: Vec::new(),
            });
        crate::api::auth_handlers::save_user_config_to_disk(config_dir_str, "admin", &admin_cfg)
            .await
            .expect("admin config save should succeed");
        tokio::fs::write(
            temp_dir.join("user_admin.json"),
            serde_json::to_vec(&admin_cfg).unwrap(),
        )
        .await
        .unwrap();

        // 2. Simulate historical bug where 'test' user file was written with admin's contaminated copy
        let contaminated_test_cfg = admin_cfg.clone();
        crate::api::auth_handlers::save_user_config_to_disk(
            config_dir_str,
            "test",
            &contaminated_test_cfg,
        )
        .await
        .expect("test config save should succeed");

        // 3. Load config for 'test' -> auto-healer must detect token match and reset to clean 0 subscriptions
        let healed_cfg = load_user_config(config_dir_str, "test", "test_hash").await;

        // 4. Verify healed config is clean and has 0 subscriptions and new unique token
        assert_eq!(
            healed_cfg.subscriptions.len(),
            0,
            "Contaminated user config must be auto-healed to 0 subscriptions"
        );
        assert_ne!(
            healed_cfg.subscription_token, "rulehub_admin_secret_token_123",
            "Healed config must generate a new unique token"
        );

        // 5. Clean up
        let _ = tokio::fs::remove_dir_all(temp_dir).await;
    }
}
