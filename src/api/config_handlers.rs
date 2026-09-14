use crate::api::auth_handlers::{
    check_admin, check_admin_with_data_lock, check_auth, check_auth_with_data_lock,
    save_user_config_to_disk, AppState,
};
use crate::engine::compiler::compile_config_to_js;
use crate::engine::format_converter::{
    convert_to_base64, convert_to_singbox_json, convert_to_surge_list, node_supported_by_target,
};
use crate::engine::renamer::format_node_name;
use crate::models::UserConfig;
use axum::{
    extract::{ConnectInfo, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
};
use futures_util::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};
use std::path::Path as FilePath;

// ── Auth helper ──────────────────────────────────────────────────────────────

async fn get_authenticated_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<String, (StatusCode, Json<serde_json::Value>)> {
    Ok(check_auth(state, headers).await?.username)
}

async fn recheck_authenticated_user(
    state: &AppState,
    headers: &HeaderMap,
    expected_username: &str,
) -> Result<(), (StatusCode, Json<serde_json::Value>)> {
    let current = check_auth_with_data_lock(state, headers).await?;
    if current.username.eq_ignore_ascii_case(expected_username) {
        Ok(())
    } else {
        Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "登录身份已变化，请重新登录" })),
        ))
    }
}

fn internal_error(error: impl std::fmt::Display) -> (StatusCode, Json<serde_json::Value>) {
    tracing::error!(%error, "持久化操作失败");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(serde_json::json!({ "error": "服务器保存数据失败" })),
    )
}

fn request_error(
    status: StatusCode,
    message: impl Into<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    (status, Json(serde_json::json!({ "error": message.into() })))
}

async fn require_backup_archive(
    config_dir: &str,
    filename: &str,
) -> Result<(String, std::path::PathBuf), (StatusCode, Json<serde_json::Value>)> {
    let clean = crate::backup::sanitize_backup_filename(filename)
        .map_err(|error| request_error(StatusCode::BAD_REQUEST, error))?;
    let target = FilePath::new(config_dir).join("backups").join(&clean);
    let metadata = match tokio::fs::symlink_metadata(&target).await {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(request_error(StatusCode::NOT_FOUND, "备份文件不存在"));
        }
        Err(error) => return Err(internal_error(error)),
    };
    if !metadata.file_type().is_file() {
        return Err(request_error(StatusCode::NOT_FOUND, "备份文件不存在"));
    }
    Ok((clean, target))
}

fn validate_backup_batch_names(filenames: &[String]) -> Result<Vec<String>, String> {
    if filenames.is_empty() {
        return Err("至少选择一个备份文件".to_string());
    }
    if filenames.len() > 1_000 {
        return Err("单次最多删除 1000 个备份文件".to_string());
    }

    let mut seen = std::collections::HashSet::with_capacity(filenames.len());
    let mut clean_names = Vec::with_capacity(filenames.len());
    for filename in filenames {
        let clean = crate::backup::sanitize_backup_filename(filename)?;
        if !seen.insert(clean.clone()) {
            return Err(format!("备份文件重复: {clean}"));
        }
        clean_names.push(clean);
    }
    Ok(clean_names)
}

fn expected_config_revision(
    headers: &HeaderMap,
) -> Result<u64, (StatusCode, Json<serde_json::Value>)> {
    headers
        .get("x-config-revision")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or_else(|| {
            (
                StatusCode::PRECONDITION_REQUIRED,
                Json(serde_json::json!({
                    "error": "缺少有效的 X-Config-Revision，请重新加载配置"
                })),
            )
        })
}

fn ensure_config_revision(
    expected: u64,
    current: u64,
) -> Result<(), (StatusCode, Json<serde_json::Value>)> {
    if expected == current {
        return Ok(());
    }
    Err((
        StatusCode::CONFLICT,
        Json(serde_json::json!({
            "error": "配置已在其他设备更新，请重新加载后再操作",
            "currentRevision": current
        })),
    ))
}

fn next_config_revision(current: u64) -> Result<u64, (StatusCode, Json<serde_json::Value>)> {
    current.checked_add(1).ok_or_else(|| {
        (
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "error": "配置 revision 已达到上限，无法继续修改"
            })),
        )
    })
}

fn validate_string_list(
    name: &str,
    values: &[String],
    max_items: usize,
    max_item_bytes: usize,
) -> Result<(), String> {
    if values.len() > max_items {
        return Err(format!("{name} 最多允许 {max_items} 项"));
    }
    if values
        .iter()
        .any(|value| value.len() > max_item_bytes || value.contains('\0'))
    {
        return Err(format!("{name} 包含过长或非法内容"));
    }
    Ok(())
}

fn validate_trimmed_string_list(name: &str, values: &[String]) -> Result<(), String> {
    if values.iter().any(|value| {
        value.trim().is_empty() || value != value.trim() || value.chars().any(char::is_control)
    }) {
        return Err(format!("{name} 包含空值、首尾空格或控制字符"));
    }
    Ok(())
}

fn validate_rule_list(name: &str, values: &[String]) -> Result<(), String> {
    validate_string_list(name, values, 10_000, 512)?;
    if values.iter().any(|value| {
        value.trim().is_empty()
            || value.chars().any(|character| {
                character.is_control() || matches!(character, ',' | '"' | '`' | '\\')
            })
    }) {
        return Err(format!("{name} 包含空值或不可用于 Clash 规则的字符"));
    }
    Ok(())
}

fn validate_ip_rule_list(name: &str, values: &[String]) -> Result<(), String> {
    validate_rule_list(name, values)?;
    for value in values {
        let value = value.trim();
        let (address, prefix) = match value.split_once('/') {
            Some((address, prefix)) => (address, Some(prefix)),
            None => (value, None),
        };
        let address = address
            .parse::<std::net::IpAddr>()
            .map_err(|_| format!("{name} 包含无效 IP 或 CIDR: {value}"))?;
        if let Some(prefix) = prefix {
            let prefix = prefix
                .parse::<u8>()
                .map_err(|_| format!("{name} 包含无效 CIDR 前缀: {value}"))?;
            let max = if address.is_ipv4() { 32 } else { 128 };
            if prefix > max {
                return Err(format!("{name} 包含无效 CIDR 前缀: {value}"));
            }
        }
    }
    Ok(())
}

fn validate_subscription_user_info(
    subscription_name: &str,
    value: &serde_json::Value,
) -> Result<(), String> {
    let object = value
        .as_object()
        .ok_or_else(|| format!("订阅 {subscription_name} 的流量元数据必须是对象"))?;
    let expected = [
        "upload",
        "download",
        "total",
        "used",
        "remaining",
        "percentUsed",
        "expire",
    ];
    if object.len() != expected.len() || expected.iter().any(|key| !object.contains_key(*key)) {
        return Err(format!("订阅 {subscription_name} 的流量元数据字段无效"));
    }

    let number = |key: &str| object.get(key).and_then(serde_json::Value::as_u64);
    let (Some(upload), Some(download), Some(total), Some(used), Some(remaining), Some(percent)) = (
        number("upload"),
        number("download"),
        number("total"),
        number("used"),
        number("remaining"),
        number("percentUsed"),
    ) else {
        return Err(format!("订阅 {subscription_name} 的流量元数据数值无效"));
    };
    let expected_percent = if total > 0 {
        (((used as f64 / total as f64) * 100.0).round() as u64).min(100)
    } else {
        0
    };
    if !object
        .get("expire")
        .is_some_and(|expire| expire.is_null() || expire.as_u64().is_some())
        || used != upload.saturating_add(download)
        || remaining != total.saturating_sub(used)
        || percent != expected_percent
    {
        return Err(format!("订阅 {subscription_name} 的流量元数据不一致"));
    }
    Ok(())
}

pub(crate) fn validate_user_config_data(config: &UserConfig) -> Result<(), String> {
    if config.schema_version != crate::models::USER_CONFIG_SCHEMA_VERSION {
        return Err(format!(
            "配置 schemaVersion {} 不受支持，当前仅接受 {}",
            config.schema_version,
            crate::models::USER_CONFIG_SCHEMA_VERSION
        ));
    }
    if !(100..=10_000).contains(&config.latency_timeout_ms) {
        return Err("节点检测超时必须在 100 到 10000 毫秒之间".to_string());
    }
    if !matches!(config.mode.as_str(), "gui" | "custom") {
        return Err("配置模式只能是 gui 或 custom".to_string());
    }
    if !matches!(config.fallback_rule.as_str(), "DIRECT" | "PROXY") {
        return Err("兜底策略只能是 DIRECT 或 PROXY".to_string());
    }
    if !matches!(config.auto_test_scope.as_str(), "all" | "custom") {
        return Err("自动测速范围只能是 all 或 custom".to_string());
    }
    if config.auto_test_scope == "custom" && config.auto_test_regions.is_empty() {
        return Err("自定义自动测速范围至少需要选择一个地区".to_string());
    }
    if config.subscription_token.len() < 16
        || config.subscription_token.len() > 128
        || !config
            .subscription_token
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
    {
        return Err("订阅 Token 格式无效".to_string());
    }
    if let Some(expires_at) = config.token_expires_at.as_deref() {
        chrono::DateTime::parse_from_rfc3339(expires_at)
            .map_err(|_| "订阅 Token 到期时间格式无效".to_string())?;
    }
    if let Some(value) = config.custom_proxy_group_name.as_deref() {
        if value.len() > 128
            || value != value.trim()
            || value.chars().any(|character| character.is_control())
            || value.contains(',')
        {
            return Err("自定义策略组名称过长、首尾含空格或包含非法字符".to_string());
        }
    }
    let allowed_platforms = ["macos", "windows", "ios", "android"];
    let unique_platforms: std::collections::HashSet<_> =
        config.target_platforms.iter().map(String::as_str).collect();
    if unique_platforms.len() != config.target_platforms.len()
        || config
            .target_platforms
            .iter()
            .any(|platform| !allowed_platforms.contains(&platform.as_str()))
    {
        return Err("目标平台包含重复或不支持的值".to_string());
    }
    let allowed_regions: std::collections::HashSet<_> = crate::engine::renamer::REGION_FLAGS
        .iter()
        .map(|region| region.code)
        .collect();
    let unique_regions: std::collections::HashSet<_> = config
        .auto_test_regions
        .iter()
        .map(String::as_str)
        .collect();
    if unique_regions.len() != config.auto_test_regions.len()
        || config
            .auto_test_regions
            .iter()
            .any(|region| !allowed_regions.contains(region.as_str()))
    {
        return Err("自动测速地区包含重复或不支持的值".to_string());
    }
    if config.subscriptions.len() > 20 {
        return Err("单个账号最多保存 20 个订阅源".to_string());
    }

    validate_string_list("自动测速地区", &config.auto_test_regions, 32, 32)?;
    validate_string_list(
        "自动测速排除节点",
        &config.excluded_auto_test_nodes,
        5_000,
        512,
    )?;
    validate_string_list("DNS 服务器", &config.nameservers, 32, 2_048)?;
    validate_string_list("备用 DNS", &config.fallback_dns, 32, 2_048)?;
    validate_trimmed_string_list("DNS 服务器", &config.nameservers)?;
    validate_trimmed_string_list("备用 DNS", &config.fallback_dns)?;
    validate_ip_rule_list("代理 IP 规则", &config.proxy_ips)?;
    validate_rule_list("代理进程规则", &config.proxy_processes)?;
    validate_rule_list("代理关键词规则", &config.proxy_keywords)?;
    validate_rule_list("代理域名规则", &config.proxy_domains)?;
    validate_ip_rule_list("直连 IP 规则", &config.direct_ips)?;
    validate_rule_list("直连进程规则", &config.direct_processes)?;
    validate_rule_list("直连关键词规则", &config.direct_keywords)?;
    validate_rule_list("直连域名规则", &config.direct_domains)?;
    validate_string_list("Fake-IP 排除规则", &config.fake_ip_filter, 10_000, 512)?;
    validate_trimmed_string_list("Fake-IP 排除规则", &config.fake_ip_filter)?;
    for (name, value) in [
        ("自动测速包含关键词", &config.auto_test_include_keywords),
        ("自动测速排除关键词", &config.auto_test_exclude_keywords),
    ] {
        if value
            .as_ref()
            .is_some_and(|value| value.len() > 2_048 || value.contains('\0'))
        {
            return Err(format!("{name} 过长或包含非法内容"));
        }
        if let Some(pattern) = value.as_deref().filter(|value| !value.trim().is_empty()) {
            regex::Regex::new(&format!("(?i){}", pattern.trim()))
                .map_err(|error| format!("{name}正则无效: {error}"))?;
        }
    }
    if config.custom_rename_rules.len() > 100
        || config.custom_rename_rules.iter().any(|rule| {
            rule.search.len() > 1_024
                || rule.replace.len() > 1_024
                || rule.search.contains('\0')
                || rule.replace.contains('\0')
        })
    {
        return Err("自定义重命名规则过多、过长或包含非法内容".to_string());
    }
    for rule in config
        .custom_rename_rules
        .iter()
        .filter(|rule| rule.enabled && rule.is_regex)
    {
        regex::Regex::new(&rule.search)
            .map_err(|error| format!("自定义重命名正则无效: {error}"))?;
    }
    if let Some(script) = config.custom_script.as_deref() {
        if script.len() > 1024 * 1024 || script.contains('\0') {
            return Err("自定义脚本不能超过 1 MiB 或包含 NUL 字符".to_string());
        }
    }
    if config.mode == "custom"
        && config
            .custom_script
            .as_deref()
            .is_none_or(|script| script.trim().is_empty())
    {
        return Err("自由 JS 模式必须提供非空的自定义脚本".to_string());
    }

    let mut ids = std::collections::HashSet::new();
    let mut subscription_names = std::collections::HashSet::new();
    for subscription in &config.subscriptions {
        if subscription.id.is_empty()
            || subscription.id.len() > 128
            || !subscription.id.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '-')
            })
            || !ids.insert(subscription.id.clone())
        {
            return Err("订阅 ID 为空、重复或过长".to_string());
        }
        if subscription.name.trim().is_empty()
            || subscription.name.len() > 128
            || subscription.name != subscription.name.trim()
            || subscription
                .name
                .chars()
                .any(|character| character.is_control())
            || subscription.name.contains(',')
            || !subscription_names.insert(subscription.name.clone())
            || subscription.prefix.as_ref().is_some_and(|prefix| {
                prefix.trim().is_empty()
                    || prefix != prefix.trim()
                    || prefix.len() > 128
                    || prefix.chars().any(|character| character.is_control())
            })
        {
            return Err("订阅名称为空、重复、首尾含空格或包含非法字符".to_string());
        }
        if subscription
            .default_region
            .as_ref()
            .is_some_and(|region| !allowed_regions.contains(region.as_str()))
        {
            return Err(format!("订阅 {} 的默认地区无效", subscription.name));
        }
        if subscription.auto_refresh_interval > 10_080 {
            return Err(format!(
                "订阅 {} 的刷新间隔必须为 0（仅手动）或不超过 7 天",
                subscription.name
            ));
        }
        if subscription.nodes_count.is_some_and(|count| count > 20_000) {
            return Err(format!("订阅 {} 的节点统计超出限制", subscription.name));
        }
        if subscription
            .status
            .as_deref()
            .is_some_and(|status| !matches!(status, "online" | "error"))
        {
            return Err(format!("订阅 {} 的状态无效", subscription.name));
        }
        if subscription
            .updated_at
            .as_deref()
            .is_some_and(|updated_at| chrono::DateTime::parse_from_rfc3339(updated_at).is_err())
        {
            return Err(format!("订阅 {} 的更新时间无效", subscription.name));
        }
        for (field, value) in [
            ("默认地区", subscription.default_region.as_ref()),
            ("状态", subscription.status.as_ref()),
            ("错误信息", subscription.error.as_ref()),
            ("来源类型", subscription.source_type.as_ref()),
            ("更新时间", subscription.updated_at.as_ref()),
        ] {
            if value.is_some_and(|value| value.len() > 2_048 || value.contains('\0')) {
                return Err(format!("订阅 {} 的{field}过长或无效", subscription.name));
            }
        }
        if let Some(custom_expire) = subscription.custom_expire.as_deref() {
            let valid = chrono::DateTime::parse_from_rfc3339(custom_expire).is_ok()
                || chrono::NaiveDate::parse_from_str(custom_expire, "%Y-%m-%d").is_ok();
            if !valid {
                return Err(format!("订阅 {} 的自定义到期时间无效", subscription.name));
            }
        }
        if let Some(user_info) = subscription.user_info.as_ref() {
            if user_info.to_string().len() > 16 * 1024 {
                return Err(format!("订阅 {} 的流量元数据过大", subscription.name));
            }
            validate_subscription_user_info(&subscription.name, user_info)?;
        }
        crate::security::validate_subscription_url(&subscription.url)
            .map_err(|error| format!("订阅 {} 无效: {error}", subscription.name))?;
        let source = subscription.url.trim();
        if source != subscription.url {
            return Err(format!("订阅 {} 的链接首尾不能有空格", subscription.name));
        }
        if !source.starts_with("http://")
            && !source.starts_with("https://")
            && crate::engine::fetcher::parse_subscription_content(source, "").is_empty()
        {
            return Err(format!(
                "订阅 {} 不包含可解析的当前协议节点",
                subscription.name
            ));
        }
    }

    let mut group_names: std::collections::HashSet<String> = ["DIRECT", "REJECT", "GLOBAL"]
        .into_iter()
        .map(str::to_string)
        .collect();
    for group_name in crate::engine::aggregator::generated_proxy_group_names(config) {
        if group_name.len() > 256
            || group_name.contains(',')
            || !group_names.insert(group_name.clone())
        {
            return Err(format!("策略组名称为空、重复或无效: {group_name}"));
        }
    }
    Ok(())
}

pub(crate) fn validate_user_config(
    config: &UserConfig,
) -> Result<(), (StatusCode, Json<serde_json::Value>)> {
    validate_user_config_data(config).map_err(|error| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": error })),
        )
    })
}

// ── Config Handlers ──────────────────────────────────────────────────────────

pub async fn get_config_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserConfig>, (StatusCode, Json<serde_json::Value>)> {
    let uname = get_authenticated_user(&state, &headers).await?;
    let _guard = state.lock_user_config(&uname).await;
    recheck_authenticated_user(&state, &headers, &uname).await?;
    let cfg = load_user_config(&state.config_dir, &uname)
        .await
        .map_err(internal_error)?;
    Ok(Json(cfg))
}

pub async fn save_config_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(mut payload): Json<UserConfig>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let uname = get_authenticated_user(&state, &headers).await?;
    state
        .rate_limiter
        .check_and_record(
            &format!("save_config_user:{uname}"),
            61,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({ "error": "配置保存过于频繁，请稍后再试" })),
            )
        })?;
    let _guard = state.lock_user_config(&uname).await;
    recheck_authenticated_user(&state, &headers, &uname).await?;
    let current = load_user_config(&state.config_dir, &uname)
        .await
        .map_err(internal_error)?;
    if payload.revision != current.revision {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "error": "配置已在其他设备更新，请重新加载后再保存",
                "currentRevision": current.revision
            })),
        ));
    }
    payload.subscription_token = current.subscription_token;
    payload.token_expires_at = current.token_expires_at;
    validate_user_config(&payload)?;
    payload.revision = next_config_revision(current.revision)?;

    save_user_config_to_disk(&state.config_dir, &uname, &payload)
        .await
        .map_err(internal_error)?;

    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);

    record_access_log(
        &state,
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

pub async fn purge_config_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let expected_revision = expected_config_revision(&headers)?;
    let uname = get_authenticated_user(&state, &headers).await?;
    state
        .rate_limiter
        .check_and_record(
            &format!("purge_config_user:{uname}"),
            6,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({ "error": "配置重置过于频繁，请稍后再试" })),
            )
        })?;
    let _guard = state.lock_user_config(&uname).await;
    recheck_authenticated_user(&state, &headers, &uname).await?;
    let current = load_user_config(&state.config_dir, &uname)
        .await
        .map_err(internal_error)?;
    ensure_config_revision(expected_revision, current.revision)?;
    let clean_config = UserConfig {
        revision: next_config_revision(current.revision)?,
        ..UserConfig::default()
    };
    save_user_config_to_disk(&state.config_dir, &uname, &clean_config)
        .await
        .map_err(internal_error)?;
    let mut token_index = state.subscription_tokens.write().await;
    token_index.remove(&current.subscription_token);
    token_index.insert(clean_config.subscription_token.clone(), uname.clone());

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "服务器配置已清空并重新初始化",
        "config": clean_config
    })))
}

// ── Token Management ─────────────────────────────────────────────────────────

pub async fn regenerate_token_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let expected_revision = expected_config_revision(&headers)?;
    let uname = get_authenticated_user(&state, &headers).await?;
    state
        .rate_limiter
        .check_and_record(
            &format!("regenerate_token_user:{uname}"),
            6,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({ "error": "Token 重置过于频繁，请稍后再试" })),
            )
        })?;
    let _guard = state.lock_user_config(&uname).await;
    recheck_authenticated_user(&state, &headers, &uname).await?;
    let mut cfg = load_user_config(&state.config_dir, &uname)
        .await
        .map_err(internal_error)?;
    ensure_config_revision(expected_revision, cfg.revision)?;

    use rand::RngCore;
    let mut token_bytes = [0_u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut token_bytes);
    let new_token = format!("rulehub_{}", hex::encode(token_bytes));
    let old_token = std::mem::replace(&mut cfg.subscription_token, new_token.clone());
    cfg.revision = next_config_revision(cfg.revision)?;

    save_user_config_to_disk(&state.config_dir, &uname, &cfg)
        .await
        .map_err(internal_error)?;
    let mut token_index = state.subscription_tokens.write().await;
    token_index.remove(&old_token);
    token_index.insert(new_token.clone(), uname.clone());

    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);

    record_access_log(
        &state,
        &uname,
        &ip,
        ua,
        "🔄 重置直链 Token",
        200,
        "重新生成专属订阅 Token",
    )
    .await;

    Ok(Json(
        serde_json::json!({ "success": true, "token": new_token, "revision": cfg.revision }),
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetExpiryPayload {
    pub expires_at: Option<String>,
}

pub async fn set_token_expiry_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<SetExpiryPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let expected_revision = expected_config_revision(&headers)?;
    let uname = get_authenticated_user(&state, &headers).await?;
    let _guard = state.lock_user_config(&uname).await;
    recheck_authenticated_user(&state, &headers, &uname).await?;
    let mut cfg = load_user_config(&state.config_dir, &uname)
        .await
        .map_err(internal_error)?;
    ensure_config_revision(expected_revision, cfg.revision)?;

    if let Some(expires_at) = payload.expires_at.as_deref() {
        chrono::DateTime::parse_from_rfc3339(expires_at).map_err(|_| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "到期时间必须是 RFC 3339 格式" })),
            )
        })?;
    }
    cfg.token_expires_at = payload.expires_at.clone();
    cfg.revision = next_config_revision(cfg.revision)?;
    save_user_config_to_disk(&state.config_dir, &uname, &cfg)
        .await
        .map_err(internal_error)?;

    Ok(Json(serde_json::json!({
        "success": true,
        "tokenExpiresAt": payload.expires_at,
        "revision": cfg.revision
    })))
}

// ── Subscription Node Inspection & Refresh ────────────────────────────────────

pub async fn inspect_nodes_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(sub_id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let expected_revision = expected_config_revision(&headers)?;
    let uname = get_authenticated_user(&state, &headers).await?;
    state
        .rate_limiter
        .check_and_record(
            &format!("inspect_nodes_user:{uname}"),
            31,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({ "error": "节点检查过于频繁，请稍后再试" })),
            )
        })?;
    let (cfg_snapshot, sub_snapshot) = {
        let _guard = state.lock_user_config(&uname).await;
        recheck_authenticated_user(&state, &headers, &uname).await?;
        let cfg = load_user_config(&state.config_dir, &uname)
            .await
            .map_err(internal_error)?;
        ensure_config_revision(expected_revision, cfg.revision)?;
        let sub = cfg
            .subscriptions
            .iter()
            .find(|subscription| subscription.id == sub_id)
            .cloned()
            .ok_or_else(|| {
                (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "error": "订阅源不存在" })),
                )
            })?;
        (cfg, sub)
    };
    let _job_permit = state.try_acquire_public_job().map_err(|_| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({
                "error": "服务器订阅任务已满，请稍后重试"
            })),
        )
    })?;

    let prefix = sub_snapshot
        .prefix
        .as_deref()
        .or(Some(&sub_snapshot.name))
        .unwrap_or_default();
    let res = state
        .fetcher
        .fetch(&sub_snapshot.url, prefix, true)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    let mut nodes_json = Vec::new();
    for node in &res.nodes {
        let region_server = if cfg_snapshot.enable_geo_ip_lookup {
            node.server.as_str()
        } else {
            ""
        };
        let formatted = crate::engine::renamer::format_node_name(
            &node.name,
            region_server,
            cfg_snapshot.enable_auto_flags,
            cfg_snapshot.enable_clean_ad_and_rate,
            &cfg_snapshot.custom_rename_rules,
            sub_snapshot.default_region.as_deref(),
        );
        let region = crate::engine::renamer::detect_node_primary_region(
            &formatted,
            region_server,
            sub_snapshot.default_region.as_deref(),
        );
        let (country_code, country_name, country_flag) = match region {
            Some(r) => (r.code.to_string(), r.name.to_string(), r.flag.to_string()),
            None => ("UN".into(), "其它".into(), "🌐".into()),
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

    let _guard = state.lock_user_config(&uname).await;
    recheck_authenticated_user(&state, &headers, &uname).await?;
    let mut cfg = load_user_config(&state.config_dir, &uname)
        .await
        .map_err(internal_error)?;
    ensure_config_revision(expected_revision, cfg.revision)?;
    let sub = cfg
        .subscriptions
        .iter_mut()
        .find(|subscription| subscription.id == sub_id)
        .ok_or_else(|| {
            (
                StatusCode::CONFLICT,
                Json(serde_json::json!({ "error": "订阅源已被其他设备修改，请重新加载" })),
            )
        })?;
    sub.nodes_count = Some(nodes_json.len());
    sub.user_info = res.user_info.clone();
    sub.source_type = Some(res.source_type.clone());
    sub.status = Some("online".into());
    sub.error = None;
    sub.updated_at = Some(res.updated_at.clone());
    let updated_subscription = sub.clone();
    cfg.revision = next_config_revision(cfg.revision)?;
    save_user_config_to_disk(&state.config_dir, &uname, &cfg)
        .await
        .map_err(internal_error)?;

    Ok(Json(serde_json::json!({
        "success": true,
        "nodesCount": nodes_json.len(),
        "nodes": nodes_json,
        "sourceType": res.source_type,
        "userInfo": res.user_info,
        "subscription": updated_subscription,
        "revision": cfg.revision
    })))
}

#[derive(Default, Deserialize)]
pub struct RefreshSubscriptionsQuery {
    pub id: Option<String>,
}

pub async fn refresh_subscriptions_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<RefreshSubscriptionsQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let expected_revision = expected_config_revision(&headers)?;
    let uname = get_authenticated_user(&state, &headers).await?;
    state
        .rate_limiter
        .check_and_record(
            &format!("refresh_subscriptions_user:{uname}"),
            11,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({ "error": "订阅刷新过于频繁，请稍后再试" })),
            )
        })?;
    let cfg_snapshot = {
        let _guard = state.lock_user_config(&uname).await;
        recheck_authenticated_user(&state, &headers, &uname).await?;
        let cfg = load_user_config(&state.config_dir, &uname)
            .await
            .map_err(internal_error)?;
        ensure_config_revision(expected_revision, cfg.revision)?;
        if let Some(id) = query.id.as_deref() {
            if !cfg
                .subscriptions
                .iter()
                .any(|subscription| subscription.id == id)
            {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "error": "订阅源不存在" })),
                ));
            }
        }
        cfg
    };
    let _job_permit = state.try_acquire_public_job().map_err(|_| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({
                "error": "服务器订阅任务已满，请稍后重试"
            })),
        )
    })?;

    let semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(8));
    let mut tasks = tokio::task::JoinSet::new();
    for sub in cfg_snapshot.subscriptions.iter().filter(|subscription| {
        !subscription.url.is_empty()
            && query
                .id
                .as_deref()
                .map_or(subscription.enabled, |id| subscription.id == id)
    }) {
        let id = sub.id.clone();
        let url = sub.url.clone();
        let prefix = sub.prefix.clone().unwrap_or_else(|| sub.name.clone());
        let fetcher = state.fetcher.clone();
        let semaphore = semaphore.clone();
        tasks.spawn(async move {
            let _permit = semaphore.acquire_owned().await;
            (id, fetcher.fetch(&url, &prefix, true).await)
        });
    }

    let mut outcomes = std::collections::HashMap::new();
    while let Some(task) = tasks.join_next().await {
        if let Ok((id, outcome)) = task {
            outcomes.insert(id, outcome);
        }
    }

    let _guard = state.lock_user_config(&uname).await;
    recheck_authenticated_user(&state, &headers, &uname).await?;
    let mut cfg = load_user_config(&state.config_dir, &uname)
        .await
        .map_err(internal_error)?;
    ensure_config_revision(expected_revision, cfg.revision)?;
    let mut succeeded = 0_usize;
    let mut failed = 0_usize;
    for sub in cfg.subscriptions.iter_mut().filter(|subscription| {
        query
            .id
            .as_deref()
            .map_or(subscription.enabled, |id| subscription.id == id)
    }) {
        match outcomes.remove(&sub.id) {
            Some(Ok(res)) => {
                sub.nodes_count = Some(res.nodes.len());
                sub.user_info = res.user_info;
                sub.source_type = Some(res.source_type);
                sub.status = Some("online".into());
                sub.error = None;
                sub.updated_at = Some(res.updated_at);
                succeeded += 1;
            }
            Some(Err(error)) => {
                sub.status = Some("error".into());
                sub.error = Some(error);
                sub.updated_at = Some(chrono::Utc::now().to_rfc3339());
                failed += 1;
            }
            None if !sub.url.is_empty() => {
                sub.status = Some("error".into());
                sub.error = Some("订阅刷新任务异常终止".into());
                sub.updated_at = Some(chrono::Utc::now().to_rfc3339());
                failed += 1;
            }
            None => {}
        }
    }

    if succeeded > 0 || failed > 0 {
        cfg.revision = next_config_revision(cfg.revision)?;
        save_user_config_to_disk(&state.config_dir, &uname, &cfg)
            .await
            .map_err(internal_error)?;
    }

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("订阅刷新完成：{} 个成功，{} 个失败", succeeded, failed),
        "succeeded": succeeded,
        "failed": failed,
        "subscriptions": cfg.subscriptions,
        "revision": cfg.revision
    })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestSubPayload {
    pub url: String,
    pub prefix: Option<String>,
}

pub async fn test_subscription_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<TestSubPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let _ = get_authenticated_user(&state, &headers).await?;
    let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
    state
        .rate_limiter
        .check_and_record(
            &format!("test_subscription_ip:{ip}"),
            11,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({ "error": "订阅测试过于频繁，请稍后再试" })),
            )
        })?;
    let _job_permit = state.try_acquire_public_job().map_err(|_| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({
                "error": "服务器订阅任务已满，请稍后重试"
            })),
        )
    })?;

    if payload.prefix.as_ref().is_some_and(|prefix| {
        prefix.trim().is_empty()
            || prefix != prefix.trim()
            || prefix.len() > 128
            || prefix.chars().any(char::is_control)
    }) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "订阅前缀过长或包含非法内容" })),
        ));
    }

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
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PreviewRenamePayload {
    #[serde(default)]
    pub sample_nodes: Vec<serde_json::Value>,
    #[serde(default)]
    pub sample_names: Vec<String>,
    #[serde(default = "default_true")]
    pub enable_auto_flags: bool,
    #[serde(default = "default_true")]
    pub enable_clean_ad_and_rate: bool,
    #[serde(default)]
    pub custom_rename_rules: Vec<crate::models::CustomRenameRule>,
    #[serde(default)]
    pub default_region: String,
}

fn default_true() -> bool {
    true
}

pub async fn preview_rename_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<PreviewRenamePayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
    state
        .rate_limiter
        .check_and_record(
            &format!("preview_rename_ip:{ip}"),
            61,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({ "error": "预览请求过于频繁，请稍后再试" })),
            )
        })?;
    if payload
        .sample_names
        .len()
        .saturating_add(payload.sample_nodes.len())
        > 1_000
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "单次最多预览 1000 个节点名称" })),
        ));
    }
    let mut names = payload.sample_names;
    if names.is_empty() {
        for node in payload.sample_nodes {
            if let Some(n) = node.get("name").and_then(|s| s.as_str()) {
                names.push(n.to_string());
            }
        }
    }
    if names.iter().any(|name| name.len() > 1_024) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "节点名称不能超过 1024 字节" })),
        ));
    }
    if payload.custom_rename_rules.len() > 100
        || payload.custom_rename_rules.iter().any(|rule| {
            rule.search.len() > 1_024
                || rule.replace.len() > 1_024
                || rule.search.contains('\0')
                || rule.replace.contains('\0')
        })
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "自定义重命名规则过多、过长或包含非法内容" })),
        ));
    }
    for rule in payload
        .custom_rename_rules
        .iter()
        .filter(|rule| rule.enabled && rule.is_regex)
    {
        regex::Regex::new(&rule.search).map_err(|error| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": format!("自定义重命名正则无效: {error}")
                })),
            )
        })?;
    }
    if !payload.default_region.is_empty()
        && !crate::engine::renamer::REGION_FLAGS
            .iter()
            .any(|region| region.code == payload.default_region)
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "默认地区无效" })),
        ));
    }

    let mut results = Vec::new();
    for name in &names {
        let formatted = format_node_name(
            name,
            "",
            payload.enable_auto_flags,
            payload.enable_clean_ad_and_rate,
            &payload.custom_rename_rules,
            if payload.default_region.is_empty() {
                None
            } else {
                Some(&payload.default_region)
            },
        );
        results.push(serde_json::json!({
            "original": name,
            "formatted": formatted
        }));
    }

    Ok(Json(
        serde_json::json!({ "success": true, "results": results }),
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HealthTestPayload {
    #[serde(default = "default_timeout")]
    pub timeout_ms: u64,
    #[serde(default)]
    pub config: Option<UserConfig>,
}

fn default_timeout() -> u64 {
    2000
}

pub async fn nodes_health_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<HealthTestPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    if !(100..=10_000).contains(&payload.timeout_ms) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "测速超时必须在 100 到 10000 毫秒之间" })),
        ));
    }
    let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
    state
        .rate_limiter
        .check_and_record(
            &format!("node_health_ip:{ip}"),
            10,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({ "error": "测速请求过于频繁，请稍后再试" })),
            )
        })?;
    let _job_permit = state.try_acquire_public_job().map_err(|_| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({
                "error": "服务器公共计算任务已满，请稍后重试"
            })),
        )
    })?;

    let cfg = match check_auth(&state, &headers).await {
        Ok(user) => {
            let _guard = state.lock_user_config(&user.username).await;
            recheck_authenticated_user(&state, &headers, &user.username).await?;
            load_user_config(&state.config_dir, &user.username)
                .await
                .map_err(internal_error)?
        }
        Err(auth_error) => match payload.config {
            Some(config) => {
                validate_user_config(&config)?;
                config
            }
            None => return Err(auth_error),
        },
    };

    let fetch_specs: Vec<_> = cfg
        .subscriptions
        .iter()
        .filter(|subscription| subscription.enabled && !subscription.url.is_empty())
        .map(|subscription| {
            (
                subscription.url.clone(),
                subscription
                    .prefix
                    .clone()
                    .filter(|prefix| !prefix.is_empty())
                    .unwrap_or_else(|| subscription.name.clone()),
            )
        })
        .collect();
    let fetches = fetch_specs.into_iter().map(|(url, prefix)| {
        let fetcher = state.fetcher.clone();
        async move { fetcher.fetch(&url, &prefix, false).await }
    });
    let outcomes = stream::iter(fetches)
        .buffer_unordered(8)
        .collect::<Vec<_>>()
        .await;
    let source_failures = outcomes.iter().filter(|result| result.is_err()).count();
    let mut all_proxies = Vec::new();
    for result in outcomes.into_iter().flatten() {
        all_proxies.extend(result.nodes);
        if all_proxies.len() > crate::engine::aggregator::MAX_HEALTH_CHECK_NODES {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": format!(
                        "单次最多测速 {} 个节点，请减少已启用订阅",
                        crate::engine::aggregator::MAX_HEALTH_CHECK_NODES
                    )
                })),
            ));
        }
    }
    if all_proxies.is_empty() && source_failures > 0 {
        return Err((
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": "所有已启用订阅均拉取失败" })),
        ));
    }

    let results =
        crate::engine::aggregator::batch_test_proxies_health(&all_proxies, payload.timeout_ms)
            .await;
    let alive_count = results
        .iter()
        .filter(|result| result.get("alive").and_then(|value| value.as_bool()) == Some(true))
        .count();
    let alive_latencies: Vec<u64> = results
        .iter()
        .filter(|result| result.get("alive").and_then(|value| value.as_bool()) == Some(true))
        .filter_map(|result| result.get("latency").and_then(|value| value.as_u64()))
        .collect();
    let average_latency = if alive_latencies.is_empty() {
        0
    } else {
        alive_latencies.iter().sum::<u64>() / alive_latencies.len() as u64
    };

    Ok(Json(serde_json::json!({
        "success": true,
        "totalNodes": results.len(),
        "aliveCount": alive_count,
        "deadCount": results.len().saturating_sub(alive_count),
        "avgLatency": average_latency,
        "sourceFailures": source_failures,
        "proxies": results
    })))
}

// ── Access Logs ──────────────────────────────────────────────────────────────

const ACCESS_LOG_SCHEMA_VERSION: u64 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AccessLogDocument {
    schema_version: u64,
    username: String,
    logs: Vec<AccessLogEntry>,
}

impl AccessLogDocument {
    fn empty(username: &str) -> Self {
        Self {
            schema_version: ACCESS_LOG_SCHEMA_VERSION,
            username: username.to_string(),
            logs: Vec::new(),
        }
    }
}

async fn load_access_logs(file: &FilePath, username: &str) -> Result<AccessLogDocument, String> {
    let content = match crate::storage::read_to_string_limited(file, 1024 * 1024).await {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(AccessLogDocument::empty(username));
        }
        Err(error) => return Err(format!("读取访问日志失败: {error}")),
    };
    let document: AccessLogDocument =
        serde_json::from_str(&content).map_err(|error| format!("访问日志不是当前格式: {error}"))?;
    if document.schema_version != ACCESS_LOG_SCHEMA_VERSION {
        return Err(format!(
            "访问日志 schemaVersion {} 不受支持",
            document.schema_version
        ));
    }
    if !document.username.eq_ignore_ascii_case(username) {
        return Err("访问日志文件与用户名不匹配".to_string());
    }
    crate::security::validate_username(&document.username)
        .map_err(|error| format!("访问日志用户名无效: {error}"))?;
    if document.logs.len() > 100 {
        return Err(format!("用户 {username} 的访问日志超过 100 条限制"));
    }
    for entry in &document.logs {
        if entry.id.len() > 128
            || entry.ip.len() > 64
            || entry.ua.len() > 512
            || entry.log_type.len() > 128
            || entry.detail.len() > 1_024
            || !(100..=599).contains(&entry.status)
            || chrono::DateTime::parse_from_rfc3339(&entry.time).is_err()
            || [
                entry.id.as_str(),
                entry.ip.as_str(),
                entry.ua.as_str(),
                entry.log_type.as_str(),
                entry.detail.as_str(),
            ]
            .iter()
            .any(|value| value.contains('\0'))
        {
            return Err(format!("用户 {username} 的访问日志字段无效"));
        }
    }
    Ok(document)
}

pub(crate) async fn validate_access_log_storage(
    config_dir: &str,
    username: &str,
) -> Result<(), String> {
    let file = crate::storage::access_log_path(config_dir, username)?;
    load_access_logs(&file, username).await.map(|_| ())
}

pub async fn record_access_log(
    state: &AppState,
    username: &str,
    ip: &str,
    ua: &str,
    log_type: &str,
    status: u16,
    detail: &str,
) {
    if crate::security::validate_username(username).is_err() {
        tracing::error!(%username, "拒绝为无效用户名写入访问日志");
        return;
    }
    let users_guard = state.users.read().await;
    let user_exists = users_guard
        .iter()
        .any(|user| user.username.eq_ignore_ascii_case(username));
    if !user_exists {
        tracing::warn!(%username, "用户已不存在，跳过访问日志写入");
        return;
    }
    let _global_guard = state.access_log_lock.read().await;
    let _user_guard = state.lock_access_log(username).await;
    drop(users_guard);
    let file = match crate::storage::access_log_path(&state.config_dir, username) {
        Ok(file) => file,
        Err(error) => {
            tracing::error!(%error, "访问日志路径无效");
            return;
        }
    };
    let mut document = match load_access_logs(&file, username).await {
        Ok(document) => document,
        Err(error) => {
            tracing::error!(%error, "读取访问日志失败，拒绝覆盖现有文件");
            return;
        }
    };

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
            ua.chars().take(512).collect()
        },
        log_type: log_type.to_string(),
        status,
        detail: detail.chars().take(1_024).collect(),
    };
    document.logs.insert(0, entry);
    if document.logs.len() > 100 {
        document.logs.truncate(100);
    }

    if let Err(error) = crate::storage::write_json_atomic(&file, &document).await {
        tracing::error!(%error, "保存访问日志失败");
    }
}

pub async fn get_access_logs_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let _data_guard = state.data_lock.read().await;
    let uname = check_auth_with_data_lock(&state, &headers).await?.username;
    let _global_guard = state.access_log_lock.read().await;
    let _user_guard = state.lock_access_log(&uname).await;
    let file =
        crate::storage::access_log_path(&state.config_dir, &uname).map_err(internal_error)?;
    let document = load_access_logs(&file, &uname)
        .await
        .map_err(internal_error)?;
    Ok(Json(
        serde_json::to_value(document.logs).map_err(internal_error)?,
    ))
}

pub async fn clear_access_logs_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let _data_guard = state.data_lock.read().await;
    let uname = check_auth_with_data_lock(&state, &headers).await?.username;
    let _global_guard = state.access_log_lock.read().await;
    let _user_guard = state.lock_access_log(&uname).await;
    let file =
        crate::storage::access_log_path(&state.config_dir, &uname).map_err(internal_error)?;
    let document = AccessLogDocument::empty(&uname);
    crate::storage::write_json_atomic(&file, &document)
        .await
        .map_err(internal_error)?;
    Ok(Json(
        serde_json::json!({ "success": true, "message": "日志已清空" }),
    ))
}

// ── Transient JS Compilation & Previews ──────────────────────────────────────

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TransientCompilePayload {
    pub config: UserConfig,
    pub target: String,
    pub client_ua: Option<String>,
}

pub async fn compile_transient_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<TransientCompilePayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
    state
        .rate_limiter
        .check_and_record(
            &format!("transient_compile_ip:{ip}"),
            20,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({ "error": "编译请求过于频繁，请稍后再试" })),
            )
        })?;
    let _job_permit = state.try_acquire_public_job().map_err(|_| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({
                "error": "服务器公共计算任务已满，请稍后重试"
            })),
        )
    })?;
    validate_user_config(&payload.config)?;

    let ua = payload.client_ua.as_deref().unwrap_or_else(|| {
        headers
            .get(header::USER_AGENT)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
    });
    let target = payload.target.to_ascii_lowercase();
    if target == "js" {
        let content = compile_config_to_js(&payload.config, ua);
        return Ok(Json(serde_json::json!({
            "success": true,
            "content": content,
            "filename": "subhub-rules.js",
            "nodesCount": 0
        })));
    }
    if !matches!(
        target.as_str(),
        "clash" | "singbox" | "sing-box" | "surge" | "base64"
    ) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "不支持的编译目标" })),
        ));
    }

    let aggregated =
        crate::engine::aggregator::aggregate_clash_yaml(&payload.config, &state.fetcher, ua)
            .await
            .map_err(|error| {
                use crate::engine::aggregator::AggregationError;
                let status = match &error {
                    AggregationError::NoEnabledSubscriptions
                    | AggregationError::NoHealthyNodes
                    | AggregationError::Capacity(_) => StatusCode::UNPROCESSABLE_ENTITY,
                    AggregationError::UpstreamUnavailable => StatusCode::BAD_GATEWAY,
                    AggregationError::InvalidConfiguration(_) => StatusCode::BAD_REQUEST,
                    AggregationError::Serialization(_) => StatusCode::INTERNAL_SERVER_ERROR,
                };
                (
                    status,
                    Json(serde_json::json!({ "error": error.to_string() })),
                )
            })?;
    let compatible_proxies = aggregated
        .proxies
        .iter()
        .filter(|node| node_supported_by_target(node, &target))
        .cloned()
        .collect::<Vec<_>>();
    if target != "clash" && compatible_proxies.is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({
                "error": "没有目标客户端支持的节点协议"
            })),
        ));
    }
    let (content, filename, nodes_count) = match target.as_str() {
        "clash" => (aggregated.yaml, "subhub-clash.yaml", aggregated.total_nodes),
        "singbox" | "sing-box" => (
            convert_to_singbox_json(&compatible_proxies),
            "subhub-sing-box.json",
            compatible_proxies.len(),
        ),
        "surge" => (
            convert_to_surge_list(&compatible_proxies),
            "subhub-surge.list",
            compatible_proxies.len(),
        ),
        "base64" => (
            convert_to_base64(&compatible_proxies),
            "subhub-nodes.txt",
            compatible_proxies.len(),
        ),
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "不支持的编译目标" })),
            ));
        }
    };
    Ok(Json(serde_json::json!({
        "success": true,
        "content": content,
        "filename": filename,
        "nodesCount": nodes_count
    })))
}

pub async fn preview_config_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<UserConfig>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
    state
        .rate_limiter
        .check_and_record(
            &format!("preview_config_ip:{ip}"),
            61,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({ "error": "预览请求过于频繁，请稍后再试" })),
            )
        })?;
    validate_user_config(&payload)?;
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let js = compile_config_to_js(&payload, ua);
    Ok(Json(serde_json::json!({ "success": true, "js": js })))
}

#[derive(Deserialize)]
pub struct RulesQuery {
    pub token: Option<String>,
}

pub async fn serve_rules_js_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<RulesQuery>,
) -> Response {
    let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
    let bad_token_key = format!("sub_bad_token_ip:{ip}");
    if state
        .rate_limiter
        .check_and_record(
            &format!("subscription_request_ip:{ip}"),
            121,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .is_err()
    {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "订阅请求过于频繁，请稍后再试",
        )
            .into_response();
    }
    if let Err(remaining) = state.rate_limiter.check(&bad_token_key).await {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            format!(
                "Token 校验失败次数过多，请等待 {} 秒后再试",
                remaining.as_secs().max(1)
            ),
        )
            .into_response();
    }
    let token = query.token.or_else(|| {
        headers
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .map(|value| {
                value
                    .strip_prefix("Bearer ")
                    .unwrap_or(value)
                    .trim()
                    .to_string()
            })
    });
    let Some(token) = token.filter(|value| !value.is_empty()) else {
        let _ = state
            .rate_limiter
            .record_failure(
                &bad_token_key,
                10,
                std::time::Duration::from_secs(60),
                std::time::Duration::from_secs(300),
            )
            .await;
        return (StatusCode::UNAUTHORIZED, "Token 缺失").into_response();
    };
    let Some((user, cfg)) =
        crate::api::sub_handlers::find_config_by_subscription_token(&state, &token).await
    else {
        let _ = state
            .rate_limiter
            .record_failure(
                &bad_token_key,
                10,
                std::time::Duration::from_secs(60),
                std::time::Duration::from_secs(300),
            )
            .await;
        return (StatusCode::UNAUTHORIZED, "无效的订阅 Token").into_response();
    };
    state.rate_limiter.record_success(&bad_token_key).await;
    if crate::api::auth_handlers::is_user_disabled(&user) {
        return (StatusCode::FORBIDDEN, "该账号已被禁用").into_response();
    }
    if crate::api::sub_handlers::subscription_token_expired(&cfg) {
        return (StatusCode::FORBIDDEN, "订阅 Token 已过期").into_response();
    }

    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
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
    let uname = check_admin(&state, &headers).await?.username;

    let _data_guard = state.data_lock.write().await;
    let locked_admin = check_admin_with_data_lock(&state, &headers).await?;
    if !locked_admin.username.eq_ignore_ascii_case(&uname) {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "登录身份已变化，请重新登录" })),
        ));
    }
    let users = state.users.read().await;
    let mut configs = std::collections::BTreeMap::new();

    for u in users.iter() {
        let cfg = load_user_config(&state.config_dir, &u.username)
            .await
            .map_err(internal_error)?;
        configs.insert(u.username.clone(), cfg);
    }

    let snapshot =
        crate::backup::create_snapshot_value(users.clone(), configs, uname, "export".to_string())
            .map_err(internal_error)?;
    let snapshot_size = serde_json::to_vec(&snapshot).map_err(internal_error)?.len();
    if snapshot_size > crate::backup::MAX_SNAPSHOT_BYTES {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(serde_json::json!({ "error": "系统快照超过 64 MiB 导出限制" })),
        ));
    }
    Ok(Json(snapshot))
}

pub async fn admin_backup_restore_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let admin = check_admin(&state, &headers).await?;
    let session_token = crate::api::auth_handlers::session_token(&headers)
        .unwrap_or_default()
        .to_string();

    let (new_users, configs) = crate::backup::parse_snapshot(&payload).map_err(|error| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": error })),
        )
    })?;
    crate::backup::restore_snapshot_contents(
        &state.config_dir,
        &state,
        new_users,
        configs,
        Some((&session_token, &admin.username)),
    )
    .await
    .map_err(internal_error)?;

    Ok(Json(
        serde_json::json!({ "success": true, "message": "系统数据已成功从备份快照完全还原！" }),
    ))
}

pub async fn admin_get_backups_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let _backup_guard = state.backup_lock.lock().await;
    check_admin(&state, &headers).await?;
    let settings = crate::backup::load_backup_settings(&state.config_dir)
        .await
        .map_err(internal_error)?;
    let archives = crate::backup::list_backup_archives(&state.config_dir)
        .await
        .map_err(internal_error)?;
    Ok(Json(serde_json::json!({
        "settings": settings,
        "archives": archives
    })))
}

pub async fn admin_save_backup_settings_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(mut payload): Json<crate::backup::BackupSettings>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let _backup_guard = state.backup_lock.lock().await;
    check_admin(&state, &headers).await?;
    payload.last_backup_time = crate::backup::load_backup_settings(&state.config_dir)
        .await
        .map_err(internal_error)?
        .last_backup_time;
    crate::backup::validate_backup_settings(&payload).map_err(|error| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": error })),
        )
    })?;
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
    let admin = check_admin(&state, &headers).await?;
    let session_token = crate::api::auth_handlers::session_token(&headers)
        .unwrap_or_default()
        .to_string();
    let info = crate::backup::create_backup_archive(
        &state.config_dir,
        &state,
        "manual",
        Some((&session_token, &admin.username)),
    )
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

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RestoreBackupPayload {
    pub filename: String,
}

pub async fn admin_restore_backup_archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<RestoreBackupPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let admin = check_admin(&state, &headers).await?;
    let session_token = crate::api::auth_handlers::session_token(&headers)
        .unwrap_or_default()
        .to_string();
    let _backup_guard = state.backup_lock.lock().await;
    let (clean, _) = require_backup_archive(&state.config_dir, &payload.filename).await?;

    crate::backup::restore_backup_archive(
        &state.config_dir,
        &state,
        &clean,
        Some((&session_token, &admin.username)),
    )
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        )
    })?;

    Ok(Json(
        serde_json::json!({ "success": true, "message": format!("已成功从快照 {} 完整还原系统数据！", clean) }),
    ))
}

pub async fn admin_delete_backup_archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(filename): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let _backup_guard = state.backup_lock.lock().await;
    check_admin(&state, &headers).await?;
    let (clean, _) = require_backup_archive(&state.config_dir, &filename).await?;
    crate::backup::delete_backup_archive(&state.config_dir, &clean)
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
#[serde(deny_unknown_fields)]
pub struct BatchDeleteBackupsPayload {
    #[serde(default)]
    pub filenames: Vec<String>,
}

pub async fn admin_batch_delete_backups_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<BatchDeleteBackupsPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let clean_names = validate_backup_batch_names(&payload.filenames)
        .map_err(|error| request_error(StatusCode::BAD_REQUEST, error))?;
    let _backup_guard = state.backup_lock.lock().await;
    check_admin(&state, &headers).await?;
    for filename in &clean_names {
        require_backup_archive(&state.config_dir, filename).await?;
    }
    let mut count = 0;
    let mut failures = Vec::new();
    for filename in &clean_names {
        match crate::backup::delete_backup_archive(&state.config_dir, filename).await {
            Ok(()) => count += 1,
            Err(error) => failures.push(format!("{filename}: {error}")),
        }
    }
    if !failures.is_empty() {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "部分备份删除失败",
                "deletedCount": count,
                "failures": failures
            })),
        ));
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
    check_admin(&state, &headers).await?;
    let _backup_guard = state.backup_lock.lock().await;
    check_admin(&state, &headers).await?;
    let list = crate::backup::list_backup_archives(&state.config_dir)
        .await
        .map_err(internal_error)?;
    let mut cleared = 0_usize;
    let mut failures = Vec::new();
    for b in list {
        match crate::backup::delete_backup_archive(&state.config_dir, &b.filename).await {
            Ok(()) => cleared += 1,
            Err(error) => failures.push(format!("{}: {error}", b.filename)),
        }
    }
    if !failures.is_empty() {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "部分备份清理失败",
                "clearedCount": cleared,
                "failures": failures
            })),
        ));
    }
    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("已清空全部 {} 份快照文件", cleared),
        "clearedCount": cleared
    })))
}

pub async fn admin_download_backup_archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(filename): Path<String>,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let _backup_guard = state.backup_lock.lock().await;
    check_admin(&state, &headers).await?;
    let (clean, target) = require_backup_archive(&state.config_dir, &filename).await?;
    let size = tokio::fs::metadata(&target)
        .await
        .map_err(internal_error)?
        .len();
    if size > 64 * 1024 * 1024 {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(serde_json::json!({ "error": "备份文件超过 64 MiB 限制" })),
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
            format!("attachment; filename=\"{clean}\""),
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

// Only the canonical per-user path is supported. Missing and old files are errors.
pub async fn load_user_config(config_dir: &str, username: &str) -> Result<UserConfig, String> {
    let user_secret =
        crate::api::auth_handlers::load_user_secret_from_disk(config_dir, username).await?;
    load_user_config_with_secret(config_dir, username, &user_secret).await
}

pub(crate) async fn load_user_config_with_secret(
    config_dir: &str,
    username: &str,
    user_secret: &str,
) -> Result<UserConfig, String> {
    let file = crate::storage::user_config_path(config_dir, username)?;
    let content = crate::storage::read_to_string_limited(&file, 8 * 1024 * 1024)
        .await
        .map_err(|error| format!("读取用户配置 {} 失败: {error}", file.display()))?;
    let bundle: serde_json::Value = serde_json::from_str(&content)
        .map_err(|error| format!("用户配置 {} 不是 JSON: {error}", file.display()))?;
    let secret = user_secret.to_string();
    let username_owned = username.to_string();
    let decrypted = tokio::task::spawn_blocking(move || {
        crate::engine::crypto::decrypt_user_config_bundle(&bundle, &secret, &username_owned)
    })
    .await
    .map_err(|error| format!("配置解密任务失败: {error}"))?
    .map_err(|error| format!("用户配置 {} 无法解密: {error}", file.display()))?;
    let config: UserConfig = serde_json::from_value(decrypted)
        .map_err(|error| format!("用户配置 {} 不是当前格式: {error}", file.display()))?;
    validate_user_config_data(&config)
        .map_err(|error| format!("用户配置 {} 无效: {error}", file.display()))?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_user_config_isolation() {
        let temp_dir =
            std::env::temp_dir().join(format!("subhub_test_isolation_{}", rand::random::<u64>()));
        let _ = tokio::fs::create_dir_all(&temp_dir).await;
        let config_dir_str = temp_dir.to_str().unwrap();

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
            });
        crate::api::auth_handlers::save_user_config_to_disk_with_secret(
            config_dir_str,
            "admin",
            &admin_cfg,
            "admin-secret",
        )
        .await
        .unwrap();

        // 2. A missing per-user config is rejected instead of inheriting or generating data.
        assert!(
            load_user_config_with_secret(config_dir_str, "test", "test-secret")
                .await
                .is_err()
        );
        let test_cfg = UserConfig::default();
        crate::api::auth_handlers::save_user_config_to_disk_with_secret(
            config_dir_str,
            "test",
            &test_cfg,
            "test-secret",
        )
        .await
        .unwrap();
        let test_cfg = load_user_config_with_secret(config_dir_str, "test", "test-secret")
            .await
            .unwrap();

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
    async fn test_unversioned_canonical_config_is_rejected() {
        let temp_dir = std::env::temp_dir().join(format!(
            "subhub_test_unversioned_config_{}",
            rand::random::<u64>()
        ));
        let config_dir_str = temp_dir.to_str().unwrap();
        let path = crate::storage::user_config_path(config_dir_str, "test").unwrap();
        let mut value = serde_json::to_value(UserConfig::default()).unwrap();
        value.as_object_mut().unwrap().remove("schemaVersion");
        crate::storage::write_json_atomic(&path, &value)
            .await
            .unwrap();

        assert!(
            load_user_config_with_secret(config_dir_str, "test", "test-secret")
                .await
                .is_err()
        );
        let _ = tokio::fs::remove_dir_all(temp_dir).await;
    }

    #[tokio::test]
    async fn test_old_canonical_config_version_is_rejected() {
        let temp_dir = std::env::temp_dir().join(format!(
            "subhub_test_old_config_version_{}",
            rand::random::<u64>()
        ));
        let config_dir_str = temp_dir.to_str().unwrap();
        let path = crate::storage::user_config_path(config_dir_str, "test").unwrap();
        let mut value = serde_json::to_value(UserConfig::default()).unwrap();
        value["schemaVersion"] = serde_json::json!(0);
        crate::storage::write_json_atomic(&path, &value)
            .await
            .unwrap();

        assert!(
            load_user_config_with_secret(config_dir_str, "test", "test-secret")
                .await
                .is_err()
        );
        let _ = tokio::fs::remove_dir_all(temp_dir).await;
    }

    #[test]
    fn rejects_rules_that_break_generated_javascript() {
        let mut config = UserConfig::default();
        config
            .proxy_domains
            .push("example.com`,injected".to_string());
        assert!(validate_user_config_data(&config).is_err());
    }

    #[test]
    fn custom_mode_requires_a_non_empty_script() {
        let mut config = UserConfig {
            mode: "custom".to_string(),
            ..UserConfig::default()
        };
        assert!(validate_user_config_data(&config).is_err());

        config.custom_script = Some("function main(config) { return config; }".to_string());
        assert!(validate_user_config_data(&config).is_ok());
    }

    #[test]
    fn rejects_invalid_ip_and_auto_test_filters() {
        let mut config = UserConfig {
            proxy_ips: vec!["not-an-ip".into()],
            ..UserConfig::default()
        };
        assert!(validate_user_config_data(&config).is_err());

        config.proxy_ips = vec!["2001:db8::1".into(), "192.0.2.0/24".into()];
        config.auto_test_include_keywords = Some("(".into());
        assert!(validate_user_config_data(&config).is_err());

        config.auto_test_include_keywords = None;
        config.auto_test_scope = "custom".into();
        config.auto_test_regions.clear();
        assert!(validate_user_config_data(&config).is_err());
    }

    #[test]
    fn rejects_blank_or_untrimmed_dns_and_prefix_values() {
        let mut config = UserConfig {
            nameservers: vec![" ".into()],
            ..UserConfig::default()
        };
        assert!(validate_user_config_data(&config).is_err());

        config.nameservers = vec!["1.1.1.1 ".into()];
        assert!(validate_user_config_data(&config).is_err());

        config.nameservers = vec!["1.1.1.1".into()];
        config.subscriptions = vec![subscription("one", "work")];
        config.subscriptions[0].prefix = Some(" ".into());
        assert!(validate_user_config_data(&config).is_err());
    }

    fn subscription(id: &str, name: &str) -> crate::models::SubscriptionItem {
        crate::models::SubscriptionItem {
            id: id.to_string(),
            name: name.to_string(),
            url: "https://example.com/subscription".to_string(),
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
        }
    }

    #[test]
    fn rejects_proxy_group_namespace_collisions() {
        let mut config = UserConfig {
            custom_proxy_group_name: Some("DIRECT".to_string()),
            ..UserConfig::default()
        };
        assert!(validate_user_config_data(&config).is_err());

        config.custom_proxy_group_name = Some("🤖 AI 专线".to_string());
        assert!(validate_user_config_data(&config).is_err());

        config.custom_proxy_group_name = Some("group,with,commas".to_string());
        assert!(validate_user_config_data(&config).is_err());
    }

    #[test]
    fn rejects_duplicate_or_unsafe_subscription_names() {
        let mut config = UserConfig {
            subscriptions: vec![subscription("one", "工作"), subscription("two", "工作")],
            ..UserConfig::default()
        };
        assert!(validate_user_config_data(&config).is_err());

        config.subscriptions = vec![subscription("one", " 工作")];
        assert!(validate_user_config_data(&config).is_err());

        config.subscriptions = vec![subscription("one", "工作,备用")];
        assert!(validate_user_config_data(&config).is_err());

        config.subscriptions = vec![subscription("path/break", "工作")];
        assert!(validate_user_config_data(&config).is_err());

        config.subscriptions = vec![subscription("safe-id", "工作")];
        config.subscriptions[0].url.push(' ');
        assert!(validate_user_config_data(&config).is_err());
    }

    #[test]
    fn validates_derived_subscription_user_info() {
        let mut config = UserConfig {
            subscriptions: vec![subscription("safe-id", "工作")],
            ..UserConfig::default()
        };
        config.subscriptions[0].user_info = Some(serde_json::json!({
            "upload": 1,
            "download": 2,
            "total": 10,
            "used": 3,
            "remaining": 7,
            "percentUsed": 30,
            "expire": null
        }));
        assert!(validate_user_config_data(&config).is_ok());

        config.subscriptions[0].user_info.as_mut().unwrap()["used"] = serde_json::json!(4);
        assert!(validate_user_config_data(&config).is_err());

        config.subscriptions[0].user_info = Some(serde_json::json!({
            "upload": 1,
            "download": 2,
            "total": 10,
            "used": 3,
            "remaining": 7,
            "percentUsed": 31,
            "expire": null
        }));
        assert!(validate_user_config_data(&config).is_err());
    }

    #[test]
    fn validates_complete_backup_delete_batches_before_mutation() {
        assert!(validate_backup_batch_names(&[]).is_err());
        assert!(validate_backup_batch_names(&[
            "subhub_backup_one_manual.json".to_string(),
            "subhub_backup_one_manual.json".to_string(),
        ])
        .is_err());
        assert!(
            validate_backup_batch_names(&["../subhub_backup_one_manual.json".to_string()]).is_err()
        );

        let valid = validate_backup_batch_names(&[
            "subhub_backup_one_manual.json".to_string(),
            "subhub_backup_two_auto.json".to_string(),
        ])
        .unwrap();
        assert_eq!(valid.len(), 2);
    }
}
