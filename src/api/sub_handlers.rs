use crate::api::auth_handlers::{is_user_disabled, AppState};
use crate::api::config_handlers::{load_user_config, record_access_log};
use crate::engine::aggregator::{aggregate_clash_yaml, AggregationError};
use crate::engine::format_converter::{
    convert_to_base64, convert_to_singbox_json, convert_to_surge_list, detect_client_target,
    node_supported_by_target,
};
use axum::{
    extract::{ConnectInfo, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use serde::Deserialize;

fn aggregation_error_status(error: &AggregationError) -> StatusCode {
    match error {
        AggregationError::NoEnabledSubscriptions
        | AggregationError::NoHealthyNodes
        | AggregationError::Capacity(_) => StatusCode::UNPROCESSABLE_ENTITY,
        AggregationError::UpstreamUnavailable => StatusCode::BAD_GATEWAY,
        AggregationError::InvalidConfiguration(_) => StatusCode::BAD_REQUEST,
        AggregationError::Serialization(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub async fn find_config_by_subscription_token(
    state: &AppState,
    token: &str,
) -> Option<(crate::models::User, crate::models::UserConfig)> {
    if token.len() < 16
        || token.len() > 128
        || !token
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
    {
        return None;
    }
    let username = state.subscription_tokens.read().await.get(token).cloned()?;
    let _guard = state.lock_user_config(&username).await;
    let user = state
        .users
        .read()
        .await
        .iter()
        .find(|user| user.username.eq_ignore_ascii_case(&username))
        .cloned()?;
    let config = load_user_config(&state.config_dir, &user.username)
        .await
        .ok()?;
    (config.subscription_token == token).then_some((user, config))
}

pub fn subscription_token_expired(config: &crate::models::UserConfig) -> bool {
    config
        .token_expires_at
        .as_deref()
        .is_some_and(|expires_at| {
            chrono::DateTime::parse_from_rfc3339(expires_at)
                .map(|value| value.with_timezone(&chrono::Utc) <= chrono::Utc::now())
                .unwrap_or(true)
        })
}

#[derive(Deserialize)]
pub struct SubQuery {
    pub token: Option<String>,
    pub target: Option<String>,
    pub force: Option<bool>,
    pub refresh: Option<bool>,
}

pub async fn unified_sub_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    uri: axum::http::Uri,
    headers: HeaderMap,
    Query(query): Query<SubQuery>,
) -> Response {
    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
    let ip_token_key = format!("sub_bad_token_ip:{ip}");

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

    // 1. Anti Token Brute-Force Rate Limiter Check
    if let Err(remaining) = state.rate_limiter.check(&ip_token_key).await {
        let secs = remaining.as_secs().max(1);
        tracing::warn!(client_ip = %ip, remaining_seconds = secs, user_agent = %ua, "订阅 Token 请求因连续校验失败被临时锁定");

        return (
            StatusCode::TOO_MANY_REQUESTS,
            format!("请求过于频繁，触发安全防护拦截，请等待 {secs} 秒后再试"),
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
            let _ = state
                .rate_limiter
                .record_failure(
                    &ip_token_key,
                    10,
                    std::time::Duration::from_secs(60),
                    std::time::Duration::from_secs(300),
                )
                .await;
            tracing::warn!(client_ip = %ip, user_agent = %ua, "订阅请求缺少 Token");
            return (StatusCode::UNAUTHORIZED, "Token 缺失").into_response();
        }
    };

    let (matched_user, cfg) = match find_config_by_subscription_token(&state, &token).await {
        Some(result) => {
            state.rate_limiter.record_success(&ip_token_key).await;
            result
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

            tracing::warn!(
                client_ip = %ip,
                lock_seconds = lock_dur.map(|duration| duration.as_secs()).unwrap_or(0),
                user_agent = %ua,
                "订阅请求使用了无效 Token"
            );
            return (StatusCode::UNAUTHORIZED, "无效的订阅 Token").into_response();
        }
    };

    let username = matched_user.username.as_str();

    if is_user_disabled(&matched_user) {
        record_access_log(
            &state,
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

    if subscription_token_expired(&cfg) {
        record_access_log(
            &state,
            username,
            &ip,
            ua,
            "🌐 订阅请求",
            403,
            "订阅 Token 已过期",
        )
        .await;
        return (StatusCode::FORBIDDEN, "订阅 Token 已过期").into_response();
    }

    let _job_permit = match state.try_acquire_public_job() {
        Ok(permit) => permit,
        Err(_) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                "服务器订阅构建任务已满，请稍后重试",
            )
                .into_response();
        }
    };

    // Determine target format from path, query or user-agent auto-negotiation
    let path = uri.path().to_lowercase();
    let target = query.target.as_deref().unwrap_or_else(|| {
        if path.contains("singbox") || path.contains("sing-box") || path.contains("sb.json") {
            "singbox"
        } else if path.contains("surge") {
            "surge"
        } else if path.contains("base64") || path.contains("sub.txt") || path.contains("nodes.txt")
        {
            "base64"
        } else if path.contains("clash") {
            "clash"
        } else {
            detect_client_target(ua)
        }
    });
    let target = match target.to_ascii_lowercase().as_str() {
        "clash" | "mihomo" | "clash.meta" => "clash".to_string(),
        "singbox" | "sing-box" | "sfa" | "sfi" | "sfm" => "singbox".to_string(),
        "surge" => "surge".to_string(),
        "base64" | "shadowrocket" | "v2ray" => "base64".to_string(),
        _ => return (StatusCode::BAD_REQUEST, "不支持的订阅目标格式").into_response(),
    };

    if query.force.unwrap_or(false) || query.refresh.unwrap_or(false) {
        if state
            .rate_limiter
            .check_and_record(
                &format!("subscription_force:{username}:{ip}"),
                6,
                std::time::Duration::from_secs(60),
                std::time::Duration::from_secs(60),
            )
            .await
            .is_err()
        {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                "强制刷新请求过于频繁，请稍后再试",
            )
                .into_response();
        }
        for subscription in &cfg.subscriptions {
            state.fetcher.clear_cache(Some(&subscription.url)).await;
        }
    }

    match aggregate_clash_yaml(&cfg, &state.fetcher, ua).await {
        Ok(agg) => {
            let compatible_proxies = agg
                .proxies
                .iter()
                .filter(|node| node_supported_by_target(node, &target))
                .cloned()
                .collect::<Vec<_>>();
            if target != "clash" && compatible_proxies.is_empty() {
                record_access_log(
                    &state,
                    username,
                    &ip,
                    ua,
                    "🌐 订阅构建",
                    422,
                    "没有目标客户端支持的节点协议",
                )
                .await;
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "没有目标客户端支持的节点协议",
                )
                    .into_response();
            }

            let mut res = match target.as_str() {
                "singbox" => {
                    let json_str = convert_to_singbox_json(&compatible_proxies);
                    Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
                        .header(
                            header::CONTENT_DISPOSITION,
                            format!("attachment; filename=\"{username}-singbox.json\""),
                        )
                        .header("profile-update-interval", "24")
                        .header("profile-title", format!("SubHub ({username})"))
                        .header(
                            "profile-web-page-url",
                            "https://github.com/wm1634208243/sub-hub",
                        )
                        .body(axum::body::Body::from(json_str))
                        .unwrap()
                }
                "surge" => {
                    let list_str = convert_to_surge_list(&compatible_proxies);
                    Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
                        .header(
                            header::CONTENT_DISPOSITION,
                            format!("attachment; filename=\"{username}-surge.conf\""),
                        )
                        .header("profile-update-interval", "24")
                        .header("profile-title", format!("SubHub ({username})"))
                        .header(
                            "profile-web-page-url",
                            "https://github.com/wm1634208243/sub-hub",
                        )
                        .body(axum::body::Body::from(list_str))
                        .unwrap()
                }
                "base64" => {
                    let b64_str = convert_to_base64(&compatible_proxies);
                    Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
                        .header(
                            header::CONTENT_DISPOSITION,
                            format!("attachment; filename=\"{username}-nodes.txt\""),
                        )
                        .header("profile-update-interval", "24")
                        .header("profile-title", format!("SubHub ({username})"))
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
                            format!("attachment; filename=\"{username}.yaml\""),
                        )
                        .header("profile-update-interval", "24")
                        .header("profile-title", format!("SubHub ({username})"))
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

            // Record successful access log
            let type_label = match target.as_str() {
                "singbox" => "📦 Sing-Box 原生 JSON",
                "surge" => "⚡ Surge 策略列表",
                "base64" => "🔗 Base64 单节点列表",
                _ => "🌟 Clash YAML 订阅",
            };

            record_access_log(
                &state,
                username,
                &ip,
                ua,
                type_label,
                200,
                &format!(
                    "成功下发 {} 个聚合节点",
                    if target == "clash" {
                        agg.total_nodes
                    } else {
                        compatible_proxies.len()
                    }
                ),
            )
            .await;

            res
        }
        Err(e) => {
            let status = aggregation_error_status(&e);
            record_access_log(
                &state,
                username,
                &ip,
                ua,
                "🌐 订阅构建",
                status.as_u16(),
                &format!("生成订阅失败: {e}"),
            )
            .await;
            (status, format!("生成订阅失败: {e}")).into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_expected_aggregation_failures_to_client_and_upstream_statuses() {
        assert_eq!(
            aggregation_error_status(&AggregationError::NoEnabledSubscriptions),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            aggregation_error_status(&AggregationError::UpstreamUnavailable),
            StatusCode::BAD_GATEWAY
        );
        assert_eq!(
            aggregation_error_status(&AggregationError::Serialization("failed".into())),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[test]
    fn subscription_expiry_is_enforced() {
        let mut config = crate::models::UserConfig {
            token_expires_at: Some(
                (chrono::Utc::now() - chrono::Duration::seconds(1)).to_rfc3339(),
            ),
            ..crate::models::UserConfig::default()
        };
        assert!(subscription_token_expired(&config));

        config.token_expires_at =
            Some((chrono::Utc::now() + chrono::Duration::hours(1)).to_rfc3339());
        assert!(!subscription_token_expired(&config));

        config.token_expires_at = Some("invalid".to_string());
        assert!(subscription_token_expired(&config));
    }
}
