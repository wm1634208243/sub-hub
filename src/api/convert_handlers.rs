use crate::api::auth_handlers::AppState;
use crate::engine::format_converter::{
    build_clash_yaml_from_nodes, convert_to_base64, convert_to_clash_proxies_only,
    convert_to_loon_conf, convert_to_quanx_conf, convert_to_raw_links, convert_to_singbox_json,
    convert_to_surge_conf, detect_client_target, node_supported_by_target,
};
use crate::engine::renamer::format_node_name;
use crate::models::ProxyNode;
use axum::{
    extract::{ConnectInfo, Query, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use futures_util::stream::{self, StreamExt};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Deserialize, Debug)]
pub struct ConvertQuery {
    pub url: Option<String>,
    pub target: Option<String>,
    pub emoji: Option<bool>,
    pub udp: Option<bool>,
    pub skip_cert_verify: Option<bool>,
    pub preserve_user_info: Option<bool>,
    pub include: Option<String>,
    pub exclude: Option<String>,
    pub filename: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct ConvertPreviewPayload {
    pub url: String,
    pub target: Option<String>,
    pub emoji: Option<bool>,
    pub udp: Option<bool>,
    pub skip_cert_verify: Option<bool>,
    pub preserve_user_info: Option<bool>,
    pub include: Option<String>,
    pub exclude: Option<String>,
}

#[derive(Serialize)]
pub struct ConvertPreviewResponse {
    pub success: bool,
    pub content: String,
    pub target: String,
    #[serde(rename = "nodesCount")]
    pub nodes_count: usize,
    #[serde(rename = "skippedNodes")]
    pub skipped_nodes: usize,
    #[serde(rename = "userInfo")]
    pub user_info: Option<serde_json::Value>,
    #[serde(rename = "detectedCountries")]
    pub detected_countries: Vec<serde_json::Value>,
    #[serde(rename = "sampleNodes")]
    pub sample_nodes: Vec<serde_json::Value>,
}

fn is_direct_source(value: &str) -> bool {
    [
        "http://",
        "https://",
        "vless://",
        "vmess://",
        "trojan://",
        "ss://",
        "hysteria2://",
        "hy2://",
        "tuic://",
    ]
    .iter()
    .any(|scheme| value.starts_with(scheme))
}

fn split_conversion_sources(input: &str) -> Vec<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    // JSON/YAML and wrapped Base64 must reach the content parser as one block.
    let looks_structured = trimmed.starts_with('{')
        || trimmed.starts_with('[')
        || trimmed.starts_with("proxies:")
        || trimmed.starts_with("port:")
        || trimmed.starts_with("mixed-port:")
        || trimmed.contains("\nproxies:");
    if looks_structured {
        return vec![trimmed.to_string()];
    }

    let pipe_parts = trimmed
        .split('|')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    if pipe_parts.len() > 1 && pipe_parts.iter().all(|value| is_direct_source(value)) {
        return pipe_parts.into_iter().map(str::to_string).collect();
    }

    let line_parts = trimmed
        .lines()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    if line_parts.len() > 1 && line_parts.iter().all(|value| is_direct_source(value)) {
        return line_parts.into_iter().map(str::to_string).collect();
    }

    vec![trimmed.to_string()]
}

fn is_supported_target(target: &str) -> bool {
    matches!(
        target,
        "clash"
            | "mihomo"
            | "clash.meta"
            | "clash_proxies"
            | "clash-proxies"
            | "proxies"
            | "singbox"
            | "sing-box"
            | "sfa"
            | "sfi"
            | "sfm"
            | "surge"
            | "loon"
            | "quanx"
            | "quantumultx"
            | "quantumult_x"
            | "raw"
            | "nodes"
            | "links"
            | "base64"
            | "shadowrocket"
            | "v2ray"
    )
}

fn validate_download_filename(filename: &str) -> Result<(), &'static str> {
    if filename.is_empty()
        || filename != filename.trim()
        || matches!(filename, "." | "..")
        || filename.len() > 128
        || !filename.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-' | ' ')
        })
    {
        return Err("下载文件名格式无效");
    }
    Ok(())
}

fn compatible_nodes(nodes: Vec<ProxyNode>, target: &str) -> (Vec<ProxyNode>, usize) {
    let total = nodes.len();
    let compatible = nodes
        .into_iter()
        .filter(|node| node_supported_by_target(node, target))
        .collect::<Vec<_>>();
    let skipped = total.saturating_sub(compatible.len());
    (compatible, skipped)
}

fn deduplicate_and_uniquify(nodes: Vec<ProxyNode>) -> Vec<ProxyNode> {
    let mut identities = HashSet::new();
    let mut names = HashSet::from([
        "DIRECT".to_string(),
        "REJECT".to_string(),
        "GLOBAL".to_string(),
        "🚀 节点选择".to_string(),
        "⚡ 自动优选".to_string(),
        "🤖 AI 专线".to_string(),
        "🎬 国际流媒体".to_string(),
        "🐟 漏网之鱼".to_string(),
        "direct".to_string(),
    ]);
    let mut result = Vec::new();

    for mut node in nodes {
        let mut value = match serde_json::to_value(&node) {
            Ok(serde_json::Value::Object(map)) => map,
            _ => continue,
        };
        value.remove("name");
        let identity = match serde_json::to_string(&value) {
            Ok(identity) => identity,
            Err(_) => continue,
        };
        if !identities.insert(identity) {
            continue;
        }

        let base = if node.name.trim().is_empty() {
            "Node".to_string()
        } else {
            node.name.trim().chars().take(480).collect()
        };
        let mut unique = base.clone();
        for suffix in 2_u64.. {
            if names.insert(unique.clone()) {
                break;
            }
            unique = format!("{base} ({suffix})");
        }
        node.name = unique;
        result.push(node);
    }
    result
}

#[derive(Clone, Copy)]
struct ConversionOptions<'a> {
    emoji: bool,
    udp: bool,
    skip_cert_verify: bool,
    preserve_user_info: bool,
    include_regex: Option<&'a str>,
    exclude_regex: Option<&'a str>,
}

/// Fetch, merge, and filter nodes from multiple raw links / sub URLs
async fn process_conversion_nodes(
    state: &AppState,
    raw_url_input: &str,
    options: ConversionOptions<'_>,
) -> Result<(Vec<ProxyNode>, Option<serde_json::Value>, Option<String>), String> {
    let input = raw_url_input.trim();
    if input.is_empty() {
        return Err("源订阅链接或节点内容不能为空".into());
    }

    let urls_to_fetch = split_conversion_sources(input);

    if urls_to_fetch.is_empty() {
        return Err("未提取到有效的订阅地址或节点内容".into());
    }
    if urls_to_fetch.len() > 20 {
        return Err("单次转换最多允许 20 个订阅源".into());
    }

    let mut merged_nodes: Vec<ProxyNode> = Vec::new();
    let mut agg_upload: u64 = 0;
    let mut agg_download: u64 = 0;
    let mut agg_total: u64 = 0;
    let mut min_expire: Option<u64> = None;
    let mut has_user_info = false;

    let fetches = urls_to_fetch
        .into_iter()
        .enumerate()
        .map(|(source_index, url)| async move {
            let result = state.fetcher.fetch(&url, "", false).await;
            (source_index, result)
        });
    let mut outcomes = stream::iter(fetches)
        .buffer_unordered(8)
        .collect::<Vec<_>>()
        .await;
    outcomes.sort_by_key(|(source_index, _)| *source_index);
    for (source_index, outcome) in outcomes {
        match outcome {
            Ok(res) => {
                if options.preserve_user_info {
                    if let Some(ui) = res.user_info {
                        has_user_info = true;
                        if let Some(up) = ui.get("upload").and_then(|v| v.as_u64()) {
                            agg_upload = agg_upload.saturating_add(up);
                        }
                        if let Some(down) = ui.get("download").and_then(|v| v.as_u64()) {
                            agg_download = agg_download.saturating_add(down);
                        }
                        if let Some(tot) = ui.get("total").and_then(|v| v.as_u64()) {
                            agg_total = agg_total.saturating_add(tot);
                        }
                        if let Some(exp) = ui.get("expire").and_then(|v| v.as_u64()) {
                            min_expire = Some(min_expire.map_or(exp, |curr| curr.min(exp)));
                        }
                    }
                }
                merged_nodes.extend(res.nodes);
                if merged_nodes.len() > 20_000 {
                    return Err("单次转换的节点总数不能超过 20000".into());
                }
            }
            Err(e) => {
                tracing::warn!(
                    source_number = source_index + 1,
                    error = %e,
                    "公共订阅转换源拉取失败"
                );
            }
        }
    }

    if merged_nodes.is_empty() {
        return Err("未能从提供的订阅源或节点中解析出任何有效代理节点".into());
    }

    // Filter by include / exclude regex
    let compile_filter = |label: &str, pattern: Option<&str>| -> Result<Option<Regex>, String> {
        let Some(pattern) = pattern.filter(|value| !value.trim().is_empty()) else {
            return Ok(None);
        };
        if pattern.len() > 1_024 {
            return Err(format!("{label}正则不能超过 1024 字节"));
        }
        Regex::new(pattern.trim())
            .map(Some)
            .map_err(|error| format!("{label}正则无效: {error}"))
    };
    let inc_re = compile_filter("包含", options.include_regex)?;
    let exc_re = compile_filter("排除", options.exclude_regex)?;

    let mut filtered_nodes = Vec::new();
    for mut node in merged_nodes {
        if let Some(re) = &inc_re {
            if !re.is_match(&node.name) {
                continue;
            }
        }
        if let Some(re) = &exc_re {
            if re.is_match(&node.name) {
                continue;
            }
        }

        // Apply emoji and renaming
        if options.emoji {
            node.name = format_node_name(&node.name, &node.server, true, true, &[], None);
        }

        // Apply UDP and Skip Cert Verify overrides
        node.udp = Some(options.udp);
        if options.skip_cert_verify {
            node.skip_cert_verify = Some(true);
        }

        filtered_nodes.push(node);
    }

    let filtered_nodes = deduplicate_and_uniquify(filtered_nodes);
    if filtered_nodes.is_empty() {
        return Err("所有节点均被正则规则过滤排除，无可用节点".into());
    }

    let user_info_header = if has_user_info
        || agg_total > 0
        || agg_upload > 0
        || agg_download > 0
        || min_expire.is_some()
    {
        let mut s = format!("upload={agg_upload}; download={agg_download}; total={agg_total}");
        if let Some(exp) = min_expire {
            let exp_sec = if exp > 100_000_000_000 {
                exp / 1000
            } else {
                exp
            };
            s.push_str(&format!("; expire={exp_sec}"));
        }
        Some(s)
    } else {
        None
    };

    let user_info_json = if has_user_info {
        let used = agg_upload.saturating_add(agg_download);
        let percent_used = if agg_total > 0 {
            (((used as f64 / agg_total as f64) * 100.0).round() as u32).min(100)
        } else {
            0
        };
        Some(serde_json::json!({
            "upload": agg_upload,
            "download": agg_download,
            "total": agg_total,
            "used": used,
            "remaining": agg_total.saturating_sub(used),
            "percentUsed": percent_used,
            "expire": min_expire
        }))
    } else {
        None
    };

    Ok((filtered_nodes, user_info_json, user_info_header))
}

/// GET /api/convert - Universal Conversion Subscription Endpoint for All Clients
pub async fn universal_convert_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<ConvertQuery>,
) -> Response {
    let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
    if state
        .rate_limiter
        .check_and_record(
            &format!("convert_ip:{ip}"),
            11,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .is_err()
    {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "转换请求过于频繁，请稍后再试",
        )
            .into_response();
    }
    let _job_permit = match state.try_acquire_public_job() {
        Ok(permit) => permit,
        Err(_) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                "服务器公共计算任务已满，请稍后重试",
            )
                .into_response();
        }
    };
    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let target = query
        .target
        .as_deref()
        .unwrap_or_else(|| detect_client_target(ua))
        .to_ascii_lowercase();
    if !is_supported_target(&target) {
        return (StatusCode::BAD_REQUEST, "不支持的转换目标格式").into_response();
    }
    if let Some(filename) = query.filename.as_deref() {
        if let Err(error) = validate_download_filename(filename) {
            return (StatusCode::BAD_REQUEST, error).into_response();
        }
    }
    let raw_url = match query.url {
        Some(u) if !u.trim().is_empty() => u,
        _ => return (StatusCode::BAD_REQUEST, "缺少 url 参数").into_response(),
    };

    let emoji = query.emoji.unwrap_or(true);
    let udp = query.udp.unwrap_or(true);
    let skip_cert = query.skip_cert_verify.unwrap_or(false);
    let preserve_user_info = query.preserve_user_info.unwrap_or(true);

    let (nodes, _ui_json, ui_header) = match process_conversion_nodes(
        &state,
        &raw_url,
        ConversionOptions {
            emoji,
            udp,
            skip_cert_verify: skip_cert,
            preserve_user_info,
            include_regex: query.include.as_deref(),
            exclude_regex: query.exclude.as_deref(),
        },
    )
    .await
    {
        Ok(res) => res,
        Err(e) => return (StatusCode::BAD_REQUEST, format!("订阅转换失败: {e}")).into_response(),
    };

    let (nodes, skipped_nodes) = compatible_nodes(nodes, &target);
    if nodes.is_empty() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            "输入中没有目标客户端支持的节点协议",
        )
            .into_response();
    }

    let (content, content_type, filename) = match target.as_str() {
        "clash" | "mihomo" | "clash.meta" => {
            let y = build_clash_yaml_from_nodes(&nodes, udp);
            (
                y,
                "text/yaml; charset=utf-8",
                query.filename.unwrap_or_else(|| "SubHub-Clash.yaml".into()),
            )
        }
        "clash_proxies" | "clash-proxies" | "proxies" => {
            let y = convert_to_clash_proxies_only(&nodes);
            (
                y,
                "text/yaml; charset=utf-8",
                query
                    .filename
                    .unwrap_or_else(|| "SubHub-Proxies.yaml".into()),
            )
        }
        "singbox" | "sing-box" | "sfa" | "sfi" | "sfm" => {
            let j = convert_to_singbox_json(&nodes);
            (
                j,
                "application/json; charset=utf-8",
                query
                    .filename
                    .unwrap_or_else(|| "SubHub-SingBox.json".into()),
            )
        }
        "surge" => {
            let c = convert_to_surge_conf(&nodes);
            (
                c,
                "text/plain; charset=utf-8",
                query.filename.unwrap_or_else(|| "SubHub-Surge.conf".into()),
            )
        }
        "loon" => {
            let c = convert_to_loon_conf(&nodes);
            (
                c,
                "text/plain; charset=utf-8",
                query.filename.unwrap_or_else(|| "SubHub-Loon.conf".into()),
            )
        }
        "quanx" | "quantumultx" | "quantumult_x" => {
            let c = convert_to_quanx_conf(&nodes);
            (
                c,
                "text/plain; charset=utf-8",
                query
                    .filename
                    .unwrap_or_else(|| "SubHub-QuantumultX.conf".into()),
            )
        }
        "raw" | "nodes" | "links" => {
            let r = convert_to_raw_links(&nodes);
            (
                r,
                "text/plain; charset=utf-8",
                query.filename.unwrap_or_else(|| "SubHub-Nodes.txt".into()),
            )
        }
        "base64" | "shadowrocket" | "v2ray" => {
            let b = convert_to_base64(&nodes);
            (
                b,
                "text/plain; charset=utf-8",
                query.filename.unwrap_or_else(|| "SubHub-Base64.txt".into()),
            )
        }
        _ => unreachable!("target was validated before conversion"),
    };

    let mut resp = (StatusCode::OK, content).into_response();
    let resp_headers = resp.headers_mut();

    if let Ok(v) = HeaderValue::from_str(content_type) {
        resp_headers.insert(header::CONTENT_TYPE, v);
    }
    let disp = format!("attachment; filename=\"{filename}\"");
    if let Ok(v) = HeaderValue::from_str(&disp) {
        resp_headers.insert(header::CONTENT_DISPOSITION, v);
    }
    if let Some(ui_h) = ui_header {
        if let Ok(v) = HeaderValue::from_str(&ui_h) {
            resp_headers.insert(HeaderName::from_static("subscription-userinfo"), v);
        }
    }
    if skipped_nodes > 0 {
        if let Ok(value) = HeaderValue::from_str(&skipped_nodes.to_string()) {
            resp_headers.insert(HeaderName::from_static("x-subhub-skipped-nodes"), value);
        }
    }

    resp
}

/// POST /api/convert/preview - Instant Web Preview and Node Inspection
pub async fn universal_convert_preview_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<ConvertPreviewPayload>,
) -> Result<Json<ConvertPreviewResponse>, (StatusCode, Json<serde_json::Value>)> {
    let ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
    state
        .rate_limiter
        .check_and_record(
            &format!("convert_preview_ip:{ip}"),
            11,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({ "error": "转换请求过于频繁，请稍后再试" })),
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
    let emoji = payload.emoji.unwrap_or(true);
    let udp = payload.udp.unwrap_or(true);
    let skip_cert = payload.skip_cert_verify.unwrap_or(false);
    let preserve_user_info = payload.preserve_user_info.unwrap_or(true);
    let target = payload
        .target
        .as_deref()
        .unwrap_or("clash")
        .to_ascii_lowercase();
    if !is_supported_target(&target) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "不支持的转换目标格式" })),
        ));
    }

    let (nodes, user_info, _ui_header) = process_conversion_nodes(
        &state,
        &payload.url,
        ConversionOptions {
            emoji,
            udp,
            skip_cert_verify: skip_cert,
            preserve_user_info,
            include_regex: payload.include.as_deref(),
            exclude_regex: payload.exclude.as_deref(),
        },
    )
    .await
    .map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e })),
        )
    })?;

    let (nodes, skipped_nodes) = compatible_nodes(nodes, &target);
    if nodes.is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({ "error": "输入中没有目标客户端支持的节点协议" })),
        ));
    }

    let content = match target.as_str() {
        "clash" | "mihomo" | "clash.meta" => build_clash_yaml_from_nodes(&nodes, udp),
        "clash_proxies" | "clash-proxies" | "proxies" => convert_to_clash_proxies_only(&nodes),
        "singbox" | "sing-box" | "sfa" | "sfi" | "sfm" => convert_to_singbox_json(&nodes),
        "surge" => convert_to_surge_conf(&nodes),
        "loon" => convert_to_loon_conf(&nodes),
        "quanx" | "quantumultx" | "quantumult_x" => convert_to_quanx_conf(&nodes),
        "raw" | "nodes" | "links" => convert_to_raw_links(&nodes),
        "base64" | "shadowrocket" | "v2ray" => convert_to_base64(&nodes),
        _ => unreachable!("target was validated before conversion"),
    };

    // Calculate country distribution and sample nodes
    let mut country_counts: HashMap<String, usize> = HashMap::new();
    let mut sample_nodes = Vec::new();

    for (idx, n) in nodes.iter().enumerate() {
        let mut region = "其他".to_string();
        if n.name.contains("🇭🇰") || n.name.contains("香港") || n.name.contains("HK") {
            region = "🇭🇰 香港".into();
        } else if n.name.contains("🇯🇵")
            || n.name.contains("日本")
            || n.name.contains("JP")
            || n.name.contains("东京")
        {
            region = "🇯🇵 日本".into();
        } else if n.name.contains("🇺🇸") || n.name.contains("美国") || n.name.contains("US")
        {
            region = "🇺🇸 美国".into();
        } else if n.name.contains("🇸🇬") || n.name.contains("新加坡") || n.name.contains("SG")
        {
            region = "🇸🇬 新加坡".into();
        } else if n.name.contains("🇹🇼") || n.name.contains("台湾") || n.name.contains("TW")
        {
            region = "🇹🇼 台湾".into();
        } else if n.name.contains("🇰🇷") || n.name.contains("韩国") || n.name.contains("KR")
        {
            region = "🇰🇷 韩国".into();
        } else if n.name.contains("🇬🇧") || n.name.contains("英国") || n.name.contains("UK")
        {
            region = "🇬🇧 英国".into();
        } else if n.name.contains("🇩🇪") || n.name.contains("德国") || n.name.contains("DE")
        {
            region = "🇩🇪 德国".into();
        }
        *country_counts.entry(region.clone()).or_insert(0) += 1;

        if idx < 20 {
            sample_nodes.push(serde_json::json!({
                "name": n.name,
                "type": n.node_type.to_uppercase(),
                "server": n.server,
                "port": n.port,
                "country": region
            }));
        }
    }

    let mut detected_countries: Vec<serde_json::Value> = country_counts
        .into_iter()
        .map(|(k, v)| serde_json::json!({ "label": k, "count": v }))
        .collect();
    detected_countries.sort_by(|a, b| {
        b.get("count")
            .and_then(|v| v.as_u64())
            .unwrap_or(0)
            .cmp(&a.get("count").and_then(|v| v.as_u64()).unwrap_or(0))
    });

    Ok(Json(ConvertPreviewResponse {
        success: true,
        content,
        target,
        nodes_count: nodes.len(),
        skipped_nodes,
        user_info,
        detected_countries,
        sample_nodes,
    }))
}

#[cfg(test)]
mod tests {
    use super::{deduplicate_and_uniquify, split_conversion_sources, validate_download_filename};
    use crate::models::ProxyNode;

    #[test]
    fn keeps_structured_and_wrapped_content_intact() {
        let json = "{\n  \"outbounds\": []\n}";
        assert_eq!(split_conversion_sources(json), vec![json]);

        let wrapped_base64 = "dmxlc3M6Ly9pZApleGFtcGxl";
        assert_eq!(
            split_conversion_sources(wrapped_base64),
            vec![wrapped_base64]
        );
    }

    #[test]
    fn splits_only_explicit_source_lists() {
        let sources = "https://one.example/sub\nvless://id@two.example:443";
        assert_eq!(
            split_conversion_sources(sources),
            vec!["https://one.example/sub", "vless://id@two.example:443"]
        );
    }

    #[test]
    fn removes_connection_duplicates_and_reserves_group_names() {
        let first = ProxyNode {
            name: "🚀 节点选择".into(),
            node_type: "ss".into(),
            server: "192.0.2.1".into(),
            port: 8388,
            cipher: Some("aes-256-gcm".into()),
            password: Some("secret".into()),
            ..Default::default()
        };
        let mut duplicate = first.clone();
        duplicate.name = "same connection".into();
        let mut second = first.clone();
        second.server = "192.0.2.2".into();

        let result = deduplicate_and_uniquify(vec![first, duplicate, second]);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].name, "🚀 节点选择 (2)");
        assert_eq!(result[1].name, "🚀 节点选择 (3)");
    }

    #[test]
    fn accepts_only_canonical_download_filenames() {
        assert!(validate_download_filename("SubHub-Clash.yaml").is_ok());
        assert!(validate_download_filename("my config.json").is_ok());
        for invalid in ["", ".", "..", " leading.yaml", "trailing.yaml ", "bad/name"] {
            assert!(validate_download_filename(invalid).is_err(), "{invalid:?}");
        }
    }
}
