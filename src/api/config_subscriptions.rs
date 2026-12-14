use crate::api::auth_handlers::{save_user_config_to_disk, AppState};
use crate::api::config_auth::get_authenticated_user;
use crate::api::config_loader::load_user_config;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Json,
};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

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

pub fn auto_refresh_interval_seconds(interval_minutes: u32) -> Option<u64> {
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
