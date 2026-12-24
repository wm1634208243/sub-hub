//! Proxy-group helpers and scenario pool filtering.

use crate::models::{ProxyNode, ScenarioPoolConfig, UrlTestProfile};
use regex::Regex;
use std::collections::{HashMap, HashSet};

/// Prefix for hidden groups that exist only as nested rows inside「🚀 节点选择」.
/// Clash Verge nested rows show the member name only; the right-hand navigator
/// uses the first character of each *visible* group name.
pub(crate) const NESTED_NODE_SELECT_AUTO_PREFIX: &str = "[内置] ";

pub(crate) fn region_auto_visible_name(flag: &str, region_label: &str) -> String {
    format!("{flag} {region_label} · 自动切换")
}

pub(crate) fn region_auto_nested_name(region_label: &str) -> String {
    format!("{NESTED_NODE_SELECT_AUTO_PREFIX}{region_label} · 自动切换")
}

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

/// Build ordered proxy names for the master「🚀 节点选择」select group.
pub(crate) fn build_master_selector_proxies(
    auto_selector_name: &str,
    region_auto_groups: &[(String, String, Vec<String>)],
    sub_auto_groups: &[(String, Vec<String>)],
    include_manual_selector: bool,
    manual_selector_name: &str,
) -> Vec<String> {
    let mut proxies = Vec::new();
    proxies.push(auto_selector_name.to_string());
    for (_, nested_name, _) in region_auto_groups {
        proxies.push(nested_name.clone());
    }
    for (auto_name, _) in sub_auto_groups {
        proxies.push(auto_name.clone());
    }
    if include_manual_selector {
        proxies.push(manual_selector_name.to_string());
    }
    proxies.push("DIRECT".to_string());
    proxies.retain(|s| !s.trim().is_empty());
    proxies.dedup();
    proxies
}

/// Reorder members inside the top-level node-select group: url-test / auto pool names first,
/// nested `select` groups last, keeping `DIRECT` at the end when it was already last.
pub(crate) fn sort_node_select_group_members(
    proxy_groups: &mut [serde_json::Value],
    node_select_group_name: &str,
) {
    let group_types: HashMap<String, String> = proxy_groups
        .iter()
        .filter_map(|group| {
            let name = group.get("name")?.as_str()?;
            let group_type = group.get("type")?.as_str()?;
            Some((name.to_owned(), group_type.to_owned()))
        })
        .collect();

    let Some(group) = proxy_groups.iter_mut().find(|group| {
        group.get("name").and_then(|value| value.as_str()) == Some(node_select_group_name)
    }) else {
        return;
    };
    let Some(members) = group
        .get_mut("proxies")
        .and_then(|value| value.as_array_mut())
    else {
        return;
    };

    let direct_last = members
        .last()
        .and_then(|value| value.as_str())
        .is_some_and(|name| name == "DIRECT");

    let mut non_select = Vec::with_capacity(members.len());
    let mut nested_select = Vec::new();
    let mut direct = None;

    for member in members.drain(..) {
        let Some(name) = member.as_str() else {
            non_select.push(member);
            continue;
        };
        if direct_last && name == "DIRECT" {
            direct = Some(member);
            continue;
        }
        if group_types
            .get(name)
            .is_some_and(|group_type| group_type == "select")
        {
            nested_select.push(member);
        } else {
            non_select.push(member);
        }
    }

    non_select.append(&mut nested_select);
    if let Some(direct_member) = direct {
        non_select.push(direct_member);
    }
    *members = non_select;
}

/// Move every `[内置]` member to sit immediately before `DIRECT`.
/// Other members keep their relative order, and `[内置]` members keep theirs.
pub(crate) fn place_nested_builtin_members_before_direct(proxy_groups: &mut [serde_json::Value]) {
    for group in proxy_groups {
        let Some(members) = group
            .get_mut("proxies")
            .and_then(|value| value.as_array_mut())
        else {
            continue;
        };
        let has_nested = members.iter().any(|member| {
            member
                .as_str()
                .is_some_and(|name| name.starts_with(NESTED_NODE_SELECT_AUTO_PREFIX))
        });
        let has_direct = members
            .iter()
            .any(|member| member.as_str() == Some("DIRECT"));
        if !has_nested || !has_direct {
            continue;
        }

        let mut nested = Vec::new();
        let mut others = Vec::new();
        for member in members.drain(..) {
            if member
                .as_str()
                .is_some_and(|name| name.starts_with(NESTED_NODE_SELECT_AUTO_PREFIX))
            {
                nested.push(member);
            } else {
                others.push(member);
            }
        }
        let Some(direct_idx) = others
            .iter()
            .position(|member| member.as_str() == Some("DIRECT"))
        else {
            others.append(&mut nested);
            *members = others;
            continue;
        };
        others.splice(direct_idx..direct_idx, nested);
        *members = others;
    }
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

#[cfg(test)]
mod proxy_group_name_tests {
    #[test]
    fn region_auto_nested_prefix_is_distinct_from_visible_name() {
        assert_eq!(
            super::region_auto_visible_name("🇯🇵", "日本"),
            "🇯🇵 日本 · 自动切换"
        );
        assert_eq!(
            super::region_auto_nested_name("日本"),
            "[内置] 日本 · 自动切换"
        );
        assert!(!super::region_auto_nested_name("日本").starts_with("🇯🇵"));
    }
}

#[cfg(test)]
mod sort_node_select_tests {
    use super::*;

    #[test]
    fn master_selector_lists_regions_before_subscription_auto_groups() {
        let auto_selector = "⚡ 自动优选 · 自动切换";
        let manual = "🎯 手动选择 · 固定线路";
        let region_auto_groups = vec![
            (
                "🇭🇰 香港 · 自动切换".into(),
                "[内置] 香港 · 自动切换".into(),
                vec!["hk-node".into()],
            ),
            (
                "🇯🇵 日本 · 自动切换".into(),
                "[内置] 日本 · 自动切换".into(),
                vec!["jp-node".into()],
            ),
        ];
        let sub_auto_groups = vec![
            ("⚡ 优选 · Alpha · 自动切换".into(), vec!["a".into()]),
            ("⚡ 优选 · Beta · 自动切换".into(), vec!["b".into()]),
        ];

        let proxies = build_master_selector_proxies(
            auto_selector,
            &region_auto_groups,
            &sub_auto_groups,
            true,
            manual,
        );

        assert_eq!(
            proxies,
            vec![
                auto_selector,
                "[内置] 香港 · 自动切换",
                "[内置] 日本 · 自动切换",
                "⚡ 优选 · Alpha · 自动切换",
                "⚡ 优选 · Beta · 自动切换",
                manual,
                "DIRECT",
            ]
        );
    }

    #[test]
    fn node_select_members_put_nested_selectors_before_trailing_direct() {
        let manual = "🎯 手动选择 · 固定线路";
        let mut proxy_groups = vec![
            serde_json::json!({
                "name": "🚀 节点选择",
                "type": "select",
                "proxies": [
                    manual,
                    "⚡ 自动优选 · 自动切换",
                    "🇭🇰 香港 · 自动切换",
                    "DIRECT"
                ]
            }),
            serde_json::json!({
                "name": "⚡ 自动优选 · 自动切换",
                "type": "url-test",
                "proxies": ["node-a"]
            }),
            serde_json::json!({
                "name": "🇭🇰 香港 · 自动切换",
                "type": "url-test",
                "proxies": ["node-a"]
            }),
            serde_json::json!({
                "name": manual,
                "type": "select",
                "proxies": ["node-a"]
            }),
        ];

        sort_node_select_group_members(&mut proxy_groups, "🚀 节点选择");

        let members: Vec<&str> = proxy_groups[0]["proxies"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();
        assert_eq!(
            members,
            vec![
                "⚡ 自动优选 · 自动切换",
                "🇭🇰 香港 · 自动切换",
                manual,
                "DIRECT"
            ]
        );
    }

    #[test]
    fn nested_builtin_members_move_immediately_before_direct() {
        let mut proxy_groups = vec![
            serde_json::json!({
                "name": "🚀 节点选择",
                "type": "select",
                "proxies": [
                    "⚡ 自动优选 · 自动切换",
                    "[内置] 香港 · 自动切换",
                    "[内置] 日本 · 自动切换",
                    "⚡ 优选 · Alpha · 自动切换",
                    "[内置] 手动选择 · 固定线路",
                    "DIRECT"
                ]
            }),
            serde_json::json!({
                "name": "🍎 Apple / 微软",
                "type": "select",
                "proxies": [
                    "DIRECT",
                    "[内置] 香港 · 自动切换",
                    "⚡ 自动优选 · 自动切换"
                ]
            }),
            serde_json::json!({
                "name": "no-direct",
                "type": "select",
                "proxies": [
                    "[内置] 香港 · 自动切换",
                    "⚡ 自动优选 · 自动切换"
                ]
            }),
        ];

        place_nested_builtin_members_before_direct(&mut proxy_groups);

        let master: Vec<&str> = proxy_groups[0]["proxies"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();
        assert_eq!(
            master,
            vec![
                "⚡ 自动优选 · 自动切换",
                "⚡ 优选 · Alpha · 自动切换",
                "[内置] 香港 · 自动切换",
                "[内置] 日本 · 自动切换",
                "[内置] 手动选择 · 固定线路",
                "DIRECT"
            ]
        );

        let apple: Vec<&str> = proxy_groups[1]["proxies"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();
        assert_eq!(
            apple,
            vec!["[内置] 香港 · 自动切换", "DIRECT", "⚡ 自动优选 · 自动切换"]
        );

        let untouched: Vec<&str> = proxy_groups[2]["proxies"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();
        assert_eq!(
            untouched,
            vec!["[内置] 香港 · 自动切换", "⚡ 自动优选 · 自动切换"]
        );
    }
}
