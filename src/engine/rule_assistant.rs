use crate::engine::ruleset::{
    detect_custom_rule_conflicts, preview_rule_hit, RuleConflictHint, RuleHitPreview,
};
use crate::models::UserConfig;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantParsedTarget {
    pub target_type: String,
    pub value: String,
    pub display_value: String,
    pub host: Option<String>,
    pub root_domain: Option<String>,
    pub user_intent: Option<String>,
    pub wants_fake_ip_filter: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantAmbiguousChoice {
    pub label: String,
    pub as_type: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantActionButton {
    pub id: String,
    pub label: String,
    pub description: String,
    pub primary: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    pub action: AssistantAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AssistantAction {
    SetPolicy {
        policy: String,
        #[serde(rename = "targetType")]
        target_type: String,
        value: String,
        #[serde(default, rename = "matchMode")]
        match_mode: String,
        #[serde(default, rename = "cleanupConflicts")]
        cleanup_conflicts: bool,
    },
    AddFakeIpFilter {
        domain: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantAnalyzeResult {
    pub status: String,
    pub message: String,
    pub parsed: Option<AssistantParsedTarget>,
    pub hit: Option<RuleHitPreview>,
    pub conflicts: Vec<RuleConflictHint>,
    pub relevant_conflicts: Vec<RuleConflictHint>,
    pub actions: Vec<AssistantActionButton>,
    pub ambiguous_choices: Vec<AssistantAmbiguousChoice>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzeInput {
    pub input: String,
    #[serde(default)]
    pub as_type: Option<String>,
}

pub fn analyze_rule_assistant(
    config: &UserConfig,
    payload: &AnalyzeInput,
) -> AssistantAnalyzeResult {
    let trimmed = payload.input.trim();
    if trimmed.is_empty() {
        return AssistantAnalyzeResult {
            status: "empty".into(),
            message: "请输入域名、完整 URL、进程名或一句简单中文说明。".into(),
            parsed: None,
            hit: None,
            conflicts: Vec::new(),
            relevant_conflicts: Vec::new(),
            actions: Vec::new(),
            ambiguous_choices: Vec::new(),
        };
    }

    let (intent, wants_fake_ip, remainder) = parse_user_intent(trimmed);
    let as_type = payload
        .as_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if let Some(ambiguous) = detect_ambiguous(&remainder, as_type) {
        return ambiguous;
    }

    let parsed = parse_target(&remainder, as_type, intent.as_deref(), wants_fake_ip);
    let query_for_hit = preview_query_for(&parsed);
    let hit = preview_rule_hit(config, &query_for_hit);
    let conflicts = detect_custom_rule_conflicts(config);
    let relevant = filter_relevant_conflicts(&conflicts, &parsed, config);

    let message = build_diagnosis_message(config, &parsed, &hit, &relevant);
    let mut actions = build_action_buttons(config, &parsed, &hit, &relevant);
    if parsed.wants_fake_ip_filter {
        if let Some(host) = parsed.host.clone().or_else(|| {
            if parsed.target_type == "domain" {
                Some(parsed.value.clone())
            } else {
                None
            }
        }) {
            actions.push(fake_ip_action(&host));
        }
    } else if parsed.target_type == "domain" {
        if let Some(host) = &parsed.host {
            actions.push(fake_ip_action(host));
        }
    }

    AssistantAnalyzeResult {
        status: "ready".into(),
        message,
        parsed: Some(parsed),
        hit: Some(hit),
        conflicts,
        relevant_conflicts: relevant,
        actions,
        ambiguous_choices: Vec::new(),
    }
}

pub fn apply_assistant_action(
    config: &UserConfig,
    action: &AssistantAction,
) -> Result<UserConfig, String> {
    let mut next = config.clone();
    match action {
        AssistantAction::SetPolicy {
            policy,
            target_type,
            value,
            match_mode,
            cleanup_conflicts,
        } => {
            let norm_policy = normalize_policy(policy);
            let value = value.trim();
            if value.is_empty() {
                return Err("目标值为空".into());
            }
            if *cleanup_conflicts {
                remove_target_from_routing_lists(&mut next, target_type, value, match_mode);
            }
            match target_type.as_str() {
                "domain" => {
                    let domain = normalize_domain_value(value, match_mode);
                    if *cleanup_conflicts {
                        remove_domain_everywhere(&mut next, &domain);
                    }
                    let list = if norm_policy == "direct" {
                        &mut next.direct_domains
                    } else {
                        &mut next.proxy_domains
                    };
                    push_unique(list, domain);
                }
                "process" => {
                    if *cleanup_conflicts {
                        remove_process_everywhere(&mut next, value);
                    }
                    let list = if norm_policy == "direct" {
                        &mut next.direct_processes
                    } else {
                        &mut next.proxy_processes
                    };
                    push_unique(list, value.to_string());
                }
                "keyword" => {
                    if *cleanup_conflicts {
                        remove_keyword_everywhere(&mut next, value);
                    }
                    let list = if norm_policy == "direct" {
                        &mut next.direct_keywords
                    } else {
                        &mut next.proxy_keywords
                    };
                    push_unique(list, value.to_string());
                }
                other => return Err(format!("不支持的 target_type: {other}")),
            }
        }
        AssistantAction::AddFakeIpFilter { domain } => {
            let domain = normalize_host(domain);
            if domain.is_empty() {
                return Err("域名为空".into());
            }
            push_unique(&mut next.fake_ip_filter, domain);
        }
    }
    Ok(next)
}

fn parse_user_intent(raw: &str) -> (Option<String>, bool, String) {
    let lower = raw.to_ascii_lowercase();
    let wants_fake_ip = lower.contains("fake-ip")
        || lower.contains("fakeip")
        || lower.contains("fake ip")
        || raw.contains("跳过")
            && (lower.contains("fake") || raw.contains("假ip") || raw.contains("假 IP"));
    let mut intent: Option<String> = None;

    const DIRECT_MARKERS: &[&str] = &[
        "走直连",
        "设为直连",
        "设置直连",
        "直连",
        "direct",
        "国内",
        "不走代理",
    ];
    const PROXY_MARKERS: &[&str] = &[
        "走代理",
        "设为代理",
        "设置代理",
        "代理",
        "proxy",
        "翻墙",
        "科学",
    ];

    for marker in DIRECT_MARKERS {
        if raw.contains(marker) || lower.contains(&marker.to_ascii_lowercase()) {
            intent = Some("direct".into());
            break;
        }
    }
    if intent.is_none() {
        for marker in PROXY_MARKERS {
            if raw.contains(marker) || lower.contains(&marker.to_ascii_lowercase()) {
                intent = Some("proxy".into());
                break;
            }
        }
    }

    let mut remainder = raw.to_string();
    const FAKE_IP_MARKERS: &[&str] = &[
        "fake-ip",
        "fakeip",
        "fake ip",
        "跳过 fake-ip",
        "跳过fakeip",
        "跳过 fakeip",
    ];
    for marker in DIRECT_MARKERS
        .iter()
        .chain(PROXY_MARKERS.iter())
        .chain(FAKE_IP_MARKERS.iter())
    {
        remainder = remainder.replace(marker, " ");
    }
    remainder = remainder.replace(['，', ','], " ");
    remainder = remainder.split_whitespace().collect::<Vec<_>>().join(" ");
    remainder = remainder.trim().to_string();
    if wants_fake_ip {
        intent.get_or_insert_with(|| "direct".into());
    }
    (intent, wants_fake_ip, remainder)
}

fn detect_ambiguous(remainder: &str, as_type: Option<&str>) -> Option<AssistantAnalyzeResult> {
    if as_type.is_some() {
        return None;
    }
    let token = remainder.trim();
    if token.is_empty() {
        return None;
    }
    if looks_like_ipv4(token) {
        return None;
    }
    if token.contains('.')
        || token.contains('。')
        || token.contains('*')
        || token.contains('+')
        || token.contains('/')
        || token.contains("://")
    {
        return None;
    }
    if token.ends_with(".exe")
        || token.ends_with(".EXE")
        || token.ends_with(".app")
        || token.ends_with(".APP")
    {
        return None;
    }
    if token
        .chars()
        .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
    {
        return None;
    }
    Some(AssistantAnalyzeResult {
        status: "ambiguous".into(),
        message: format!(
            "「{token}」可能是进程名，也可能是域名关键词。请选择配置方式，或输入完整域名（例如 {token}.com）。"
        ),
        parsed: None,
        hit: None,
        conflicts: Vec::new(),
        relevant_conflicts: Vec::new(),
        actions: Vec::new(),
        ambiguous_choices: vec![
            AssistantAmbiguousChoice {
                label: "按进程名配置".into(),
                as_type: "process".into(),
                description: "适用于桌面客户端 / 游戏进程（PROCESS-NAME）".into(),
            },
            AssistantAmbiguousChoice {
                label: "按域名关键词配置".into(),
                as_type: "keyword".into(),
                description: "匹配域名中包含该关键词的流量（DOMAIN-KEYWORD）".into(),
            },
        ],
    })
}

fn parse_target(
    remainder: &str,
    as_type: Option<&str>,
    user_intent: Option<&str>,
    wants_fake_ip: bool,
) -> AssistantParsedTarget {
    let raw = remainder.trim();

    if as_type == Some("keyword") {
        return AssistantParsedTarget {
            target_type: "keyword".into(),
            value: raw.to_string(),
            display_value: raw.to_string(),
            host: None,
            root_domain: None,
            user_intent: user_intent.map(str::to_string),
            wants_fake_ip_filter: false,
        };
    }

    if as_type == Some("process")
        || raw.ends_with(".exe")
        || raw.ends_with(".EXE")
        || raw.ends_with(".app")
        || raw.ends_with(".APP")
        || (!raw.contains('.') && raw.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)))
    {
        return AssistantParsedTarget {
            target_type: "process".into(),
            value: raw.to_string(),
            display_value: raw.to_string(),
            host: None,
            root_domain: None,
            user_intent: user_intent.map(str::to_string),
            wants_fake_ip_filter: wants_fake_ip,
        };
    }

    // domain / URL
    let mut domain_token = raw.to_string();
    if let Some(host_part) = domain_token.strip_prefix("*.") {
        domain_token = host_part.to_string();
    } else if let Some(host_part) = domain_token.strip_prefix("+.") {
        domain_token = host_part.to_string();
    }
    let host = normalize_host(&domain_token);
    let root = suggest_root_domain(&host);
    AssistantParsedTarget {
        target_type: "domain".into(),
        value: host.clone(),
        display_value: host.clone(),
        host: Some(host),
        root_domain: root,
        user_intent: user_intent.map(str::to_string),
        wants_fake_ip_filter: wants_fake_ip,
    }
}

fn preview_query_for(parsed: &AssistantParsedTarget) -> String {
    match parsed.target_type.as_str() {
        "process" => parsed.value.clone(),
        "keyword" => format!("{}.example.com", parsed.value),
        _ => parsed.value.clone(),
    }
}

fn build_diagnosis_message(
    config: &UserConfig,
    parsed: &AssistantParsedTarget,
    hit: &RuleHitPreview,
    relevant: &[RuleConflictHint],
) -> String {
    let mut parts = Vec::new();
    match parsed.target_type.as_str() {
        "domain" => parts.push(format!("目标域名：{}", parsed.display_value)),
        "process" => parts.push(format!("目标进程：{}", parsed.display_value)),
        "keyword" => parts.push(format!("域名关键词：{}", parsed.display_value)),
        _ => {}
    }

    if let Some(rule) = &hit.matched_rule {
        let layer = describe_rule_layer(rule);
        let policy = hit.policy.clone().unwrap_or_else(|| "未知".into());
        parts.push(format!("当前有效策略约为「{policy}」（{layer}）"));
        if let Some(note) = &hit.note {
            parts.push(note.clone());
        }
    } else {
        parts.push(
            "暂未在已编译规则中命中明确条目，可能由上游订阅规则或完整 GEOSITE 数据库决定。".into(),
        );
    }

    if in_custom_lists(config, parsed) {
        parts.push("该目标已出现在您的自定义规则列表中。".into());
    }

    if !relevant.is_empty() {
        parts.push(format!(
            "检测到 {} 条与当前目标相关的冲突/覆盖提示，可按需一键清理后写入。",
            relevant.len()
        ));
    } else if hit
        .matched_rule
        .as_deref()
        .is_some_and(|r| r.contains("GEOSITE,cn"))
    {
        parts.push("该域名样例已落入 GEOSITE,cn（国内站默认直连），通常无需额外配置；仍可按需强制代理/直连覆盖。".into());
    }

    parts.join("\n")
}

fn describe_rule_layer(rule: &str) -> &'static str {
    if rule.starts_with("PROCESS-NAME,") {
        "自定义或内置进程规则"
    } else if rule.starts_with("DOMAIN-KEYWORD,") || rule.starts_with("DOMAIN-SUFFIX,") {
        if rule.contains("wmxhub.com") {
            "内置固定规则"
        } else {
            "自定义域名规则层"
        }
    } else if rule.starts_with("GEOSITE,") {
        "内置 GEOSITE 场景/地理规则"
    } else if rule.starts_with("RULE-SET,") {
        "内置规则集"
    } else if rule.starts_with("GEOIP,") || rule.starts_with("IP-CIDR") {
        "IP 地理/网段规则"
    } else if rule.starts_with("MATCH,") {
        "最终 MATCH 兜底"
    } else {
        "内置规则"
    }
}

fn build_action_buttons(
    config: &UserConfig,
    parsed: &AssistantParsedTarget,
    hit: &RuleHitPreview,
    relevant: &[RuleConflictHint],
) -> Vec<AssistantActionButton> {
    let has_conflict = !relevant.is_empty()
        || opposite_custom_entry(config, parsed)
        || shadowed_proxy_custom(parsed, hit);
    let pref = parsed.user_intent.as_deref().unwrap_or("");

    let mut actions = Vec::new();
    let (primary_direct, primary_proxy) = match pref {
        "direct" => (true, false),
        "proxy" => (false, true),
        _ => (false, false),
    };

    match parsed.target_type.as_str() {
        "domain" => {
            let value = parsed.value.clone();
            actions.push(policy_button(
                "direct-domain",
                &format!("仅 {value} 走直连"),
                "写入强制直连域名列表（DOMAIN-SUFFIX）",
                primary_direct || (!primary_proxy && policy_looks_direct(hit)),
                "direct",
                "direct",
                "domain",
                &value,
                "suffix",
                has_conflict,
            ));
            actions.push(policy_button(
                "proxy-domain",
                &format!("仅 {value} 走代理"),
                "写入强制代理域名列表（DOMAIN-SUFFIX）",
                primary_proxy || (!primary_direct && !policy_looks_direct(hit)),
                "proxy",
                "proxy",
                "domain",
                &value,
                "suffix",
                has_conflict,
            ));
            if let Some(root) = &parsed.root_domain {
                if root != &parsed.value {
                    actions.push(AssistantActionButton {
                        id: format!("direct-root-{root}"),
                        label: format!("整站 {root}（含全部子域）走直连"),
                        description: "对整个主域名及其子域生效（推荐大多数测速/官网场景）".into(),
                        primary: false,
                        style: Some("direct".into()),
                        action: AssistantAction::SetPolicy {
                            policy: "direct".into(),
                            target_type: "domain".into(),
                            value: root.clone(),
                            match_mode: "suffix".into(),
                            cleanup_conflicts: has_conflict,
                        },
                    });
                    actions.push(AssistantActionButton {
                        id: format!("proxy-root-{root}"),
                        label: format!("整站 {root}（含全部子域）走代理"),
                        description: "对整个主域名及其子域走主代理组".into(),
                        primary: false,
                        style: Some("proxy".into()),
                        action: AssistantAction::SetPolicy {
                            policy: "proxy".into(),
                            target_type: "domain".into(),
                            value: root.clone(),
                            match_mode: "suffix".into(),
                            cleanup_conflicts: has_conflict,
                        },
                    });
                }
            }
        }
        "process" => {
            let value = parsed.value.clone();
            actions.push(policy_button(
                "direct-process",
                "进程走直连",
                "写入 PROCESS-NAME 直连列表",
                primary_direct || !primary_proxy,
                "direct",
                "direct",
                "process",
                &value,
                "exact",
                has_conflict,
            ));
            actions.push(policy_button(
                "proxy-process",
                "进程走代理",
                "写入 PROCESS-NAME 代理列表",
                primary_proxy,
                "proxy",
                "proxy",
                "process",
                &value,
                "exact",
                has_conflict,
            ));
        }
        "keyword" => {
            let value = parsed.value.clone();
            actions.push(policy_button(
                "direct-keyword",
                "关键词走直连",
                "DOMAIN-KEYWORD 直连",
                primary_direct || !primary_proxy,
                "direct",
                "direct",
                "keyword",
                &value,
                "keyword",
                has_conflict,
            ));
            actions.push(policy_button(
                "proxy-keyword",
                "关键词走代理",
                "DOMAIN-KEYWORD 代理",
                primary_proxy,
                "proxy",
                "proxy",
                "keyword",
                &value,
                "keyword",
                has_conflict,
            ));
        }
        _ => {}
    }

    if has_conflict {
        for btn in &mut actions {
            if matches!(btn.action, AssistantAction::SetPolicy { .. }) {
                btn.description = format!("{}，并清理相反/重复自定义项", btn.description);
            }
        }
    }
    actions
}

fn policy_button(
    id: &str,
    label: &str,
    description: &str,
    primary: bool,
    style: &str,
    policy: &str,
    target_type: &str,
    value: &str,
    match_mode: &str,
    cleanup: bool,
) -> AssistantActionButton {
    AssistantActionButton {
        id: id.into(),
        label: label.into(),
        description: description.into(),
        primary,
        style: Some(style.into()),
        action: AssistantAction::SetPolicy {
            policy: policy.into(),
            target_type: target_type.into(),
            value: value.into(),
            match_mode: match_mode.into(),
            cleanup_conflicts: cleanup,
        },
    }
}

fn fake_ip_action(host: &str) -> AssistantActionButton {
    AssistantActionButton {
        id: format!("fake-ip-{host}"),
        label: "加入 Fake-IP 排除列表".into(),
        description: "对该域名使用真实 DNS 解析，避免 Fake-IP 影响直连站点".into(),
        primary: false,
        style: Some("info".into()),
        action: AssistantAction::AddFakeIpFilter {
            domain: host.to_string(),
        },
    }
}

fn policy_looks_direct(hit: &RuleHitPreview) -> bool {
    hit.policy
        .as_deref()
        .is_some_and(|p| p == "DIRECT" || p.contains("直连"))
}

fn opposite_custom_entry(config: &UserConfig, parsed: &AssistantParsedTarget) -> bool {
    match parsed.target_type.as_str() {
        "domain" => {
            list_contains(&config.proxy_domains, &parsed.value)
                && list_contains(&config.direct_domains, &parsed.value)
        }
        "process" => {
            list_contains(&config.proxy_processes, &parsed.value)
                && list_contains(&config.direct_processes, &parsed.value)
        }
        "keyword" => {
            list_contains(&config.proxy_keywords, &parsed.value)
                && list_contains(&config.direct_keywords, &parsed.value)
        }
        _ => false,
    }
}

fn shadowed_proxy_custom(parsed: &AssistantParsedTarget, hit: &RuleHitPreview) -> bool {
    parsed.target_type == "domain"
        && hit
            .matched_rule
            .as_ref()
            .is_some_and(|r| r.starts_with("GEOSITE,") && !r.contains(",DIRECT"))
}

fn filter_relevant_conflicts(
    conflicts: &[RuleConflictHint],
    parsed: &AssistantParsedTarget,
    config: &UserConfig,
) -> Vec<RuleConflictHint> {
    let needle = parsed.value.to_ascii_lowercase();
    conflicts
        .iter()
        .filter(|c| {
            c.custom_value.eq_ignore_ascii_case(&parsed.value)
                || c.custom_value.to_ascii_lowercase().contains(&needle)
                || c.message.contains(&parsed.value)
        })
        .cloned()
        .chain(extra_opposite_side_hint(config, parsed))
        .collect()
}

fn extra_opposite_side_hint(
    config: &UserConfig,
    parsed: &AssistantParsedTarget,
) -> Option<RuleConflictHint> {
    let (in_direct, in_proxy) = match parsed.target_type.as_str() {
        "domain" => (
            list_contains(&config.direct_domains, &parsed.value),
            list_contains(&config.proxy_domains, &parsed.value),
        ),
        "process" => (
            list_contains(&config.direct_processes, &parsed.value),
            list_contains(&config.proxy_processes, &parsed.value),
        ),
        "keyword" => (
            list_contains(&config.direct_keywords, &parsed.value),
            list_contains(&config.proxy_keywords, &parsed.value),
        ),
        _ => (false, false),
    };
    if in_direct && in_proxy {
        Some(RuleConflictHint {
            severity: "error".into(),
            custom_kind: format!("{}_both", parsed.target_type),
            custom_value: parsed.value.clone(),
            shadowed_by: "相反侧自定义列表".into(),
            message: format!(
                "「{}」同时出现在代理与直连自定义列表中，需要清理其一。",
                parsed.display_value
            ),
            removable: false,
        })
    } else {
        None
    }
}

fn in_custom_lists(config: &UserConfig, parsed: &AssistantParsedTarget) -> bool {
    match parsed.target_type.as_str() {
        "domain" => {
            list_contains(&config.direct_domains, &parsed.value)
                || list_contains(&config.proxy_domains, &parsed.value)
        }
        "process" => {
            list_contains(&config.direct_processes, &parsed.value)
                || list_contains(&config.proxy_processes, &parsed.value)
        }
        "keyword" => {
            list_contains(&config.direct_keywords, &parsed.value)
                || list_contains(&config.proxy_keywords, &parsed.value)
        }
        _ => false,
    }
}

fn normalize_policy(policy: &str) -> &str {
    match policy.to_ascii_lowercase().as_str() {
        "direct" | "直连" => "direct",
        _ => "proxy",
    }
}

fn normalize_domain_value(value: &str, match_mode: &str) -> String {
    let host = normalize_host(value);
    if match_mode == "subdomain" {
        host
    } else {
        host.trim_start_matches("*.").to_string()
    }
}

fn remove_target_from_routing_lists(
    config: &mut UserConfig,
    target_type: &str,
    value: &str,
    match_mode: &str,
) {
    match target_type {
        "domain" => {
            let domain = normalize_domain_value(value, match_mode);
            remove_domain_everywhere(config, &domain);
        }
        "process" => remove_process_everywhere(config, value),
        "keyword" => remove_keyword_everywhere(config, value),
        _ => {}
    }
}

fn remove_domain_everywhere(config: &mut UserConfig, domain: &str) {
    let domain = domain.to_ascii_lowercase();
    config
        .direct_domains
        .retain(|d| d.to_ascii_lowercase() != domain);
    config
        .proxy_domains
        .retain(|d| d.to_ascii_lowercase() != domain);
}

fn remove_process_everywhere(config: &mut UserConfig, process: &str) {
    config
        .direct_processes
        .retain(|p| !p.eq_ignore_ascii_case(process));
    config
        .proxy_processes
        .retain(|p| !p.eq_ignore_ascii_case(process));
}

fn remove_keyword_everywhere(config: &mut UserConfig, keyword: &str) {
    let needle = keyword.to_ascii_lowercase();
    config
        .direct_keywords
        .retain(|k| k.to_ascii_lowercase() != needle);
    config
        .proxy_keywords
        .retain(|k| k.to_ascii_lowercase() != needle);
}

fn push_unique(list: &mut Vec<String>, value: String) {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return;
    }
    if list.iter().any(|item| item.eq_ignore_ascii_case(trimmed)) {
        return;
    }
    list.insert(0, trimmed.to_string());
}

fn list_contains(list: &[String], value: &str) -> bool {
    list.iter().any(|item| item.eq_ignore_ascii_case(value))
}

fn normalize_host(query: &str) -> String {
    query
        .trim()
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or(query)
        .split(':')
        .next()
        .unwrap_or(query)
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

fn suggest_root_domain(host: &str) -> Option<String> {
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() <= 2 {
        return None;
    }
    Some(parts[parts.len() - 2..].join("."))
}

fn looks_like_ipv4(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    parts.iter().all(|part| {
        !part.is_empty()
            && part.len() <= 3
            && part.chars().all(|c| c.is_ascii_digit())
            && part.parse::<u8>().is_ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_url_with_direct_intent() {
        let input = AnalyzeInput {
            input: "https://www.speedtest.cn/foo?bar=1 走直连".into(),
            as_type: None,
        };
        let result = analyze_rule_assistant(&UserConfig::default(), &input);
        assert_eq!(result.status, "ready");
        let parsed = result.parsed.expect("parsed");
        assert_eq!(parsed.target_type, "domain");
        assert_eq!(parsed.value, "www.speedtest.cn");
        assert_eq!(parsed.root_domain.as_deref(), Some("speedtest.cn"));
        assert_eq!(parsed.user_intent.as_deref(), Some("direct"));
    }

    #[test]
    fn ambiguous_token_requires_type() {
        let input = AnalyzeInput {
            input: "steam".into(),
            as_type: None,
        };
        let result = analyze_rule_assistant(&UserConfig::default(), &input);
        assert_eq!(result.status, "ambiguous");
        assert_eq!(result.ambiguous_choices.len(), 2);
    }

    #[test]
    fn process_name_with_exe() {
        let input = AnalyzeInput {
            input: "WeChat.exe 走代理".into(),
            as_type: None,
        };
        let result = analyze_rule_assistant(&UserConfig::default(), &input);
        let parsed = result.parsed.unwrap();
        assert_eq!(parsed.target_type, "process");
        assert_eq!(parsed.value, "WeChat.exe");
        assert_eq!(parsed.user_intent.as_deref(), Some("proxy"));
    }

    #[test]
    fn apply_direct_domain_and_cleanup_proxy() {
        let mut config = UserConfig::default();
        config.proxy_domains.push("speedtest.cn".into());
        let action = AssistantAction::SetPolicy {
            policy: "direct".into(),
            target_type: "domain".into(),
            value: "speedtest.cn".into(),
            match_mode: "suffix".into(),
            cleanup_conflicts: true,
        };
        let next = apply_assistant_action(&config, &action).unwrap();
        assert!(next.direct_domains.iter().any(|d| d == "speedtest.cn"));
        assert!(!next.proxy_domains.iter().any(|d| d == "speedtest.cn"));
    }

    #[test]
    fn fake_ip_filter_action() {
        let config = UserConfig::default();
        let action = AssistantAction::AddFakeIpFilter {
            domain: "speedtest.cn".into(),
        };
        let next = apply_assistant_action(&config, &action).unwrap();
        assert!(next.fake_ip_filter.iter().any(|d| d == "speedtest.cn"));
    }

    #[test]
    fn keyword_via_as_type() {
        let input = AnalyzeInput {
            input: "steam".into(),
            as_type: Some("keyword".into()),
        };
        let result = analyze_rule_assistant(&UserConfig::default(), &input);
        assert_eq!(result.status, "ready");
        assert_eq!(result.parsed.unwrap().target_type, "keyword");
    }

    #[test]
    fn detects_proxy_direct_overlap_conflict() {
        let mut config = UserConfig::default();
        config.direct_domains.push("example.com".into());
        config.proxy_domains.push("example.com".into());
        let input = AnalyzeInput {
            input: "example.com".into(),
            as_type: None,
        };
        let result = analyze_rule_assistant(&config, &input);
        assert!(!result.relevant_conflicts.is_empty());
        assert!(result.actions.iter().any(|a| matches!(
            a.action,
            AssistantAction::SetPolicy {
                cleanup_conflicts: true,
                ..
            }
        )));
    }

    #[test]
    fn routing_preview_for_cn_domain() {
        let input = AnalyzeInput {
            input: "baidu.com".into(),
            as_type: None,
        };
        let result = analyze_rule_assistant(&UserConfig::default(), &input);
        let hit = result.hit.unwrap();
        assert!(hit
            .matched_rule
            .as_deref()
            .unwrap_or("")
            .contains("GEOSITE,cn"));
    }

    #[test]
    fn subdomain_action_labels_name_host_and_root() {
        let input = AnalyzeInput {
            input: "us-fast.wmxhub.com".into(),
            as_type: None,
        };
        let result = analyze_rule_assistant(&UserConfig::default(), &input);
        assert_eq!(result.status, "ready");
        let labels: Vec<&str> = result.actions.iter().map(|a| a.label.as_str()).collect();
        assert!(labels.iter().any(|l| *l == "仅 us-fast.wmxhub.com 走直连"));
        assert!(labels.iter().any(|l| *l == "仅 us-fast.wmxhub.com 走代理"));
        assert!(labels
            .iter()
            .any(|l| *l == "整站 wmxhub.com（含全部子域）走直连"));
        assert!(labels
            .iter()
            .any(|l| *l == "整站 wmxhub.com（含全部子域）走代理"));
    }
}
