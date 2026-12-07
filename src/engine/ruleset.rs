use crate::models::UserConfig;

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

const DOMESTIC_PROCESSES: &[&str] = &[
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

    // UDP/443 (QUIC) is rejected before any routing so video apps fall back to
    // TCP instead of stalling on lossy proxied QUIC. This stays a single rule.
    head.push("AND,((NETWORK,udp),(DST-PORT,443)),REJECT".into());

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
    head.push("DOMAIN-SUFFIX,wmxhub.com,DIRECT".into());
    for domain in non_empty(&config.direct_domains) {
        head.push(format!("DOMAIN-SUFFIX,{domain},DIRECT"));
    }

    // Chinese communities that were previously forced through the proxy.
    head.push("DOMAIN-SUFFIX,v2ex.com,DIRECT".into());
    head.push("DOMAIN-SUFFIX,hostloc.com,DIRECT".into());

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
            .any(|rule| rule == "DOMAIN-SUFFIX,v2ex.com,🚀 节点选择"));

        assert!(pos(&rules, "GEOSITE,category-ads-all,REJECT") < pos(&rules, "GEOSITE,cn,DIRECT"));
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
}
