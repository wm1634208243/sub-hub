use crate::api::auth_handlers::{save_user_config_to_disk, save_users_to_disk, AppState};
use crate::engine::compiler::compile_config_to_js;
use crate::engine::crypto::decrypt_user_config_bundle;
use crate::engine::renamer::format_node_name;
use crate::engine::ruleset::{detect_custom_rule_conflicts, preview_rule_hit};
use crate::models::{User, UserConfig};
use axum::extract::ConnectInfo;
use axum::{
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::path::Path as FilePath;

lazy_static::lazy_static! {
    static ref ACCESS_LOG_LOCKS: tokio::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<tokio::sync::Mutex<()>>>> = tokio::sync::Mutex::new(std::collections::HashMap::new());
    static ref CONFIG_HISTORY_LOCKS: tokio::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<tokio::sync::Mutex<()>>>> = tokio::sync::Mutex::new(std::collections::HashMap::new());
}

// ── Auth helper ──────────────────────────────────────────────────────────────

async fn get_authenticated_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(String, String), (StatusCode, Json<serde_json::Value>)> {
    let auth_header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let token = auth_header
        .strip_prefix("Bearer ")
        .unwrap_or_default()
        .trim();

    let sessions = state.sessions.read().await;
    let session = sessions.get(token).ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "未登录或会话已过期" })),
        )
    })?;

    let now = chrono::Utc::now().timestamp() as u64;
    if now > session.expires_at {
        drop(sessions);
        let mut write_sessions = state.sessions.write().await;
        write_sessions.remove(token);
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "会话已过期，请重新登录" })),
        ));
    }
    let uname = session.username.clone();
    drop(sessions);

    let users = state.users.read().await;
    let user_secret = users
        .iter()
        .find(|u| u.username.to_lowercase() == uname.to_lowercase())
        .map(|u| u.password_hash.clone())
        .unwrap_or_else(|| "subhub_master_secret_fallback_v1".to_string());

    Ok((uname, user_secret))
}

// ── Config Handlers ──────────────────────────────────────────────────────────
// 配置历史仅保存加密快照，并限制为最近 10 个版本。
async fn save_config_history_snapshot(
    config_dir: &str,
    username: &str,
    secret: &str,
    config: &UserConfig,
) -> Result<(), String> {
    let history_dir = FilePath::new(config_dir).join("config_history");
    tokio::fs::create_dir_all(&history_dir)
        .await
        .map_err(|e| format!("创建配置历史目录失败: {}", e))?;
    let file = history_dir.join(format!("{}.json", username.to_lowercase()));
    let existing = match tokio::fs::read_to_string(&file).await {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "[]".to_string(),
        Err(error) => return Err(format!("读取配置历史失败: {}", error)),
    };
    let mut entries: Vec<serde_json::Value> =
        serde_json::from_str(&existing).map_err(|e| format!("配置历史文件格式损坏: {}", e))?;
    let config_value =
        serde_json::to_value(config).map_err(|e| format!("序列化配置历史失败: {}", e))?;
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
        serde_json::to_vec_pretty(&entries).map_err(|e| format!("序列化配置历史失败: {}", e))?;
    atomic_write_history_file(&file, &content)
        .await
        .map_err(|e| format!("保存配置历史失败: {}", e))
}

async fn config_history_lock(config_dir: &str, username: &str) -> tokio::sync::OwnedMutexGuard<()> {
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
    Json(mut payload): Json<UserConfig>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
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

    Ok(Json(
        serde_json::json!({ "success": true, "message": "配置保存成功" }),
    ))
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

async fn validate_generated_config(
    config: &UserConfig,
    fetcher: &crate::engine::fetcher::SubscriptionFetcher,
    cache_dir: Option<&std::path::Path>,
) -> Result<(serde_yaml::Value, crate::engine::aggregator::DuplicateAudit), String> {
    let mut preview_config = config.clone();
    preview_config.enable_dead_node_filter = false;
    preview_config.enable_latency_sort = false;
    let aggregated = crate::engine::aggregator::aggregate_clash_yaml_with_cache(
        &preview_config,
        fetcher,
        cache_dir,
    )
    .await?;
    let yaml: serde_yaml::Value = serde_yaml::from_str(&aggregated.yaml)
        .map_err(|e| format!("生成配置 YAML 校验失败: {}", e))?;
    let groups = yaml
        .get("proxy-groups")
        .and_then(serde_yaml::Value::as_sequence)
        .ok_or_else(|| "生成配置缺少 proxy-groups 列表".to_string())?;
    let mut valid_targets = std::collections::HashSet::from([
        "DIRECT".to_string(),
        "REJECT".to_string(),
        "GLOBAL".to_string(),
    ]);
    let mut group_names = std::collections::HashSet::new();
    for group in groups {
        if let Some(name) = group.get("name").and_then(serde_yaml::Value::as_str) {
            if !group_names.insert(name.to_string()) {
                return Err(format!("策略组名称重复：{}", name));
            }
            valid_targets.insert(name.to_string());
        }
    }
    if let Some(proxies) = yaml.get("proxies").and_then(serde_yaml::Value::as_sequence) {
        for proxy in proxies {
            if let Some(name) = proxy.get("name").and_then(serde_yaml::Value::as_str) {
                valid_targets.insert(name.to_string());
            }
        }
    }
    for group in groups {
        if let Some(members) = group
            .get("proxies")
            .and_then(serde_yaml::Value::as_sequence)
        {
            for member in members {
                let Some(target) = member.as_str() else {
                    return Err("策略组包含无效的代理引用".into());
                };
                if !valid_targets.contains(target) {
                    return Err(format!("策略组引用了不存在的节点或策略组：{}", target));
                }
            }
        }
    }
    let rules = yaml
        .get("rules")
        .and_then(serde_yaml::Value::as_sequence)
        .ok_or_else(|| "生成配置缺少 rules 列表".to_string())?;
    for (index, rule) in rules.iter().enumerate() {
        let Some(rule) = rule.as_str() else {
            return Err(format!("第 {} 条规则不是字符串", index + 1));
        };
        let fields: Vec<&str> = rule.rsplit(',').map(str::trim).collect();
        let modifier_count = fields
            .iter()
            .take_while(|field| {
                matches!(**field, "no-resolve" | "src" | "dst" | "extended-matching")
            })
            .count();
        let Some(target) = fields.get(modifier_count).copied() else {
            return Err(format!("第 {} 条规则格式无效", index + 1));
        };
        if !valid_targets.contains(target) {
            return Err(format!(
                "第 {} 条规则引用了不存在的策略组：{}",
                index + 1,
                target
            ));
        }
    }
    Ok((yaml, aggregated.duplicate_audit))
}

/// Split generated proxy groups into the groups a client lists and the
/// per-country auto groups. Hidden url-test groups stay out of the policy list.
fn summarize_proxy_groups(yaml: &serde_yaml::Value) -> (Vec<String>, Vec<String>) {
    let mut policy_groups = Vec::new();
    let mut region_groups = Vec::new();
    let Some(groups) = yaml
        .get("proxy-groups")
        .and_then(|value| value.as_sequence())
    else {
        return (policy_groups, region_groups);
    };
    for group in groups {
        let Some(name) = group.get("name").and_then(|value| value.as_str()) else {
            continue;
        };
        let hidden = group
            .get("hidden")
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        let is_region = name.contains("· 自动切换") && !name.starts_with('⚡');
        if is_region {
            region_groups.push(name.to_string());
        }
        if !hidden && !is_region {
            policy_groups.push(name.to_string());
        }
    }
    (policy_groups, region_groups)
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
                .map_or(false, |name| {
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

/// POST /api/rules/preview — rule-hit sandbox + custom vs GEOSITE conflict hints.
pub async fn rules_preview_handler(
    Json(payload): Json<RulesPreviewPayload>,
) -> Json<serde_json::Value> {
    let config = payload.config.unwrap_or_default();
    let hit = preview_rule_hit(&config, &payload.query);
    let conflicts = detect_custom_rule_conflicts(&config);
    Json(serde_json::json!({
        "success": true,
        "hit": hit,
        "conflicts": conflicts
    }))
}

pub async fn purge_config_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, _) = get_authenticated_user(&state, &headers).await?;

    let history_file = FilePath::new(&state.config_dir)
        .join("config_history")
        .join(format!("{}.json", uname.to_lowercase()));
    let _ = tokio::fs::remove_file(history_file).await;
    let cfg_file =
        FilePath::new(&state.config_dir).join(format!("user_{}.json", uname.to_lowercase()));
    let _ = tokio::fs::remove_file(cfg_file).await;

    let configs_file = FilePath::new(&state.config_dir)
        .join("configs")
        .join(format!("{}.json", uname));
    let _ = tokio::fs::remove_file(configs_file).await;

    Ok(Json(
        serde_json::json!({ "success": true, "message": "云端配置数据已彻底物理抹除！" }),
    ))
}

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

// ── Subscription Node Inspection & Refresh ────────────────────────────────────

pub async fn inspect_nodes_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(sub_id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, secret) = get_authenticated_user(&state, &headers).await?;

    let mut cfg = load_user_config(&state.config_dir, &uname, &secret).await;
    let sub = cfg
        .subscriptions
        .iter_mut()
        .find(|s| s.id == sub_id)
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "订阅源不存在" })),
            )
        })?;

    let prefix = sub
        .prefix
        .as_deref()
        .or(Some(&sub.name))
        .unwrap_or_default();
    let res = state
        .fetcher
        .fetch(&sub.url, prefix, true)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    let geoip_map = crate::engine::geoip::resolve_server_countries(
        Some(std::path::Path::new(&state.config_dir)),
        res.nodes.iter().map(|n| n.server.clone()),
        cfg.enable_geo_ip_lookup,
    )
    .await;

    let mut nodes_json = Vec::new();
    for node in &res.nodes {
        let geoip_country = geoip_map.get(&node.server).map(|s| s.as_str());
        let formatted = crate::engine::renamer::format_node_name(
            &node.name,
            &node.server,
            cfg.enable_auto_flags,
            cfg.enable_clean_ad_and_rate,
            &cfg.custom_rename_rules,
            sub.default_region.as_deref(),
            geoip_country,
        );
        let region = crate::engine::renamer::detect_node_primary_region(
            &formatted,
            &node.server,
            sub.default_region.as_deref(),
            geoip_country,
        );
        let (country_code, country_name, country_flag) = match region {
            Some(r) => (r.code.to_string(), r.name.to_string(), r.flag.to_string()),
            None => (
                crate::engine::renamer::OTHER_REGION.code.into(),
                crate::engine::renamer::OTHER_REGION.name.into(),
                crate::engine::renamer::OTHER_REGION.flag.into(),
            ),
        };

        nodes_json.push(serde_json::json!({
            "name": formatted,
            "type": node.node_type.to_uppercase(),
            "server": node.server,
            "port": node.port,
            "countryCode": country_code,
            "countryName": country_name,
            "countryFlag": country_flag,
            "rawName": node.raw_name.clone().unwrap_or_else(|| node.name.clone())
        }));
    }

    sub.nodes_count = Some(nodes_json.len());
    sub.user_info = res.user_info.clone();
    sub.source_type = Some(res.source_type.clone());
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
        "nodesCount": nodes_json.len(),
        "nodes": nodes_json,
        "sourceType": res.source_type,
        "userInfo": res.user_info
    })))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RefreshSubscriptionsPayload {
    pub subscription_id: Option<String>,
}

async fn remember_fetched_subscription(
    state: &AppState,
    username: &str,
    subscription_id: &str,
    fetched: &crate::engine::FetchResult,
) {
    let secret = {
        let users = state.users.read().await;
        match users
            .iter()
            .find(|user| user.username.eq_ignore_ascii_case(username))
        {
            Some(user) => user.password_hash.clone(),
            None => return,
        }
    };
    let mut cfg = load_user_config(&state.config_dir, username, &secret).await;
    let Some(sub) = cfg
        .subscriptions
        .iter_mut()
        .find(|sub| sub.id == subscription_id)
    else {
        return;
    };
    sub.nodes_count = Some(fetched.nodes.len());
    sub.user_info = fetched.user_info.clone();
    sub.source_type = Some(fetched.source_type.clone());
    sub.updated_at = Some(fetched.updated_at.clone());
    sub.import_dropped = Some(fetched.import_dropped);
    sub.import_notes = fetched.import_notes.clone();
    if let Some(error) = &fetched.refresh_error {
        sub.status = Some("error".into());
        sub.error = Some(error.clone());
    } else {
        sub.status = Some("online".into());
        sub.error = None;
    }
    if save_user_config_to_disk(&state.config_dir, username, &cfg)
        .await
        .is_err()
    {
        return;
    }
    if let Err(error) = crate::engine::alerts::dispatch_alerts(username, &cfg, false).await {
        tracing::warn!("站外提醒没有发出: user={}, error={}", username, error);
    }
}

fn auto_refresh_interval_seconds(interval_minutes: u32) -> Option<u64> {
    (interval_minutes > 0).then_some(interval_minutes.min(1440) as u64 * 60)
}

/// 后台按每个订阅配置的周期刷新上游并预热共享缓存，供后续客户端订阅请求复用。
pub async fn run_subscription_auto_refresh_scheduler(state: AppState) {
    use futures::stream::StreamExt;
    use std::time::Duration;
    use tokio::time::Instant;

    let mut ticker = tokio::time::interval(Duration::from_secs(30));
    let mut schedules: HashMap<String, (Instant, u32, u32)> = HashMap::new();
    let mut alert_scan = 0u32;
    loop {
        ticker.tick().await;
        let users = state.users.read().await.clone();
        alert_scan = alert_scan.wrapping_add(1);
        if alert_scan % 60 == 1 {
            for user in &users {
                if user.disabled.unwrap_or(false) {
                    continue;
                }
                let config =
                    load_user_config(&state.config_dir, &user.username, &user.password_hash).await;
                if config.alert_webhook_url.trim().is_empty() {
                    continue;
                }
                if let Err(error) =
                    crate::engine::alerts::dispatch_alerts(&user.username, &config, false).await
                {
                    tracing::warn!("站外提醒没有发出: user={}, error={}", user.username, error);
                }
            }
        }
        let mut active_keys = HashSet::new();
        let mut due = Vec::new();
        let now = Instant::now();

        for user in users {
            if user.disabled.unwrap_or(false) {
                continue;
            }
            let config =
                load_user_config(&state.config_dir, &user.username, &user.password_hash).await;
            for sub in config
                .subscriptions
                .iter()
                .filter(|sub| sub.enabled && !sub.url.is_empty())
            {
                let Some(interval_seconds) =
                    auto_refresh_interval_seconds(sub.auto_refresh_interval)
                else {
                    continue;
                };
                let interval_minutes = (interval_seconds / 60) as u32;
                if !(sub.url.starts_with("http://") || sub.url.starts_with("https://")) {
                    continue;
                }
                let key = format!("{}:{}", user.username.to_lowercase(), sub.id);
                active_keys.insert(key.clone());
                let schedule = schedules.entry(key.clone()).or_insert_with(|| {
                    let next_due = sub
                        .updated_at
                        .as_deref()
                        .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
                        .map(|updated| {
                            let due_at = updated.with_timezone(&chrono::Utc)
                                + chrono::Duration::minutes(interval_minutes as i64);
                            let remaining =
                                (due_at - chrono::Utc::now()).to_std().unwrap_or_default();
                            now + remaining
                        })
                        .unwrap_or(now);
                    (next_due, interval_minutes, 0)
                });
                if schedule.1 != interval_minutes {
                    schedule.1 = interval_minutes;
                    schedule.0 = now;
                }
                {
                    let mut statuses = state.subscription_refresh_status.write().await;
                    statuses.entry(key.clone()).or_insert_with(|| serde_json::json!({
                        "status": "scheduled",
                        "error": null,
                        "lastRefreshAt": sub.updated_at,
                        "nextRefreshAt": (chrono::Utc::now() + chrono::Duration::seconds(schedule.0.saturating_duration_since(now).as_secs() as i64)).to_rfc3339(),
                        "source": "auto"
                    }));
                }
                if schedule.0 <= now {
                    due.push((
                        key.clone(),
                        user.username.clone(),
                        sub.id.clone(),
                        sub.name.clone(),
                        sub.url.clone(),
                        sub.prefix.clone().unwrap_or_else(|| sub.name.clone()),
                        interval_minutes,
                    ));
                    // Set a temporary deadline before dispatch so a slow fetch cannot be launched twice.
                    schedule.0 = now + Duration::from_secs(30);
                    state.subscription_refresh_status.write().await.insert(
                        key.clone(),
                        serde_json::json!({
                            "status": "running",
                            "error": null,
                            "lastRefreshAt": sub.updated_at,
                            "nextRefreshAt": null,
                            "source": "auto"
                        }),
                    );
                }
            }
        }
        schedules.retain(|key, _| active_keys.contains(key));
        if due.is_empty() {
            continue;
        }

        let fetcher = state.fetcher.clone();
        let outcomes = futures::stream::iter(due.into_iter().map(
            |(key, username, subscription_id, name, url, prefix, interval_minutes)| {
                let fetcher = fetcher.clone();
                async move {
                    let result = fetcher.fetch(&url, &prefix, true).await;
                    (
                        key,
                        username,
                        subscription_id,
                        name,
                        interval_minutes,
                        result,
                    )
                }
            },
        ))
        .buffer_unordered(4)
        .collect::<Vec<_>>()
        .await;

        for (key, username, subscription_id, name, interval_minutes, result) in outcomes {
            let schedule = schedules
                .entry(key)
                .or_insert((Instant::now(), interval_minutes, 0));
            schedule.1 = interval_minutes;
            let (status, error, next_refresh) = match result {
                Ok(result) if result.refresh_error.is_none() => {
                    remember_fetched_subscription(&state, &username, &subscription_id, &result)
                        .await;
                    schedule.2 = 0;
                    schedule.0 = Instant::now() + Duration::from_secs(interval_minutes as u64 * 60);
                    tracing::info!(
                        "订阅自动刷新成功: user={}, source={}, nodes={}",
                        username,
                        name,
                        result.nodes.len()
                    );
                    ("success", None, interval_minutes as u64 * 60)
                }
                Ok(result) => {
                    remember_fetched_subscription(&state, &username, &subscription_id, &result)
                        .await;
                    schedule.2 = schedule.2.saturating_add(1);
                    let backoff = (60u64.saturating_mul(1u64 << schedule.2.min(8)))
                        .min(interval_minutes as u64 * 60);
                    schedule.0 = Instant::now() + Duration::from_secs(backoff.max(60));
                    let error = result.refresh_error.unwrap_or_default();
                    tracing::warn!(
                        "订阅自动刷新使用缓存: user={}, source={}, error={}",
                        username,
                        name,
                        error
                    );
                    (
                        "stale",
                        Some(error),
                        schedule
                            .0
                            .saturating_duration_since(Instant::now())
                            .as_secs(),
                    )
                }
                Err(error) => {
                    schedule.2 = schedule.2.saturating_add(1);
                    let backoff = (60u64.saturating_mul(1u64 << schedule.2.min(8)))
                        .min(interval_minutes as u64 * 60);
                    schedule.0 = Instant::now() + Duration::from_secs(backoff.max(60));
                    tracing::warn!(
                        "订阅自动刷新失败: user={}, source={}, error={}",
                        username,
                        name,
                        error
                    );
                    (
                        "error",
                        Some(error),
                        schedule
                            .0
                            .saturating_duration_since(Instant::now())
                            .as_secs(),
                    )
                }
            };
            state.subscription_refresh_status.write().await.insert(
                format!("{}:{}", username.to_lowercase(), subscription_id),
                serde_json::json!({"status": status, "error": error, "lastRefreshAt": chrono::Utc::now().to_rfc3339(), "nextRefreshAt": (chrono::Utc::now() + chrono::Duration::seconds(next_refresh as i64)).to_rfc3339(), "source": "auto"}),
            );
        }
    }
}

pub async fn subscription_refresh_status_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (username, _) = get_authenticated_user(&state, &headers).await?;
    let prefix = format!("{}:", username.to_lowercase());
    let statuses = state.subscription_refresh_status.read().await;
    let result: HashMap<String, serde_json::Value> = statuses
        .iter()
        .filter_map(|(key, value)| {
            key.strip_prefix(&prefix)
                .map(|id| (id.to_string(), value.clone()))
        })
        .collect();
    Ok(Json(serde_json::json!({"statuses": result})))
}

pub async fn refresh_subscriptions_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    payload: Option<Json<RefreshSubscriptionsPayload>>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let (uname, secret) = get_authenticated_user(&state, &headers).await?;
    let mut cfg = load_user_config(&state.config_dir, &uname, &secret).await;
    let selected_id = payload.and_then(|Json(value)| value.subscription_id);
    if let Some(id) = selected_id.as_ref() {
        if !cfg.subscriptions.iter().any(|sub| &sub.id == id) {
            return Err((
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "订阅源不存在" })),
            ));
        }
    }
    let mut refreshed_count = 0usize;
    let mut failed_count = 0usize;

    for sub in &mut cfg.subscriptions {
        if selected_id.as_ref().map_or(true, |id| id == &sub.id) && !sub.url.is_empty() {
            let prefix = sub
                .prefix
                .as_deref()
                .or(Some(&sub.name))
                .unwrap_or_default();
            match state.fetcher.fetch(&sub.url, prefix, true).await {
                Ok(res) => {
                    sub.nodes_count = Some(res.nodes.len());
                    sub.user_info = res.user_info;
                    sub.source_type = Some(res.source_type);
                    sub.updated_at = Some(res.updated_at);
                    sub.import_dropped = Some(res.import_dropped);
                    sub.import_notes = res.import_notes;
                    if let Some(error) = res.refresh_error {
                        failed_count += 1;
                        sub.status = Some("error".into());
                        sub.error = Some(error);
                    } else {
                        refreshed_count += 1;
                        sub.status = Some("online".into());
                        sub.error = None;
                    }
                }
                Err(error) => {
                    failed_count += 1;
                    sub.status = Some("error".into());
                    sub.error = Some(error);
                }
            }
        }
    }

    save_user_config_to_disk(&state.config_dir, &uname, &cfg)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;
    if let Err(error) = crate::engine::alerts::dispatch_alerts(&uname, &cfg, false).await {
        tracing::warn!("站外提醒没有发出: user={}, error={}", uname, error);
    }

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("刷新完成：{} 个成功，{} 个失败", refreshed_count, failed_count),
        "refreshedCount": refreshed_count,
        "failedCount": failed_count,
        "subscriptions": cfg.subscriptions
    })))
}

#[derive(Deserialize)]
pub struct TestSubPayload {
    pub url: String,
    pub prefix: Option<String>,
}

pub async fn test_subscription_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<TestSubPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let _ = get_authenticated_user(&state, &headers).await?;

    let prefix = payload.prefix.as_deref().unwrap_or_default();
    let res = state
        .fetcher
        .fetch(&payload.url, prefix, true)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": format!("测试拉取失败: {}", e) })),
            )
        })?;

    Ok(Json(serde_json::json!({
        "success": true,
        "nodesCount": res.nodes.len(),
        "sourceType": res.source_type,
        "userInfo": res.user_info
    })))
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
        proxy_sources.extend(std::iter::repeat(source_index).take(end - start));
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

// ── Backup Export & Restore ──────────────────────────────────────────────────

pub async fn admin_backup_export_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let admin_user = crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let uname = admin_user.username;

    let users = state.users.read().await;
    let mut configs = serde_json::Map::new();

    for u in users.iter() {
        let cfg = load_user_config(&state.config_dir, &u.username, &u.password_hash).await;
        configs.insert(
            u.username.clone(),
            serde_json::to_value(cfg).unwrap_or(serde_json::Value::Null),
        );
    }

    Ok(Json(serde_json::json!({
        "version": "2.0.0",
        "exportedAt": chrono::Utc::now().to_rfc3339(),
        "exportedBy": uname,
        "users": *users,
        "configs": configs
    })))
}

pub async fn admin_backup_restore_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;

    if let Some(users_val) = payload.get("users") {
        if let Ok(new_users) = serde_json::from_value::<Vec<User>>(users_val.clone()) {
            let mut users = state.users.write().await;
            *users = new_users.clone();
            save_users_to_disk(&state.config_dir, &new_users)
                .await
                .map_err(|e| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({ "error": e })),
                    )
                })?;
        }
    }

    if let Some(configs_val) = payload.get("configs").and_then(|v| v.as_object()) {
        for (uname, cfg_val) in configs_val {
            if let Ok(cfg) = serde_json::from_value::<UserConfig>(cfg_val.clone()) {
                save_user_config_to_disk(&state.config_dir, uname, &cfg)
                    .await
                    .map_err(|e| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(serde_json::json!({ "error": e })),
                        )
                    })?;
            }
        }
    }

    Ok(Json(
        serde_json::json!({ "success": true, "message": "系统数据已成功从备份快照完全还原！" }),
    ))
}

pub async fn admin_get_backups_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let settings = crate::backup::load_backup_settings(&state.config_dir).await;
    let archives = crate::backup::list_backup_archives(&state.config_dir).await;
    Ok(Json(serde_json::json!({
        "settings": settings,
        "archives": archives
    })))
}

pub async fn admin_save_backup_settings_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<crate::backup::BackupSettings>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    crate::backup::save_backup_settings(&state.config_dir, &payload)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;
    Ok(Json(
        serde_json::json!({ "success": true, "settings": payload }),
    ))
}

pub async fn admin_create_backup_archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let info = crate::backup::create_backup_archive(&state.config_dir, &state, "manual")
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;
    Ok(Json(
        serde_json::json!({ "success": true, "archive": info }),
    ))
}

pub async fn admin_restore_backup_archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let filename = payload
        .get("filename")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "缺少 filename 参数" })),
            )
        })?;

    crate::backup::restore_backup_archive(&state.config_dir, &state, filename)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    Ok(Json(
        serde_json::json!({ "success": true, "message": format!("已成功从快照 {} 完整还原系统数据！", filename) }),
    ))
}

pub async fn admin_delete_backup_archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(filename): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    crate::backup::delete_backup_archive(&state.config_dir, &filename)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;
    Ok(Json(
        serde_json::json!({ "success": true, "message": "备份快照已成功删除" }),
    ))
}

#[derive(Debug, Deserialize)]
pub struct BatchDeleteBackupsPayload {
    #[serde(default)]
    pub filenames: Vec<String>,
}

pub async fn admin_batch_delete_backups_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<BatchDeleteBackupsPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let mut count = 0;
    for filename in &payload.filenames {
        if crate::backup::delete_backup_archive(&state.config_dir, filename)
            .await
            .is_ok()
        {
            count += 1;
        }
    }
    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("已成功批量删除 {} 份快照", count),
        "deletedCount": count
    })))
}

pub async fn admin_clear_all_backups_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let list = crate::backup::list_backup_archives(&state.config_dir).await;
    let total = list.len();
    for b in list {
        let _ = crate::backup::delete_backup_archive(&state.config_dir, &b.filename).await;
    }
    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("已清空全部 {} 份快照文件", total),
        "clearedCount": total
    })))
}

pub async fn admin_download_backup_archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(filename): Path<String>,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let clean = filename.trim();
    if clean.contains("..")
        || clean.contains('/')
        || clean.contains('\\')
        || !clean.ends_with(".json")
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "非法文件名" })),
        ));
    }
    let target = FilePath::new(&state.config_dir).join("backups").join(clean);
    if !target.exists() {
        return Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "文件不存在" })),
        ));
    }
    let bytes = tokio::fs::read(&target).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
    })?;

    let res = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", clean),
        )
        .body(axum::body::Body::from(bytes))
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
        })?;

    Ok(res)
}

// ── Multi-Path User Config Loader ─────────────────────────────────────────────

pub async fn load_user_config(config_dir: &str, username: &str, user_secret: &str) -> UserConfig {
    let uname_lower = username.trim().to_lowercase();
    let is_admin = uname_lower == "admin";

    let mut candidate_secrets = vec![
        user_secret.to_string(),
        "subhub_master_secret_fallback_v1".to_string(),
    ];
    if is_admin {
        candidate_secrets.push("admin".to_string());
    }

    // Collect all known user hashes from users.json files
    let users_files = [
        FilePath::new(config_dir).join("users.json"),
        FilePath::new(config_dir).join("../data/users.json"),
        FilePath::new("data/users.json").to_path_buf(),
    ];
    for uf in users_files {
        if let Ok(content) = tokio::fs::read_to_string(&uf).await {
            if let Ok(users) = serde_json::from_str::<Vec<User>>(&content) {
                for u in users {
                    if u.username.to_lowercase() == uname_lower {
                        if !candidate_secrets.contains(&u.password_hash) {
                            candidate_secrets.push(u.password_hash);
                        }
                    }
                }
            }
        }
    }

    // STRICT USER ISOLATION: Non-admin users must ONLY search their own user files
    let candidates: Vec<std::path::PathBuf> = if is_admin {
        vec![
            FilePath::new(config_dir).join("user_admin.json"),
            FilePath::new(config_dir).join("configs").join("admin.json"),
            FilePath::new(config_dir).join("admin.json"),
            FilePath::new(config_dir)
                .join("../data/configs")
                .join("admin.json"),
            FilePath::new(config_dir).join("../data/config.json"),
            FilePath::new(config_dir).join("config.json"),
            FilePath::new("data/config.json").to_path_buf(),
            FilePath::new("data/configs/admin.json").to_path_buf(),
        ]
    } else {
        vec![
            FilePath::new(config_dir).join(format!("user_{}.json", uname_lower)),
            FilePath::new(config_dir)
                .join("configs")
                .join(format!("{}.json", uname_lower)),
            FilePath::new(config_dir).join(format!("{}.json", uname_lower)),
            FilePath::new(config_dir)
                .join("../data/configs")
                .join(format!("{}.json", uname_lower)),
            FilePath::new("data/configs").join(format!("{}.json", uname_lower)),
        ]
    };

    let mut best_fallback: Option<UserConfig> = None;

    for file in candidates {
        if file.exists() {
            if let Ok(content) = tokio::fs::read_to_string(&file).await {
                if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&content) {
                    // Check if it's already an unencrypted UserConfig
                    if json_val.get("_encrypted").and_then(|v| v.as_bool()) != Some(true) {
                        if let Ok(cfg) = serde_json::from_value::<UserConfig>(json_val.clone()) {
                            if !cfg.subscriptions.is_empty() {
                                best_fallback = Some(cfg);
                                break;
                            }
                            if best_fallback.is_none() {
                                best_fallback = Some(cfg);
                            }
                        }
                    } else {
                        // It is encrypted, try candidate secrets for this user
                        for sec in &candidate_secrets {
                            if let Ok(decrypted_val) =
                                decrypt_user_config_bundle(&json_val, sec, &uname_lower)
                            {
                                if let Ok(cfg) = serde_json::from_value::<UserConfig>(decrypted_val)
                                {
                                    if !cfg.subscriptions.is_empty() {
                                        best_fallback = Some(cfg);
                                        break;
                                    }
                                    if best_fallback.is_none() {
                                        best_fallback = Some(cfg);
                                    }
                                }
                            }
                        }
                        if best_fallback
                            .as_ref()
                            .map_or(false, |c| !c.subscriptions.is_empty())
                        {
                            break;
                        }
                    }
                }
            }
        }
    }

    // Auto-healing: If non-admin user has a config contaminated with admin's token/data from previous bug, auto-reset it
    if !is_admin {
        let admin_candidates = [
            FilePath::new(config_dir).join("user_admin.json"),
            FilePath::new(config_dir).join("configs").join("admin.json"),
            FilePath::new(config_dir).join("admin.json"),
            FilePath::new(config_dir)
                .join("../data/configs")
                .join("admin.json"),
            FilePath::new(config_dir).join("../data/config.json"),
            FilePath::new(config_dir).join("config.json"),
        ];
        let mut admin_token: Option<String> = None;
        for af in admin_candidates {
            if let Ok(content) = tokio::fs::read_to_string(&af).await {
                if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Some(t) = json_val.get("subscriptionToken").and_then(|v| v.as_str()) {
                        admin_token = Some(t.to_string());
                        break;
                    }
                }
            }
        }

        if let Some(cfg) = &best_fallback {
            let token_match = admin_token
                .as_ref()
                .map_or(false, |at| at == &cfg.subscription_token)
                || cfg.subscription_token == "rulehub_dd1e3bc5ef6388b9";
            if token_match && !cfg.subscriptions.is_empty() {
                let clean_cfg = UserConfig::default();
                if let Err(error) = save_user_config_to_disk(config_dir, username, &clean_cfg).await
                {
                    tracing::error!("自动修复用户配置失败: {}", error);
                }
                return clean_cfg;
            }
        }
    }

    best_fallback.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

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
