use crate::api::auth_handlers::AppState;
use crate::api::config_loader::load_user_config;
use crate::api::record_access_log;
use crate::engine::aggregator::aggregate_clash_yaml_with_cache;
use crate::engine::format_converter::{
    convert_to_base64, convert_to_shadowrocket_config, convert_to_singbox_json_with,
    convert_to_surge_conf_with, convert_to_surge_list, describe_client_target,
    resolve_client_target,
};
use axum::{
    extract::{ConnectInfo, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use std::net::SocketAddr;

#[derive(Deserialize)]
pub struct SubQuery {
    pub token: Option<String>,
    pub target: Option<String>,
    pub force: Option<bool>,
    pub refresh: Option<bool>,
}

pub async fn unified_sub_handler(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    uri: axum::http::Uri,
    headers: HeaderMap,
    Query(query): Query<SubQuery>,
) -> Response {
    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let ip = crate::security::extract_client_ip(Some(addr.ip()), &headers, &state.client_ip);
    let ip_token_key = format!("sub_bad_token_ip:{}", ip);

    // 1. Anti Token Brute-Force Rate Limiter Check
    if let Err(remaining) = state.rate_limiter.check(&ip_token_key).await {
        let secs = remaining.as_secs().max(1);
        record_access_log(
            &state.config_dir,
            "admin",
            &ip,
            ua,
            "🚫 Token 爆破拦截",
            429,
            &format!(
                "该 IP 连续请求无效 Token 触发防扫描保护，剩余锁定 {} 秒",
                secs
            ),
        )
        .await;

        return (
            StatusCode::TOO_MANY_REQUESTS,
            format!("请求过于频繁，触发安全防护拦截，请等待 {} 秒后再试", secs),
        )
            .into_response();
    }

    let token = query.token.or_else(|| {
        headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.strip_prefix("Bearer ").unwrap_or(s).trim().to_string())
    });

    let token = match token {
        Some(t) if !t.is_empty() => t,
        _ => {
            record_access_log(
                &state.config_dir,
                "admin",
                &ip,
                ua,
                "🌐 订阅请求",
                401,
                "Token 缺失被拦截",
            )
            .await;
            return (StatusCode::UNAUTHORIZED, "Token 缺失").into_response();
        }
    };

    let users = state.users.read().await.clone();
    let mut matched_user = None;
    let mut matched_cfg = None;

    for u in &users {
        let cfg = load_user_config(&state.config_dir, &u.username, &u.password_hash).await;
        if cfg.subscription_token == token || cfg.share_link_matches(&token) {
            matched_user = Some(u.clone());
            matched_cfg = Some(cfg);
            break;
        }
    }

    // If not matched in memory users, search through all json files in config and data directory!
    if matched_cfg.is_none() {
        let dirs_to_check = [
            format!("{}/configs", state.config_dir),
            state.config_dir.clone(),
            "data/configs".to_string(),
            "data".to_string(),
        ];

        for d in dirs_to_check {
            if let Ok(mut entries) = tokio::fs::read_dir(&d).await {
                while let Ok(Some(entry)) = entries.next_entry().await {
                    let path = entry.path();
                    if path.extension().and_then(|s| s.to_str()) == Some("json") {
                        let fname = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or_default();
                        let uname = fname.strip_prefix("user_").unwrap_or(fname);
                        let cfg = load_user_config(
                            &state.config_dir,
                            uname,
                            "subhub_master_secret_fallback_v1",
                        )
                        .await;
                        if cfg.subscription_token == token || cfg.share_link_matches(&token) {
                            matched_cfg = Some(cfg);
                            break;
                        }
                    }
                }
            }
            if matched_cfg.is_some() {
                break;
            }
        }
    }

    let cfg = match matched_cfg {
        Some(c) => {
            state.rate_limiter.record_success(&ip_token_key).await;
            c
        }
        None => {
            use std::time::Duration;
            let lock_dur = state
                .rate_limiter
                .record_failure(
                    &ip_token_key,
                    10, // 10 bad tokens within 60s
                    Duration::from_secs(60),
                    Duration::from_secs(300), // 5-minute lock
                )
                .await;

            let detail = if let Some(dur) = lock_dur {
                format!("连续 10 次无效 Token，已触发 IP 封锁 {} 秒", dur.as_secs())
            } else {
                "无效 Token 拒绝访问".to_string()
            };

            record_access_log(
                &state.config_dir,
                "admin",
                &ip,
                ua,
                "🌐 订阅请求",
                401,
                &detail,
            )
            .await;
            return (StatusCode::UNAUTHORIZED, "无效的订阅 Token").into_response();
        }
    };

    let username = matched_user
        .as_ref()
        .map(|u| u.username.as_str())
        .unwrap_or("admin");

    if let Some(user) = &matched_user {
        if user.disabled.unwrap_or(false) {
            record_access_log(
                &state.config_dir,
                username,
                &ip,
                ua,
                "🌐 订阅请求",
                403,
                "账号已被禁用，暂停下发",
            )
            .await;
            return (StatusCode::FORBIDDEN, "该账号已被禁用，订阅已暂停下发").into_response();
        }
    }

    let via_share = cfg.share_link_matches(&token);
    if via_share && !cfg.share_link_active_at(chrono::Utc::now()) {
        record_access_log(
            &state.config_dir,
            username,
            &ip,
            ua,
            "🌐 订阅请求",
            403,
            "只读分享链接已到期",
        )
        .await;
        return (
            StatusCode::FORBIDDEN,
            "只读分享链接已到期，请让对方重新生成",
        )
            .into_response();
    }

    // Token Expiration Enforcement
    if let Some(exp_str) = &cfg.token_expires_at {
        let is_expired = if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(exp_str) {
            chrono::Utc::now() > dt
        } else if let Ok(dt) = chrono::NaiveDate::parse_from_str(exp_str, "%Y-%m-%d") {
            if let Some(ndt) = dt.and_hms_opt(23, 59, 59) {
                chrono::Utc::now().naive_utc() > ndt
            } else {
                false
            }
        } else {
            false
        };

        if is_expired {
            record_access_log(
                &state.config_dir,
                username,
                &ip,
                ua,
                "🌐 订阅请求",
                403,
                "Token 已过期失效被拦截",
            )
            .await;
            let message = if via_share {
                "分享链接对应的订阅已到期"
            } else {
                "该订阅 Token 已到期失效，请联系管理员续费或更新"
            };
            return (StatusCode::FORBIDDEN, message).into_response();
        }
    }

    // Determine target format from query (`target=`), path, or User-Agent sniff.
    let path = uri.path().to_lowercase();
    let (target, target_source) = resolve_client_target(&path, query.target.as_deref(), ua);
    let target_hint = describe_client_target(target);

    if query.force.unwrap_or(false) || query.refresh.unwrap_or(false) {
        let urls: Vec<&str> = cfg
            .subscriptions
            .iter()
            .map(|item| item.url.as_str())
            .collect();
        state.fetcher.clear_cache_urls(&urls).await;
    }

    match aggregate_clash_yaml_with_cache(
        &cfg,
        &state.fetcher,
        Some(std::path::Path::new(&state.config_dir)),
    )
    .await
    {
        Ok(agg) => {
            let mut res = match target {
                "singbox" => {
                    let json_str =
                        convert_to_singbox_json_with(&agg.proxies, &cfg.url_test_profile());
                    Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
                        .header(
                            header::CONTENT_DISPOSITION,
                            format!("attachment; filename=\"{}-singbox.json\"", username),
                        )
                        .header("profile-update-interval", "24")
                        .header("profile-title", format!("SubHub ({})", username))
                        .header(
                            "profile-web-page-url",
                            "https://github.com/wm1634208243/sub-hub",
                        )
                        .body(axum::body::Body::from(json_str))
                        .unwrap()
                }
                "surge" => {
                    let conf_str = convert_to_surge_conf_with(&agg.proxies, &cfg.url_test_profile());
                    Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
                        .header(
                            header::CONTENT_DISPOSITION,
                            format!("attachment; filename=\"{}-surge.conf\"", username),
                        )
                        .header("profile-update-interval", "24")
                        .header("profile-title", format!("SubHub Surge ({})", username))
                        .header(
                            "profile-web-page-url",
                            "https://github.com/wm1634208243/sub-hub",
                        )
                        .body(axum::body::Body::from(conf_str))
                        .unwrap()
                }
                "surge-list" => {
                    let list_str = convert_to_surge_list(&agg.proxies);
                    Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
                        .header(
                            header::CONTENT_DISPOSITION,
                            format!("attachment; filename=\"{}-surge.list\"", username),
                        )
                        .header("profile-update-interval", "24")
                        .header("profile-title", format!("SubHub Surge List ({})", username))
                        .header(
                            "profile-web-page-url",
                            "https://github.com/wm1634208243/sub-hub",
                        )
                        .body(axum::body::Body::from(list_str))
                        .unwrap()
                }
                "shadowrocket" => match convert_to_shadowrocket_config(&agg.yaml) {
                    Ok(config) => Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "text/yaml; charset=utf-8")
                        .header(
                            header::CONTENT_DISPOSITION,
                            format!("attachment; filename=\"{}-shadowrocket.yaml\"", username),
                        )
                        .header("profile-update-interval", "24")
                        .header(
                            "profile-title",
                            format!("SubHub Shadowrocket ({})", username),
                        )
                        .header(
                            "profile-web-page-url",
                            "https://github.com/wm1634208243/sub-hub",
                        )
                        .header(
                            "x-subhub-ruleset-note",
                            "remote RULE-SET via testingcf.jsdelivr.net; classical DOMAIN-SUFFIX fallbacks included",
                        )
                        .body(axum::body::Body::from(config))
                        .unwrap(),
                    Err(error) => {
                        tracing::error!("Failed to generate Shadowrocket config: {}", error);
                        (StatusCode::INTERNAL_SERVER_ERROR, "生成小火箭配置失败").into_response()
                    }
                },
                "base64" => {
                    let b64_str = convert_to_base64(&agg.proxies);
                    Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
                        .header(
                            header::CONTENT_DISPOSITION,
                            format!("attachment; filename=\"{}-nodes.txt\"", username),
                        )
                        .header("profile-update-interval", "24")
                        .header("profile-title", format!("SubHub ({})", username))
                        .header(
                            "profile-web-page-url",
                            "https://github.com/wm1634208243/sub-hub",
                        )
                        .body(axum::body::Body::from(b64_str))
                        .unwrap()
                }
                _ => {
                    // Default Clash YAML
                    Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "text/yaml; charset=utf-8")
                        .header(
                            header::CONTENT_DISPOSITION,
                            format!("attachment; filename=\"{}.yaml\"", username),
                        )
                        .header("profile-update-interval", "24")
                        .header("profile-title", format!("SubHub ({})", username))
                        .header(
                            "profile-web-page-url",
                            "https://github.com/wm1634208243/sub-hub",
                        )
                        .body(axum::body::Body::from(agg.yaml))
                        .unwrap()
                }
            };

            if let Some(ui) = &agg.user_info {
                if let Ok(val) = HeaderValue::from_str(ui) {
                    res.headers_mut()
                        .insert("subscription-userinfo", val.clone());
                    res.headers_mut().insert("Subscription-Userinfo", val);
                }
            }

            // Explainability: what format was chosen and why (query / path / ua)
            if let Ok(val) = HeaderValue::from_str(target) {
                res.headers_mut().insert("x-subhub-target", val);
            }
            if let Ok(val) = HeaderValue::from_str(target_source) {
                res.headers_mut().insert("x-subhub-target-source", val);
            }
            if let Ok(val) = HeaderValue::from_str(target_hint) {
                res.headers_mut().insert("x-subhub-target-hint", val);
            }
            if target_source == "ua" {
                if let Ok(val) = HeaderValue::from_str(
                    "append &target=clash|singbox|surge|shadowrocket|base64 to force format",
                ) {
                    res.headers_mut().insert("x-subhub-target-force", val);
                }
            }

            // Record successful access log
            let type_label = match target {
                "singbox" => "📦 Sing-Box 原生 JSON",
                "surge" => "⚡ Surge 完整配置",
                "surge-list" => "⚡ Surge 策略列表",
                "base64" => "🔗 Base64 单节点列表",
                "shadowrocket" => "🚀 Shadowrocket 配置订阅",
                _ => "🌟 Clash YAML 订阅",
            };

            record_access_log(
                &state.config_dir,
                username,
                &ip,
                ua,
                type_label,
                200,
                &format!(
                    "成功下发 {} 个聚合节点 · target={} ({})",
                    agg.total_nodes, target, target_source
                ),
            )
            .await;

            res
        }
        Err(e) => {
            record_access_log(
                &state.config_dir,
                username,
                &ip,
                ua,
                "🌐 订阅构建",
                500,
                &format!("生成订阅失败: {}", e),
            )
            .await;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("生成订阅失败: {}", e),
            )
                .into_response()
        }
    }
}
