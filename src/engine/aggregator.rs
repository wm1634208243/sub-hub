use crate::engine::fetcher::{proxy_fingerprint, SubscriptionFetcher};
use crate::engine::geoip::resolve_server_countries;
use crate::engine::renamer::{
    detect_node_primary_region, format_node_name, OTHER_REGION, REGION_FLAGS,
};
use crate::engine::ruleset::{allow_process_rules_for_platforms, build_rules, RuleBuildOptions};
use crate::models::{ProxyNode, ScenarioPoolConfig, UrlTestProfile, UserConfig};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::path::Path;

fn proxy_rank_key(is_alive: Option<bool>, score_ms: Option<u64>) -> (bool, u64) {
    (is_alive == Some(false), score_ms.unwrap_or(u64::MAX))
}

pub struct AggregatedResult {
    pub yaml: String,
    pub user_info: Option<String>,
    pub total_nodes: usize,
    pub proxies: Vec<ProxyNode>,
    pub duplicate_audit: DuplicateAudit,
}

#[derive(Clone, Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateAudit {
    pub exact_duplicate_count: usize,
    pub same_name_different_config_count: usize,
    pub same_endpoint_different_protocol_count: usize,
    pub examples: Vec<DuplicateExample>,
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateExample {
    pub category: &'static str,
    pub name: String,
    pub first_source: String,
    pub duplicate_source: String,
    pub first_protocol: String,
    pub protocol: String,
    pub server: String,
    pub port: u16,
}

pub async fn aggregate_clash_yaml(
    config: &UserConfig,
    fetcher: &SubscriptionFetcher,
) -> Result<AggregatedResult, String> {
    aggregate_clash_yaml_with_cache(config, fetcher, None).await
}

pub async fn aggregate_clash_yaml_with_cache(
    config: &UserConfig,
    fetcher: &SubscriptionFetcher,
    cache_dir: Option<&Path>,
) -> Result<AggregatedResult, String> {
    let mut all_proxies: Vec<ProxyNode> = Vec::new();
    let mut sub_group_map: Vec<(String, Vec<String>)> = Vec::new();

    let mut agg_upload: u64 = 0;
    let mut agg_download: u64 = 0;
    let mut agg_total: u64 = 0;
    let mut min_expire: Option<u64> = None;

    let mut seen_names: HashSet<String> = HashSet::new();
    let mut canonical_node_names: HashMap<[u8; 32], String> = HashMap::new();
    let mut seen_fingerprints: HashMap<[u8; 32], (String, String, String)> = HashMap::new();
    let mut seen_display_names: HashMap<String, ([u8; 32], String, String)> = HashMap::new();
    let mut seen_endpoints: HashMap<(String, u16), (String, String, [u8; 32])> = HashMap::new();
    let mut duplicate_audit = DuplicateAudit::default();
    let mut sub_info_nodes = Vec::new();

    let enabled_subs: Vec<_> = config
        .subscriptions
        .iter()
        .filter(|s| s.enabled && !s.url.is_empty())
        .collect();
    let fetch_futs = enabled_subs.iter().map(|sub| async move {
        let prefix = sub
            .prefix
            .as_deref()
            .or(Some(&sub.name))
            .unwrap_or_default();
        let res = fetcher.fetch(&sub.url, prefix, false).await;
        (*sub, res)
    });
    let fetched_results = futures::future::join_all(fetch_futs).await;

    let geoip_servers: Vec<String> = fetched_results
        .iter()
        .filter_map(|(_, res)| res.as_ref().ok())
        .flat_map(|res| res.nodes.iter().map(|n| n.server.clone()))
        .collect();
    let geoip_map =
        resolve_server_countries(cache_dir, geoip_servers, config.enable_geo_ip_lookup).await;

    for (sub, fetched_res) in fetched_results {
        let mut sub_upload: u64 = 0;
        let mut sub_download: u64 = 0;
        let mut sub_total: u64 = 0;
        let mut sub_min_expire: Option<u64> = None;

        let mut current_sub_nodes = Vec::new();

        if let Ok(res) = &fetched_res {
            let ui_opt = res.user_info.as_ref().or(sub.user_info.as_ref());
            if let Some(ui) = ui_opt {
                if let Some(up) = ui.get("upload").and_then(|v| v.as_u64()) {
                    sub_upload += up;
                    agg_upload += up;
                }
                if let Some(down) = ui.get("download").and_then(|v| v.as_u64()) {
                    sub_download += down;
                    agg_download += down;
                }
                if let Some(tot) = ui.get("total").and_then(|v| v.as_u64()) {
                    sub_total += tot;
                    agg_total += tot;
                }
                if let Some(exp) = ui.get("expire").and_then(|v| v.as_u64()) {
                    if exp > 0 {
                        let exp_sec = if exp > 100_000_000_000 {
                            exp / 1000
                        } else {
                            exp
                        };
                        sub_min_expire = Some(sub_min_expire.map_or(exp_sec, |m| m.min(exp_sec)));
                        min_expire = Some(min_expire.map_or(exp_sec, |m| m.min(exp_sec)));
                    }
                }
            }
            if let Some(exp_str) = &sub.custom_expire {
                if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(exp_str) {
                    let sec = dt.timestamp() as u64;
                    if sec > 0 {
                        sub_min_expire = Some(sub_min_expire.map_or(sec, |m| m.min(sec)));
                        min_expire = Some(min_expire.map_or(sec, |m| m.min(sec)));
                    }
                } else if let Ok(dt) = chrono::NaiveDate::parse_from_str(exp_str, "%Y-%m-%d") {
                    if let Some(ndt) = dt.and_hms_opt(23, 59, 59) {
                        let sec = ndt.and_utc().timestamp() as u64;
                        if sec > 0 {
                            sub_min_expire = Some(sub_min_expire.map_or(sec, |m| m.min(sec)));
                            min_expire = Some(min_expire.map_or(sec, |m| m.min(sec)));
                        }
                    }
                }
            }
        } else if let Err(e) = &fetched_res {
            tracing::warn!("Failed to fetch subscription {}: {}", sub.name, e);
            if let Some(ui) = &sub.user_info {
                if let Some(up) = ui.get("upload").and_then(|v| v.as_u64()) {
                    sub_upload += up;
                    agg_upload += up;
                }
                if let Some(down) = ui.get("download").and_then(|v| v.as_u64()) {
                    sub_download += down;
                    agg_download += down;
                }
                if let Some(tot) = ui.get("total").and_then(|v| v.as_u64()) {
                    sub_total += tot;
                    agg_total += tot;
                }
                if let Some(exp) = ui.get("expire").and_then(|v| v.as_u64()) {
                    if exp > 0 {
                        let exp_sec = if exp > 100_000_000_000 {
                            exp / 1000
                        } else {
                            exp
                        };
                        sub_min_expire = Some(sub_min_expire.map_or(exp_sec, |m| m.min(exp_sec)));
                        min_expire = Some(min_expire.map_or(exp_sec, |m| m.min(exp_sec)));
                    }
                }
            }
        }

        // Per-Subscription Traffic Info Node
        let mut sub_meta_parts = Vec::new();
        if sub_total > 0 {
            let s_used = sub_upload + sub_download;
            let s_used_str = format_bytes_human(s_used);
            let s_total_str = format_bytes_human(sub_total);
            let rem_str = if sub_total >= s_used {
                format_bytes_human(sub_total - s_used)
            } else {
                "0 B".into()
            };
            let s_pct = ((s_used as f64 / sub_total as f64) * 100.0).round() as u32;
            sub_meta_parts.push(format!(
                "剩余 {} (已用 {}/{} {}%)",
                rem_str, s_used_str, s_total_str, s_pct
            ));
        }

        if let Some(exp_sec) = sub_min_expire {
            if exp_sec > 2500000000 {
                sub_meta_parts.push("永久有效".to_string());
            } else if let Some(dt) = chrono::DateTime::from_timestamp(exp_sec as i64, 0) {
                sub_meta_parts.push(format!("{} 到期", dt.format("%Y-%m-%d")));
            }
        }

        if !sub_meta_parts.is_empty() {
            let sub_info_name = format!("📊 {} | {}", sub.name, sub_meta_parts.join(" · "));
            sub_info_nodes.push(ProxyNode {
                name: sub_info_name,
                node_type: "ss".to_string(),
                server: "198.18.0.1".to_string(),
                port: 80,
                cipher: Some("aes-128-gcm".to_string()),
                password: Some("subhub_traffic_dashboard".to_string()),
                udp: Some(false),
                ..Default::default()
            });
        }

        if let Ok(res) = fetched_res {
            for mut node in res.nodes {
                let fingerprint = proxy_fingerprint(&node);
                if let Some((canonical_name, first_source, first_protocol)) =
                    seen_fingerprints.get(&fingerprint)
                {
                    record_duplicate_example(
                        &mut duplicate_audit,
                        "exact",
                        canonical_name,
                        first_source,
                        first_protocol,
                        &sub.name,
                        &node,
                    );
                    duplicate_audit.exact_duplicate_count += 1;
                } else {
                    seen_fingerprints.insert(
                        fingerprint,
                        (node.name.clone(), sub.name.clone(), node.node_type.clone()),
                    );
                }
                if config.deduplicate_nodes {
                    if let Some(canonical_name) = canonical_node_names.get(&fingerprint) {
                        push_unique_group_node(&mut current_sub_nodes, canonical_name);
                        continue;
                    }
                }

                let geoip_country = geoip_map.get(&node.server).map(|s| s.as_str());
                let formatted = format_node_name(
                    &node.name,
                    &node.server,
                    config.enable_auto_flags,
                    config.enable_clean_ad_and_rate,
                    &config.custom_rename_rules,
                    sub.default_region.as_deref(),
                    geoip_country,
                );

                let duplicate_base_name = formatted.clone();
                if let Some((first_fingerprint, first_source, first_protocol)) =
                    seen_display_names.get(&duplicate_base_name)
                {
                    if first_fingerprint != &fingerprint {
                        duplicate_audit.same_name_different_config_count += 1;
                        record_duplicate_example(
                            &mut duplicate_audit,
                            "same-name",
                            &duplicate_base_name,
                            first_source,
                            first_protocol,
                            &sub.name,
                            &node,
                        );
                    }
                } else {
                    seen_display_names.insert(
                        duplicate_base_name.clone(),
                        (fingerprint, sub.name.clone(), node.node_type.clone()),
                    );
                }

                let endpoint_key = (node.server.trim().to_lowercase(), node.port);
                if let Some((first_protocol, first_source, first_fingerprint)) =
                    seen_endpoints.get(&endpoint_key)
                {
                    if !first_protocol.eq_ignore_ascii_case(&node.node_type)
                        && first_fingerprint != &fingerprint
                    {
                        duplicate_audit.same_endpoint_different_protocol_count += 1;
                        record_duplicate_example(
                            &mut duplicate_audit,
                            "same-endpoint-protocol",
                            &duplicate_base_name,
                            first_source,
                            first_protocol,
                            &sub.name,
                            &node,
                        );
                    }
                } else {
                    seen_endpoints.insert(
                        endpoint_key,
                        (node.node_type.clone(), sub.name.clone(), fingerprint),
                    );
                }

                let formatted = unique_node_name(
                    formatted,
                    &node.node_type,
                    &sub.name,
                    &node.server,
                    node.port,
                    &mut seen_names,
                );

                node.name = formatted.clone();
                node.default_region = sub.default_region.clone();
                node.extra.remove("name");
                push_unique_group_node(&mut current_sub_nodes, &formatted);
                if config.deduplicate_nodes {
                    canonical_node_names.insert(fingerprint, formatted);
                }
                all_proxies.push(node);
            }
        }

        if !current_sub_nodes.is_empty() {
            let sub_group_name = format!("📦 订阅源 · {}", sub.name);
            sub_group_map.push((sub_group_name, current_sub_nodes));
        }
    }

    if let Some(exp_str) = &config.token_expires_at {
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(exp_str) {
            let sec = dt.timestamp() as u64;
            if sec > 0 {
                min_expire = Some(min_expire.map_or(sec, |m| m.min(sec)));
            }
        } else if let Ok(dt) = chrono::NaiveDate::parse_from_str(exp_str, "%Y-%m-%d") {
            if let Some(ndt) = dt.and_hms_opt(23, 59, 59) {
                let sec = ndt.and_utc().timestamp() as u64;
                if sec > 0 {
                    min_expire = Some(min_expire.map_or(sec, |m| m.min(sec)));
                }
            }
        }
    }

    if !config.fast_generate && (config.enable_latency_sort || config.enable_dead_node_filter) {
        let layer = if config.probe_layer_is_http() {
            ProbeLayer::Http
        } else {
            ProbeLayer::Tcp
        };
        let profile = config.url_test_profile();
        let health = batch_test_proxies_health_layered(
            &all_proxies,
            config.latency_timeout_ms as u64,
            layer,
            &profile,
        )
        .await;
        let scores = fetcher.update_latency_scores(&all_proxies, &health).await;
        let mut offline = vec![false; all_proxies.len()];
        for probe in &health {
            offline[probe.proxy_index] = probe_failed(probe, layer);
        }
        if config.enable_dead_node_filter && config.marks_dead_nodes() {
            mark_failed_nodes(&mut all_proxies, &offline, &mut sub_group_map);
        }
        let mut indexed: Vec<_> = all_proxies.into_iter().enumerate().collect();
        if config.enable_dead_node_filter && !config.marks_dead_nodes() {
            indexed.retain(|(i, _)| !offline[*i]);
        }
        if config.enable_latency_sort {
            // Stable ties retain upstream order. A failed probe never inherits an old fast score.
            indexed
                .sort_by_key(|(index, _)| proxy_rank_key(Some(!offline[*index]), scores[*index]));
        }
        all_proxies = indexed.into_iter().map(|(_, node)| node).collect();
        let positions: HashMap<_, _> = all_proxies
            .iter()
            .enumerate()
            .map(|(i, node)| (node.name.as_str(), i))
            .collect();
        for (_, names) in &mut sub_group_map {
            names.retain(|name| positions.contains_key(name.as_str()));
            if config.enable_latency_sort {
                names.sort_by_key(|name| positions[name.as_str()]);
            }
        }
    }

    let url_test = config.url_test_profile();

    let mut final_proxies = Vec::new();

    // 1. Add per-subscription info nodes first
    final_proxies.extend(sub_info_nodes);

    // 2. Add aggregate total if more than 1 subscription
    if config.subscriptions.len() > 1 && agg_total > 0 {
        let agg_used = agg_upload + agg_download;
        let agg_used_str = format_bytes_human(agg_used);
        let agg_total_str = format_bytes_human(agg_total);
        let rem_str = if agg_total >= agg_used {
            format_bytes_human(agg_total - agg_used)
        } else {
            "0 B".to_string()
        };
        let agg_pct = ((agg_used as f64 / agg_total as f64) * 100.0).round() as u32;
        let info_node_name = format!(
            "📊 聚合总计 | 剩余 {} (已用 {}/{} {}%)",
            rem_str, agg_used_str, agg_total_str, agg_pct
        );
        final_proxies.push(ProxyNode {
            name: info_node_name,
            node_type: "ss".to_string(),
            server: "198.18.0.1".to_string(),
            port: 80,
            cipher: Some("aes-128-gcm".to_string()),
            password: Some("subhub_traffic_dashboard".to_string()),
            udp: Some(false),
            ..Default::default()
        });
    }

    if let Some(exp_sec) = min_expire {
        let expire_label = if exp_sec > 2500000000 {
            "永久有效 (无到期限制)".to_string()
        } else if let Some(dt) = chrono::DateTime::from_timestamp(exp_sec as i64, 0) {
            format!("{} 到期", dt.format("%Y-%m-%d"))
        } else {
            "永久有效".to_string()
        };
        let info_node_name = format!("📅 最早到期 | {}", expire_label);
        final_proxies.push(ProxyNode {
            name: info_node_name,
            node_type: "ss".to_string(),
            server: "198.18.0.1".to_string(),
            port: 80,
            cipher: Some("aes-128-gcm".to_string()),
            password: Some("subhub_traffic_dashboard".to_string()),
            udp: Some(false),
            ..Default::default()
        });
    }

    final_proxies.extend(all_proxies);
    let all_proxies = final_proxies;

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
    // 手动选择只列出真实代理线路，过滤用于显示流量和到期信息的虚拟节点。
    let manual_node_names: Vec<String> = all_proxies
        .iter()
        .filter(|proxy| {
            proxy.server != "198.18.0.1"
                && !proxy.name.starts_with("📊")
                && !proxy.name.starts_with("📅")
                && !proxy.name.starts_with("⏰")
        })
        .map(|proxy| proxy.name.clone())
        .collect();
    let active_proxies: Vec<ProxyNode> = all_proxies.clone();

    let main_proxy_group = config
        .custom_proxy_group_name
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("🚀 节点选择");

    // 1. Regional node grouping
    let mut node_region_map: HashMap<String, String> = HashMap::new(); // nodeName -> regionCode
    for p in &active_proxies {
        let geoip_country = if config.enable_geo_ip_lookup {
            geoip_map.get(&p.server).map(|s| s.as_str())
        } else {
            None
        };
        if let Some(reg) = detect_node_primary_region(
            &p.name,
            &p.server,
            p.default_region.as_deref(),
            geoip_country,
        ) {
            node_region_map.insert(p.name.clone(), reg.code.to_string());
        }
    }

    let mut region_auto_groups: Vec<(String, Vec<String>)> = Vec::new();
    for reg in REGION_FLAGS {
        let matched: Vec<String> = manual_node_names
            .iter()
            .filter(|name| {
                node_region_map
                    .get(*name)
                    .map_or(false, |code| code == reg.code)
            })
            .cloned()
            .collect();
        if !matched.is_empty() {
            let auto_name = format!("{} {} · 自动切换", reg.flag, reg.name);
            region_auto_groups.push((auto_name, matched));
        }
    }

    // Unrecognized / other: flagless nodes get a dedicated auto group for batch prefer.
    let unmatched: Vec<String> = manual_node_names
        .iter()
        .filter(|name| !node_region_map.contains_key(*name))
        .cloned()
        .collect();
    if !unmatched.is_empty() {
        let auto_name = format!("{} {} · 自动切换", OTHER_REGION.flag, OTHER_REGION.name);
        region_auto_groups.push((auto_name, unmatched));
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

    if config.auto_test_scope == "custom" && !config.auto_test_regions.is_empty() {
        let allowed_region_set: HashSet<String> = config
            .auto_test_regions
            .iter()
            .map(|r| r.to_uppercase())
            .collect();
        auto_test_candidates.retain(|name| {
            node_region_map
                .get(name)
                .map_or(false, |c| allowed_region_set.contains(c))
        });
    }

    if let Some(inc_kw) = &config.auto_test_include_keywords {
        if !inc_kw.trim().is_empty() {
            if let Ok(re) = Regex::new(&format!("(?i){}", inc_kw.trim())) {
                auto_test_candidates.retain(|name| re.is_match(name));
            }
        }
    }

    if let Some(exc_kw) = &config.auto_test_exclude_keywords {
        if !exc_kw.trim().is_empty() {
            if let Ok(re) = Regex::new(&format!("(?i){}", exc_kw.trim())) {
                auto_test_candidates.retain(|name| !re.is_match(name));
            }
        }
    }

    let final_auto_test_proxies = if !auto_test_candidates.is_empty() {
        auto_test_candidates
    } else if !all_node_names.is_empty() {
        all_node_names.clone()
    } else {
        vec!["DIRECT".into()]
    };

    // 3. Construct Proxy Groups (极简核心策略组排布：主控置顶，场景分流组紧随)
    let mut proxy_groups: Vec<serde_json::Value> = Vec::new();

    // 3.1 Per-Subscription Auto Groups
    let mut sub_auto_groups: Vec<(String, Vec<String>)> = Vec::new();
    for (group_name, nodes) in &sub_group_map {
        if !nodes.is_empty() {
            let source_name = group_name
                .strip_prefix("📦 订阅源 · ")
                .unwrap_or(group_name);
            let auto_name = format!("⚡ 优选 · {} · 自动切换", source_name);
            sub_auto_groups.push((auto_name, nodes.clone()));
        }
    }

    // 3.2 🚀 节点选择 (Master Selector - 置顶展示)
    let manual_selector_name = "🎯 手动选择 · 固定线路";
    let auto_selector_name = "⚡ 自动优选 · 自动切换";
    let mut master_selector_proxies = Vec::new();
    master_selector_proxies.push(auto_selector_name.to_string());
    for (auto_name, _) in &sub_auto_groups {
        master_selector_proxies.push(auto_name.clone());
    }
    for (auto_name, _) in &region_auto_groups {
        master_selector_proxies.push(auto_name.clone());
    }
    if !manual_node_names.is_empty() {
        master_selector_proxies.push(manual_selector_name.to_string());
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
    proxy_groups.push(url_test_group(
        auto_selector_name,
        &final_auto_test_proxies,
        &url_test,
        true,
    ));

    // 3.4 各订阅源专属自动优选组 (从主界面卡片隐藏，收纳于「🚀 节点选择」内)
    for (auto_name, nodes) in &sub_auto_groups {
        proxy_groups.push(url_test_group(auto_name, nodes, &url_test, true));
    }

    // 按地区展示自动测速组，同时提供给主选择器和场景策略组使用。
    for (auto_name, nodes) in &region_auto_groups {
        proxy_groups.push(url_test_group(auto_name, nodes, &url_test, false));
    }

    // 独立展示手动选线大类，同时保留它作为主选择器的可选模式。
    if !manual_node_names.is_empty() {
        proxy_groups.push(serde_json::json!({
            "name": manual_selector_name,
            "type": "select",
            "proxies": manual_node_names
        }));
    }

    // 3.5 Shared scenario proxy list (used when a scene pool is not customized).
    let mut scenario_proxies = Vec::new();
    scenario_proxies.push(main_proxy_group.to_string());
    scenario_proxies.push(auto_selector_name.to_string());
    for (auto_name, _) in &sub_auto_groups {
        scenario_proxies.push(auto_name.clone());
    }
    for (auto_name, _) in &region_auto_groups {
        scenario_proxies.push(auto_name.clone());
    }
    scenario_proxies.push("DIRECT".to_string());
    scenario_proxies.retain(|s| !s.trim().is_empty());
    scenario_proxies.dedup();

    let mut direct_first_proxies = Vec::new();
    direct_first_proxies.push("DIRECT".to_string());
    direct_first_proxies.push(main_proxy_group.to_string());
    direct_first_proxies.push(auto_selector_name.to_string());
    for (auto_name, _) in &sub_auto_groups {
        direct_first_proxies.push(auto_name.clone());
    }
    for (auto_name, _) in &region_auto_groups {
        direct_first_proxies.push(auto_name.clone());
    }
    direct_first_proxies.retain(|s| !s.trim().is_empty());
    direct_first_proxies.dedup();

    let selectable_node_names: Vec<String> = manual_node_names.clone();

    // 3.4 Scenario groups — optional independent candidate pools per scene.
    if config.enable_ai_group {
        push_scenario_group(
            &mut proxy_groups,
            "🤖 AI 专线",
            "⚡ AI · 自动优选",
            &config.scenario_ai_pool,
            &scenario_proxies,
            main_proxy_group,
            &selectable_node_names,
            &node_region_map,
            &url_test,
        );
    }
    if config.enable_media_group {
        push_scenario_group(
            &mut proxy_groups,
            "🎬 国际流媒体",
            "⚡ 流媒体 · 自动优选",
            &config.scenario_media_pool,
            &scenario_proxies,
            main_proxy_group,
            &selectable_node_names,
            &node_region_map,
            &url_test,
        );
    }
    if config.enable_telegram_group {
        push_scenario_group(
            &mut proxy_groups,
            "📲 Telegram",
            "⚡ Telegram · 自动优选",
            &config.scenario_telegram_pool,
            &scenario_proxies,
            main_proxy_group,
            &selectable_node_names,
            &node_region_map,
            &url_test,
        );
    }
    if config.enable_game_group {
        // International storefronts default to the proxy. Steam download CDNs are
        // carved out as DIRECT rules so updates do not use the proxy.
        push_scenario_group(
            &mut proxy_groups,
            "🎮 游戏平台",
            "⚡ 游戏 · 自动优选",
            &config.scenario_game_pool,
            &scenario_proxies,
            main_proxy_group,
            &selectable_node_names,
            &node_region_map,
            &url_test,
        );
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

    // 4. Compiled rule plan: GEOSITE tries instead of inline suffix dumps and
    // overlapping Loyalsoldier text providers.
    let compiled_rules = build_rules(
        config,
        &RuleBuildOptions {
            allow_process_rules: allow_process_rules_for_platforms(&config.target_platforms),
            proxy_policy: main_proxy_group.to_string(),
        },
    );
    let rules = compiled_rules.all_rules();

    let mut clash_map = serde_json::Map::new();
    clash_map.insert("mixed-port".into(), serde_json::json!(7890));
    clash_map.insert("allow-lan".into(), serde_json::json!(true));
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

    let mut nameservers = config.nameservers.clone();
    if nameservers.is_empty() {
        nameservers = vec![
            "223.5.5.5".to_string(),
            "119.29.29.29".to_string(),
            "180.76.76.76".to_string(),
            "https://223.5.5.5/dns-query".to_string(),
            "https://1.12.12.12/dns-query".to_string(),
        ];
    } else {
        if !nameservers
            .iter()
            .any(|s| s.contains("223.5.5.5/dns-query"))
        {
            nameservers.push("https://223.5.5.5/dns-query".to_string());
        }
        if !nameservers
            .iter()
            .any(|s| s.contains("1.12.12.12/dns-query"))
        {
            nameservers.push("https://1.12.12.12/dns-query".to_string());
        }
    }
    dns_cfg.insert(
        "nameserver".into(),
        serde_json::to_value(&nameservers).unwrap_or_default(),
    );

    let mut fallback_dns = config.fallback_dns.clone();
    if fallback_dns.is_empty() {
        fallback_dns = vec![
            "https://1.1.1.1/dns-query".to_string(),
            "https://8.8.8.8/dns-query".to_string(),
        ];
    }
    dns_cfg.insert(
        "fallback".into(),
        serde_json::to_value(&fallback_dns).unwrap_or_default(),
    );

    // Standard clean fake-ip-filter (Strip normal websites that break direct resolution)
    let mut clean_fake_ip_filter = vec![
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
        let trimmed = item.trim().to_lowercase();
        if !trimmed.is_empty()
            && !trimmed.contains("bilibili")
            && !trimmed.contains("bilivideo")
            && !trimmed.contains("hdslb")
            && !trimmed.contains("baidu")
            && !trimmed.contains("qq.com")
            && !trimmed.contains("tencent")
            && !trimmed.contains("aliyun")
            && !trimmed.contains("taobao")
            && !trimmed.contains("jd.com")
            && !trimmed.contains("wps")
            && !trimmed.contains("douyin")
            && !trimmed.contains("bytedance")
            && !trimmed.contains("pstatp")
            && !trimmed.contains("snssdk")
            && !trimmed.contains("zijieapi")
            && !trimmed.contains("bytetos")
            && !trimmed.contains(".cn")
            && !clean_fake_ip_filter.contains(&trimmed)
        {
            clean_fake_ip_filter.push(item.trim().to_string());
        }
    }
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
    let domestic_doh = serde_json::json!([
        "223.5.5.5",
        "119.29.29.29",
        "180.76.76.76",
        "https://223.5.5.5/dns-query",
        "https://1.12.12.12/dns-query"
    ]);
    ns_policy.insert("+.cn".into(), domestic_doh.clone());
    ns_policy.insert("geosite:cn,private".into(), domestic_doh.clone());
    ns_policy.insert("+.wmxhub.com".into(), domestic_doh.clone());
    ns_policy.insert("+.bilibili.com,+.bilivideo.com,+.hdslb.com,+.baidu.com,+.baidupcs.com,+.qq.com,+.weixin.qq.com,+.tencent.com,+.taobao.com,+.aliyun.com,+.aliyuncs.com,+.jd.com,+.163.com,+.126.net,+.zhihu.com,+.douyin.com,+.douyincdn.com,+.douyinvod.com,+.iesdouyin.com,+.bytedance.com,+.byteimg.com,+.bytetos.com,+.pstatp.com,+.snssdk.com,+.zijieapi.com,+.kuaishou.com,+.xiaohongshu.com,+.weibo.com,+.sina.com.cn,+.sohu.com,+.meituan.com,+.amap.com,+.autonavi.com,+.123pan.com,+.wps.com,+.wps.cn,+.wpscdn.com,+.kingsoft.com,+.todesk.com,+.feishu.cn,+.dingtalk.com,+.mi.com,+.xiaomi.com,+.mifile.cn,+.gitee.com,+.csdn.net".into(), domestic_doh);
    dns_cfg.insert(
        "nameserver-policy".into(),
        serde_json::Value::Object(ns_policy),
    );
    clash_map.insert("dns".into(), serde_json::Value::Object(dns_cfg));

    // High-availability direct domain mapping for SubHub server management
    let mut hosts_map = serde_json::Map::new();
    hosts_map.insert(
        "subhub.wmxhub.com".into(),
        serde_json::json!("64.186.237.84"),
    );
    clash_map.insert("hosts".into(), serde_json::Value::Object(hosts_map));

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

    if let Some(geox) = &compiled_rules.geox_url {
        clash_map.insert("geodata-mode".into(), serde_json::json!(true));
        clash_map.insert(
            "geox-url".into(),
            serde_json::json!({
                "geoip": geox.geoip,
                "geosite": geox.geosite,
                "mmdb": geox.mmdb,
            }),
        );
    }
    if !compiled_rules.providers.is_empty() {
        let mut providers = serde_json::Map::new();
        for provider in &compiled_rules.providers {
            providers.insert(
                provider.name.clone(),
                serde_json::json!({
                    "type": "http",
                    "behavior": provider.behavior,
                    "format": provider.format,
                    "url": provider.url,
                    "path": provider.path,
                    "interval": provider.interval,
                }),
            );
        }
        clash_map.insert(
            "rule-providers".into(),
            serde_json::Value::Object(providers),
        );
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

    let yaml_string =
        serde_yaml::to_string(&clash_map).map_err(|e| format!("YAML 序列化失败: {}", e))?;

    let mut userinfo_header = None;
    if agg_total > 0 || agg_upload > 0 || agg_download > 0 || min_expire.is_some() {
        let mut s = format!(
            "upload={}; download={}; total={}",
            agg_upload, agg_download, agg_total
        );
        if let Some(exp) = min_expire {
            let exp_sec = if exp > 100_000_000_000 {
                exp / 1000
            } else {
                exp
            };
            s.push_str(&format!("; expire={}", exp_sec));
        }
        userinfo_header = Some(s);
    }

    Ok(AggregatedResult {
        yaml: yaml_string,
        user_info: userinfo_header,
        total_nodes: active_proxies.len(),
        proxies: active_proxies,
        duplicate_audit,
    })
}

fn record_duplicate_example(
    audit: &mut DuplicateAudit,
    category: &'static str,
    name: &str,
    first_source: &str,
    first_protocol: &str,
    duplicate_source: &str,
    node: &ProxyNode,
) {
    const MAX_EXAMPLES: usize = 12;
    if audit.examples.len() < MAX_EXAMPLES {
        audit.examples.push(DuplicateExample {
            category,
            name: name.to_owned(),
            first_source: first_source.to_owned(),
            duplicate_source: duplicate_source.to_owned(),
            first_protocol: first_protocol.to_owned(),
            protocol: node.node_type.clone(),
            server: node.server.clone(),
            port: node.port,
        });
    }
}

fn unique_node_name(
    base: String,
    node_type: &str,
    source_name: &str,
    server: &str,
    port: u16,
    seen: &mut HashSet<String>,
) -> String {
    if seen.insert(base.clone()) {
        return base;
    }

    let protocol_name = format!("{} · {}", base, node_type.to_uppercase());
    if seen.insert(protocol_name.clone()) {
        return protocol_name;
    }

    let source_name = format!("{} · {} · {}", base, node_type.to_uppercase(), source_name);
    if seen.insert(source_name.clone()) {
        return source_name;
    }

    let endpoint_name = format!("{} · {}:{}", base, server, port);
    if seen.insert(endpoint_name.clone()) {
        return endpoint_name;
    }

    let mut suffix = 2usize;
    loop {
        let candidate = format!("{} · {}:{} ({})", base, server, port, suffix);
        if seen.insert(candidate.clone()) {
            return candidate;
        }
        suffix += 1;
    }
}

fn push_unique_group_node(nodes: &mut Vec<String>, name: &str) {
    if !nodes.iter().any(|existing| existing == name) {
        nodes.push(name.to_owned());
    }
}

/// Filter node names for a scene-specific candidate pool.
pub fn filter_scenario_pool_nodes(
    node_names: &[String],
    region_map: &HashMap<String, String>,
    pool: &ScenarioPoolConfig,
) -> Vec<String> {
    let mut candidates: Vec<String> = node_names
        .iter()
        .filter(|name| {
            let n = name.as_str();
            !n.starts_with('📊')
                && !n.starts_with('📅')
                && !n.starts_with('⏰')
                && !n.starts_with('📦')
        })
        .cloned()
        .collect();

    if !pool.regions.is_empty() {
        let allowed: HashSet<String> = pool
            .regions
            .iter()
            .map(|region| region.trim().to_uppercase())
            .filter(|region| !region.is_empty())
            .collect();
        if !allowed.is_empty() {
            candidates.retain(|name| {
                region_map
                    .get(name)
                    .map_or(false, |code| allowed.contains(code))
            });
        }
    }

    if let Some(include) = &pool.include_keywords {
        let include = include.trim();
        if !include.is_empty() {
            if let Ok(re) = Regex::new(&format!("(?i){include}")) {
                candidates.retain(|name| re.is_match(name));
            }
        }
    }

    if let Some(exclude) = &pool.exclude_keywords {
        let exclude = exclude.trim();
        if !exclude.is_empty() {
            if let Ok(re) = Regex::new(&format!("(?i){exclude}")) {
                candidates.retain(|name| !re.is_match(name));
            }
        }
    }

    candidates
}

fn push_scenario_group(
    proxy_groups: &mut Vec<serde_json::Value>,
    select_name: &str,
    auto_name: &str,
    pool: &ScenarioPoolConfig,
    shared_proxies: &[String],
    main_proxy_group: &str,
    node_names: &[String],
    region_map: &HashMap<String, String>,
    url_test: &UrlTestProfile,
) {
    if !pool.enabled {
        proxy_groups.push(serde_json::json!({
            "name": select_name,
            "type": "select",
            "proxies": shared_proxies
        }));
        return;
    }

    let filtered = filter_scenario_pool_nodes(node_names, region_map, pool);
    if filtered.is_empty() {
        // Keep the scene usable even if filters matched nothing.
        proxy_groups.push(serde_json::json!({
            "name": select_name,
            "type": "select",
            "proxies": shared_proxies
        }));
        return;
    }

    proxy_groups.push(url_test_group(auto_name, &filtered, url_test, false));

    let mut proxies = Vec::new();
    proxies.push(main_proxy_group.to_string());
    proxies.push(auto_name.to_string());
    proxies.push("DIRECT".to_string());
    for name in &filtered {
        push_unique_group_node(&mut proxies, name);
    }

    proxy_groups.push(serde_json::json!({
        "name": select_name,
        "type": "select",
        "proxies": proxies
    }));
}

#[allow(dead_code)]
pub fn format_bytes_human(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    let k = 1024.0;
    let b = bytes as f64;
    if b < k {
        format!("{} B", bytes)
    } else if b < k * k {
        format!("{:.1} KB", b / k)
    } else if b < k * k * k {
        format!("{:.2} MB", b / (k * k))
    } else if b < k * k * k * k {
        format!("{:.2} GB", b / (k * k * k))
    } else {
        format!("{:.2} TB", b / (k * k * k * k))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeLayer {
    Tcp,
    Http,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeResult {
    pub proxy_index: usize,
    pub name: String,
    pub server: String,
    pub port: u16,
    /// Port accepted a TCP connection. This is not proxy usability.
    pub alive: bool,
    pub tcp_alive: bool,
    /// `Some` only when this node type can be asked to open the probe URL.
    pub usable: Option<bool>,
    /// `not-tested`, `client-only`, `open`, `closed`, or `unreachable`.
    pub usability: &'static str,
    pub latency: u64,
    pub error: Option<String>,
    pub test_method: &'static str,
    pub test_target: String,
}

pub fn probe_failed(probe: &ProbeResult, layer: ProbeLayer) -> bool {
    if !probe.tcp_alive {
        return true;
    }
    layer == ProbeLayer::Http && probe.usable == Some(false)
}

fn url_test_group(
    name: &str,
    proxies: &[String],
    profile: &UrlTestProfile,
    hidden: bool,
) -> serde_json::Value {
    let mut value = serde_json::json!({
        "name": name,
        "type": "url-test",
        "url": profile.url,
        "interval": profile.interval,
        "tolerance": profile.tolerance,
        "lazy": profile.lazy,
        "proxies": proxies,
    });
    if hidden {
        if let Some(object) = value.as_object_mut() {
            object.insert("hidden".into(), serde_json::json!(true));
        }
    }
    value
}

fn mark_failed_nodes(
    proxies: &mut [ProxyNode],
    offline: &[bool],
    sub_group_map: &mut [(String, Vec<String>)],
) {
    let mut used: HashSet<String> = proxies.iter().map(|node| node.name.clone()).collect();
    let mut renamed = HashMap::new();
    for (index, node) in proxies.iter_mut().enumerate() {
        if !offline.get(index).copied().unwrap_or(false) || node.name.starts_with("⚠️ ") {
            continue;
        }
        let mut next = format!("⚠️ {}", node.name);
        if used.contains(&next) {
            next = format!("⚠️ {} · {}", node.name, node.port);
        }
        used.remove(&node.name);
        used.insert(next.clone());
        renamed.insert(node.name.clone(), next.clone());
        node.name = next;
    }
    for (_, names) in sub_group_map {
        for name in names.iter_mut() {
            if let Some(next) = renamed.get(name) {
                *name = next.clone();
            }
        }
    }
}

fn probe_destination(raw: &str) -> Option<(String, u16)> {
    let url = url::Url::parse(raw).ok()?;
    let host = url.host_str()?.to_string();
    let port = url
        .port()
        .unwrap_or(if url.scheme() == "https" { 443 } else { 80 });
    Some((host, port))
}

fn extra_string(node: &ProxyNode, key: &str) -> Option<String> {
    node.extra
        .get(key)
        .and_then(|value| value.as_str())
        .map(|value| value.to_string())
        .filter(|value| !value.is_empty())
}

async fn try_proxy_tunnel(
    proxy: &ProxyNode,
    host: &str,
    port: u16,
    timeout_ms: u64,
) -> Result<(), String> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;
    use tokio::time::{timeout, Duration};

    let limit = Duration::from_millis(timeout_ms.max(1));
    let mut stream = timeout(
        limit,
        TcpStream::connect((proxy.server.as_str(), proxy.port)),
    )
    .await
    .map_err(|_| "可用性探测超时".to_string())?
    .map_err(|err| format!("连不上代理端口: {err}"))?;
    let username = extra_string(proxy, "username");
    let password = proxy
        .password
        .clone()
        .or_else(|| extra_string(proxy, "password"));
    let kind = proxy.node_type.to_ascii_lowercase();
    if kind == "http" {
        let request = http_connect_request(host, port, username.as_deref(), password.as_deref());
        timeout(limit, stream.write_all(request.as_bytes()))
            .await
            .map_err(|_| "写入超时".to_string())?
            .map_err(|err| err.to_string())?;
        let mut buf = [0u8; 512];
        let read = timeout(limit, stream.read(&mut buf))
            .await
            .map_err(|_| "读取超时".to_string())?
            .map_err(|err| err.to_string())?;
        let text = String::from_utf8_lossy(&buf[..read]);
        let status = text.split_whitespace().nth(1).unwrap_or("");
        if status == "200" {
            Ok(())
        } else {
            Err(format!(
                "代理没有打开隧道: {}",
                text.lines().next().unwrap_or("空响应")
            ))
        }
    } else {
        let has_auth = username.is_some() || password.is_some();
        timeout(limit, stream.write_all(&socks5_greeting(has_auth)))
            .await
            .map_err(|_| "写入超时".to_string())?
            .map_err(|err| err.to_string())?;
        let mut reply = [0u8; 2];
        timeout(limit, stream.read_exact(&mut reply))
            .await
            .map_err(|_| "读取超时".to_string())?
            .map_err(|err| err.to_string())?;
        if reply[0] != 0x05 || (has_auth && reply[1] != 0x02) || (!has_auth && reply[1] != 0x00) {
            return Err("SOCKS 握手失败".into());
        }
        if has_auth {
            let user = username.unwrap_or_default();
            let pass = password.unwrap_or_default();
            if user.len() > 255 || pass.len() > 255 {
                return Err("SOCKS 账号过长".into());
            }
            let mut auth = vec![0x01, user.len() as u8];
            auth.extend_from_slice(user.as_bytes());
            auth.push(pass.len() as u8);
            auth.extend_from_slice(pass.as_bytes());
            timeout(limit, stream.write_all(&auth))
                .await
                .map_err(|_| "写入超时".to_string())?
                .map_err(|err| err.to_string())?;
            let mut auth_reply = [0u8; 2];
            timeout(limit, stream.read_exact(&mut auth_reply))
                .await
                .map_err(|_| "读取超时".to_string())?
                .map_err(|err| err.to_string())?;
            if auth_reply[1] != 0x00 {
                return Err("SOCKS 认证失败".into());
            }
        }
        let packet = socks5_connect_packet(host, port);
        timeout(limit, stream.write_all(&packet))
            .await
            .map_err(|_| "写入超时".to_string())?
            .map_err(|err| err.to_string())?;
        let mut connect_reply = [0u8; 2];
        timeout(limit, stream.read_exact(&mut connect_reply))
            .await
            .map_err(|_| "读取超时".to_string())?
            .map_err(|err| err.to_string())?;
        if connect_reply[1] == 0x00 {
            Ok(())
        } else {
            Err(format!("SOCKS 没能连上测速地址 ({})", connect_reply[1]))
        }
    }
}

pub fn http_connect_request(
    host: &str,
    port: u16,
    username: Option<&str>,
    password: Option<&str>,
) -> String {
    use base64::Engine;
    let mut request = format!("CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\n");
    if let (Some(user), Some(pass)) = (username.filter(|v| !v.is_empty()), password) {
        let raw = format!("{user}:{pass}");
        let token =
            base64::Engine::encode(&base64::engine::general_purpose::STANDARD, raw.as_bytes());
        request.push_str(&format!("Proxy-Authorization: Basic {token}\r\n"));
    }
    request.push_str("Proxy-Connection: close\r\n\r\n");
    request
}

pub fn socks5_greeting(has_auth: bool) -> Vec<u8> {
    if has_auth {
        vec![0x05, 0x01, 0x02]
    } else {
        vec![0x05, 0x01, 0x00]
    }
}

pub fn socks5_connect_packet(host: &str, port: u16) -> Vec<u8> {
    let host_bytes = host.as_bytes();
    let mut packet = vec![0x05, 0x01, 0x00, 0x03, host_bytes.len() as u8];
    packet.extend_from_slice(host_bytes);
    packet.push((port >> 8) as u8);
    packet.push((port & 0xff) as u8);
    packet
}

pub async fn batch_test_proxies_health(proxies: &[ProxyNode], timeout_ms: u64) -> Vec<ProbeResult> {
    batch_test_proxies_health_layered(
        proxies,
        timeout_ms,
        ProbeLayer::Tcp,
        &UrlTestProfile::default(),
    )
    .await
}

pub async fn batch_test_proxies_health_layered(
    proxies: &[ProxyNode],
    timeout_ms: u64,
    layer: ProbeLayer,
    profile: &UrlTestProfile,
) -> Vec<ProbeResult> {
    use futures::stream::{self, StreamExt};
    use std::time::Instant;
    use tokio::net::{lookup_host, TcpStream};
    use tokio::time::{timeout, Duration};

    let targets: Vec<(usize, ProxyNode)> = proxies
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            !p.name.starts_with("📊")
                && !p.name.starts_with("📅")
                && !p.name.starts_with("⏰")
                && p.server != "127.0.0.1"
                && p.server != "198.18.0.1"
        })
        .map(|(i, p)| (i, p.clone()))
        .collect();

    let destination = probe_destination(&profile.url);
    let mut results = stream::iter(targets)
        .map(|(index, proxy)| {
            let destination = destination.clone();
            async move {
                let started = Instant::now();
                let test = async {
                    let mut addresses = lookup_host((proxy.server.as_str(), proxy.port))
                        .await
                        .map_err(|e| format!("DNS 解析失败: {}", e))?;
                    let mut last_error = None;
                    while let Some(address) = addresses.next() {
                        match TcpStream::connect(address).await {
                            Ok(_) => return Ok::<(), String>(()),
                            Err(e) => last_error = Some(e.to_string()),
                        }
                    }
                    Err(last_error.unwrap_or_else(|| "DNS 未返回可连接地址".into()))
                };

                let (alive, tcp_error) =
                    match timeout(Duration::from_millis(timeout_ms.max(1)), test).await {
                        Ok(Ok(())) => (true, None),
                        Ok(Err(error)) => (false, Some(format!("TCP 连接失败: {}", error))),
                        Err(_) => (false, Some(format!("连接超时 ({} ms)", timeout_ms.max(1)))),
                    };
                let latency = if alive {
                    started.elapsed().as_millis() as u64
                } else {
                    0
                };
                let kind = proxy.node_type.to_ascii_lowercase();
                let can_tunnel = matches!(kind.as_str(), "http" | "socks5" | "socks");
                let (usable, usability, test_method, error) = if !alive {
                    (None, "unreachable", "tcp-connect", tcp_error)
                } else if layer == ProbeLayer::Tcp || !can_tunnel {
                    (
                        None,
                        if layer == ProbeLayer::Tcp {
                            "not-tested"
                        } else {
                            "client-only"
                        },
                        "tcp-connect",
                        None,
                    )
                } else if let Some((host, port)) = destination.as_ref() {
                    match try_proxy_tunnel(&proxy, host, *port, timeout_ms).await {
                        Ok(()) => (Some(true), "open", "proxy-tunnel", None),
                        Err(err) => (Some(false), "closed", "proxy-tunnel", Some(err)),
                    }
                } else {
                    (
                        Some(false),
                        "closed",
                        "proxy-tunnel",
                        Some("测速地址无效".into()),
                    )
                };
                ProbeResult {
                    proxy_index: index,
                    test_target: format!("{}:{}", proxy.server, proxy.port),
                    test_method,
                    name: proxy.name,
                    server: proxy.server,
                    port: proxy.port,
                    alive,
                    tcp_alive: alive,
                    usable,
                    usability,
                    latency,
                    error,
                }
            }
        })
        .buffer_unordered(64)
        .collect::<Vec<_>>()
        .await;

    results.sort_by_key(|result| result.proxy_index);
    results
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

    #[test]
    fn tcp_failure_drops_a_node_and_http_failure_drops_only_on_the_http_layer() {
        let closed = ProbeResult {
            proxy_index: 0,
            name: "n".into(),
            server: "1.1.1.1".into(),
            port: 443,
            alive: false,
            tcp_alive: false,
            usable: None,
            usability: "unreachable",
            latency: 0,
            error: None,
            test_method: "tcp-connect",
            test_target: "1.1.1.1:443".into(),
        };
        assert!(probe_failed(&closed, ProbeLayer::Tcp));
        let tunnel_closed = ProbeResult {
            tcp_alive: true,
            alive: true,
            usable: Some(false),
            usability: "closed",
            ..closed
        };
        assert!(!probe_failed(&tunnel_closed, ProbeLayer::Tcp));
        assert!(probe_failed(&tunnel_closed, ProbeLayer::Http));
        let client_only = ProbeResult {
            usable: None,
            usability: "client-only",
            ..tunnel_closed
        };
        assert!(!probe_failed(&client_only, ProbeLayer::Http));
    }

    #[test]
    fn tunnel_requests_describe_the_probe_target() {
        let request = http_connect_request("cp.cloudflare.com", 80, Some("ada"), Some("secret"));
        assert!(request.starts_with("CONNECT cp.cloudflare.com:80 HTTP/1.1\r\n"));
        assert!(request.contains("Proxy-Authorization: Basic "));
        assert_eq!(socks5_greeting(false), vec![0x05, 0x01, 0x00]);
        assert_eq!(socks5_greeting(true), vec![0x05, 0x01, 0x02]);
        let packet = socks5_connect_packet("example.com", 443);
        assert_eq!(packet[0], 0x05);
        assert_eq!(packet[3], 0x03);
        assert_eq!(packet[4], b"example.com".len() as u8);
        assert_eq!(&packet[packet.len() - 2..], &[0x01, 0xbb]);
    }

    #[test]
    fn ranking_never_uses_a_stale_fast_score_for_an_offline_node() {
        assert!(proxy_rank_key(Some(false), Some(1)) > proxy_rank_key(Some(true), Some(90)));
        assert_eq!(
            proxy_rank_key(Some(true), None),
            proxy_rank_key(Some(true), None)
        );
    }

    #[test]
    fn scenario_pool_filters_by_region_and_keywords() {
        let names = vec![
            "🇭🇰 香港 Netflix".into(),
            "🇺🇸 美国 GPT".into(),
            "🇯🇵 日本 普通".into(),
            "📊 流量".into(),
        ];
        let mut regions = HashMap::new();
        regions.insert("🇭🇰 香港 Netflix".into(), "HK".into());
        regions.insert("🇺🇸 美国 GPT".into(), "US".into());
        regions.insert("🇯🇵 日本 普通".into(), "JP".into());

        let pool = ScenarioPoolConfig {
            enabled: true,
            regions: vec!["HK".into(), "US".into()],
            include_keywords: Some("Netflix|GPT".into()),
            exclude_keywords: None,
        };
        let filtered = filter_scenario_pool_nodes(&names, &regions, &pool);
        assert_eq!(
            filtered,
            vec!["🇭🇰 香港 Netflix".to_string(), "🇺🇸 美国 GPT".to_string()]
        );
    }

    #[test]
    fn duplicate_names_receive_distinct_group_safe_names() {
        let mut seen = HashSet::new();
        assert_eq!(
            unique_node_name("Tokyo".into(), "vless", "A", "a.example", 443, &mut seen),
            "Tokyo"
        );
        assert_eq!(
            unique_node_name("Tokyo".into(), "hy2", "A", "a.example", 443, &mut seen),
            "Tokyo · HY2"
        );
        assert_eq!(
            unique_node_name("Tokyo".into(), "vless", "B", "b.example", 443, &mut seen),
            "Tokyo · VLESS"
        );
        assert_eq!(
            unique_node_name("Tokyo".into(), "vless", "C", "b.example", 443, &mut seen),
            "Tokyo · VLESS · C"
        );
        assert_eq!(
            unique_node_name("Tokyo".into(), "vless", "C", "b.example", 443, &mut seen),
            "Tokyo · b.example:443"
        );
    }

    #[test]
    fn node_fingerprint_ignores_display_name_but_keeps_connection_fields() {
        let first = ProxyNode {
            name: "Airport A · Tokyo".into(),
            node_type: "vless".into(),
            server: "node.example.com".into(),
            port: 443,
            uuid: Some("user-id".into()),
            ..Default::default()
        };
        let mut renamed = first.clone();
        renamed.name = "Airport B · Tokyo".into();
        assert_eq!(proxy_fingerprint(&first), proxy_fingerprint(&renamed));

        renamed.port = 8443;
        assert_ne!(proxy_fingerprint(&first), proxy_fingerprint(&renamed));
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
        println!("Generated YAML:\n{}", yaml);

        assert!(!yaml.contains("null"), "YAML should not contain any nulls!");
        assert!(yaml.contains("client-fingerprint: chrome"));
        assert!(yaml.contains("reality-opts:"));
        assert!(!yaml.contains("reality_opts:"));
        assert!(!yaml.contains("cipher:"));
        assert!(!yaml.contains("alter_id:"));
        assert!(!yaml.contains("password:"));
    }

    #[tokio::test]
    async fn exact_duplicates_are_kept_once_and_remain_in_each_subscription_group() {
        use crate::models::SubscriptionItem;

        let link_a = "vless://5935302c-3d1c-4063-9b90-8b66fbb6d71d@154.36.179.51:443?type=tcp&security=reality&pbk=JNB0fv4NYiJr4etyNEu7S7b_hGdhxbPJz2yo0ALhaTw&fp=chrome&sni=www.cloudflare.com&sid=ee1a1954#HK-Node-A";
        let link_b = link_a.replace("Node-A", "Node-B");
        let mut config = UserConfig {
            deduplicate_nodes: true,
            enable_auto_flags: false,
            enable_clean_ad_and_rate: false,
            ..UserConfig::default()
        };
        config.subscriptions = [
            ("source-a", "Source A", link_a.to_owned()),
            ("source-b", "Source B", link_b),
        ]
        .into_iter()
        .map(|(id, name, url)| SubscriptionItem {
            id: id.into(),
            name: name.into(),
            url,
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
        })
        .collect();

        config.subscriptions[0].user_info = Some(serde_json::json!({
            "upload": 1_000_000_u64,
            "download": 2_000_000_u64,
            "total": 10_000_000_u64
        }));
        let result = aggregate_clash_yaml(&config, &SubscriptionFetcher::new())
            .await
            .unwrap();
        let yaml: serde_yaml::Value = serde_yaml::from_str(&result.yaml).unwrap();
        let proxies = yaml["proxies"].as_sequence().unwrap();
        let node_names: Vec<_> = proxies
            .iter()
            .filter_map(|node| node["name"].as_str())
            .filter(|name| {
                !name.starts_with("📊") && !name.starts_with("📅") && !name.starts_with("⏰")
            })
            .collect();
        assert_eq!(
            node_names.len(),
            1,
            "exact duplicate should only be emitted once"
        );
        assert_eq!(result.duplicate_audit.exact_duplicate_count, 1);
        assert_eq!(result.duplicate_audit.examples[0].first_source, "Source A");
        assert_eq!(
            result.duplicate_audit.examples[0].duplicate_source,
            "Source B"
        );

        let groups = yaml["proxy-groups"].as_sequence().unwrap();
        for source_name in [
            "⚡ 优选 · Source A · 自动切换",
            "⚡ 优选 · Source B · 自动切换",
        ] {
            let group = groups
                .iter()
                .find(|group| group["name"] == source_name)
                .unwrap();
            assert_eq!(group["proxies"].as_sequence().unwrap().len(), 1);
            assert_eq!(group["proxies"][0].as_str(), node_names.first().copied());
        }
        let master = groups
            .iter()
            .find(|group| group["name"] == "🚀 节点选择")
            .unwrap();
        let master_candidates = master["proxies"].as_sequence().unwrap();
        assert!(!master_candidates
            .iter()
            .any(|candidate| candidate.as_str() == node_names.first().copied()));
        assert!(master_candidates
            .iter()
            .any(|candidate| candidate == "🎯 手动选择 · 固定线路"));
        let region_group_name = "🇭🇰 香港 · 自动切换";
        assert!(master_candidates
            .iter()
            .any(|candidate| candidate == region_group_name));

        let region_group = groups
            .iter()
            .find(|group| group["name"] == region_group_name)
            .unwrap();
        assert_eq!(region_group["type"].as_str(), Some("url-test"));
        assert!(
            region_group.get("hidden").is_none(),
            "region auto-selection should be a visible standalone group"
        );
        assert_eq!(region_group["proxies"].as_sequence().unwrap().len(), 1);
        assert_eq!(
            region_group["proxies"][0].as_str(),
            node_names.first().copied()
        );

        let manual_selector = groups
            .iter()
            .find(|group| group["name"] == "🎯 手动选择 · 固定线路")
            .unwrap();
        assert_eq!(manual_selector["type"].as_str(), Some("select"));
        assert!(
            manual_selector.get("hidden").is_none(),
            "manual selection should be a standalone visible group"
        );
        assert_eq!(
            manual_selector["proxies"].as_sequence().unwrap().len(),
            1,
            "system traffic-info proxies must not appear in manual selection"
        );
        assert_eq!(
            manual_selector["proxies"][0].as_str(),
            node_names.first().copied()
        );

        for group_name in [
            "🤖 AI 专线",
            "🎬 国际流媒体",
            "📲 Telegram",
            "🎮 游戏平台",
            "🍎 Apple / 微软",
        ] {
            if let Some(group) = groups.iter().find(|group| group["name"] == group_name) {
                assert!(!group["proxies"]
                    .as_sequence()
                    .unwrap()
                    .iter()
                    .any(|candidate| candidate.as_str() == node_names.first().copied()));
            }
        }
    }

    #[tokio::test]
    async fn flagless_nodes_land_in_unrecognized_region_group() {
        use crate::models::SubscriptionItem;

        // Public IP + brand-less name with no region tokens; GeoIP off so it stays unrecognized.
        let link = "vless://5935302c-3d1c-4063-9b90-8b66fbb6d71d@203.0.113.10:443?type=tcp&security=reality&pbk=JNB0fv4NYiJr4etyNEu7S7b_hGdhxbPJz2yo0ALhaTw&fp=chrome&sni=www.cloudflare.com&sid=ee1a1954#Premium-Edge-01";
        let mut config = UserConfig {
            deduplicate_nodes: true,
            enable_auto_flags: false,
            enable_clean_ad_and_rate: false,
            enable_geo_ip_lookup: false,
            ..UserConfig::default()
        };
        config.subscriptions = vec![SubscriptionItem {
            id: "source-x".into(),
            name: "Source X".into(),
            url: link.into(),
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
        }];

        let result = aggregate_clash_yaml(&config, &SubscriptionFetcher::new())
            .await
            .unwrap();
        let yaml: serde_yaml::Value = serde_yaml::from_str(&result.yaml).unwrap();
        let groups = yaml["proxy-groups"].as_sequence().unwrap();
        let other = groups
            .iter()
            .find(|group| group["name"] == "🌐 未识别 · 自动切换")
            .expect("unrecognized region group must exist for flagless nodes");
        assert_eq!(other["type"].as_str(), Some("url-test"));
        let listed = other["proxies"].as_sequence().unwrap();
        assert!(
            listed.iter().any(|p| {
                p.as_str()
                    .map(|name| name.contains("Premium-Edge-01"))
                    .unwrap_or(false)
            }),
            "flagless node should be listed under 未识别, got: {:?}",
            listed
        );
        let master = groups
            .iter()
            .find(|group| group["name"] == "🚀 节点选择")
            .unwrap();
        assert!(master["proxies"]
            .as_sequence()
            .unwrap()
            .iter()
            .any(|candidate| candidate == "🌐 未识别 · 自动切换"));
    }

    #[tokio::test]
    async fn test_aggregation_user_info_and_compatible_nodes() {
        use crate::models::SubscriptionItem;

        let mut config = UserConfig::default();
        config.subscriptions = vec![SubscriptionItem {
            id: "sub-1".into(),
            name: "DMIT".into(),
            url: "https://example.com/sub".into(),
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
            import_dropped: None,
            import_notes: Vec::new(),
        }];

        let fetcher = SubscriptionFetcher::new();
        let res = aggregate_clash_yaml(&config, &fetcher).await.unwrap();

        assert!(res.user_info.is_some(), "user_info header must be produced");
        let ui = res.user_info.unwrap();
        assert!(ui.contains("upload=1000000000"));
        assert!(ui.contains("download=2000000000"));
        assert!(ui.contains("total=100000000000"));
        assert!(
            ui.contains("expire=1788060000"),
            "expire must be in seconds, not ms! got {}",
            ui
        );

        // Check YAML is valid and clean
        assert!(res.yaml.contains("🚀 节点选择"));
        assert!(res.yaml.contains("⚡ 自动优选 · 自动切换"));

        // If mihomo binary is available on system, execute live kernel syntax test
        if std::path::Path::new("/tmp/mihomo").exists() {
            let tmp_path = format!("/tmp/unit_test_{}.yaml", std::process::id());
            std::fs::write(&tmp_path, &res.yaml).unwrap();
            let output = std::process::Command::new("/tmp/mihomo")
                .args(&["-t", "-f", &tmp_path])
                .output()
                .expect("failed to execute mihomo test");
            let _ = std::fs::remove_file(&tmp_path);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success(),
                "mihomo kernel validation failed!\nSTDOUT:\n{}\nSTDERR:\n{}",
                stdout,
                stderr
            );
        }
    }
}
