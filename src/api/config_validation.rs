use crate::models::UserConfig;

pub async fn validate_generated_config(
    config: &UserConfig,
    fetcher: &crate::engine::fetcher::SubscriptionFetcher,
    cache_dir: Option<&std::path::Path>,
) -> Result<(serde_yaml::Value, crate::engine::DuplicateAudit), String> {
    let mut preview_config = config.clone();
    preview_config.enable_dead_node_filter = false;
    preview_config.enable_latency_sort = false;
    let aggregated = crate::engine::aggregator::aggregate_clash_yaml_with_cache(
        &preview_config,
        fetcher,
        cache_dir,
    )
    .await?;
    let yaml: serde_yaml::Value = serde_yaml::from_str(&aggregated.yaml)
        .map_err(|e| format!("生成配置 YAML 校验失败: {e}"))?;
    let groups = yaml
        .get("proxy-groups")
        .and_then(serde_yaml::Value::as_sequence)
        .ok_or_else(|| "生成配置缺少 proxy-groups 列表".to_string())?;
    let mut valid_targets = std::collections::HashSet::from([
        "DIRECT".to_string(),
        "REJECT".to_string(),
        "GLOBAL".to_string(),
    ]);
    let mut group_names = std::collections::HashSet::new();
    for group in groups {
        if let Some(name) = group.get("name").and_then(serde_yaml::Value::as_str) {
            if !group_names.insert(name.to_string()) {
                return Err(format!("策略组名称重复：{name}"));
            }
            valid_targets.insert(name.to_string());
        }
    }
    if let Some(proxies) = yaml.get("proxies").and_then(serde_yaml::Value::as_sequence) {
        for proxy in proxies {
            if let Some(name) = proxy.get("name").and_then(serde_yaml::Value::as_str) {
                valid_targets.insert(name.to_string());
            }
        }
    }
    for group in groups {
        if let Some(members) = group
            .get("proxies")
            .and_then(serde_yaml::Value::as_sequence)
        {
            for member in members {
                let Some(target) = member.as_str() else {
                    return Err("策略组包含无效的代理引用".into());
                };
                if !valid_targets.contains(target) {
                    return Err(format!("策略组引用了不存在的节点或策略组：{target}"));
                }
            }
        }
    }
    let rules = yaml
        .get("rules")
        .and_then(serde_yaml::Value::as_sequence)
        .ok_or_else(|| "生成配置缺少 rules 列表".to_string())?;
    for (index, rule) in rules.iter().enumerate() {
        let Some(rule) = rule.as_str() else {
            return Err(format!("第 {} 条规则不是字符串", index + 1));
        };
        let fields: Vec<&str> = rule.rsplit(',').map(str::trim).collect();
        let modifier_count = fields
            .iter()
            .take_while(|field| {
                matches!(**field, "no-resolve" | "src" | "dst" | "extended-matching")
            })
            .count();
        let Some(target) = fields.get(modifier_count).copied() else {
            return Err(format!("第 {} 条规则格式无效", index + 1));
        };
        if !valid_targets.contains(target) {
            return Err(format!(
                "第 {} 条规则引用了不存在的策略组：{}",
                index + 1,
                target
            ));
        }
    }
    Ok((yaml, aggregated.duplicate_audit))
}

/// Split generated proxy groups into the groups a client lists and the
/// per-country auto groups. Hidden url-test groups stay out of the policy list.
pub fn summarize_proxy_groups(yaml: &serde_yaml::Value) -> (Vec<String>, Vec<String>) {
    let mut policy_groups = Vec::new();
    let mut region_groups = Vec::new();
    let Some(groups) = yaml
        .get("proxy-groups")
        .and_then(|value| value.as_sequence())
    else {
        return (policy_groups, region_groups);
    };
    for group in groups {
        let Some(name) = group.get("name").and_then(|value| value.as_str()) else {
            continue;
        };
        let hidden = group
            .get("hidden")
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        let group_type = group.get("type").and_then(|value| value.as_str());
        let is_region = is_visible_region_url_test_group(name, hidden, group_type);
        if is_region {
            region_groups.push(name.to_string());
        }
        if !hidden && !is_region {
            policy_groups.push(name.to_string());
        }
    }
    (policy_groups, region_groups)
}

/// Per-country sidebar url-test groups (visible copy with a leading flag in the name), not nested
///「节点选择」internals nor global/subscription auto pools.
fn is_visible_region_url_test_group(name: &str, hidden: bool, group_type: Option<&str>) -> bool {
    if hidden || group_type != Some("url-test") {
        return false;
    }
    name.ends_with("· 自动切换")
        && !name.starts_with('⚡')
        && !name.starts_with("[内置] ")
        && !name.starts_with("自动优选")
        && !name.starts_with("优选 ·")
}
