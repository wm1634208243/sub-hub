use serde::{Deserialize, Serialize};

pub const USER_CONFIG_SCHEMA_VERSION: u64 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubscriptionItem {
    pub id: String,
    pub name: String,
    pub url: String,
    pub prefix: Option<String>,
    pub default_region: Option<String>,
    pub custom_expire: Option<String>,
    pub enabled: bool,
    pub auto_refresh_interval: u32,
    pub status: Option<String>,
    pub error: Option<String>,
    pub nodes_count: Option<usize>,
    pub source_type: Option<String>,
    pub user_info: Option<serde_json::Value>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CustomRenameRule {
    pub search: String,
    pub replace: String,
    pub is_regex: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UserConfig {
    pub schema_version: u64,
    pub revision: u64,
    pub subscription_token: String,
    pub token_expires_at: Option<String>,
    pub mode: String,
    pub fallback_rule: String,
    pub enable_geo_site_cn: bool,
    pub enable_geo_ip_cn: bool,
    pub enable_sniffer: bool,
    pub enable_tcp_concurrent: bool,
    pub enable_no_resolve: bool,
    pub enable_unified_delay: bool,
    pub enable_process_strict: bool,
    pub custom_proxy_group_name: Option<String>,
    pub enable_ai_group: bool,
    pub enable_media_group: bool,
    pub enable_telegram_group: bool,
    pub enable_game_group: bool,
    pub enable_apple_group: bool,
    pub enable_ad_block: bool,
    pub enable_final_group: bool,
    pub enable_loyalsoldier: bool,
    pub target_platforms: Vec<String>,
    pub enable_auto_platform_detect: bool,
    pub subscriptions: Vec<SubscriptionItem>,
    pub enable_auto_flags: bool,
    pub enable_clean_ad_and_rate: bool,
    pub enable_geo_ip_lookup: bool,
    pub enable_dead_node_filter: bool,
    pub enable_latency_sort: bool,
    pub latency_timeout_ms: u32,
    pub custom_rename_rules: Vec<CustomRenameRule>,
    // URLTest Candidate Pool Settings
    pub auto_test_scope: String,
    pub auto_test_regions: Vec<String>,
    pub auto_test_include_keywords: Option<String>,
    pub auto_test_exclude_keywords: Option<String>,
    pub excluded_auto_test_nodes: Vec<String>,
    pub nameservers: Vec<String>,
    pub fallback_dns: Vec<String>,
    pub proxy_ips: Vec<String>,
    pub proxy_processes: Vec<String>,
    pub proxy_keywords: Vec<String>,
    pub proxy_domains: Vec<String>,
    pub direct_ips: Vec<String>,
    pub direct_processes: Vec<String>,
    pub direct_keywords: Vec<String>,
    pub direct_domains: Vec<String>,
    pub fake_ip_filter: Vec<String>,
    pub custom_script: Option<String>,
}

pub fn default_token() -> String {
    use rand::Rng;
    let bytes: [u8; 16] = rand::thread_rng().gen();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn default_gui() -> String {
    "gui".to_string()
}
fn default_direct() -> String {
    "DIRECT".to_string()
}
fn default_all() -> String {
    "all".to_string()
}
fn default_platforms() -> Vec<String> {
    vec![
        "macos".into(),
        "windows".into(),
        "ios".into(),
        "android".into(),
    ]
}
fn default_regions() -> Vec<String> {
    vec!["HK".into(), "JP".into(), "SG".into(), "US".into()]
}
fn default_nameservers() -> Vec<String> {
    vec!["223.5.5.5".into(), "119.29.29.29".into()]
}
fn default_fallback_dns() -> Vec<String> {
    vec![
        "https://1.1.1.1/dns-query".into(),
        "https://8.8.8.8/dns-query".into(),
    ]
}

impl Default for UserConfig {
    fn default() -> Self {
        UserConfig {
            schema_version: USER_CONFIG_SCHEMA_VERSION,
            revision: 0,
            subscription_token: default_token(),
            token_expires_at: None,
            mode: default_gui(),
            fallback_rule: default_direct(),
            enable_geo_site_cn: true,
            enable_geo_ip_cn: true,
            enable_sniffer: true,
            enable_tcp_concurrent: true,
            enable_no_resolve: true,
            enable_unified_delay: true,
            enable_process_strict: true,
            custom_proxy_group_name: None,
            enable_ai_group: true,
            enable_media_group: true,
            enable_telegram_group: true,
            enable_game_group: true,
            enable_apple_group: true,
            enable_ad_block: true,
            enable_final_group: true,
            enable_loyalsoldier: true,
            target_platforms: default_platforms(),
            enable_auto_platform_detect: true,
            subscriptions: vec![],
            enable_auto_flags: true,
            enable_clean_ad_and_rate: true,
            enable_geo_ip_lookup: true,
            enable_dead_node_filter: false,
            enable_latency_sort: false,
            latency_timeout_ms: 2000,
            custom_rename_rules: vec![],
            auto_test_scope: default_all(),
            auto_test_regions: default_regions(),
            auto_test_include_keywords: None,
            auto_test_exclude_keywords: None,
            excluded_auto_test_nodes: vec![],
            nameservers: default_nameservers(),
            fallback_dns: default_fallback_dns(),
            proxy_ips: vec![],
            proxy_processes: vec![],
            proxy_keywords: vec![],
            proxy_domains: vec![],
            direct_ips: vec![],
            direct_processes: vec![],
            direct_keywords: vec![],
            direct_domains: vec![],
            fake_ip_filter: vec![],
            custom_script: None,
        }
    }
}
