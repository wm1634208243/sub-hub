use crate::api::auth_handlers::{check_auth, AppState};
use axum::{
    extract::{ConnectInfo, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub async fn health_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "success": true,
        "status": "healthy"
    }))
}

async fn writable_directory(path: &std::path::Path) -> bool {
    let Ok(metadata) = tokio::fs::metadata(path).await else {
        return false;
    };
    if !metadata.is_dir() || metadata.permissions().readonly() {
        return false;
    }
    tokio::fs::read_dir(path).await.is_ok()
}

pub async fn readiness_handler(State(state): State<AppState>) -> Response {
    let root = std::path::Path::new(&state.config_dir);
    let users_loaded = {
        let users = state.users.read().await;
        !users.is_empty()
            && users.iter().any(|user| {
                user.role == "admin" && !crate::api::auth_handlers::is_user_disabled(user)
            })
    };
    let ready = users_loaded
        && writable_directory(root).await
        && writable_directory(&root.join("configs")).await;
    let status = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(serde_json::json!({
            "success": ready,
            "status": if ready { "ready" } else { "not_ready" }
        })),
    )
        .into_response()
}

#[derive(Deserialize)]
pub struct VersionQuery {
    #[serde(default)]
    pub check: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionResponse {
    pub success: bool,
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub commit_hash: String,
    pub checked: bool,
    pub check_error: Option<String>,
    pub repo_url: String,
    pub is_docker: bool,
    pub is_git: bool,
    pub versions: Vec<serde_json::Value>,
}

fn parse_version_parts(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.trim().trim_start_matches('v').split('.');
    let parsed = [
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ];
    parts.next().is_none().then_some(parsed)
}

fn compare_semver(v1: &str, v2: &str) -> std::cmp::Ordering {
    match (parse_version_parts(v1), parse_version_parts(v2)) {
        (Some(left), Some(right)) => left.cmp(&right),
        (Some(_), None) => std::cmp::Ordering::Greater,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

async fn response_bytes_limited(
    mut response: reqwest::Response,
    max_bytes: usize,
    label: &str,
) -> Result<Vec<u8>, String> {
    if response
        .content_length()
        .is_some_and(|length| length > max_bytes as u64)
    {
        return Err(format!("{label}超过 {max_bytes} 字节限制"));
    }

    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("读取{label}失败: {error}"))?
    {
        if bytes.len().saturating_add(chunk.len()) > max_bytes {
            return Err(format!("{label}超过 {max_bytes} 字节限制"));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

pub async fn get_versions_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<VersionQuery>,
) -> Result<Json<VersionResponse>, (StatusCode, Json<serde_json::Value>)> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    let is_check = query.check.as_deref() == Some("true");
    let _job_permit = if is_check {
        check_auth(&state, &headers).await?;
        let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
        state
            .rate_limiter
            .check_and_record(
                &format!("version_check_ip:{ip}"),
                6,
                std::time::Duration::from_secs(60),
                std::time::Duration::from_secs(60),
            )
            .await
            .map_err(|_| {
                (
                    StatusCode::TOO_MANY_REQUESTS,
                    Json(serde_json::json!({ "error": "版本检查过于频繁，请稍后再试" })),
                )
            })?;
        Some(state.try_acquire_public_job().map_err(|_| {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({
                    "error": "服务器远程检查任务已满，请稍后重试"
                })),
            )
        })?)
    } else {
        None
    };

    let mut discovered: HashMap<String, serde_json::Value> = HashMap::new();
    discovered.insert(
        current_version.clone(),
        serde_json::json!({
            "version": current_version.clone(),
            "tag": format!("v{}", current_version),
            "name": format!("SubHub v{}", current_version),
            "publishedAt": "",
            "highlights": [
                "Rust 单二进制订阅聚合与格式转换",
                "按账号隔离的服务器 JSON 配置",
                "配置修订号冲突检测与全站快照"
            ],
            "changelogZh": "当前运行版本。完整变更请以 GitHub Release 为准。"
        }),
    );

    // Fetch remote GitHub Releases only when explicitly requested
    let mut check_error = None;
    if is_check {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(6))
            .build()
            .unwrap_or_default();

        let gh_url = "https://api.github.com/repos/wm1634208243/sub-hub/releases?per_page=30";
        match client
            .get(gh_url)
            .header("User-Agent", "SubHub-Updater")
            .header("Accept", "application/vnd.github.v3+json")
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                const MAX_RELEASE_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
                match response_bytes_limited(resp, MAX_RELEASE_RESPONSE_BYTES, "GitHub 发布数据")
                    .await
                    .and_then(|bytes| {
                        serde_json::from_slice::<Vec<serde_json::Value>>(&bytes)
                            .map_err(|error| format!("GitHub 发布数据解析失败: {error}"))
                    }) {
                    Ok(releases) => {
                        for r in releases {
                            if let Some(tag) = r.get("tag_name").and_then(|v| v.as_str()) {
                                let raw_ver = tag.strip_prefix('v').unwrap_or_default().trim();
                                if parse_version_parts(raw_ver).is_some() {
                                    let name =
                                        r.get("name").and_then(|v| v.as_str()).unwrap_or(tag);
                                    let body = r.get("body").and_then(|v| v.as_str()).unwrap_or("");
                                    let pub_at = r
                                        .get("published_at")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("");

                                    let existing = discovered.get(raw_ver);
                                    let mut highlights = existing
                                        .and_then(|e| e.get("highlights"))
                                        .cloned()
                                        .unwrap_or_else(|| serde_json::json!([]));

                                    // If highlights is empty or default, dynamically extract bullet items from body
                                    if (highlights.as_array().map(|a| a.is_empty()).unwrap_or(true)
                                        || highlights
                                            .as_array()
                                            .map(|a| a.len() <= 2)
                                            .unwrap_or(false))
                                        && !body.is_empty()
                                    {
                                        let mut extracted = Vec::new();
                                        for line in body.lines() {
                                            let trim_line = line.trim();
                                            if let Some(bullet) = trim_line
                                                .strip_prefix("- ")
                                                .or_else(|| trim_line.strip_prefix("* "))
                                            {
                                                let clean_b = bullet.trim();
                                                if !clean_b.is_empty() && extracted.len() < 6 {
                                                    extracted.push(serde_json::Value::String(
                                                        clean_b.to_string(),
                                                    ));
                                                }
                                            }
                                        }
                                        if !extracted.is_empty() {
                                            highlights = serde_json::Value::Array(extracted);
                                        } else {
                                            highlights = serde_json::json!([
                                                "官方 GitHub 稳定发布版",
                                                "请在服务器运行 install.sh，或更新容器镜像"
                                            ]);
                                        }
                                    }

                                    discovered.insert(raw_ver.to_string(), serde_json::json!({
                                "version": raw_ver,
                                "tag": tag,
                                "name": name,
                                "publishedAt": pub_at,
                                "highlights": highlights,
                                "changelogZh": if body.is_empty() { format!("### SubHub {tag}\n- 请在服务器运行 install.sh，或更新容器镜像完成升级。") } else { body.to_string() }
                            }));
                                }
                            }
                        }
                    }
                    Err(error) => check_error = Some(error),
                }
            }
            Ok(resp) => check_error = Some(format!("GitHub 返回 HTTP {}", resp.status())),
            Err(error) => check_error = Some(format!("GitHub 版本检查失败: {error}")),
        }
    }

    // Sort versions descending
    let mut ver_keys: Vec<String> = discovered.keys().cloned().collect();
    ver_keys.sort_by(|a, b| compare_semver(b, a));

    let latest_version = ver_keys
        .first()
        .cloned()
        .unwrap_or_else(|| current_version.clone());
    let has_update =
        compare_semver(&latest_version, &current_version) == std::cmp::Ordering::Greater;

    let mut versions_list = Vec::new();
    for (idx, k) in ver_keys.iter().enumerate() {
        if let Some(mut obj) = discovered.remove(k) {
            let is_latest = idx == 0;
            let is_curr = compare_semver(k, &current_version) == std::cmp::Ordering::Equal;
            let action_type = match compare_semver(k, &current_version) {
                std::cmp::Ordering::Greater => "upgrade",
                std::cmp::Ordering::Less => "history",
                std::cmp::Ordering::Equal => "current",
            };

            if let Some(m) = obj.as_object_mut() {
                m.insert("isLatest".into(), serde_json::Value::Bool(is_latest));
                m.insert("isCurrent".into(), serde_json::Value::Bool(is_curr));
                m.insert(
                    "actionType".into(),
                    serde_json::Value::String(action_type.into()),
                );
            }
            versions_list.push(obj);
        }
    }

    Ok(Json(VersionResponse {
        success: true,
        current_version: current_version.clone(),
        latest_version,
        has_update,
        commit_hash: option_env!("SUBHUB_COMMIT_HASH").unwrap_or("").into(),
        checked: is_check && check_error.is_none(),
        check_error,
        repo_url: "https://github.com/wm1634208243/sub-hub".into(),
        is_docker: std::path::Path::new("/.dockerenv").exists(),
        is_git: false,
        versions: versions_list,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_strict_three_part_versions() {
        assert_eq!(parse_version_parts("v2.5.7"), Some([2, 5, 7]));
        assert_eq!(parse_version_parts("2.5.7"), Some([2, 5, 7]));
        assert_eq!(parse_version_parts("v999.bad.1"), None);
        assert_eq!(parse_version_parts("2.5"), None);
        assert_eq!(parse_version_parts("2.5.7.1"), None);
        assert_eq!(
            compare_semver("2.10.0", "2.9.9"),
            std::cmp::Ordering::Greater
        );
    }
}
