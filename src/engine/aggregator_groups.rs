//! Proxy-group helpers and scenario pool filtering.

use crate::models::{ProxyNode, ScenarioPoolConfig, UrlTestProfile};
use regex::Regex;
use std::collections::{HashMap, HashSet};

pub(crate) fn unique_node_name(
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

    let endpoint_name = format!("{base} · {server}:{port}");
    if seen.insert(endpoint_name.clone()) {
        return endpoint_name;
    }

    let mut suffix = 2usize;
    loop {
        let candidate = format!("{base} · {server}:{port} ({suffix})");
        if seen.insert(candidate.clone()) {
            return candidate;
        }
        suffix += 1;
    }
}

pub(crate) fn push_unique_group_node(nodes: &mut Vec<String>, name: &str) {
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
                    .is_some_and(|code| allowed.contains(code))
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

/// Stable partition: keep relative order within each kind, list `select` groups last.
pub(crate) fn sort_proxy_groups_selectors_last(proxy_groups: &mut Vec<serde_json::Value>) {
    let mut non_select = Vec::with_capacity(proxy_groups.len());
    let mut select_groups = Vec::new();
    for group in proxy_groups.drain(..) {
        let is_select = group
            .get("type")
            .and_then(|value| value.as_str())
            .is_some_and(|group_type| group_type == "select");
        if is_select {
            select_groups.push(group);
        } else {
            non_select.push(group);
        }
    }
    non_select.append(&mut select_groups);
    *proxy_groups = non_select;
}

pub(crate) fn push_scenario_group(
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
pub(crate) fn url_test_group(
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

pub(crate) fn mark_failed_nodes(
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

#[allow(dead_code)]
pub fn format_bytes_human(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    let k = 1024.0;
    let b = bytes as f64;
    if b < k {
        format!("{bytes} B")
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
