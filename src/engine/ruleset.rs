use crate::engine::geosite::{self, GeoSiteDb};
use crate::models::UserConfig;
use std::collections::HashSet;

/// Policy placeholder used by the Clash script so the client can resolve the
/// real proxy group at runtime. The subscription YAML uses a concrete group name.
pub const SCRIPT_PROXY_POLICY: &str = "${targetProxyName}";

const LOYALSOLDIER_GEOSITE: &str =
    "https://testingcf.jsdelivr.net/gh/Loyalsoldier/v2ray-rules-dat@release/geosite.dat";
const LOYALSOLDIER_GEOIP: &str =
    "https://testingcf.jsdelivr.net/gh/Loyalsoldier/v2ray-rules-dat@release/geoip.dat";
const LOYALSOLDIER_MMDB: &str =
    "https://testingcf.jsdelivr.net/gh/MetaCubeX/meta-rules-dat@release/country.mmdb";
const APPLICATIONS_URL: &str =
    "https://testingcf.jsdelivr.net/gh/Loyalsoldier/clash-rules@release/applications.txt";

/// Official Telegram IPv4 ranges from Loyalsoldier `telegramcidr` (IPv6 omitted;
/// generated configs disable IPv6). One consolidated CIDR replaces several
/// overlapping smaller prefixes.
const TELEGRAM_CIDRS: &[&str] = &[
    "91.105.192.0/23",
    "91.108.4.0/22",
    "91.108.8.0/21",
    "91.108.16.0/21",
    "91.108.56.0/22",
    "95.161.64.0/20",
    "149.154.160.0/20",
    "185.76.151.0/24",
];

pub const BUILTIN_DIRECT_WMXHUB_SUFFIX: &str = "wmxhub.com";

const BUILTIN_PROXY_DOMAIN_SUFFIXES: &[&str] =
    &["nodeseek.com", "linux.do", "v2ex.com", "hostloc.com"];

const DOMESTIC_PROCESSES: &[&str] = &[
    "Douyin",
    "抖音",
    "Douyin-Darwin",
    "NeteaseMusic",
    "QQMusic",
    "KugouMusic",
    "WeChat",
    "QQ",
    "企业微信",
    "DingTalk",
    "Feishu",
    "bilibili",
];

/// Steam content CDNs that are reachable from mainland China. They stay DIRECT
/// so game downloads do not consume the proxy; the store and community still
/// follow the game group.
const STEAM_DIRECT_SUFFIXES: &[&str] = &["steamcontent.com", "steamserver.net", "steamstatic.com"];

const MEDIA_GEOSITES: &[&str] = &["youtube", "netflix", "disney", "spotify", "hbo", "tiktok"];
const GAME_GEOSITES: &[&str] = &[
    "steam",
    "epicgames",
    "ea",
    "riot",
    "blizzard",
    "playstation",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleProvider {
    pub name: String,
    pub behavior: &'static str,
    pub format: &'static str,
    pub url: String,
    pub path: String,
    pub interval: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeoxUrl {
    pub geosite: String,
    pub geoip: String,
    pub mmdb: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledRules {
    /// Rules that must win over any upstream subscription rules.
    pub head: Vec<String>,
    /// Foreign catch-all, China IP, and the final MATCH. Appended after upstream rules.
    pub tail: Vec<String>,
    pub providers: Vec<RuleProvider>,
    pub geox_url: Option<GeoxUrl>,
}

impl CompiledRules {
    pub fn all_rules(&self) -> Vec<String> {
        let mut rules = self.head.clone();
        rules.extend(self.tail.iter().cloned());
        rules
    }
}

#[derive(Debug, Clone)]
pub struct RuleBuildOptions {
    pub allow_process_rules: bool,
    /// Clash policy name, or [`SCRIPT_PROXY_POLICY`] for the preprocessor script.
    pub proxy_policy: String,
}

pub fn allow_process_rules_for_platforms(platforms: &[String]) -> bool {
    platforms.is_empty()
        || platforms
            .iter()
            .any(|platform| platform == "macos" || platform == "windows")
}

pub fn allow_process_rules_for_ua(ua: &str, platforms: &[String]) -> bool {
    if ua.is_empty() {
        return allow_process_rules_for_platforms(platforms);
    }
    let mobile = ua.contains("iPhone")
        || ua.contains("iPad")
        || ua.contains("iPod")
        || ua.contains("iOS")
        || ua.contains("Stash")
        || ua.contains("Android")
        || ua.contains("CFNetwork");
    !mobile && allow_process_rules_for_platforms(platforms)
}

pub fn build_rules(config: &UserConfig, options: &RuleBuildOptions) -> CompiledRules {
    let proxy = options.proxy_policy.as_str();
    let no_resolve = config.enable_no_resolve;
    let mut head = Vec::new();

    for ip in non_empty(&config.direct_ips) {
        head.push(ip_rule("IP-CIDR", ip, "DIRECT", no_resolve));
    }
    if options.allow_process_rules {
        for process in non_empty(&config.direct_processes) {
            head.push(format!("PROCESS-NAME,{process},DIRECT"));
        }
        for process in DOMESTIC_PROCESSES {
            head.push(format!("PROCESS-NAME,{process},DIRECT"));
        }
    }
    for keyword in non_empty(&config.direct_keywords) {
        head.push(format!("DOMAIN-KEYWORD,{keyword},DIRECT"));
    }
    head.push(format!(
        "DOMAIN-SUFFIX,{BUILTIN_DIRECT_WMXHUB_SUFFIX},DIRECT"
    ));
    for domain in non_empty(&config.direct_domains) {
        head.push(format!("DOMAIN-SUFFIX,{domain},DIRECT"));
    }

    if options.allow_process_rules && config.enable_loyalsoldier {
        head.push("RULE-SET,applications,DIRECT".into());
    }

    head.push("GEOSITE,private,DIRECT".into());
    head.push(ip_rule("GEOIP", "LAN", "DIRECT", no_resolve));

    if config.enable_ad_block {
        // Same 209k-domain reject set as Loyalsoldier reject.txt, compiled into
        // geosite.dat. One trie lookup instead of a text rule-provider.
        head.push("GEOSITE,category-ads-all,REJECT".into());
    }

    // Direct apps and mainland destinations keep QUIC. Rejecting UDP/443 before
    // those rules made WeChat, QQ and other domestic apps stall, then retry on
    // TCP. Remaining QUIC is still rejected here so proxied sites fall back to
    // TCP instead of hanging on lossy proxy UDP.
    push_direct_quic_rules(&mut head, config, options.allow_process_rules);
    head.push(QUIC_REJECT_RULE.into());

    if config.enable_ai_group {
        head.push("DOMAIN-SUFFIX,copilot.microsoft.com,🤖 AI 专线".into());
        head.push("GEOSITE,category-ai-!cn,🤖 AI 专线".into());
    } else if config.enable_apple_group {
        // Keep Copilot off the Microsoft direct group when AI routing is disabled.
        head.push(format!("DOMAIN-SUFFIX,copilot.microsoft.com,{proxy}"));
    }

    if config.enable_media_group {
        for site in MEDIA_GEOSITES {
            head.push(format!("GEOSITE,{site},🎬 国际流媒体"));
        }
    }

    if config.enable_telegram_group {
        head.push("GEOSITE,telegram,📲 Telegram".into());
        for cidr in TELEGRAM_CIDRS {
            head.push(ip_rule("IP-CIDR", cidr, "📲 Telegram", no_resolve));
        }
    }

    if config.enable_game_group {
        for domain in STEAM_DIRECT_SUFFIXES {
            head.push(format!("DOMAIN-SUFFIX,{domain},DIRECT"));
        }
        for site in GAME_GEOSITES {
            head.push(format!("GEOSITE,{site},🎮 游戏平台"));
        }
    }

    // GitHub must be decided before GEOSITE,microsoft, which also contains it.
    head.push(format!("GEOSITE,github,{proxy}"));
    head.push(format!("GEOSITE,gitlab,{proxy}"));
    head.push(format!("DOMAIN-SUFFIX,nodeseek.com,{proxy}"));
    head.push(format!("DOMAIN-SUFFIX,linux.do,{proxy}"));
    head.push(format!("DOMAIN-SUFFIX,v2ex.com,{proxy}"));
    head.push(format!("DOMAIN-SUFFIX,hostloc.com,{proxy}"));

    if config.enable_apple_group {
        head.push("GEOSITE,apple,🍎 Apple / 微软".into());
        head.push("GEOSITE,microsoft,🍎 Apple / 微软".into());
    }

    for ip in non_empty(&config.proxy_ips) {
        head.push(ip_rule("IP-CIDR", ip, proxy, no_resolve));
    }
    if options.allow_process_rules {
        for process in non_empty(&config.proxy_processes) {
            head.push(format!("PROCESS-NAME,{process},{proxy}"));
        }
    }
    for keyword in non_empty(&config.proxy_keywords) {
        head.push(format!("DOMAIN-KEYWORD,{keyword},{proxy}"));
    }
    for domain in non_empty(&config.proxy_domains) {
        head.push(format!("DOMAIN-SUFFIX,{domain},{proxy}"));
    }

    // Domestic domains win over foreign TLD and geolocation rules, including
    // Chinese services that use .io / .ai / .dev.
    if config.enable_geo_site_cn {
        head.push("GEOSITE,cn,DIRECT".into());
    }

    let mut tail = Vec::new();
    // Blacklist-style fallback (MATCH DIRECT) still has to name foreign
    // destinations explicitly. Whitelist-style fallback (MATCH proxy) does not:
    // anything that survived GEOSITE,cn is proxied by the final rule, so the
    // 27k-domain geolocation set would be a wasted lookup.
    if config.enable_loyalsoldier && fallback_is_direct(config) {
        tail.push(format!("GEOSITE,geolocation-!cn,{proxy}"));
        tail.push(format!("GEOSITE,tld-!cn,{proxy}"));
    }
    if config.enable_geo_ip_cn {
        tail.push(ip_rule("GEOIP", "CN", "DIRECT", no_resolve));
    }
    tail.push(format!("MATCH,{}", final_policy(config, proxy)));

    let mut providers = Vec::new();
    if options.allow_process_rules && config.enable_loyalsoldier {
        providers.push(RuleProvider {
            name: "applications".into(),
            behavior: "classical",
            format: "yaml",
            url: APPLICATIONS_URL.into(),
            path: "./ruleset/loyalsoldier/applications.yaml".into(),
            interval: 86400,
        });
    }

    let geox_url = config.enable_loyalsoldier.then(|| GeoxUrl {
        geosite: LOYALSOLDIER_GEOSITE.into(),
        geoip: LOYALSOLDIER_GEOIP.into(),
        mmdb: LOYALSOLDIER_MMDB.into(),
    });

    CompiledRules {
        head,
        tail,
        providers,
        geox_url,
    }
}

pub fn final_policy(config: &UserConfig, proxy: &str) -> String {
    if config.enable_final_group {
        "🐟 漏网之鱼".into()
    } else if fallback_is_direct(config) {
        "DIRECT".into()
    } else {
        proxy.to_string()
    }
}

pub fn fallback_is_direct(config: &UserConfig) -> bool {
    config.fallback_rule == "DIRECT"
}

fn non_empty(values: &[String]) -> impl Iterator<Item = &str> {
    values
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
}

fn ip_rule(kind: &str, value: &str, policy: &str, no_resolve: bool) -> String {
    if no_resolve {
        format!("{kind},{value},{policy},no-resolve")
    } else {
        format!("{kind},{value},{policy}")
    }
}

const QUIC_REJECT_RULE: &str = "AND,((NETWORK,udp),(DST-PORT,443)),REJECT";

fn quic_direct_rule(matcher: &str) -> String {
    format!("AND,((NETWORK,udp),(DST-PORT,443),({matcher})),DIRECT")
}

fn push_direct_quic_rules(head: &mut Vec<String>, config: &UserConfig, allow_process_rules: bool) {
    for ip in non_empty(&config.direct_ips) {
        let matcher = if config.enable_no_resolve {
            format!("IP-CIDR,{ip},no-resolve")
        } else {
            format!("IP-CIDR,{ip}")
        };
        head.push(quic_direct_rule(&matcher));
    }
    if allow_process_rules {
        for process in non_empty(&config.direct_processes) {
            head.push(quic_direct_rule(&format!("PROCESS-NAME,{process}")));
        }
        for process in DOMESTIC_PROCESSES {
            head.push(quic_direct_rule(&format!("PROCESS-NAME,{process}")));
        }
    }
    for keyword in non_empty(&config.direct_keywords) {
        head.push(quic_direct_rule(&format!("DOMAIN-KEYWORD,{keyword}")));
    }
    head.push(quic_direct_rule(&format!(
        "DOMAIN-SUFFIX,{BUILTIN_DIRECT_WMXHUB_SUFFIX}"
    )));
    for domain in non_empty(&config.direct_domains) {
        head.push(quic_direct_rule(&format!("DOMAIN-SUFFIX,{domain}")));
    }
    head.push(quic_direct_rule("GEOSITE,private"));
    let lan = if config.enable_no_resolve {
        "GEOIP,LAN,no-resolve"
    } else {
        "GEOIP,LAN"
    };
    head.push(quic_direct_rule(lan));
    if config.enable_geo_site_cn {
        head.push(quic_direct_rule("GEOSITE,cn"));
    }
    if config.enable_geo_ip_cn {
        let cn = if config.enable_no_resolve {
            "GEOIP,CN,no-resolve"
        } else {
            "GEOIP,CN"
        };
        head.push(quic_direct_rule(cn));
    }
}

/// Well-known domain samples used only for panel rule-hit / conflict previews.
/// Real clients still match against the full Loyalsoldier GEOSITE dat.
const PREVIEW_GEOSITE_SAMPLES: &[(&str, &[&str])] = &[
    (
        "category-ai-!cn",
        &[
            "openai.com",
            "chatgpt.com",
            "anthropic.com",
            "claude.ai",
            "gemini.google.com",
            "googleapis.com",
            "cursor.com",
            "cursor.sh",
            "perplexity.ai",
            "groq.com",
            "x.ai",
        ],
    ),
    (
        "youtube",
        &["youtube.com", "youtu.be", "googlevideo.com", "ytimg.com"],
    ),
    (
        "netflix",
        &["netflix.com", "nflxvideo.net", "nflxso.net", "nflximg.net"],
    ),
    ("disney", &["disneyplus.com", "disney.com", "bamgrid.com"]),
    ("spotify", &["spotify.com", "scdn.co", "spoti.fi"]),
    ("hbo", &["hbo.com", "hbomax.com", "max.com"]),
    ("tiktok", &["tiktok.com", "tiktokv.com", "musical.ly"]),
    (
        "telegram",
        &["telegram.org", "t.me", "telegram.me", "telesco.pe"],
    ),
    (
        "steam",
        &[
            "steampowered.com",
            "steamcommunity.com",
            "steamgames.com",
            "steamusercontent.com",
        ],
    ),
    (
        "epicgames",
        &["epicgames.com", "unrealengine.com", "fortnite.com"],
    ),
    ("ea", &["ea.com", "origin.com", "battlefield.com"]),
    (
        "riot",
        &["riotgames.com", "leagueoflegends.com", "valorant.com"],
    ),
    (
        "blizzard",
        &["blizzard.com", "battle.net", "playoverwatch.com"],
    ),
    (
        "playstation",
        &["playstation.com", "sonyentertainmentnetwork.com"],
    ),
    (
        "apple",
        &[
            "apple.com",
            "icloud.com",
            "me.com",
            "mzstatic.com",
            "cdn-apple.com",
        ],
    ),
    (
        "microsoft",
        &[
            "microsoft.com",
            "live.com",
            "office.com",
            "office365.com",
            "windows.com",
            "xbox.com",
            "github.com",
        ],
    ),
    (
        "github",
        &[
            "github.com",
            "githubusercontent.com",
            "githubassets.com",
            "ghcr.io",
        ],
    ),
    ("gitlab", &["gitlab.com", "gitlab.io"]),
    (
        "cn",
        &[
            "baidu.com",
            "qq.com",
            "weixin.qq.com",
            "taobao.com",
            "aliyun.com",
            "jd.com",
            "163.com",
            "bilibili.com",
            "zhihu.com",
        ],
    ),
    (
        "category-ads-all",
        &[
            "doubleclick.net",
            "googlesyndication.com",
            "adservice.google.com",
        ],
    ),
    ("private", &["localhost", "local", "lan"]),
];

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RuleHitPreview {
    pub query: String,
    pub input_kind: String,
    pub matched_rule: Option<String>,
    pub policy: Option<String>,
    pub rule_index: Option<usize>,
    pub approximate: bool,
    /// `full` = Loyalsoldier geosite.dat, `sample` = PREVIEW_GEOSITE_SAMPLES, `none` = no GEOSITE match
    pub geosite_source: String,
    pub note: Option<String>,
    /// When a later custom proxy/direct entry would never win over the matched rule.
    pub shadowed_custom_rule: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RuleConflictHint {
    pub severity: String,
    pub custom_kind: String,
    pub custom_value: String,
    pub shadowed_by: String,
    pub message: String,
    /// UI may offer one-click removal for redundant entries (not pure advisory hints).
    pub removable: bool,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RulePriorityStep {
    pub order: u32,
    pub label: String,
    pub detail: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BuiltinSceneGroup {
    pub geosite: String,
    pub policy: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BuiltinRulesView {
    pub domestic_processes: Vec<String>,
    pub builtin_direct_domains: Vec<String>,
    pub steam_direct_suffixes: Vec<String>,
    pub builtin_proxy_domains: Vec<String>,
    pub builtin_proxy_geosite: Vec<String>,
    pub scene_groups: Vec<BuiltinSceneGroup>,
    pub priority_steps: Vec<RulePriorityStep>,
}

pub fn domestic_processes_list() -> &'static [&'static str] {
    DOMESTIC_PROCESSES
}

pub fn steam_direct_suffixes_list() -> &'static [&'static str] {
    STEAM_DIRECT_SUFFIXES
}

pub fn builtin_proxy_domains_list() -> &'static [&'static str] {
    BUILTIN_PROXY_DOMAIN_SUFFIXES
}

pub fn preview_rule_hit(config: &UserConfig, query: &str) -> RuleHitPreview {
    preview_rule_hit_with_geosite(config, query, None)
}

pub fn preview_rule_hit_with_geosite(
    config: &UserConfig,
    query: &str,
    geosite_db: Option<&GeoSiteDb>,
) -> RuleHitPreview {
    let trimmed = query.trim();
    let input_kind = classify_preview_input(trimmed);
    if trimmed.is_empty() {
        return RuleHitPreview {
            query: trimmed.to_string(),
            input_kind,
            matched_rule: None,
            policy: None,
            rule_index: None,
            approximate: false,
            geosite_source: "none".into(),
            note: Some("请输入域名、进程名或 IP".into()),
            shadowed_custom_rule: None,
        };
    }

    let compiled = build_rules(
        config,
        &RuleBuildOptions {
            allow_process_rules: true,
            proxy_policy: config
                .custom_proxy_group_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("🚀 节点选择")
                .to_string(),
        },
    );
    let rules = compiled.all_rules();
    let host = normalize_host(trimmed);

    for (index, rule) in rules.iter().enumerate() {
        if let Some((matched, policy, approx, geosite_src, note)) =
            match_preview_rule(rule, &input_kind, trimmed, &host, geosite_db)
        {
            if matched {
                let shadowed = shadowed_custom_rule_for_hit(&rules, index, &input_kind, &host);
                return RuleHitPreview {
                    query: trimmed.to_string(),
                    input_kind,
                    matched_rule: Some(rule.clone()),
                    policy: Some(policy),
                    rule_index: Some(index),
                    approximate: approx,
                    geosite_source: geosite_src,
                    note,
                    shadowed_custom_rule: shadowed,
                };
            }
        }
    }

    RuleHitPreview {
        query: trimmed.to_string(),
        input_kind,
        matched_rule: None,
        policy: None,
        rule_index: None,
        approximate: false,
        geosite_source: "none".into(),
        note: Some("未匹配到已编译规则（可能落在上游订阅规则或完整 GEOSITE 库）".into()),
        shadowed_custom_rule: None,
    }
}

fn shadowed_custom_rule_for_hit(
    rules: &[String],
    hit_index: usize,
    input_kind: &str,
    host: &str,
) -> Option<String> {
    if input_kind != "domain" {
        return None;
    }
    for rule in rules.iter().skip(hit_index + 1) {
        if let Some(rest) = rule.strip_prefix("DOMAIN-SUFFIX,") {
            let mut parts = rest.splitn(3, ',');
            let suffix = parts.next()?.trim();
            let policy = parts.next()?.trim();
            if domain_matches_suffix(host, suffix)
                && (policy.contains("代理")
                    || policy.contains("节点选择")
                    || policy == "DIRECT"
                    || !policy.is_empty())
            {
                return Some(rule.clone());
            }
        }
        if let Some(rest) = rule.strip_prefix("DOMAIN-KEYWORD,") {
            let mut parts = rest.splitn(3, ',');
            let keyword = parts.next()?.trim().to_ascii_lowercase();
            if host.contains(&keyword) {
                return Some(rule.clone());
            }
        }
    }
    None
}

pub fn rule_priority_outline(config: &UserConfig) -> Vec<RulePriorityStep> {
    let allow_process = allow_process_rules_for_platforms(&config.target_platforms);
    let mut order = 1u32;
    let mut steps = Vec::new();
    steps.push(step(
        order,
        "强制直连（自定义 IP/进程/关键词/域名）",
        None,
        true,
    ));
    order += 1;
    if allow_process {
        steps.push(step(
            order,
            "内置国内常用进程直连",
            Some("微信 / QQ / 企业微信 / 钉钉 / 飞书 / bilibili 等"),
            true,
        ));
        order += 1;
    }
    steps.push(step(
        order,
        format!("内置域名 {BUILTIN_DIRECT_WMXHUB_SUFFIX} 直连"),
        None,
        true,
    ));
    order += 1;
    if allow_process && config.enable_loyalsoldier {
        steps.push(step(order, "RULE-SET applications → 直连", None, true));
        order += 1;
    }
    steps.push(step(
        order,
        "局域网 GEOSITE,private / GEOIP,LAN",
        None,
        true,
    ));
    order += 1;
    steps.push(step(
        order,
        "广告拦截 GEOSITE,category-ads-all",
        None,
        config.enable_ad_block,
    ));
    order += 1;
    steps.push(step(
        order,
        "国内与直连目标保留 QUIC，其余 UDP 443 拒绝并回落 TCP",
        Some("微信、QQ、GEOSITE,cn、GEOIP,CN 的 QUIC 直连；代理流量仍先拒绝 QUIC"),
        true,
    ));
    order += 1;
    if config.enable_ai_group {
        steps.push(step(order, "🤖 AI 专线场景组", None, true));
        order += 1;
    }
    if config.enable_media_group {
        steps.push(step(order, "🎬 国际流媒体场景组", None, true));
        order += 1;
    }
    if config.enable_telegram_group {
        steps.push(step(order, "📲 Telegram 场景组 + CIDR", None, true));
        order += 1;
    }
    if config.enable_game_group {
        steps.push(step(order, "🎮 游戏平台（Steam CDN 直连优先）", None, true));
        order += 1;
    }
    steps.push(step(
        order,
        "GitHub / GitLab GEOSITE + 内置社区域名代理",
        Some("nodeseek / linux.do / v2ex / hostloc"),
        true,
    ));
    order += 1;
    if config.enable_apple_group {
        steps.push(step(order, "🍎 Apple / 微软场景组", None, true));
        order += 1;
    }
    steps.push(step(order, "强制代理（自定义规则）", None, true));
    order += 1;
    steps.push(step(
        order,
        "GEOSITE,cn → 直连",
        None,
        config.enable_geo_site_cn,
    ));
    order += 1;
    if config.enable_loyalsoldier && fallback_is_direct(config) {
        steps.push(step(order, "GEOSITE,geolocation-!cn / tld-!cn", None, true));
        order += 1;
    }
    steps.push(step(
        order,
        "GEOIP,CN → 直连",
        None,
        config.enable_geo_ip_cn,
    ));
    order += 1;
    steps.push(step(
        order,
        format!("MATCH 兜底 ({})", final_policy(config, "🚀 节点选择")),
        None,
        true,
    ));
    steps
}

fn step(
    order: u32,
    label: impl Into<String>,
    detail: Option<&str>,
    enabled: bool,
) -> RulePriorityStep {
    RulePriorityStep {
        order,
        label: label.into(),
        detail: detail.map(str::to_string),
        enabled,
    }
}

pub fn builtin_rules_view(config: &UserConfig) -> BuiltinRulesView {
    let mut scene_groups = Vec::new();
    if config.enable_ai_group {
        scene_groups.push(BuiltinSceneGroup {
            geosite: "category-ai-!cn".into(),
            policy: "🤖 AI 专线".into(),
            enabled: true,
        });
    }
    if config.enable_media_group {
        for site in MEDIA_GEOSITES {
            scene_groups.push(BuiltinSceneGroup {
                geosite: (*site).into(),
                policy: "🎬 国际流媒体".into(),
                enabled: true,
            });
        }
    }
    if config.enable_telegram_group {
        scene_groups.push(BuiltinSceneGroup {
            geosite: "telegram".into(),
            policy: "📲 Telegram".into(),
            enabled: true,
        });
    }
    if config.enable_game_group {
        for site in GAME_GEOSITES {
            scene_groups.push(BuiltinSceneGroup {
                geosite: (*site).into(),
                policy: "🎮 游戏平台".into(),
                enabled: true,
            });
        }
    }
    if config.enable_apple_group {
        scene_groups.push(BuiltinSceneGroup {
            geosite: "apple".into(),
            policy: "🍎 Apple / 微软".into(),
            enabled: true,
        });
        scene_groups.push(BuiltinSceneGroup {
            geosite: "microsoft".into(),
            policy: "🍎 Apple / 微软".into(),
            enabled: true,
        });
    }

    BuiltinRulesView {
        domestic_processes: domestic_processes_list()
            .iter()
            .map(|s| s.to_string())
            .collect(),
        builtin_direct_domains: vec![BUILTIN_DIRECT_WMXHUB_SUFFIX.into()],
        steam_direct_suffixes: steam_direct_suffixes_list()
            .iter()
            .map(|s| s.to_string())
            .collect(),
        builtin_proxy_domains: builtin_proxy_domains_list()
            .iter()
            .map(|s| s.to_string())
            .collect(),
        builtin_proxy_geosite: vec!["github".into(), "gitlab".into()],
        scene_groups,
        priority_steps: rule_priority_outline(config),
    }
}

pub fn detect_custom_rule_conflicts(config: &UserConfig) -> Vec<RuleConflictHint> {
    let mut hints = Vec::new();
    let proxy_policy = config
        .custom_proxy_group_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("🚀 节点选择");

    let compiled = build_rules(
        config,
        &RuleBuildOptions {
            allow_process_rules: true,
            proxy_policy: proxy_policy.to_string(),
        },
    );
    let rules = compiled.all_rules();

    let direct_set: HashSet<&str> = non_empty(&config.direct_domains).collect();
    for domain in non_empty(&config.proxy_domains) {
        if direct_set.contains(domain) {
            hints.push(RuleConflictHint {
                severity: "error".into(),
                custom_kind: "proxy_domain".into(),
                custom_value: domain.to_string(),
                shadowed_by: format!("DOMAIN-SUFFIX,{domain},DIRECT"),
                message: format!(
                    "域名 {domain} 同时出现在强制代理与强制直连；直连规则在前，代理条目不会生效"
                ),
                removable: true,
            });
        }
    }

    detect_builtin_hardcoded_shadows(&mut hints, config, proxy_policy);
    detect_intra_list_domain_redundancy(&mut hints, "proxy_domain", &config.proxy_domains);
    detect_intra_list_domain_redundancy(&mut hints, "direct_domain", &config.direct_domains);
    detect_fake_ip_filter_redundancy(&mut hints, &config.fake_ip_filter);

    for process in non_empty(&config.direct_processes) {
        if domestic_process_matches(process) {
            hints.push(RuleConflictHint {
                severity: "warn".into(),
                custom_kind: "direct_process".into(),
                custom_value: process.to_string(),
                shadowed_by: format!("PROCESS-NAME,{process},DIRECT (内置)"),
                message: format!(
                    "直连进程 {process} 与内置 DOMESTIC_PROCESSES 重复，可安全移除自定义条目"
                ),
                removable: true,
            });
        }
    }

    for domain in non_empty(&config.direct_domains) {
        if domain_matches_suffix(domain, BUILTIN_DIRECT_WMXHUB_SUFFIX)
            || domain.eq_ignore_ascii_case(BUILTIN_DIRECT_WMXHUB_SUFFIX)
        {
            hints.push(RuleConflictHint {
                severity: "warn".into(),
                custom_kind: "direct_domain".into(),
                custom_value: domain.to_string(),
                shadowed_by: format!("DOMAIN-SUFFIX,{BUILTIN_DIRECT_WMXHUB_SUFFIX},DIRECT (内置)"),
                message: format!(
                    "直连域名 {domain} 已被内置 {BUILTIN_DIRECT_WMXHUB_SUFFIX} 直连规则覆盖"
                ),
                removable: true,
            });
        }
        for steam in STEAM_DIRECT_SUFFIXES {
            if domain_matches_suffix(domain, steam) {
                hints.push(RuleConflictHint {
                    severity: "warn".into(),
                    custom_kind: "direct_domain".into(),
                    custom_value: domain.to_string(),
                    shadowed_by: format!("DOMAIN-SUFFIX,{steam},DIRECT (Steam CDN 内置)"),
                    message: format!("直连域名 {domain} 与内置 Steam CDN 直连后缀 {steam} 重复"),
                    removable: true,
                });
            }
        }
    }

    // Custom proxy DOMAIN-SUFFIX / KEYWORD sit after scene GEOSITE rules.
    for domain in non_empty(&config.proxy_domains) {
        if let Some(earlier) = first_earlier_geosite_hit(&rules, domain, |rule| {
            rule.contains("DOMAIN-SUFFIX,") && rule.contains(&format!(",{proxy_policy}"))
        }) {
            hints.push(RuleConflictHint {
                severity: "warn".into(),
                custom_kind: "proxy_domain".into(),
                custom_value: domain.to_string(),
                shadowed_by: earlier,
                message: format!(
                    "自定义代理域名 {domain} 可能被更靠前的场景/GEOSITE 规则抢先命中，无法落到主代理组"
                ),
                removable: true,
            });
        }
    }

    for keyword in non_empty(&config.proxy_keywords) {
        if let Some(earlier) = first_earlier_keyword_shadow(&rules, keyword, proxy_policy) {
            hints.push(RuleConflictHint {
                severity: "warn".into(),
                custom_kind: "proxy_keyword".into(),
                custom_value: keyword.to_string(),
                shadowed_by: earlier,
                message: format!("自定义代理关键词 {keyword} 可能与更靠前的场景 GEOSITE 规则冲突"),
                removable: true,
            });
        }

        let kw_lower = keyword.to_ascii_lowercase();
        if kw_lower.len() >= 3 {
            let probe = format!("{kw_lower}.cn");
            if domain_matches_suffix(&probe, "cn") && probe.contains(&kw_lower) {
                hints.push(RuleConflictHint {
                    severity: "info".into(),
                    custom_kind: "proxy_keyword".into(),
                    custom_value: keyword.to_string(),
                    shadowed_by: format!("DOMAIN-KEYWORD,{keyword} 可能误伤国内 .cn 域名"),
                    message: format!(
                        "代理关键词「{keyword}」较宽泛，可能把 {probe} 等国内站点送进代理组"
                    ),
                    removable: false,
                });
            }
        }

        for domain in non_empty(&config.proxy_domains) {
            let host = normalize_host(domain);
            if host.contains(&kw_lower) {
                hints.push(RuleConflictHint {
                    severity: "warn".into(),
                    custom_kind: "proxy_keyword".into(),
                    custom_value: keyword.to_string(),
                    shadowed_by: format!("DOMAIN-SUFFIX,{domain},{proxy_policy}"),
                    message: format!(
                        "代理关键词「{keyword}」与列表中已有域名 {domain} 功能重叠，保留其一即可"
                    ),
                    removable: true,
                });
            }
        }
        for builtin in BUILTIN_PROXY_DOMAIN_SUFFIXES {
            if builtin.contains(&kw_lower) || kw_lower.contains(builtin.trim_end_matches(".com")) {
                hints.push(RuleConflictHint {
                    severity: "warn".into(),
                    custom_kind: "proxy_keyword".into(),
                    custom_value: keyword.to_string(),
                    shadowed_by: format!("DOMAIN-SUFFIX,{builtin},{proxy_policy} (内置)"),
                    message: format!("代理关键词「{keyword}」与内置代理域名 {builtin} 重叠"),
                    removable: true,
                });
            }
        }
    }

    for domain in non_empty(&config.direct_domains) {
        if let Some(category) = geosite_category_for_domain(domain) {
            if matches!(
                category,
                "category-ai-!cn"
                    | "youtube"
                    | "netflix"
                    | "disney"
                    | "spotify"
                    | "hbo"
                    | "tiktok"
                    | "telegram"
                    | "steam"
                    | "epicgames"
                    | "github"
            ) {
                let scene = match category {
                    "category-ai-!cn" => "🤖 AI 专线",
                    "telegram" => "📲 Telegram",
                    "steam" | "epicgames" => "🎮 游戏平台",
                    "github" => proxy_policy,
                    _ => "🎬 国际流媒体",
                };
                hints.push(RuleConflictHint {
                    severity: "info".into(),
                    custom_kind: "direct_domain".into(),
                    custom_value: domain.to_string(),
                    shadowed_by: format!("GEOSITE,{category},{scene}"),
                    message: format!(
                        "直连域名 {domain} 会优先于内置 GEOSITE,{category}（{scene}）；如非有意绕过场景组请移除"
                    ),
                    removable: false,
                });
            }
        }
    }

    dedupe_conflict_hints(hints)
}

fn dedupe_conflict_hints(hints: Vec<RuleConflictHint>) -> Vec<RuleConflictHint> {
    let mut seen = HashSet::new();
    hints
        .into_iter()
        .filter(|h| {
            let key = format!("{}:{}:{}", h.custom_kind, h.custom_value, h.shadowed_by);
            seen.insert(key)
        })
        .collect()
}

fn domestic_process_matches(name: &str) -> bool {
    DOMESTIC_PROCESSES
        .iter()
        .any(|p| p.eq_ignore_ascii_case(name) || *p == name)
}

fn detect_builtin_hardcoded_shadows(
    hints: &mut Vec<RuleConflictHint>,
    config: &UserConfig,
    proxy_policy: &str,
) {
    for domain in non_empty(&config.proxy_domains) {
        let host = normalize_host(domain);
        if domain_matches_suffix(&host, BUILTIN_DIRECT_WMXHUB_SUFFIX) {
            hints.push(RuleConflictHint {
                severity: "error".into(),
                custom_kind: "proxy_domain".into(),
                custom_value: domain.to_string(),
                shadowed_by: format!(
                    "DOMAIN-SUFFIX,{BUILTIN_DIRECT_WMXHUB_SUFFIX},DIRECT (内置直连)"
                ),
                message: format!(
                    "代理域名 {domain} 落在内置 {BUILTIN_DIRECT_WMXHUB_SUFFIX} 直连后缀下，永远不会走代理"
                ),
                removable: true,
            });
        }
        for builtin in BUILTIN_PROXY_DOMAIN_SUFFIXES {
            if domain_matches_suffix(&host, builtin) || host == normalize_host(builtin) {
                hints.push(RuleConflictHint {
                    severity: "warn".into(),
                    custom_kind: "proxy_domain".into(),
                    custom_value: domain.to_string(),
                    shadowed_by: format!("DOMAIN-SUFFIX,{builtin},{proxy_policy} (内置)"),
                    message: format!(
                        "代理域名 {domain} 与内置代理后缀 {builtin} 重复，自定义条目冗余"
                    ),
                    removable: true,
                });
            }
        }
        for steam in STEAM_DIRECT_SUFFIXES {
            if domain_matches_suffix(&host, steam) {
                hints.push(RuleConflictHint {
                    severity: "warn".into(),
                    custom_kind: "proxy_domain".into(),
                    custom_value: domain.to_string(),
                    shadowed_by: format!("DOMAIN-SUFFIX,{steam},DIRECT (Steam CDN 内置)"),
                    message: format!(
                        "代理域名 {domain} 已被更靠前的 Steam CDN 直连规则 {steam} 覆盖"
                    ),
                    removable: true,
                });
            }
        }
    }
}

fn detect_intra_list_domain_redundancy(
    hints: &mut Vec<RuleConflictHint>,
    kind: &str,
    domains: &[String],
) {
    let items: Vec<&str> = non_empty(domains).collect();
    for (i, a) in items.iter().enumerate() {
        for b in items.iter().skip(i + 1) {
            let ha = normalize_host(a);
            let hb = normalize_host(b);
            if domain_matches_suffix(&ha, b) {
                hints.push(RuleConflictHint {
                    severity: "warn".into(),
                    custom_kind: kind.into(),
                    custom_value: (*a).to_string(),
                    shadowed_by: format!("同列表更宽后缀 {b}"),
                    message: format!("{a} 已被同列表中的 {b} 覆盖，可移除更具体的条目"),
                    removable: true,
                });
            } else if domain_matches_suffix(&hb, a) {
                hints.push(RuleConflictHint {
                    severity: "warn".into(),
                    custom_kind: kind.into(),
                    custom_value: (*b).to_string(),
                    shadowed_by: format!("同列表更宽后缀 {a}"),
                    message: format!("{b} 已被同列表中的 {a} 覆盖，可移除更具体的条目"),
                    removable: true,
                });
            }
        }
    }
}

fn normalize_fake_ip_pattern(entry: &str) -> (bool, String) {
    let t = entry.trim();
    if let Some(rest) = t.strip_prefix("+.") {
        return (true, rest.trim_start_matches('.').to_ascii_lowercase());
    }
    if let Some(rest) = t.strip_prefix("*.") {
        return (true, rest.trim_start_matches('.').to_ascii_lowercase());
    }
    if let Some(rest) = t.strip_prefix('.') {
        return (true, rest.trim_start_matches('.').to_ascii_lowercase());
    }
    (false, t.to_ascii_lowercase())
}

fn fake_ip_covers(wider: &str, narrower: &str) -> bool {
    let (w_plus, w_suffix) = normalize_fake_ip_pattern(wider);
    let (n_plus, n_suffix) = normalize_fake_ip_pattern(narrower);
    if wider == narrower {
        return false;
    }
    if w_plus && n_plus {
        return geosite::domain_suffix_match(&n_suffix, &w_suffix);
    }
    if w_plus && !n_plus {
        return geosite::domain_suffix_match(narrower, &w_suffix);
    }
    false
}

fn detect_fake_ip_filter_redundancy(hints: &mut Vec<RuleConflictHint>, entries: &[String]) {
    let items: Vec<&str> = non_empty(entries).collect();
    for (i, a) in items.iter().enumerate() {
        for b in items.iter().skip(i + 1) {
            if fake_ip_covers(b, a) {
                hints.push(RuleConflictHint {
                    severity: "warn".into(),
                    custom_kind: "fake_ip_filter".into(),
                    custom_value: (*a).to_string(),
                    shadowed_by: format!("Fake-IP 排除 {b}"),
                    message: format!("{a} 已被更宽的 Fake-IP 排除项 {b} 覆盖"),
                    removable: true,
                });
            } else if fake_ip_covers(a, b) {
                hints.push(RuleConflictHint {
                    severity: "warn".into(),
                    custom_kind: "fake_ip_filter".into(),
                    custom_value: (*b).to_string(),
                    shadowed_by: format!("Fake-IP 排除 {a}"),
                    message: format!("{b} 已被更宽的 Fake-IP 排除项 {a} 覆盖"),
                    removable: true,
                });
            }
        }
    }
}

fn classify_preview_input(query: &str) -> String {
    if looks_like_ipv4(query) {
        "ip".into()
    } else if query.contains('.') || query.contains('。') {
        "domain".into()
    } else {
        "process".into()
    }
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

fn domain_matches_suffix(host: &str, suffix: &str) -> bool {
    let suffix = suffix.trim_start_matches('.').to_ascii_lowercase();
    host == suffix || host.ends_with(&format!(".{suffix}"))
}

fn geosite_category_for_domain(domain: &str) -> Option<&'static str> {
    let host = normalize_host(domain);
    for (category, samples) in PREVIEW_GEOSITE_SAMPLES {
        if samples
            .iter()
            .any(|sample| domain_matches_suffix(&host, sample))
        {
            return Some(*category);
        }
    }
    None
}

fn match_preview_rule(
    rule: &str,
    input_kind: &str,
    raw: &str,
    host: &str,
    geosite_db: Option<&GeoSiteDb>,
) -> Option<(bool, String, bool, String, Option<String>)> {
    let parts: Vec<&str> = rule.split(',').collect();
    if parts.is_empty() {
        return None;
    }
    let kind = parts[0].trim();

    if kind == "AND" {
        return Some((false, String::new(), false, "none".into(), None));
    }
    if kind == "MATCH" {
        let policy = parts.get(1).unwrap_or(&"").trim().to_string();
        return Some((
            true,
            policy,
            false,
            "none".into(),
            Some("未命中更具体规则，落入 MATCH 兜底".into()),
        ));
    }

    if kind == "DOMAIN-SUFFIX" && parts.len() >= 3 {
        let suffix = parts[1].trim();
        let policy = parts[2].trim().to_string();
        if input_kind == "domain" && domain_matches_suffix(host, suffix) {
            return Some((true, policy, false, "none".into(), None));
        }
        return Some((false, String::new(), false, "none".into(), None));
    }

    if kind == "DOMAIN-KEYWORD" && parts.len() >= 3 {
        let keyword = parts[1].trim().to_ascii_lowercase();
        let policy = parts[2].trim().to_string();
        if input_kind == "domain" && host.contains(&keyword) {
            return Some((true, policy, false, "none".into(), None));
        }
        return Some((false, String::new(), false, "none".into(), None));
    }

    if kind == "PROCESS-NAME" && parts.len() >= 3 {
        let process = parts[1].trim();
        let policy = parts[2].trim().to_string();
        if input_kind == "process" && raw.eq_ignore_ascii_case(process) {
            return Some((true, policy, false, "none".into(), None));
        }
        return Some((false, String::new(), false, "none".into(), None));
    }

    if (kind == "IP-CIDR" || kind == "IP-CIDR6") && parts.len() >= 3 {
        let cidr = parts[1].trim();
        let policy = parts[2].trim().to_string();
        if input_kind == "ip" && ip_matches_cidr_prefix(raw, cidr) {
            return Some((
                true,
                policy,
                true,
                "none".into(),
                Some("IP 预览仅做前缀/精确粗匹配".into()),
            ));
        }
        return Some((false, String::new(), false, "none".into(), None));
    }

    if kind == "GEOIP" && parts.len() >= 3 {
        return Some((false, String::new(), false, "none".into(), None));
    }

    if kind == "GEOSITE" && parts.len() >= 3 {
        let category = parts[1].trim();
        let policy = parts[2].trim().to_string();
        if input_kind == "domain" {
            if let Some(db) = geosite_db {
                if db
                    .find_categories_for_host(host)
                    .iter()
                    .any(|c| c == category)
                {
                    return Some((
                        true,
                        policy,
                        false,
                        "full".into(),
                        Some(format!("GEOSITE,{category} 命中完整 geosite.dat")),
                    ));
                }
            }
            if let Some(samples) = PREVIEW_GEOSITE_SAMPLES
                .iter()
                .find(|(name, _)| *name == category)
                .map(|(_, samples)| *samples)
            {
                if samples
                    .iter()
                    .any(|sample| domain_matches_suffix(host, sample))
                {
                    let src = "sample";
                    return Some((
                        true,
                        policy,
                        true,
                        src.into(),
                        Some(format!(
                            "GEOSITE,{category} 命中内置样例库{}",
                            if geosite_db.is_some() {
                                "（完整 geosite.dat 未包含此域名或未加载）"
                            } else {
                                "，离线环境可下载 geosite.dat 获得完整匹配"
                            }
                        )),
                    ));
                }
            } else if category == "geolocation-!cn" || category == "tld-!cn" {
                return Some((false, String::new(), false, "none".into(), None));
            }
        }
        return Some((false, String::new(), false, "none".into(), None));
    }

    if kind == "RULE-SET" {
        return Some((false, String::new(), false, "none".into(), None));
    }

    None
}

fn ip_matches_cidr_prefix(ip: &str, cidr: &str) -> bool {
    let (network, prefix) = match cidr.split_once('/') {
        Some((net, pref)) => (net.trim(), pref.trim().parse::<u8>().unwrap_or(32)),
        None => (cidr.trim(), 32u8),
    };
    if prefix >= 32 {
        return ip == network;
    }
    // Byte-prefix coarse match for preview only.
    let ip_octets = ipv4_octets(ip);
    let net_octets = ipv4_octets(network);
    match (ip_octets, net_octets) {
        (Some(ip_o), Some(net_o)) => {
            let full_bytes = (prefix / 8) as usize;
            let rem = prefix % 8;
            if ip_o[..full_bytes] != net_o[..full_bytes] {
                return false;
            }
            if rem == 0 || full_bytes >= 4 {
                return true;
            }
            let mask = !((1u8 << (8 - rem)) - 1);
            (ip_o[full_bytes] & mask) == (net_o[full_bytes] & mask)
        }
        _ => ip == network || cidr.starts_with(ip),
    }
}

fn ipv4_octets(ip: &str) -> Option<[u8; 4]> {
    let parts: Vec<&str> = ip.split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    Some([
        parts[0].parse().ok()?,
        parts[1].parse().ok()?,
        parts[2].parse().ok()?,
        parts[3].parse().ok()?,
    ])
}

fn first_earlier_geosite_hit(
    rules: &[String],
    domain: &str,
    is_custom_proxy_rule: impl Fn(&str) -> bool,
) -> Option<String> {
    let host = normalize_host(domain);
    let custom_needle = format!("DOMAIN-SUFFIX,{domain},");
    for rule in rules {
        if rule.contains(&custom_needle) && is_custom_proxy_rule(rule) {
            return None;
        }
        if let Some(rest) = rule.strip_prefix("GEOSITE,") {
            let mut parts = rest.splitn(2, ',');
            let category = parts.next()?.trim();
            let _policy = parts.next()?.trim();
            if let Some(samples) = PREVIEW_GEOSITE_SAMPLES
                .iter()
                .find(|(name, _)| *name == category)
                .map(|(_, samples)| *samples)
            {
                if samples
                    .iter()
                    .any(|sample| domain_matches_suffix(&host, sample))
                {
                    return Some(rule.clone());
                }
            }
        }
        if let Some(rest) = rule.strip_prefix("DOMAIN-SUFFIX,") {
            let mut parts = rest.splitn(2, ',');
            let suffix = parts.next()?.trim();
            let policy = parts.next()?.trim();
            if domain_matches_suffix(&host, suffix) && policy != "DIRECT" && !policy.is_empty() {
                // Built-in scene DOMAIN-SUFFIX (e.g. copilot) before custom proxy.
                if !rule.contains(&custom_needle) {
                    return Some(rule.clone());
                }
            }
        }
    }
    None
}

fn first_earlier_keyword_shadow(
    rules: &[String],
    keyword: &str,
    proxy_policy: &str,
) -> Option<String> {
    let needle = keyword.to_ascii_lowercase();
    let custom_rule = format!("DOMAIN-KEYWORD,{keyword},{proxy_policy}");
    for rule in rules {
        if rule == &custom_rule {
            return None;
        }
        if let Some(rest) = rule.strip_prefix("GEOSITE,") {
            let category = rest.split(',').next()?.trim();
            if let Some(samples) = PREVIEW_GEOSITE_SAMPLES
                .iter()
                .find(|(name, _)| *name == category)
                .map(|(_, samples)| *samples)
            {
                if samples
                    .iter()
                    .any(|sample| sample.to_ascii_lowercase().contains(&needle))
                {
                    return Some(rule.clone());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules_for(config: UserConfig, allow_process: bool) -> CompiledRules {
        build_rules(
            &config,
            &RuleBuildOptions {
                allow_process_rules: allow_process,
                proxy_policy: "🚀 节点选择".into(),
            },
        )
    }

    fn pos(rules: &[String], needle: &str) -> usize {
        rules
            .iter()
            .position(|rule| rule == needle)
            .unwrap_or_else(|| panic!("missing rule {needle}"))
    }

    #[test]
    fn default_plan_is_compact_ordered_and_keeps_direct_fallback() {
        let compiled = rules_for(UserConfig::default(), true);
        let rules = compiled.all_rules();
        assert!(
            rules.len() < 80,
            "inline rule count regressed: {}",
            rules.len()
        );
        assert!(rules
            .iter()
            .all(|rule| !rule.contains("DOMAIN-KEYWORD,telemetry")));
        assert!(rules
            .iter()
            .all(|rule| !rule.contains("DOMAIN-KEYWORD,github")));
        assert!(rules
            .iter()
            .all(|rule| !rule.contains("DOMAIN-KEYWORD,tencent")));
        assert!(rules
            .iter()
            .all(|rule| !rule.contains("DOMAIN-SUFFIX,baidu.com")));
        assert!(rules
            .iter()
            .all(|rule| !rule.contains("DOMAIN-SUFFIX,openai.com")));
        assert!(!rules
            .iter()
            .any(|rule| rule == "DOMAIN-SUFFIX,v2ex.com,DIRECT"));
        assert!(!rules
            .iter()
            .any(|rule| rule == "DOMAIN-SUFFIX,hostloc.com,DIRECT"));
        assert!(rules
            .iter()
            .any(|rule| rule == "DOMAIN-SUFFIX,v2ex.com,🚀 节点选择"));
        assert!(rules
            .iter()
            .any(|rule| rule == "DOMAIN-SUFFIX,hostloc.com,🚀 节点选择"));

        assert!(pos(&rules, "GEOSITE,category-ads-all,REJECT") < pos(&rules, "GEOSITE,cn,DIRECT"));
        assert!(
            pos(&rules, "PROCESS-NAME,WeChat,DIRECT")
                < pos(
                    &rules,
                    "AND,((NETWORK,udp),(DST-PORT,443),(PROCESS-NAME,WeChat)),DIRECT"
                )
        );
        assert!(
            pos(
                &rules,
                "AND,((NETWORK,udp),(DST-PORT,443),(GEOSITE,cn)),DIRECT"
            ) < pos(&rules, "AND,((NETWORK,udp),(DST-PORT,443)),REJECT")
        );
        assert!(
            pos(
                &rules,
                "AND,((NETWORK,udp),(DST-PORT,443),(GEOIP,CN,no-resolve)),DIRECT"
            ) < pos(&rules, "AND,((NETWORK,udp),(DST-PORT,443)),REJECT")
        );
        assert!(
            pos(&rules, "AND,((NETWORK,udp),(DST-PORT,443)),REJECT")
                < pos(&rules, "GEOSITE,youtube,🎬 国际流媒体")
        );
        assert!(rules.iter().any(|rule| rule == "PROCESS-NAME,QQ,DIRECT"));
        assert_ne!(
            rules.first().map(String::as_str),
            Some("AND,((NETWORK,udp),(DST-PORT,443)),REJECT")
        );
        assert!(
            pos(&rules, "GEOSITE,github,🚀 节点选择")
                < pos(&rules, "GEOSITE,microsoft,🍎 Apple / 微软")
        );
        assert!(
            pos(&rules, "DOMAIN-SUFFIX,copilot.microsoft.com,🤖 AI 专线")
                < pos(&rules, "GEOSITE,microsoft,🍎 Apple / 微软")
        );
        assert!(
            pos(&rules, "DOMAIN-SUFFIX,steamcontent.com,DIRECT")
                < pos(&rules, "GEOSITE,steam,🎮 游戏平台")
        );
        assert!(
            pos(&rules, "GEOSITE,cn,DIRECT") < pos(&rules, "GEOSITE,geolocation-!cn,🚀 节点选择")
        );
        assert!(
            pos(&rules, "GEOSITE,geolocation-!cn,🚀 节点选择")
                < pos(&rules, "GEOSITE,tld-!cn,🚀 节点选择")
        );
        assert!(
            pos(&rules, "GEOSITE,tld-!cn,🚀 节点选择") < pos(&rules, "GEOIP,CN,DIRECT,no-resolve")
        );
        assert!(rules
            .iter()
            .any(|rule| rule.contains("IP-CIDR,149.154.160.0/20,📲 Telegram,no-resolve")));
        assert_eq!(rules.last().map(String::as_str), Some("MATCH,🐟 漏网之鱼"));
        assert!(!rules.iter().any(|rule| rule == "MATCH,🚀 节点选择"));

        assert_eq!(compiled.providers.len(), 1);
        assert_eq!(compiled.providers[0].name, "applications");
        assert_eq!(compiled.providers[0].format, "yaml");
        assert_eq!(compiled.providers[0].behavior, "classical");
        assert!(compiled.providers[0].path.ends_with(".yaml"));
        assert!(compiled
            .providers
            .iter()
            .all(|provider| provider.format != "text"));
        assert!(compiled
            .providers
            .iter()
            .all(|provider| !provider.url.contains("reject.txt")));
        assert!(compiled
            .providers
            .iter()
            .all(|provider| !provider.url.contains("gfw.txt")));
        assert!(compiled
            .providers
            .iter()
            .all(|provider| !provider.url.contains("proxy.txt")));
        let geox = compiled.geox_url.expect("loyalsoldier mirror");
        assert!(geox.geosite.contains("Loyalsoldier/v2ray-rules-dat"));
        assert!(geox.geosite.ends_with("geosite.dat"));
    }

    #[test]
    fn proxy_fallback_skips_the_foreign_domain_tries() {
        let mut config = UserConfig::default();
        config.fallback_rule = "PROXY".into();
        let rules = rules_for(config, true).all_rules();
        assert!(rules.iter().any(|rule| rule == "GEOSITE,cn,DIRECT"));
        assert!(rules
            .iter()
            .all(|rule| !rule.starts_with("GEOSITE,geolocation-!cn")));
        assert!(rules
            .iter()
            .all(|rule| !rule.starts_with("GEOSITE,tld-!cn")));
        assert_eq!(rules.last().map(String::as_str), Some("MATCH,🐟 漏网之鱼"));
    }

    #[test]
    fn disabling_loyalsoldier_removes_remote_sets_and_keeps_manual_fallback() {
        let mut config = UserConfig::default();
        config.enable_loyalsoldier = false;
        config.enable_final_group = false;
        let compiled = rules_for(config, true);
        let rules = compiled.all_rules();
        assert!(compiled.geox_url.is_none());
        assert!(compiled.providers.is_empty());
        assert!(rules
            .iter()
            .all(|rule| !rule.starts_with("GEOSITE,geolocation-!cn")));
        assert!(rules
            .iter()
            .any(|rule| rule == "GEOSITE,category-ads-all,REJECT"));
        assert_eq!(rules.last().map(String::as_str), Some("MATCH,DIRECT"));
    }

    #[test]
    fn toggles_drop_their_rules_and_mobile_skips_process_providers() {
        let mut config = UserConfig::default();
        config.enable_ad_block = false;
        config.enable_telegram_group = false;
        config.enable_geo_site_cn = false;
        config.enable_geo_ip_cn = false;
        config.enable_no_resolve = false;
        config.direct_ips = vec!["10.1.0.0/16".into(), "  ".into()];
        let compiled = rules_for(config, false);
        let rules = compiled.all_rules();
        assert!(rules.iter().all(|rule| !rule.contains("category-ads-all")));
        assert!(rules.iter().all(|rule| !rule.contains("Telegram")));
        assert!(rules.iter().all(|rule| !rule.contains("GEOSITE,cn")));
        assert!(rules.iter().all(|rule| !rule.contains("GEOIP,CN")));
        assert!(rules.iter().all(|rule| !rule.contains("PROCESS-NAME")));
        assert!(rules.iter().all(|rule| !rule.contains("no-resolve")));
        assert!(compiled.providers.is_empty());
        assert!(rules
            .iter()
            .any(|rule| rule == "IP-CIDR,10.1.0.0/16,DIRECT"));
    }

    #[test]
    fn rule_hit_preview_prefers_scene_geosite_over_match() {
        let hit = preview_rule_hit(&UserConfig::default(), "www.netflix.com");
        assert_eq!(hit.input_kind, "domain");
        assert!(hit
            .matched_rule
            .as_deref()
            .unwrap()
            .contains("GEOSITE,netflix"));
        assert_eq!(hit.policy.as_deref(), Some("🎬 国际流媒体"));
        assert!(hit.approximate);
    }

    #[test]
    fn rule_hit_preview_matches_custom_direct_before_geosite() {
        let mut config = UserConfig::default();
        config.direct_domains = vec!["netflix.com".into()];
        let hit = preview_rule_hit(&config, "netflix.com");
        assert_eq!(
            hit.matched_rule.as_deref(),
            Some("DOMAIN-SUFFIX,netflix.com,DIRECT")
        );
        assert_eq!(hit.policy.as_deref(), Some("DIRECT"));
        assert!(!hit.approximate);
    }

    #[test]
    fn custom_proxy_domain_conflict_when_shadowed_by_media_geosite() {
        let mut config = UserConfig::default();
        config.proxy_domains = vec!["netflix.com".into(), "example-unique.test".into()];
        let hints = detect_custom_rule_conflicts(&config);
        assert!(hints.iter().any(|hint| {
            hint.custom_value == "netflix.com" && hint.shadowed_by.contains("GEOSITE,netflix")
        }));
        assert!(hints
            .iter()
            .all(|hint| hint.custom_value != "example-unique.test"));
    }

    #[test]
    fn dual_listed_domain_reports_error_conflict() {
        let mut config = UserConfig::default();
        config.proxy_domains = vec!["dup.example".into()];
        config.direct_domains = vec!["dup.example".into()];
        let hints = detect_custom_rule_conflicts(&config);
        assert!(hints
            .iter()
            .any(|hint| hint.severity == "error" && hint.custom_value == "dup.example"));
    }

    #[test]
    fn proxy_wmxhub_subdomain_shadowed_by_builtin_direct() {
        let mut config = UserConfig::default();
        config.proxy_domains = vec!["subhub.wmxhub.com".into()];
        let hints = detect_custom_rule_conflicts(&config);
        assert!(hints.iter().any(|h| {
            h.custom_value == "subhub.wmxhub.com"
                && h.severity == "error"
                && h.shadowed_by.contains("wmxhub.com")
        }));
    }

    #[test]
    fn builtin_proxy_domain_duplicate_is_removable() {
        let mut config = UserConfig::default();
        config.proxy_domains = vec!["v2ex.com".into()];
        let hints = detect_custom_rule_conflicts(&config);
        assert!(hints.iter().any(|h| {
            h.custom_value == "v2ex.com" && h.removable && h.shadowed_by.contains("内置")
        }));
    }

    #[test]
    fn intra_list_subdomain_redundancy() {
        let mut config = UserConfig::default();
        config.proxy_domains = vec!["cloudflare.com".into(), "dash.cloudflare.com".into()];
        let hints = detect_custom_rule_conflicts(&config);
        assert!(hints.iter().any(|h| {
            h.custom_value == "dash.cloudflare.com" && h.shadowed_by.contains("cloudflare.com")
        }));
    }

    #[test]
    fn duplicate_domestic_process_hint() {
        let mut config = UserConfig::default();
        config.direct_processes = vec!["WeChat".into()];
        let hints = detect_custom_rule_conflicts(&config);
        assert!(hints
            .iter()
            .any(|h| h.custom_kind == "direct_process" && h.removable));
    }

    #[test]
    fn fake_ip_filter_plus_cn_covers_mifile() {
        let mut config = UserConfig::default();
        config.fake_ip_filter = vec!["+.cn".into(), "+.mifile.cn".into()];
        let hints = detect_custom_rule_conflicts(&config);
        assert!(hints
            .iter()
            .any(|h| { h.custom_kind == "fake_ip_filter" && h.custom_value == "+.mifile.cn" }));
    }

    #[test]
    fn builtin_rules_view_lists_scene_groups_when_enabled() {
        let config = UserConfig::default();
        let view = builtin_rules_view(&config);
        assert!(!view.domestic_processes.is_empty());
        assert!(view.scene_groups.iter().any(|g| g.geosite == "youtube"));
        assert!(!view.priority_steps.is_empty());
    }

    #[test]
    fn priority_outline_reflects_disabled_ad_block() {
        let mut config = UserConfig::default();
        config.enable_ad_block = false;
        let steps = rule_priority_outline(&config);
        let ads = steps
            .iter()
            .find(|s| s.label.contains("广告拦截"))
            .expect("ads step");
        assert!(!ads.enabled);
    }
}
