use crate::engine::fetcher::SubscriptionFetcher;
use crate::engine::renamer::{detect_node_primary_region, format_node_name, REGION_FLAGS};
use crate::models::{ProxyNode, UserConfig};
use futures_util::stream::{self, StreamExt};
use regex::Regex;
use std::collections::{HashMap, HashSet};

pub struct AggregatedResult {
    pub yaml: String,
    pub user_info: Option<String>,
    pub total_nodes: usize,
    pub proxies: Vec<ProxyNode>,
}

#[derive(Debug)]
pub enum AggregationError {
    NoEnabledSubscriptions,
    UpstreamUnavailable,
    NoHealthyNodes,
    Capacity(String),
    InvalidConfiguration(String),
    Serialization(String),
}

impl std::fmt::Display for AggregationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoEnabledSubscriptions => formatter.write_str("没有已启用的订阅源"),
            Self::UpstreamUnavailable => formatter.write_str("所有已启用订阅均未返回有效代理节点"),
            Self::NoHealthyNodes => formatter.write_str("健康检测未发现可连接的公网节点"),
            Self::Capacity(message)
            | Self::InvalidConfiguration(message)
            | Self::Serialization(message) => formatter.write_str(message),
        }
    }
}

pub const MAX_HEALTH_CHECK_NODES: usize = 1_000;
pub const DEFAULT_PROXY_GROUP_NAME: &str = "🚀 节点选择";
pub const FIXED_PROXY_GROUP_NAMES: &[&str] = &[
    "⚡ 自动优选",
    "🤖 AI 专线",
    "🎬 国际流媒体",
    "📲 Telegram",
    "🎮 游戏平台",
    "🍎 Apple / 微软",
    "🐟 漏网之鱼",
];
pub const AD_DOMAINS: &[&str] = &[
    "adservice.google.com",
    "googleadservices.com",
    "doubleclick.net",
    "googlesyndication.com",
];
pub const AD_KEYWORDS: &[&str] = &["adservice", "adserver", "telemetry"];
pub const AI_DOMAINS: &[&str] = &[
    "openai.com",
    "chatgpt.com",
    "ai.com",
    "anthropic.com",
    "claude.ai",
    "oaistatic.com",
    "oaiusercontent.com",
    "gemini.google.com",
    "x.ai",
    "grok.com",
    "mistral.ai",
    "copilot.microsoft.com",
    "perplexity.ai",
    "deepseek.com",
];
pub const MEDIA_DOMAINS: &[&str] = &[
    "youtube.com",
    "googlevideo.com",
    "ytimg.com",
    "netflix.com",
    "netflix.net",
    "nflxvideo.net",
    "disneyplus.com",
    "spotify.com",
    "hulu.com",
    "hbo.com",
    "max.com",
    "primevideo.com",
    "tiktok.com",
    "twitch.tv",
    "bilibili.tv",
    "bahamut.com.tw",
];
pub const TELEGRAM_DOMAINS: &[&str] = &[
    "t.me",
    "telegram.org",
    "telegram.me",
    "tdesktop.com",
    "telesco.pe",
];
pub const TELEGRAM_IPS: &[&str] = &[
    "91.108.4.0/22",
    "91.108.8.0/22",
    "91.108.12.0/22",
    "91.108.16.0/22",
    "91.108.20.0/22",
    "91.108.56.0/22",
    "149.154.160.0/20",
    "149.154.164.0/22",
    "149.154.168.0/22",
    "149.154.172.0/22",
];
pub const GAME_DOMAINS: &[&str] = &[
    "steampowered.com",
    "steamcommunity.com",
    "steamgames.com",
    "epicgames.com",
    "ea.com",
    "origin.com",
    "playstation.com",
    "playstation.net",
    "xboxlive.com",
    "battle.net",
    "blizzard.com",
    "riotgames.com",
];
pub const APPLE_MICROSOFT_DOMAINS: &[&str] = &[
    "apple.com",
    "icloud.com",
    "itunes.com",
    "apple-cloudkit.com",
    "microsoft.com",
    "windowsupdate.com",
    "office.com",
    "live.com",
    "azure.com",
];
pub const GITHUB_DEVELOPER_DOMAINS: &[&str] = &[
    "github.com",
    "githubusercontent.com",
    "githubassets.com",
    "git-lfs.github.com",
    "github.io",
    "github.community",
    "github.blog",
    "ghcr.io",
    "nodeseek.com",
    "linux.do",
    "v2ex.com",
    "hostloc.com",
    "gitlab.com",
];

pub fn allow_process_rules(config: &UserConfig, client_ua: &str) -> bool {
    let desktop_selected = config
        .target_platforms
        .iter()
        .any(|platform| matches!(platform.as_str(), "macos" | "windows"));
    if !desktop_selected {
        return false;
    }
    if !config.enable_auto_platform_detect || client_ua.is_empty() {
        return true;
    }
    let ua = client_ua.to_ascii_lowercase();
    ![
        "iphone",
        "ipad",
        "ipod",
        "ios",
        "stash",
        "android",
        "cfnetwork",
    ]
    .iter()
    .any(|marker| ua.contains(marker))
}

pub fn normalized_ip_cidr(value: &str) -> String {
    let value = value.trim();
    if value.contains('/') {
        return value.to_string();
    }
    match value.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(_)) => format!("{value}/32"),
        Ok(std::net::IpAddr::V6(_)) => format!("{value}/128"),
        Err(_) => value.to_string(),
    }
}

pub(crate) fn effective_nameservers(config: &UserConfig) -> Vec<String> {
    if config.nameservers.is_empty() {
        vec![
            "223.5.5.5".to_string(),
            "119.29.29.29".to_string(),
            "180.76.76.76".to_string(),
            "https://223.5.5.5/dns-query".to_string(),
            "https://1.12.12.12/dns-query".to_string(),
        ]
    } else {
        config.nameservers.clone()
    }
}

pub(crate) fn effective_fallback_dns(config: &UserConfig) -> Vec<String> {
    if config.fallback_dns.is_empty() {
        vec![
            "https://1.1.1.1/dns-query".to_string(),
            "https://8.8.8.8/dns-query".to_string(),
        ]
    } else {
        config.fallback_dns.clone()
    }
}

pub(crate) fn effective_fake_ip_filter(config: &UserConfig) -> Vec<String> {
    let mut result = vec![
        "*.lan".to_string(),
        "*.local".to_string(),
        "*.internal".to_string(),
        "*.home.arpa".to_string(),
        "time.*.com".to_string(),
        "time.*.gov".to_string(),
        "time.*.edu.cn".to_string(),
        "time.*.apple.com".to_string(),
        "time1.cloud.tencent.com".to_string(),
        "*.ntp.org.cn".to_string(),
        "ntp.*.com".to_string(),
        "localhost.ptlogin2.qq.com".to_string(),
        "*.srv.nintendo.net".to_string(),
        "*.stun.*.*".to_string(),
        "+.msftconnecttest.com".to_string(),
        "+.msftncsi.com".to_string(),
    ];
    for item in &config.fake_ip_filter {
        if !result
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(item))
        {
            result.push(item.clone());
        }
    }
    result
}

pub fn generated_proxy_group_names(config: &UserConfig) -> Vec<String> {
    let mut names = vec![config
        .custom_proxy_group_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(DEFAULT_PROXY_GROUP_NAME)
        .to_string()];
    names.extend(
        FIXED_PROXY_GROUP_NAMES
            .iter()
            .map(|name| (*name).to_string()),
    );
    names.extend(
        config
            .subscriptions
            .iter()
            .map(|subscription| format!("⚡ 优选 · {}", subscription.name)),
    );
    for region in REGION_FLAGS {
        names.push(format!("{} {}自动", region.flag, region.name));
        names.push(format!("{} {}故障转移", region.flag, region.name));
    }
    names
}

fn unique_proxy_name(used_names: &mut HashSet<String>, desired: String) -> String {
    if used_names.insert(desired.clone()) {
        return desired;
    }
    for suffix in 2_u64.. {
        let candidate = format!("{desired} ({suffix})");
        if used_names.insert(candidate.clone()) {
            return candidate;
        }
    }
    unreachable!("u64 suffix space exhausted")
}

pub async fn aggregate_clash_yaml(
    config: &UserConfig,
    fetcher: &SubscriptionFetcher,
    client_ua: &str,
) -> Result<AggregatedResult, AggregationError> {
    const MAX_AGGREGATED_NODES: usize = 20_000;
    let mut all_proxies: Vec<ProxyNode> = Vec::new();
    let mut sub_group_map: Vec<(String, Vec<String>)> = Vec::new();

    let mut agg_upload: u64 = 0;
    let mut agg_download: u64 = 0;
    let mut agg_total: u64 = 0;
    let mut min_expire: Option<u64> = None;

    let mut seen_names: HashSet<String> = generated_proxy_group_names(config)
        .into_iter()
        .chain([
            "DIRECT".to_string(),
            "REJECT".to_string(),
            "GLOBAL".to_string(),
        ])
        .collect();

    let fetch_specs: Vec<_> = config
        .subscriptions
        .iter()
        .filter(|sub| sub.enabled && !sub.url.is_empty())
        .map(|sub| {
            (
                sub.id.clone(),
                sub.url.clone(),
                sub.prefix.clone().unwrap_or_else(|| sub.name.clone()),
                sub.auto_refresh_interval.min(10_080) as u64,
            )
        })
        .collect();
    if fetch_specs.is_empty() {
        return Err(AggregationError::NoEnabledSubscriptions);
    }
    let fetch_jobs = fetch_specs
        .into_iter()
        .map(|(id, url, prefix, cache_minutes)| async move {
            let cache_ttl = if cache_minutes == 0 {
                std::time::Duration::from_secs(10 * 365 * 24 * 60 * 60)
            } else {
                std::time::Duration::from_secs(cache_minutes * 60)
            };
            let result = fetcher
                .fetch_with_cache_ttl(&url, &prefix, false, cache_ttl)
                .await;
            (id, result)
        });
    let mut fetch_results: HashMap<_, _> = stream::iter(fetch_jobs)
        .buffer_unordered(8)
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .collect();

    for sub in &config.subscriptions {
        if !sub.enabled || sub.url.is_empty() {
            continue;
        }

        let fetched_res = fetch_results
            .remove(&sub.id)
            .unwrap_or_else(|| Err("订阅拉取任务异常终止".to_string()));

        let mut current_sub_nodes = Vec::new();

        if let Err(error) = &fetched_res {
            tracing::warn!("Failed to fetch subscription {}: {}", sub.name, error);
        }
        let user_info = fetched_res
            .as_ref()
            .ok()
            .and_then(|result| result.user_info.as_ref())
            .or(sub.user_info.as_ref());
        if let Some(info) = user_info {
            if let Some(upload) = info.get("upload").and_then(|value| value.as_u64()) {
                agg_upload = agg_upload.saturating_add(upload);
            }
            if let Some(download) = info.get("download").and_then(|value| value.as_u64()) {
                agg_download = agg_download.saturating_add(download);
            }
            if let Some(total) = info.get("total").and_then(|value| value.as_u64()) {
                agg_total = agg_total.saturating_add(total);
            }
        }

        let custom_expire = sub.custom_expire.as_deref().and_then(|value| {
            chrono::DateTime::parse_from_rfc3339(value)
                .ok()
                .and_then(|date| u64::try_from(date.timestamp()).ok())
                .or_else(|| {
                    chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d")
                        .ok()?
                        .and_hms_opt(23, 59, 59)
                        .and_then(|date| u64::try_from(date.and_utc().timestamp()).ok())
                })
        });
        let upstream_expire = user_info
            .and_then(|info| info.get("expire"))
            .and_then(|value| value.as_u64())
            .filter(|value| *value > 0)
            .map(|value| {
                if value > 100_000_000_000 {
                    value / 1000
                } else {
                    value
                }
            });
        if let Some(expires_at) = custom_expire.or(upstream_expire) {
            min_expire = Some(min_expire.map_or(expires_at, |current| current.min(expires_at)));
        }

        if let Ok(res) = fetched_res {
            for mut node in res.nodes {
                if all_proxies.len() >= MAX_AGGREGATED_NODES {
                    return Err(AggregationError::Capacity(format!(
                        "聚合节点总数超过 {MAX_AGGREGATED_NODES} 个安全限制"
                    )));
                }
                let region_server = if config.enable_geo_ip_lookup {
                    node.server.as_str()
                } else {
                    ""
                };
                let formatted = format_node_name(
                    &node.name,
                    region_server,
                    config.enable_auto_flags,
                    config.enable_clean_ad_and_rate,
                    &config.custom_rename_rules,
                    sub.default_region.as_deref(),
                );

                let formatted = unique_proxy_name(&mut seen_names, formatted);

                node.name = formatted.clone();
                node.extra.remove("name");
                current_sub_nodes.push(formatted);
                all_proxies.push(node);
            }
        }

        if !current_sub_nodes.is_empty() {
            let sub_group_name = format!("📦 订阅源 · {}", sub.name);
            sub_group_map.push((sub_group_name, current_sub_nodes));
        }
    }

    if (config.enable_dead_node_filter || config.enable_latency_sort) && !all_proxies.is_empty() {
        if all_proxies.len() > MAX_HEALTH_CHECK_NODES {
            return Err(AggregationError::Capacity(format!(
                "启用节点测速过滤或排序时，聚合节点不能超过 {MAX_HEALTH_CHECK_NODES} 个"
            )));
        }
        let health =
            batch_test_proxies_health(&all_proxies, config.latency_timeout_ms as u64).await;
        let health_by_name: HashMap<String, (bool, u64)> = health
            .into_iter()
            .filter_map(|result| {
                Some((
                    result.get("name")?.as_str()?.to_string(),
                    (
                        result.get("alive")?.as_bool()?,
                        result.get("latency")?.as_u64()?,
                    ),
                ))
            })
            .collect();

        if config.enable_dead_node_filter {
            all_proxies.retain(|proxy| {
                health_by_name
                    .get(&proxy.name)
                    .is_some_and(|(alive, _)| *alive)
            });
        }
        if config.enable_latency_sort {
            all_proxies.sort_by_key(|proxy| {
                health_by_name
                    .get(&proxy.name)
                    .map(|(_, latency)| *latency)
                    .unwrap_or(u64::MAX)
            });
        }

        let active_names: HashSet<String> =
            all_proxies.iter().map(|proxy| proxy.name.clone()).collect();
        for (_, names) in &mut sub_group_map {
            names.retain(|name| active_names.contains(name));
            if config.enable_latency_sort {
                names.sort_by_key(|name| {
                    health_by_name
                        .get(name)
                        .map(|(_, latency)| *latency)
                        .unwrap_or(u64::MAX)
                });
            }
        }
        sub_group_map.retain(|(_, names)| !names.is_empty());
        if config.enable_dead_node_filter && all_proxies.is_empty() {
            return Err(AggregationError::NoHealthyNodes);
        }
    }

    if all_proxies.is_empty() {
        return Err(AggregationError::UpstreamUnavailable);
    }

    if let Some(exp_str) = &config.token_expires_at {
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(exp_str) {
            if let Ok(sec) = u64::try_from(dt.timestamp()) {
                min_expire = Some(min_expire.map_or(sec, |m| m.min(sec)));
            }
        } else if let Ok(dt) = chrono::NaiveDate::parse_from_str(exp_str, "%Y-%m-%d") {
            if let Some(ndt) = dt.and_hms_opt(23, 59, 59) {
                if let Ok(sec) = u64::try_from(ndt.and_utc().timestamp()) {
                    min_expire = Some(min_expire.map_or(sec, |m| m.min(sec)));
                }
            }
        }
    }

    let real_proxies = all_proxies.clone();

    let cleaned_proxies: Vec<serde_json::Value> = all_proxies
        .iter()
        .map(sanitize_proxy_node_for_clash)
        .collect();
    let all_node_names: Vec<String> = cleaned_proxies
        .iter()
        .filter_map(|p| {
            p.get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        })
        .collect();
    let active_proxies: Vec<ProxyNode> = all_proxies.clone();

    let main_proxy_group = config
        .custom_proxy_group_name
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_PROXY_GROUP_NAME);

    // 1. Regional node grouping
    let mut node_region_map: HashMap<String, String> = HashMap::new(); // nodeName -> regionCode
    for p in &active_proxies {
        let region_server = if config.enable_geo_ip_lookup {
            p.server.as_str()
        } else {
            ""
        };
        if let Some(reg) =
            detect_node_primary_region(&p.name, region_server, p.default_region.as_deref())
        {
            node_region_map.insert(p.name.clone(), reg.code.to_string());
        }
    }

    let mut region_groups: Vec<(String, String, Vec<String>)> = Vec::new(); // (autoName, fallbackName, nodeNames)
    for reg in REGION_FLAGS {
        let matched: Vec<String> = all_node_names
            .iter()
            .filter(|name| node_region_map.get(*name).is_some_and(|c| c == reg.code))
            .cloned()
            .collect();
        if !matched.is_empty() {
            let auto_name = format!("{} {}自动", reg.flag, reg.name);
            let fallback_name = format!("{} {}故障转移", reg.flag, reg.name);
            region_groups.push((auto_name, fallback_name, matched));
        }
    }

    // 2. Candidate Pool Filtering for URLTest & Fallback
    let excluded_list: Vec<String> = config
        .excluded_auto_test_nodes
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let is_excluded = |candidate: &str| -> bool {
        if candidate.starts_with("📊")
            || candidate.starts_with("📅")
            || candidate.starts_with("⏰")
            || candidate.starts_with("📦")
        {
            return true;
        }
        for exc in &excluded_list {
            if exc == candidate
                || candidate.starts_with(exc)
                || exc.starts_with(candidate)
                || candidate.contains(exc)
            {
                return true;
            }
        }
        false
    };

    let mut auto_test_candidates: Vec<String> = all_node_names
        .iter()
        .filter(|name| !is_excluded(name))
        .cloned()
        .collect();

    if config.auto_test_scope == "custom" {
        let allowed_region_set: HashSet<String> = config
            .auto_test_regions
            .iter()
            .map(|r| r.to_uppercase())
            .collect();
        auto_test_candidates.retain(|name| {
            node_region_map
                .get(name)
                .is_some_and(|c| allowed_region_set.contains(c))
        });
    }

    if let Some(inc_kw) = &config.auto_test_include_keywords {
        if !inc_kw.trim().is_empty() {
            let re = Regex::new(&format!("(?i){}", inc_kw.trim())).map_err(|error| {
                AggregationError::InvalidConfiguration(format!(
                    "自动测速包含关键词正则无效: {error}"
                ))
            })?;
            auto_test_candidates.retain(|name| re.is_match(name));
        }
    }

    if let Some(exc_kw) = &config.auto_test_exclude_keywords {
        if !exc_kw.trim().is_empty() {
            let re = Regex::new(&format!("(?i){}", exc_kw.trim())).map_err(|error| {
                AggregationError::InvalidConfiguration(format!(
                    "自动测速排除关键词正则无效: {error}"
                ))
            })?;
            auto_test_candidates.retain(|name| !re.is_match(name));
        }
    }

    let final_auto_test_proxies = if auto_test_candidates.is_empty() {
        vec!["DIRECT".into()]
    } else {
        auto_test_candidates
    };

    // 3. Construct Proxy Groups (极简核心策略组排布：主控置顶，场景分流组紧随)
    let mut proxy_groups: Vec<serde_json::Value> = Vec::new();

    // 3.1 Per-Subscription Auto Groups
    let mut sub_auto_groups: Vec<(String, Vec<String>)> = Vec::new();
    for (group_name, nodes) in &sub_group_map {
        if !nodes.is_empty() {
            let auto_name = if group_name.starts_with("📦 订阅源 · ") {
                group_name.replace("📦 订阅源 · ", "⚡ 优选 · ")
            } else {
                format!("⚡ 优选 · {group_name}")
            };
            sub_auto_groups.push((auto_name, nodes.clone()));
        }
    }

    // 3.2 🚀 节点选择 (Master Selector - 置顶展示)
    let mut master_selector_proxies = Vec::new();
    master_selector_proxies.push("⚡ 自动优选".to_string());
    for (auto_name, _) in &sub_auto_groups {
        master_selector_proxies.push(auto_name.clone());
    }
    for name in &all_node_names {
        master_selector_proxies.push(name.clone());
    }
    master_selector_proxies.push("DIRECT".to_string());
    master_selector_proxies.retain(|s| !s.trim().is_empty());
    master_selector_proxies.dedup();

    proxy_groups.push(serde_json::json!({
        "name": main_proxy_group,
        "type": "select",
        "proxies": master_selector_proxies
    }));

    // 3.3 ⚡ 全局自动优选 (从主界面卡片隐藏，收纳于「🚀 节点选择」内)
    proxy_groups.push(serde_json::json!({
        "name": "⚡ 自动优选",
        "type": "url-test",
        "hidden": true,
        "url": "http://cp.cloudflare.com/generate_204",
        "interval": 300,
        "tolerance": 50,
        "lazy": true,
        "proxies": final_auto_test_proxies
    }));

    // 3.4 各订阅源专属自动优选组 (从主界面卡片隐藏，收纳于「🚀 节点选择」内)
    for (auto_name, nodes) in &sub_auto_groups {
        proxy_groups.push(serde_json::json!({
            "name": auto_name,
            "type": "url-test",
            "hidden": true,
            "url": "http://cp.cloudflare.com/generate_204",
            "interval": 300,
            "tolerance": 50,
            "lazy": true,
            "proxies": nodes
        }));
    }

    // 3.5 Scenario Groups Proxies List
    let mut scenario_proxies = Vec::new();
    scenario_proxies.push(main_proxy_group.to_string());
    scenario_proxies.push("⚡ 自动优选".to_string());
    for (auto_name, _) in &sub_auto_groups {
        scenario_proxies.push(auto_name.clone());
    }
    for name in &all_node_names {
        scenario_proxies.push(name.clone());
    }
    scenario_proxies.push("DIRECT".to_string());
    scenario_proxies.retain(|s| !s.trim().is_empty());
    scenario_proxies.dedup();

    let mut direct_first_proxies = Vec::new();
    direct_first_proxies.push("DIRECT".to_string());
    direct_first_proxies.push(main_proxy_group.to_string());
    direct_first_proxies.push("⚡ 自动优选".to_string());
    for (auto_name, _) in &sub_auto_groups {
        direct_first_proxies.push(auto_name.clone());
    }
    for name in &all_node_names {
        direct_first_proxies.push(name.clone());
    }
    direct_first_proxies.retain(|s| !s.trim().is_empty());
    direct_first_proxies.dedup();

    // 3.4 Scenario groups
    if config.enable_ai_group {
        proxy_groups.push(serde_json::json!({ "name": "🤖 AI 专线", "type": "select", "proxies": scenario_proxies }));
    }
    if config.enable_media_group {
        proxy_groups.push(serde_json::json!({ "name": "🎬 国际流媒体", "type": "select", "proxies": scenario_proxies }));
    }
    if config.enable_telegram_group {
        proxy_groups.push(serde_json::json!({ "name": "📲 Telegram", "type": "select", "proxies": scenario_proxies }));
    }
    if config.enable_game_group {
        proxy_groups.push(serde_json::json!({ "name": "🎮 游戏平台", "type": "select", "proxies": direct_first_proxies }));
    }
    if config.enable_apple_group {
        proxy_groups.push(serde_json::json!({ "name": "🍎 Apple / 微软", "type": "select", "proxies": direct_first_proxies }));
    }
    if config.enable_final_group {
        let p_list = if config.fallback_rule == "DIRECT" {
            &direct_first_proxies
        } else {
            &scenario_proxies
        };
        proxy_groups.push(
            serde_json::json!({ "name": "🐟 漏网之鱼", "type": "select", "proxies": p_list }),
        );
    }

    // 4. Build Rules List
    let mut rules: Vec<String> = Vec::new();
    let mut built_in_direct_rules: Vec<String> = Vec::new();
    let mut scenario_rules: Vec<String> = Vec::new();
    let no_resolve = if config.enable_no_resolve {
        ",no-resolve"
    } else {
        ""
    };
    let include_process_rules = allow_process_rules(config, client_ua);

    // High priority direct
    for ip in &config.direct_ips {
        if !ip.trim().is_empty() {
            rules.push(format!(
                "IP-CIDR,{},DIRECT{}",
                normalized_ip_cidr(ip),
                no_resolve
            ));
        }
    }
    if include_process_rules {
        for proc in &config.direct_processes {
            if !proc.trim().is_empty() {
                rules.push(format!("PROCESS-NAME,{},DIRECT", proc.trim()));
            }
        }
        // High-priority domestic app desktop processes
        for proc in &[
            "Douyin",
            "抖音",
            "Douyin-Darwin",
            "NeteaseMusic",
            "QQMusic",
            "KugouMusic",
            "WeChat",
            "企业微信",
            "DingTalk",
            "Feishu",
            "bilibili",
        ] {
            built_in_direct_rules.push(format!("PROCESS-NAME,{proc},DIRECT"));
        }
    }
    for kw in &config.direct_keywords {
        if !kw.trim().is_empty() {
            rules.push(format!("DOMAIN-KEYWORD,{},DIRECT", kw.trim()));
        }
    }
    // High-priority domestic keyword matches
    for kw in &[
        "douyin",
        "bytedance",
        "byteimg",
        "bytetos",
        "pstatp",
        "snssdk",
        "zijieapi",
        "iesdouyin",
        "kuaishou",
        "bilibili",
        "bilivideo",
        "hdslb",
        "alipay",
        "alicdn",
        "taobao",
        "tencent",
        "qqmusic",
        "netease",
        "123pan",
        "wps",
        "kingsoft",
        "todesk",
    ] {
        built_in_direct_rules.push(format!("DOMAIN-KEYWORD,{kw},DIRECT"));
    }
    for dom in &config.direct_domains {
        if !dom.trim().is_empty() {
            rules.push(format!("DOMAIN-SUFFIX,{},DIRECT", dom.trim()));
        }
    }

    // User proxy overrides come immediately after user direct overrides.
    for ip in &config.proxy_ips {
        if !ip.trim().is_empty() {
            rules.push(format!(
                "IP-CIDR,{},{}{}",
                normalized_ip_cidr(ip),
                main_proxy_group,
                no_resolve
            ));
        }
    }
    if include_process_rules {
        for proc in &config.proxy_processes {
            if !proc.trim().is_empty() {
                rules.push(format!("PROCESS-NAME,{},{}", proc.trim(), main_proxy_group));
            }
        }
    }
    for kw in &config.proxy_keywords {
        if !kw.trim().is_empty() {
            rules.push(format!("DOMAIN-KEYWORD,{},{}", kw.trim(), main_proxy_group));
        }
    }
    for dom in &config.proxy_domains {
        if !dom.trim().is_empty() {
            rules.push(format!("DOMAIN-SUFFIX,{},{}", dom.trim(), main_proxy_group));
        }
    }

    if config.enable_ad_block {
        for domain in AD_DOMAINS {
            scenario_rules.push(format!("DOMAIN-SUFFIX,{domain},REJECT"));
        }
        for keyword in AD_KEYWORDS {
            scenario_rules.push(format!("DOMAIN-KEYWORD,{keyword},REJECT"));
        }
    }

    // Scenario rules take precedence over the bundled domestic shortcuts.
    if config.enable_ai_group {
        scenario_rules.push("GEOSITE,openai,🤖 AI 专线".into());
        scenario_rules.push("GEOSITE,anthropic,🤖 AI 专线".into());
        for d in AI_DOMAINS {
            scenario_rules.push(format!("DOMAIN-SUFFIX,{d},🤖 AI 专线"));
        }
    }
    if config.enable_media_group {
        scenario_rules.push("GEOSITE,youtube,🎬 国际流媒体".into());
        scenario_rules.push("GEOSITE,netflix,🎬 国际流媒体".into());
        scenario_rules.push("GEOSITE,disney,🎬 国际流媒体".into());
        scenario_rules.push("GEOSITE,spotify,🎬 国际流媒体".into());
        for d in MEDIA_DOMAINS {
            scenario_rules.push(format!("DOMAIN-SUFFIX,{d},🎬 国际流媒体"));
        }
    }
    if config.enable_telegram_group {
        scenario_rules.push("GEOSITE,telegram,📲 Telegram".into());
        for ip in TELEGRAM_IPS {
            scenario_rules.push(format!("IP-CIDR,{ip},📲 Telegram{no_resolve}"));
        }
        for d in TELEGRAM_DOMAINS {
            scenario_rules.push(format!("DOMAIN-SUFFIX,{d},📲 Telegram"));
        }
    }
    if config.enable_game_group {
        scenario_rules.push("GEOSITE,steam,🎮 游戏平台".into());
        scenario_rules.push("GEOSITE,epicgames,🎮 游戏平台".into());
        for d in GAME_DOMAINS {
            scenario_rules.push(format!("DOMAIN-SUFFIX,{d},🎮 游戏平台"));
        }
    }
    scenario_rules.push(format!("GEOSITE,github,{main_proxy_group}"));
    for domain in GITHUB_DEVELOPER_DOMAINS {
        scenario_rules.push(format!("DOMAIN-SUFFIX,{domain},{main_proxy_group}"));
    }
    scenario_rules.push(format!("DOMAIN-KEYWORD,github,{main_proxy_group}"));
    if config.enable_apple_group {
        scenario_rules.push("GEOSITE,apple,🍎 Apple / 微软".into());
        scenario_rules.push("GEOSITE,microsoft,🍎 Apple / 微软".into());
        for d in APPLE_MICROSOFT_DOMAINS {
            scenario_rules.push(format!("DOMAIN-SUFFIX,{d},🍎 Apple / 微软"));
        }
    }

    rules.extend(scenario_rules);
    rules.extend(built_in_direct_rules);

    // High-priority global tech forums & developer ecosystems
    for d in &[
        "google.com",
        "googleapis.com",
        "gstatic.com",
        "twitter.com",
        "x.com",
        "twimg.com",
        "reddit.com",
        "redd.it",
        "medium.com",
        "discord.com",
        "discord.gg",
        "notion.so",
        "huggingface.co",
        "docker.com",
        "docker.io",
        "t.me",
        "telegram.org",
        "wikipedia.org",
        "stackoverflow.com",
        "cloudflare.com",
        "jsdelivr.net",
    ] {
        rules.push(format!("DOMAIN-SUFFIX,{d},{main_proxy_group}"));
    }

    // 3.5 Domestic common domains directly to DIRECT (Zero-delay, zero-download, instantaneous startup)
    if config.enable_geo_site_cn {
        rules.push("GEOSITE,private,DIRECT".into());
        rules.push("GEOSITE,cn,DIRECT".into());
        for d in &[
            "cn",
            // ByteDance / Douyin full ecosystem
            "douyin.com",
            "douyincdn.com",
            "douyinpic.com",
            "douyinstatic.com",
            "douyinvod.com",
            "iesdouyin.com",
            "bytedance.com",
            "bytegoofy.com",
            "byteimg.com",
            "bytescm.com",
            "bytetos.com",
            "bytedns.net",
            "bytednsdoc.com",
            "pstatp.com",
            "snssdk.com",
            "toutiao.com",
            "toutiaocdn.com",
            "toutiaopage.com",
            "zijieapi.com",
            "volces.com",
            "volccdn.com",
            "amemv.com",
            "feiliao.com",
            "ixigua.com",
            "pangle.cn",
            "oceanengine.com",
            "ecombdapi.com",
            "ecombdimg.com",
            // Kuaishou
            "kuaishou.com",
            "yximgs.com",
            "ksapisvr.com",
            "gifshow.com",
            // Tencent / WeChat
            "qq.com",
            "weixin.qq.com",
            "tencent.com",
            "gtimg.com",
            "gtimg.cn",
            "qlogo.cn",
            "qpic.cn",
            "servicewechat.com",
            "tenpay.com",
            // Alibaba / Taobao / Alipay
            "aliyun.com",
            "aliyuncs.com",
            "taobao.com",
            "tmall.com",
            "alipay.com",
            "alipayobjects.com",
            "alicdn.com",
            "tbcdn.cn",
            "ele.me",
            // JD
            "jd.com",
            "jd.hk",
            "360buyimg.com",
            "jdpay.com",
            // Bilibili
            "bilibili.com",
            "bilivideo.com",
            "hdslb.com",
            "biliapi.net",
            // NetEase
            "163.com",
            "126.net",
            "netease.com",
            "ydstatic.com",
            "music.163.com",
            "music.126.net",
            // Baidu
            "baidu.com",
            "baidupcs.com",
            "bdimg.com",
            "bdstatic.com",
            "baidubce.com",
            // Video / Streaming (Domestic)
            "iqiyi.com",
            "iqiyipic.com",
            "qy.net",
            "youku.com",
            "ykimg.com",
            "mgtv.com",
            "hunantv.com",
            "cctv.com",
            // Social / Content
            "zhihu.com",
            "zhimg.com",
            "xiaohongshu.com",
            "xhscdn.com",
            "xhscdn.net",
            "weibo.com",
            "weibocdn.com",
            "sinaimg.cn",
            "sina.com.cn",
            "sohu.com",
            // Life / Travel
            "meituan.com",
            "meituan.net",
            "dianping.com",
            "dpfile.com",
            "amap.com",
            "autonavi.com",
            "ctrip.com",
            "qunar.com",
            "12306.cn",
            // Productivity / Tools
            "123pan.com",
            "123pan.cn",
            "wps.com",
            "wps.cn",
            "wpscdn.com",
            "kingsoft.com",
            "ksosoft.com",
            "todesk.com",
            "feishu.cn",
            "dingtalk.com",
            // Hardware / Cloud
            "mi.com",
            "xiaomi.com",
            "mifile.cn",
            "huawei.com",
            "dbankcdn.com",
            "honor.com",
            "oppo.com",
            "vivo.com",
            // Tech Community
            "gitee.com",
            "csdn.net",
            "juejin.cn",
            "segmentfault.com",
            "oschina.net",
        ] {
            rules.push(format!("DOMAIN-SUFFIX,{d},DIRECT"));
        }
    }

    if config.enable_loyalsoldier {
        rules.extend([
            "RULE-SET,applications,DIRECT".to_string(),
            "RULE-SET,reject,REJECT".to_string(),
            format!("RULE-SET,proxy,{main_proxy_group}"),
            format!("RULE-SET,gfw,{main_proxy_group}"),
            format!("RULE-SET,tld-not-cn,{main_proxy_group}"),
            "RULE-SET,direct,DIRECT".to_string(),
            format!("RULE-SET,lancidr,DIRECT{no_resolve}"),
            format!("RULE-SET,cncidr,DIRECT{no_resolve}"),
        ]);
    }

    rules.push(format!("GEOIP,LAN,DIRECT{no_resolve}"));
    if config.enable_geo_ip_cn {
        rules.push(format!("GEOIP,CN,DIRECT{no_resolve}"));
    }
    rules.push(format!("GEOSITE,geolocation-!cn,{main_proxy_group}"));

    let final_group = if config.enable_final_group {
        "🐟 漏网之鱼"
    } else if config.fallback_rule == "DIRECT" {
        "DIRECT"
    } else {
        main_proxy_group
    };
    rules.push(format!("MATCH,{final_group}"));

    let mut clash_map = serde_json::Map::new();
    clash_map.insert("mixed-port".into(), serde_json::json!(7890));
    clash_map.insert("allow-lan".into(), serde_json::json!(false));
    clash_map.insert("mode".into(), serde_json::json!("rule"));
    clash_map.insert("log-level".into(), serde_json::json!("info"));
    clash_map.insert("ipv6".into(), serde_json::json!(false));

    // Native TUN anti-loop routing engine
    clash_map.insert(
        "tun".into(),
        serde_json::json!({
            "enable": true,
            "stack": "mixed",
            "dns-hijack": ["any:53", "tcp://any:53"],
            "auto-route": true,
            "auto-detect-interface": true,
            "strict-route": true
        }),
    );

    if config.enable_tcp_concurrent {
        clash_map.insert("tcp-concurrent".into(), serde_json::json!(true));
    }
    if config.enable_unified_delay {
        clash_map.insert("unified-delay".into(), serde_json::json!(true));
    }
    if config.enable_process_strict && include_process_rules {
        clash_map.insert("find-process-mode".into(), serde_json::json!("strict"));
    }
    if config.enable_loyalsoldier {
        let provider = |behavior: &str, file: &str| {
            serde_json::json!({
                "type": "http",
                "behavior": behavior,
                "format": "text",
                "url": format!("https://testingcf.jsdelivr.net/gh/Loyalsoldier/clash-rules@release/{file}.txt"),
                "path": format!("./ruleset/loyalsoldier/{file}.txt"),
                "interval": 86400
            })
        };
        clash_map.insert(
            "rule-providers".into(),
            serde_json::json!({
                "applications": provider("classical", "applications"),
                "reject": provider("domain", "reject"),
                "proxy": provider("domain", "proxy"),
                "gfw": provider("domain", "gfw"),
                "tld-not-cn": provider("domain", "tld-not-cn"),
                "direct": provider("domain", "direct"),
                "cncidr": provider("ipcidr", "cncidr"),
                "lancidr": provider("ipcidr", "lancidr")
            }),
        );
    }

    let mut dns_cfg = serde_json::Map::new();
    dns_cfg.insert("enable".into(), serde_json::json!(true));
    dns_cfg.insert("ipv6".into(), serde_json::json!(false));
    dns_cfg.insert("use-hosts".into(), serde_json::json!(true));
    dns_cfg.insert("use-system-hosts".into(), serde_json::json!(true));
    dns_cfg.insert("enhanced-mode".into(), serde_json::json!("fake-ip"));
    dns_cfg.insert("fake-ip-range".into(), serde_json::json!("198.18.0.1/16"));
    dns_cfg.insert(
        "default-nameserver".into(),
        serde_json::json!(["223.5.5.5", "119.29.29.29", "180.76.76.76"]),
    );
    dns_cfg.insert(
        "direct-nameserver".into(),
        serde_json::json!(["223.5.5.5", "119.29.29.29", "180.76.76.76"]),
    );

    let nameservers = effective_nameservers(config);
    dns_cfg.insert(
        "nameserver".into(),
        serde_json::to_value(&nameservers).unwrap_or_default(),
    );

    let fallback_dns = effective_fallback_dns(config);
    dns_cfg.insert(
        "fallback".into(),
        serde_json::to_value(&fallback_dns).unwrap_or_default(),
    );

    let clean_fake_ip_filter = effective_fake_ip_filter(config);
    dns_cfg.insert(
        "fake-ip-filter".into(),
        serde_json::to_value(&clean_fake_ip_filter).unwrap_or_default(),
    );

    dns_cfg.insert(
        "fallback-filter".into(),
        serde_json::json!({
            "geoip": true,
            "geoip-code": "CN",
            "ipcidr": ["240.0.0.0/4"]
        }),
    );

    let mut ns_policy = serde_json::Map::new();
    if config.enable_geo_site_cn {
        let domestic_dns = serde_json::to_value(&nameservers).unwrap_or_default();
        ns_policy.insert("+.cn".into(), domestic_dns.clone());
        ns_policy.insert("geosite:cn,private".into(), domestic_dns);
    }
    ns_policy.insert(
        "+.wmxhub.com".into(),
        serde_json::json!([
            "https://223.5.5.5/dns-query",
            "https://1.12.12.12/dns-query",
            "https://1.1.1.1/dns-query"
        ]),
    );
    dns_cfg.insert(
        "nameserver-policy".into(),
        serde_json::Value::Object(ns_policy),
    );
    clash_map.insert("dns".into(), serde_json::Value::Object(dns_cfg));
    clash_map.insert(
        "hosts".into(),
        serde_json::json!({ "subhub.wmxhub.com": "64.186.237.84" }),
    );

    if config.enable_sniffer {
        clash_map.insert(
            "sniffer".into(),
            serde_json::json!({
                "enable": true,
                "sniff": {
                    "TLS": { "ports": [443, 8443] },
                    "HTTP": { "ports": [80, 8080, 8880], "override-destination": true }
                },
                "skip-domain": [
                    "Mijia Cloud", "dlg.io.mi.com", "+.apple.com", "+.bilibili.com", "+.douyin.com",
                    "+.douyinstatic.com", "+.douyinvod.com", "+.bytedance.com", "+.pstatp.com",
                    "+.snssdk.com", "+.zijieapi.com", "+.qq.com", "+.tencent.com", "+.baidu.com",
                    "+.taobao.com", "+.aliyun.com", "+.jd.com", "+.163.com", "geosite:cn"
                ]
            }),
        );
    }

    // Collect all valid proxy names strictly from cleaned_proxies and proxy_groups
    let mut valid_target_names: HashSet<String> = HashSet::new();
    valid_target_names.insert("DIRECT".to_string());
    valid_target_names.insert("REJECT".to_string());
    valid_target_names.insert("GLOBAL".to_string());
    for p in &cleaned_proxies {
        if let Some(n) = p.get("name").and_then(|v| v.as_str()) {
            valid_target_names.insert(n.to_string());
        }
    }
    for g in &proxy_groups {
        if let Some(n) = g.get("name").and_then(|v| v.as_str()) {
            valid_target_names.insert(n.to_string());
        }
    }

    // Filter all proxy-groups to guarantee 100% referential integrity
    for g in &mut proxy_groups {
        if let Some(p_arr) = g.get_mut("proxies").and_then(|v| v.as_array_mut()) {
            p_arr.retain(|item| {
                if let Some(target) = item.as_str() {
                    valid_target_names.contains(target)
                } else {
                    false
                }
            });
            if p_arr.is_empty() {
                p_arr.push(serde_json::json!("DIRECT"));
            }
        }
    }

    clash_map.insert("proxies".into(), serde_json::Value::Array(cleaned_proxies));
    clash_map.insert(
        "proxy-groups".into(),
        serde_json::Value::Array(proxy_groups),
    );
    clash_map.insert(
        "rules".into(),
        serde_json::to_value(rules).unwrap_or_default(),
    );

    let yaml_string = serde_yaml::to_string(&clash_map)
        .map_err(|error| AggregationError::Serialization(format!("YAML 序列化失败: {error}")))?;

    let mut userinfo_header = None;
    if agg_total > 0 || agg_upload > 0 || agg_download > 0 || min_expire.is_some() {
        let mut s = format!("upload={agg_upload}; download={agg_download}; total={agg_total}");
        if let Some(exp) = min_expire {
            let exp_sec = if exp > 100_000_000_000 {
                exp / 1000
            } else {
                exp
            };
            s.push_str(&format!("; expire={exp_sec}"));
        }
        userinfo_header = Some(s);
    }

    Ok(AggregatedResult {
        yaml: yaml_string,
        user_info: userinfo_header,
        total_nodes: real_proxies.len(),
        proxies: real_proxies,
    })
}

pub async fn batch_test_proxies_health(
    proxies: &[ProxyNode],
    timeout_ms: u64,
) -> Vec<serde_json::Value> {
    use tokio::net::TcpStream;
    use tokio::sync::Semaphore;
    use tokio::task::JoinSet;
    use tokio::time::{timeout, Duration, Instant};

    let timeout_ms = timeout_ms.clamp(100, 10_000);
    let semaphore = std::sync::Arc::new(Semaphore::new(64));
    let mut tasks = JoinSet::new();
    for (index, p) in proxies.iter().enumerate() {
        if p.name.starts_with("📊")
            || p.name.starts_with("📅")
            || p.name.starts_with("⏰")
            || p.server == "127.0.0.1"
            || p.server == "198.18.0.1"
        {
            continue;
        }
        let name = p.name.clone();
        let server = p.server.clone();
        let port = p.port;
        let semaphore = semaphore.clone();
        tasks.spawn(async move {
            let Ok(_permit) = semaphore.acquire_owned().await else {
                return (index, serde_json::Value::Null);
            };
            let start = Instant::now();
            let probe = async {
                let address = crate::engine::fetcher::resolve_public_socket(&server, port).await?;
                TcpStream::connect(address)
                    .await
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            };
            let is_alive = matches!(
                timeout(Duration::from_millis(timeout_ms), probe).await,
                Ok(Ok(()))
            );
            let latency = if is_alive {
                start.elapsed().as_millis() as u64
            } else {
                9999
            };
            (
                index,
                serde_json::json!({
                    "name": name,
                    "server": server,
                    "port": port,
                    "alive": is_alive,
                    "latency": latency
                }),
            )
        });
    }

    let mut results = Vec::new();
    while let Some(result) = tasks.join_next().await {
        if let Ok((index, value)) = result {
            if !value.is_null() {
                results.push((index, value));
            }
        }
    }
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, value)| value).collect()
}

pub fn sanitize_proxy_node_for_clash(node: &ProxyNode) -> serde_json::Value {
    if let Ok(mut val) = serde_json::to_value(node) {
        if let Some(obj) = val.as_object_mut() {
            // Force name to strictly match node.name (overriding any stale name in extra)
            obj.insert("name".into(), serde_json::Value::String(node.name.clone()));

            // 1. Remove all null values
            obj.retain(|_, v| !v.is_null());

            // 2. Remove legacy snake_case keys if kebab-case exists
            for (snake, kebab) in &[
                ("reality_opts", "reality-opts"),
                ("ws_opts", "ws-opts"),
                ("grpc_opts", "grpc-opts"),
                ("h2_opts", "h2-opts"),
                ("http_opts", "http-opts"),
                ("client_fingerprint", "client-fingerprint"),
                ("skip_cert_verify", "skip-cert-verify"),
                ("alter_id", "alterId"),
            ] {
                if obj.contains_key(*kebab) {
                    obj.remove(*snake);
                }
            }

            // 3. Clean reality-opts internal keys
            if let Some(r_opts) = obj.get_mut("reality-opts").and_then(|v| v.as_object_mut()) {
                r_opts.retain(|_, v| !v.is_null());
                if let Some(pbk) = r_opts.remove("public_key") {
                    r_opts.insert("public-key".into(), pbk);
                }
                if let Some(sid) = r_opts.remove("short_id") {
                    r_opts.insert("short-id".into(), sid);
                }
            }

            // 4. Clean ws-opts internal keys
            if let Some(w_opts) = obj.get_mut("ws-opts").and_then(|v| v.as_object_mut()) {
                w_opts.retain(|_, v| !v.is_null());
            }

            // 5. Clean grpc-opts internal keys
            if let Some(g_opts) = obj.get_mut("grpc-opts").and_then(|v| v.as_object_mut()) {
                g_opts.retain(|_, v| !v.is_null());
                if let Some(svc) = g_opts
                    .remove("service_name")
                    .or_else(|| g_opts.remove("grpc_service_name"))
                {
                    g_opts.insert("grpc-service-name".into(), svc);
                }
            }

            // 6. Clean uTLS fingerprint: only allow standard browser fingerprints
            let valid_fp = [
                "chrome",
                "firefox",
                "safari",
                "ios",
                "android",
                "edge",
                "360",
                "qq",
                "random",
                "randomized",
            ];
            if let Some(fp) = obj.get("fingerprint").and_then(|v| v.as_str()) {
                if !valid_fp.contains(&fp.to_lowercase().as_str()) {
                    obj.remove("fingerprint");
                }
            }
            if let Some(fp) = obj.get("client-fingerprint").and_then(|v| v.as_str()) {
                if !valid_fp.contains(&fp.to_lowercase().as_str()) {
                    obj.remove("client-fingerprint");
                }
            }

            // 7. Clean protocol specific illegal fields
            let node_type = obj
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if node_type == "hysteria2" || node_type == "hy2" {
                obj.remove("fingerprint");
                obj.remove("client-fingerprint");
                obj.remove("mport");
            }

            // 8. Remove duplicate client-fingerprint if fingerprint is same
            if obj.contains_key("client-fingerprint") && obj.contains_key("fingerprint") {
                obj.remove("fingerprint");
            }

            return serde_json::Value::Object(obj.clone());
        }
    }
    serde_json::to_value(node).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn empty_config_reports_no_enabled_subscriptions() {
        let result =
            aggregate_clash_yaml(&UserConfig::default(), &SubscriptionFetcher::new(), "").await;
        assert!(matches!(
            result,
            Err(AggregationError::NoEnabledSubscriptions)
        ));
    }

    #[test]
    fn unique_proxy_names_cannot_collide_with_existing_suffixes() {
        let mut names = HashSet::from(["node".to_string(), "node (2)".to_string()]);
        assert_eq!(
            unique_proxy_name(&mut names, "node".to_string()),
            "node (3)"
        );
        assert!(names.contains("node (3)"));
    }

    #[test]
    fn normalizes_single_ip_rules_and_detects_mobile_clients() {
        assert_eq!(normalized_ip_cidr("192.0.2.1"), "192.0.2.1/32");
        assert_eq!(normalized_ip_cidr("2001:db8::1"), "2001:db8::1/128");
        assert_eq!(normalized_ip_cidr("192.0.2.0/24"), "192.0.2.0/24");

        let config = UserConfig::default();
        assert!(allow_process_rules(&config, "Clash-Verge/2"));
        assert!(!allow_process_rules(&config, "clash-meta Android"));
    }

    #[test]
    fn test_sanitize_vless_reality_no_nulls() {
        let node = ProxyNode {
            name: "US-Reality".into(),
            node_type: "vless".into(),
            server: "1.2.3.4".into(),
            port: 443,
            uuid: Some("uuid-1234".into()),
            tls: Some(true),
            udp: Some(true),
            servername: Some("www.cloudflare.com".into()),
            client_fingerprint: Some("chrome".into()),
            reality_opts: Some(serde_json::json!({
                "public-key": "pbk123",
                "short-id": "sid123"
            })),
            ..Default::default()
        };

        let val = sanitize_proxy_node_for_clash(&node);
        let yaml = serde_yaml::to_string(&val).unwrap();
        println!("Generated YAML:\n{yaml}");

        assert!(!yaml.contains("null"), "YAML should not contain any nulls!");
        assert!(yaml.contains("client-fingerprint: chrome"));
        assert!(yaml.contains("reality-opts:"));
        assert!(!yaml.contains("reality_opts:"));
        assert!(!yaml.contains("cipher:"));
        assert!(!yaml.contains("alter_id:"));
        assert!(!yaml.contains("password:"));
    }

    #[tokio::test]
    async fn test_aggregation_user_info_and_compatible_nodes() {
        use crate::models::SubscriptionItem;

        let config = UserConfig {
            subscriptions: vec![SubscriptionItem {
                id: "sub-1".into(),
                name: "DMIT".into(),
                url: "vless://5935302c-3d1c-4063-9b90-8b66fbb6d71d@1.1.1.1:443?security=tls&sni=example.com#US".into(),
                prefix: None,
                default_region: None,
                custom_expire: None,
                enabled: true,
                auto_refresh_interval: 60,
                status: None,
                error: None,
                nodes_count: None,
                source_type: None,
                user_info: Some(serde_json::json!({
                    "upload": 1000000000_u64,
                    "download": 2000000000_u64,
                    "total": 100000000000_u64,
                    "expire": 1788060000000_u64
                })),
                updated_at: None,
            }],
            ..UserConfig::default()
        };

        let fetcher = SubscriptionFetcher::new();
        let res = aggregate_clash_yaml(&config, &fetcher, "").await.unwrap();

        assert!(res.user_info.is_some(), "user_info header must be produced");
        let ui = res.user_info.unwrap();
        assert!(ui.contains("upload=1000000000"));
        assert!(ui.contains("download=2000000000"));
        assert!(ui.contains("total=100000000000"));
        assert!(
            ui.contains("expire=1788060000"),
            "expire must be in seconds, not ms! got {ui}"
        );

        // Check YAML is valid and clean
        assert!(res.yaml.contains("🚀 节点选择"));
        assert!(res.yaml.contains("⚡ 自动优选"));
        assert_eq!(res.total_nodes, 1);
        assert_eq!(res.proxies.len(), 1);
        assert_eq!(res.proxies[0].server, "1.1.1.1");
        assert!(!res.proxies.iter().any(|proxy| proxy.server == "198.18.0.1"));
    }

    #[tokio::test]
    #[ignore = "requires SUBHUB_MIHOMO_BIN; CI executes this test explicitly"]
    async fn external_client_validation_mihomo() {
        use crate::models::SubscriptionItem;

        let binary = std::env::var("SUBHUB_MIHOMO_BIN")
            .expect("SUBHUB_MIHOMO_BIN must point to the pinned Mihomo binary");
        let config = UserConfig {
            subscriptions: vec![SubscriptionItem {
                id: "sub-1".into(),
                name: "validator".into(),
                url: "ss://YWVzLTI1Ni1nY206c2VjcmV0@1.1.1.1:8388#US-Node".into(),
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
            }],
            ..UserConfig::default()
        };
        let generated = aggregate_clash_yaml(&config, &SubscriptionFetcher::new(), "")
            .await
            .expect("generate Mihomo configuration");
        let path = std::env::temp_dir().join(format!(
            "subhub-mihomo-validation-{}.yaml",
            std::process::id()
        ));
        std::fs::write(&path, generated.yaml).expect("write Mihomo configuration");
        let output = std::process::Command::new(binary)
            .args(["-t", "-f"])
            .arg(&path)
            .output()
            .expect("execute Mihomo validator");
        let _ = std::fs::remove_file(path);
        assert!(
            output.status.success(),
            "Mihomo validation failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[tokio::test]
    async fn generated_rules_follow_explicit_priority_order() {
        use crate::models::SubscriptionItem;

        let config = UserConfig {
            subscriptions: vec![SubscriptionItem {
                id: "sub-1".into(),
                name: "规则测试".into(),
                url: "ss://YWVzLTEyOC1nY206cGFzc3dvcmQ@1.1.1.1:443#Node".into(),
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
            }],
            direct_domains: vec!["direct.example".into()],
            proxy_domains: vec!["openai.com".into()],
            ..UserConfig::default()
        };

        let result = aggregate_clash_yaml(&config, &SubscriptionFetcher::new(), "")
            .await
            .unwrap();
        let yaml: serde_yaml::Value = serde_yaml::from_str(&result.yaml).unwrap();
        let rules = yaml["rules"].as_sequence().unwrap();
        let rules: Vec<&str> = rules.iter().filter_map(serde_yaml::Value::as_str).collect();
        let position = |rule: &str| rules.iter().position(|item| *item == rule).unwrap();

        assert!(
            position("DOMAIN-SUFFIX,direct.example,DIRECT")
                < position("DOMAIN-SUFFIX,openai.com,🚀 节点选择")
        );
        assert!(
            position("DOMAIN-SUFFIX,openai.com,🚀 节点选择")
                < position("DOMAIN-SUFFIX,openai.com,🤖 AI 专线")
        );
        assert!(
            position("DOMAIN-SUFFIX,bilibili.tv,🎬 国际流媒体")
                < position("DOMAIN-KEYWORD,bilibili,DIRECT")
        );
        assert!(
            position("DOMAIN-SUFFIX,github.com,🚀 节点选择")
                < position("GEOSITE,microsoft,🍎 Apple / 微软")
        );
        assert!(rules.contains(&"DOMAIN-SUFFIX,doubleclick.net,REJECT"));
        assert_eq!(yaml["dns"]["use-hosts"].as_bool(), Some(true));
        assert_eq!(yaml["dns"]["use-system-hosts"].as_bool(), Some(true));
        assert_eq!(
            yaml["hosts"]["subhub.wmxhub.com"].as_str(),
            Some("64.186.237.84")
        );
    }
}
