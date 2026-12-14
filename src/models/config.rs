use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionItem {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub prefix: Option<String>,
    #[serde(default)]
    pub default_region: Option<String>,
    #[serde(default)]
    pub custom_expire: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_60")]
    pub auto_refresh_interval: u32,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub nodes_count: Option<usize>,
    #[serde(default)]
    pub source_type: Option<String>,
    #[serde(default)]
    pub user_info: Option<serde_json::Value>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub import_dropped: Option<usize>,
    #[serde(default)]
    pub import_notes: Vec<String>,
}

fn default_true() -> bool {
    true
}
fn default_60() -> u32 {
    60
}
fn default_quota_alert_percent() -> u8 {
    80
}
fn default_expire_alert_days() -> u16 {
    7
}
fn default_probe_url() -> String {
    "http://cp.cloudflare.com/generate_204".into()
}
fn default_url_test_interval() -> u32 {
    300
}
fn default_url_test_tolerance() -> u32 {
    50
}
fn default_probe_layer() -> String {
    "tcp".into()
}
fn default_dead_action() -> String {
    "drop".into()
}

/// Preferred url-test values written into generated client groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlTestProfile {
    pub url: String,
    pub interval: u32,
    pub tolerance: u32,
    pub lazy: bool,
}

impl Default for UrlTestProfile {
    fn default() -> Self {
        Self {
            url: default_probe_url(),
            interval: default_url_test_interval(),
            tolerance: default_url_test_tolerance(),
            lazy: true,
        }
    }
}

impl UrlTestProfile {
    pub fn clash_args(&self) -> String {
        format!(
            "url={}, interval={}, tolerance={}",
            self.url, self.interval, self.tolerance
        )
    }

    pub fn interval_label(&self) -> String {
        format!("{}s", self.interval)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomRenameRule {
    pub search: String,
    pub replace: String,
    #[serde(default)]
    pub is_regex: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

/// Per-scene candidate node pool. When `enabled`, the scene select group uses
/// its own filtered nodes (and a dedicated url-test) instead of the shared list.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[derive(Default)]
pub struct ScenarioPoolConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub regions: Vec<String>,
    #[serde(default)]
    pub include_keywords: Option<String>,
    #[serde(default)]
    pub exclude_keywords: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserConfig {
    /// Monotonic revision for optimistic concurrency (0 when absent in legacy files).
    #[serde(default)]
    pub revision: u64,
    #[serde(default = "default_token")]
    pub subscription_token: String,
    #[serde(default)]
    pub token_expires_at: Option<String>,
    #[serde(default = "default_gui")]
    pub mode: String,
    #[serde(default = "default_direct")]
    pub fallback_rule: String,
    #[serde(default = "default_true")]
    pub enable_geo_site_cn: bool,
    #[serde(default = "default_true")]
    pub enable_geo_ip_cn: bool,
    #[serde(default = "default_true")]
    pub enable_sniffer: bool,
    #[serde(default = "default_true")]
    pub enable_tcp_concurrent: bool,
    #[serde(default = "default_true")]
    pub enable_no_resolve: bool,
    #[serde(default = "default_true")]
    pub enable_unified_delay: bool,
    #[serde(default = "default_true")]
    pub enable_process_strict: bool,
    #[serde(default)]
    pub custom_proxy_group_name: Option<String>,
    #[serde(default = "default_true")]
    pub enable_ai_group: bool,
    #[serde(default = "default_true")]
    pub enable_media_group: bool,
    #[serde(default = "default_true")]
    pub enable_telegram_group: bool,
    #[serde(default = "default_true")]
    pub enable_game_group: bool,
    #[serde(default = "default_true")]
    pub enable_apple_group: bool,
    /// Independent candidate pool for 🤖 AI 专线 (keywords / regions).
    #[serde(default)]
    pub scenario_ai_pool: ScenarioPoolConfig,
    /// Independent candidate pool for 🎬 国际流媒体.
    #[serde(default)]
    pub scenario_media_pool: ScenarioPoolConfig,
    /// Independent candidate pool for 📲 Telegram.
    #[serde(default)]
    pub scenario_telegram_pool: ScenarioPoolConfig,
    /// Independent candidate pool for 🎮 游戏平台.
    #[serde(default)]
    pub scenario_game_pool: ScenarioPoolConfig,
    #[serde(default = "default_true")]
    pub enable_ad_block: bool,
    #[serde(default = "default_true")]
    pub enable_final_group: bool,
    #[serde(default = "default_true")]
    pub enable_loyalsoldier: bool,
    #[serde(default = "default_platforms")]
    pub target_platforms: Vec<String>,
    #[serde(default = "default_true")]
    pub enable_auto_platform_detect: bool,
    #[serde(default)]
    pub subscriptions: Vec<SubscriptionItem>,
    #[serde(default = "default_true")]
    pub enable_auto_flags: bool,
    #[serde(default = "default_true")]
    pub enable_clean_ad_and_rate: bool,
    #[serde(default = "default_true")]
    pub enable_geo_ip_lookup: bool,
    #[serde(default)]
    pub enable_dead_node_filter: bool,
    #[serde(default)]
    pub enable_latency_sort: bool,
    #[serde(default = "default_true")]
    pub deduplicate_nodes: bool,
    /// Panel warns when a subscription has used at least this percent of its quota.
    #[serde(default = "default_quota_alert_percent")]
    pub quota_alert_percent: u8,
    /// Panel warns when a subscription expires within this many days.
    #[serde(default = "default_expire_alert_days")]
    pub expire_alert_days: u16,
    /// `tcp` checks that the port accepts a connection. `http` also asks HTTP/SOCKS nodes to open the probe URL.
    #[serde(default = "default_probe_layer")]
    pub health_probe_layer: String,
    /// `drop` removes failed nodes when the dead-node filter is on. `mark` keeps them with a warning prefix.
    #[serde(default = "default_dead_action")]
    pub dead_node_action: String,
    /// Skip the server probe while generating, even if filter or sort is enabled.
    #[serde(default)]
    pub fast_generate: bool,
    #[serde(default = "default_probe_url")]
    pub url_test_url: String,
    #[serde(default = "default_url_test_interval")]
    pub url_test_interval: u32,
    #[serde(default = "default_url_test_tolerance")]
    pub url_test_tolerance: u32,
    #[serde(default = "default_true")]
    pub url_test_lazy: bool,
    /// Read-only subscription token. It can download a config and cannot open the panel.
    #[serde(default)]
    pub share_token: Option<String>,
    #[serde(default)]
    pub share_token_expires_at: Option<String>,
    /// User-supplied HTTPS URL for quota and expiry alerts. Empty disables them.
    #[serde(default)]
    pub alert_webhook_url: String,
    #[serde(default = "default_2000")]
    pub latency_timeout_ms: u32,
    #[serde(default)]
    pub custom_rename_rules: Vec<CustomRenameRule>,
    // URLTest Candidate Pool Settings
    #[serde(default = "default_all")]
    pub auto_test_scope: String,
    #[serde(default = "default_regions")]
    pub auto_test_regions: Vec<String>,
    #[serde(default)]
    pub auto_test_include_keywords: Option<String>,
    #[serde(default)]
    pub auto_test_exclude_keywords: Option<String>,
    #[serde(default)]
    pub excluded_auto_test_nodes: Vec<String>,
    #[serde(default = "default_nameservers")]
    pub nameservers: Vec<String>,
    #[serde(default = "default_fallback_dns")]
    pub fallback_dns: Vec<String>,
    #[serde(default)]
    pub proxy_ips: Vec<String>,
    #[serde(default)]
    pub proxy_processes: Vec<String>,
    #[serde(default)]
    pub proxy_keywords: Vec<String>,
    #[serde(default)]
    pub proxy_domains: Vec<String>,
    #[serde(default)]
    pub direct_ips: Vec<String>,
    #[serde(default)]
    pub direct_processes: Vec<String>,
    #[serde(default)]
    pub direct_keywords: Vec<String>,
    #[serde(default)]
    pub direct_domains: Vec<String>,
    #[serde(default)]
    pub fake_ip_filter: Vec<String>,
    #[serde(default)]
    pub custom_script: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSettings {
    #[serde(default = "default_server_port")]
    pub server_port: u16,
    #[serde(default = "default_allow_registration")]
    pub allow_registration: bool,
    #[serde(default)]
    pub custom_domain: String,
    #[serde(default)]
    pub enable_https_redirect: bool,
    #[serde(default = "default_runtime")]
    pub runtime: String,
}

fn default_server_port() -> u16 {
    3000
}
fn default_allow_registration() -> bool {
    true
}
fn default_runtime() -> String {
    "Rust (Tokio + Axum) High Performance Single Binary Engine".into()
}

impl Default for SystemSettings {
    fn default() -> Self {
        Self {
            server_port: 3000,
            allow_registration: true,
            custom_domain: "".into(),
            enable_https_redirect: false,
            runtime: default_runtime(),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSettingsPatch {
    pub server_port: Option<u16>,
    pub allow_registration: Option<bool>,
    pub custom_domain: Option<String>,
    pub enable_https_redirect: Option<bool>,
    pub runtime: Option<String>,
}

pub fn registration_is_open(settings: &SystemSettings, existing_users: usize) -> bool {
    settings.allow_registration || existing_users == 0
}

pub fn normalize_custom_domain(raw: &str) -> Result<String, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(String::new());
    }
    if raw.len() > 253 || raw.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("自定义域名格式无效".into());
    }
    let with_scheme = if raw.starts_with("http://") || raw.starts_with("https://") {
        raw.to_string()
    } else {
        format!("https://{raw}")
    };
    let url = url::Url::parse(&with_scheme).map_err(|_| "自定义域名格式无效".to_string())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("自定义域名仅支持 http 或 https".into());
    }
    if !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("自定义域名不能包含账号、查询参数或片段".into());
    }
    if url.path() != "/" && !url.path().is_empty() {
        return Err("自定义域名不能包含路径".into());
    }
    let host = url
        .host_str()
        .ok_or_else(|| "自定义域名缺少主机名".to_string())?;
    match url.port() {
        Some(port) => Ok(format!("{}://{}:{}", url.scheme(), host, port)),
        None => Ok(format!("{}://{}", url.scheme(), host)),
    }
}

pub fn apply_system_settings_patch(
    current: &mut SystemSettings,
    patch: SystemSettingsPatch,
) -> Result<(), String> {
    if let Some(port) = patch.server_port {
        if port == 0 {
            return Err("服务端口必须在 1 到 65535 之间".into());
        }
        current.server_port = port;
    }
    if let Some(allow) = patch.allow_registration {
        current.allow_registration = allow;
    }
    if let Some(domain) = patch.custom_domain {
        current.custom_domain = normalize_custom_domain(&domain)?;
    }
    if let Some(enabled) = patch.enable_https_redirect {
        current.enable_https_redirect = enabled;
    }
    if let Some(runtime) = patch.runtime {
        let runtime = runtime.trim();
        if runtime.is_empty() || runtime.len() > 120 || runtime.chars().any(|c| c.is_control()) {
            return Err("运行时描述无效".into());
        }
        current.runtime = runtime.to_string();
    }
    Ok(())
}

pub async fn load_system_settings(config_dir: &str) -> SystemSettings {
    let path = std::path::Path::new(config_dir).join("system_settings.json");
    match tokio::fs::read(&path).await {
        Ok(bytes) => match serde_json::from_slice::<SystemSettings>(&bytes) {
            Ok(settings) => settings,
            Err(error) => {
                tracing::warn!("系统设置文件无法解析，使用默认值: {}", error);
                SystemSettings::default()
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => SystemSettings::default(),
        Err(error) => {
            tracing::warn!("读取系统设置失败，使用默认值: {}", error);
            SystemSettings::default()
        }
    }
}

pub async fn save_system_settings(
    config_dir: &str,
    settings: &SystemSettings,
) -> Result<(), String> {
    let path = std::path::Path::new(config_dir).join("system_settings.json");
    let bytes =
        serde_json::to_vec_pretty(settings).map_err(|e| format!("序列化系统设置失败: {e}"))?;
    atomic_write_settings(&path, &bytes)
        .await
        .map_err(|e| format!("写入系统设置失败: {e}"))
}

async fn atomic_write_settings(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use tokio::io::AsyncWriteExt;
    let parent = path.parent().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "配置文件缺少父目录")
    })?;
    crate::storage::ensure_private_directory(parent)
        .await
        .map_err(std::io::Error::other)?;
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("system_settings.json");
    let temp_path = parent.join(format!(".{}.{}.tmp", filename, rand::random::<u64>()));
    let mut options = tokio::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        options.mode(0o600);
    }
    let mut temp = options.open(&temp_path).await?;
    let write_result = async {
        temp.write_all(bytes).await?;
        temp.sync_all().await?;
        drop(temp);
        tokio::fs::rename(&temp_path, path).await
    }
    .await;
    if write_result.is_err() {
        let _ = tokio::fs::remove_file(&temp_path).await;
    }
    write_result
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
fn default_2000() -> u32 {
    2000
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

impl UserConfig {
    pub fn url_test_profile(&self) -> UrlTestProfile {
        let mut profile = UrlTestProfile::default();
        profile.url = sanitize_probe_url(&self.url_test_url);
        let interval = if self.url_test_interval == 0 {
            300
        } else {
            self.url_test_interval
        };
        profile.interval = interval.clamp(60, 3600);
        profile.tolerance = self.url_test_tolerance.min(2000);
        profile.lazy = self.url_test_lazy;
        profile
    }

    pub fn probe_layer_is_http(&self) -> bool {
        self.health_probe_layer.eq_ignore_ascii_case("http")
    }

    pub fn marks_dead_nodes(&self) -> bool {
        self.dead_node_action.eq_ignore_ascii_case("mark")
    }

    pub fn share_link_matches(&self, token: &str) -> bool {
        self.share_token.as_deref() == Some(token)
    }

    pub fn share_link_active_at(&self, now: chrono::DateTime<chrono::Utc>) -> bool {
        let Some(exp) = self.share_token_expires_at.as_deref() else {
            return false;
        };
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(exp) {
            now < dt
        } else {
            false
        }
    }
}

pub fn sanitize_probe_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 200 {
        return default_probe_url();
    }
    let Ok(url) = url::Url::parse(trimmed) else {
        return default_probe_url();
    };
    if url.scheme() != "http" && url.scheme() != "https" {
        return default_probe_url();
    }
    if url.host_str().filter(|host| !host.is_empty()).is_none() {
        return default_probe_url();
    }
    if !url.username().is_empty() || url.password().is_some() {
        return default_probe_url();
    }
    trimmed.to_string()
}

impl Default for UserConfig {
    fn default() -> Self {
        UserConfig {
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
            scenario_ai_pool: ScenarioPoolConfig::default(),
            scenario_media_pool: ScenarioPoolConfig::default(),
            scenario_telegram_pool: ScenarioPoolConfig::default(),
            scenario_game_pool: ScenarioPoolConfig::default(),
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
            deduplicate_nodes: true,
            quota_alert_percent: default_quota_alert_percent(),
            expire_alert_days: default_expire_alert_days(),
            health_probe_layer: default_probe_layer(),
            dead_node_action: default_dead_action(),
            fast_generate: false,
            url_test_url: default_probe_url(),
            url_test_interval: default_url_test_interval(),
            url_test_tolerance: default_url_test_tolerance(),
            url_test_lazy: true,
            share_token: None,
            share_token_expires_at: None,
            alert_webhook_url: String::new(),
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

#[cfg(test)]
mod settings_tests {
    use super::*;

    #[test]
    fn missing_speedtest_fields_keep_tcp_drop_and_default_url_test() {
        let cfg = serde_json::from_value::<UserConfig>(serde_json::json!({})).unwrap();
        assert_eq!(cfg.health_probe_layer, "tcp");
        assert_eq!(cfg.dead_node_action, "drop");
        assert!(!cfg.fast_generate);
        assert!(cfg.url_test_lazy);
        let profile = cfg.url_test_profile();
        assert_eq!(profile.url, "http://cp.cloudflare.com/generate_204");
        assert_eq!(profile.interval, 300);
        assert_eq!(profile.tolerance, 50);
        assert!(profile.lazy);
        let custom = UserConfig {
            url_test_url: "javascript:alert(1)".into(),
            url_test_interval: 10,
            url_test_tolerance: 9000,
            health_probe_layer: "HTTP".into(),
            dead_node_action: "mark".into(),
            fast_generate: true,
            ..UserConfig::default()
        };
        assert_eq!(
            custom.url_test_profile().url,
            "http://cp.cloudflare.com/generate_204"
        );
        assert_eq!(custom.url_test_profile().interval, 60);
        assert_eq!(custom.url_test_profile().tolerance, 2000);
        assert!(custom.probe_layer_is_http());
        assert!(custom.marks_dead_nodes());
        let mut shared = UserConfig::default();
        shared.share_token = Some("share_abc".into());
        shared.share_token_expires_at = Some("2099-01-01T00:00:00Z".into());
        assert!(shared.share_link_matches("share_abc"));
        assert!(!shared.share_link_matches("rulehub_other"));
        assert!(shared.share_link_active_at(chrono::Utc::now()));
        shared.share_token_expires_at = Some("2000-01-01T00:00:00Z".into());
        assert!(!shared.share_link_active_at(chrono::Utc::now()));
        assert_eq!(
            sanitize_probe_url("https://www.gstatic.com/generate_204"),
            "https://www.gstatic.com/generate_204"
        );
    }

    #[test]
    fn patch_keeps_unspecified_registration_flag() {
        let mut settings = SystemSettings {
            allow_registration: false,
            server_port: 8080,
            ..SystemSettings::default()
        };
        apply_system_settings_patch(
            &mut settings,
            SystemSettingsPatch {
                custom_domain: Some("https://panel.example.com/".into()),
                enable_https_redirect: Some(true),
                ..SystemSettingsPatch::default()
            },
        )
        .unwrap();
        assert!(!settings.allow_registration);
        assert_eq!(settings.server_port, 8080);
        assert_eq!(settings.custom_domain, "https://panel.example.com");
        assert!(settings.enable_https_redirect);
        assert!(!registration_is_open(&settings, 2));
        assert!(registration_is_open(&settings, 0));
    }

    #[test]
    fn custom_domain_rejects_paths_and_non_http_schemes() {
        assert!(normalize_custom_domain("javascript:alert(1)").is_err());
        assert!(normalize_custom_domain("https://panel.example.com/admin").is_err());
        assert_eq!(
            normalize_custom_domain("panel.example.com:8443").unwrap(),
            "https://panel.example.com:8443"
        );
        assert_eq!(
            normalize_custom_domain("http://sub.example.com:3000").unwrap(),
            "http://sub.example.com:3000"
        );
        assert_eq!(
            normalize_custom_domain("https://sub.example.com").unwrap(),
            "https://sub.example.com"
        );
        assert_eq!(normalize_custom_domain("").unwrap(), "");
    }

    #[tokio::test]
    async fn settings_round_trip_uses_the_same_file() {
        let dir = std::env::temp_dir().join(format!("subhub_settings_{}", rand::random::<u64>()));
        let config_dir = dir.to_str().unwrap();
        let settings = SystemSettings {
            allow_registration: false,
            custom_domain: "https://panel.example.com".into(),
            ..SystemSettings::default()
        };
        save_system_settings(config_dir, &settings).await.unwrap();
        let loaded = load_system_settings(config_dir).await;
        assert!(!loaded.allow_registration);
        assert_eq!(loaded.custom_domain, "https://panel.example.com");
        let _ = tokio::fs::remove_dir_all(dir).await;
    }
}
