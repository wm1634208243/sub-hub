use crate::engine::protocol_parser::classify_node_link;
use crate::engine::renamer::is_announcement_node;
use crate::models::ProxyNode;
use base64::Engine;
use reqwest::Client;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct FetchResult {
    pub url: String,
    pub prefix: String,
    pub nodes: Vec<ProxyNode>,
    pub user_info: Option<serde_json::Value>,
    pub source_type: String,
    pub updated_at: String,
    pub refresh_error: Option<String>,
    pub import_dropped: usize,
    pub import_notes: Vec<String>,
}

impl FetchResult {
    fn with_prefix(mut self, prefix: &str) -> Self {
        if !prefix.is_empty() {
            for node in &mut self.nodes {
                node.name = format!("[{}] {}", prefix, node.name);
            }
        }
        self.prefix = prefix.to_owned();
        self
    }
}

#[derive(Clone)]
struct CacheEntry {
    result: FetchResult,
    cached_at: Instant,
}

pub struct SubscriptionFetcher {
    cache: Arc<RwLock<HashMap<String, CacheEntry>>>,
    latency_scores: RwLock<HashMap<[u8; 32], LatencyScore>>,
}

#[derive(Clone, Copy)]
struct LatencyScore {
    ewma_ms: u64,
    last_seen: Instant,
}

pub(super) fn proxy_fingerprint(proxy: &ProxyNode) -> [u8; 32] {
    let mut value = serde_json::to_value(proxy).unwrap_or(serde_json::Value::Null);
    if let Some(object) = value.as_object_mut() {
        object.remove("name");
    }
    Sha256::digest(serde_json::to_vec(&value).expect("JSON value is serializable")).into()
}

const MAX_REDIRECTS: usize = 10;

/// 解析并校验订阅主机的所有地址，供 HTTP 客户端固定连接目标以防 DNS 重绑定。
async fn resolve_public_addresses(url: &url::Url) -> Result<Vec<SocketAddr>, String> {
    let host = url
        .host_str()
        .ok_or_else(|| "订阅链接缺少主机名".to_string())?;
    let port = url
        .port_or_known_default()
        .ok_or_else(|| "订阅链接端口无效".to_string())?;
    let addresses = if let Ok(ip) = host.parse::<IpAddr>() {
        vec![SocketAddr::new(ip, port)]
    } else {
        tokio::time::timeout(
            Duration::from_secs(5),
            tokio::net::lookup_host((host, port)),
        )
        .await
        .map_err(|_| "解析订阅服务器域名超时".to_string())?
        .map_err(|_| "无法解析订阅服务器域名".to_string())?
        .collect::<Vec<_>>()
    };
    if addresses.is_empty() {
        return Err("订阅服务器域名没有可用地址".into());
    }
    if addresses
        .iter()
        .any(|address| crate::security::is_private_or_loopback_ip(&address.ip()))
    {
        return Err("订阅服务器解析到禁止访问的本地、内网或保留地址".into());
    }
    Ok(addresses)
}

/// 每一跳重新解析、校验并固定 DNS 结果，避免重定向及 DNS 重绑定绕过 SSRF 检查。
async fn fetch_with_safe_redirects(initial_url: &str) -> Result<reqwest::Response, String> {
    let mut current =
        url::Url::parse(initial_url).map_err(|_| "订阅链接 URL 格式无效".to_string())?;
    for redirect_count in 0..=MAX_REDIRECTS {
        crate::security::validate_subscription_url(current.as_str()).map_err(str::to_string)?;
        let addresses = resolve_public_addresses(&current).await?;
        let host = current
            .host_str()
            .ok_or_else(|| "订阅链接缺少主机名".to_string())?;
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(host, &addresses)
            .timeout(Duration::from_secs(15))
            // 保持兼容使用自签名证书的订阅面板。
            .danger_accept_invalid_certs(true)
            .user_agent("ClashMeta/v1.18.0 (Clash.Meta; Mihomo; SubHub)")
            .build()
            .map_err(|e| format!("创建上游 HTTP 客户端失败: {e}"))?;
        let response = client
            .get(current.clone())
            .send()
            .await
            .map_err(|e| format!("连接上游订阅超时或网络错误: {e}"))?;
        if !response.status().is_redirection() {
            return Ok(response);
        }
        if redirect_count == MAX_REDIRECTS {
            return Err("上游订阅重定向次数超出限制".into());
        }
        let location = response
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| "上游重定向缺少有效 Location".to_string())?;
        let next = current
            .join(location)
            .map_err(|_| "上游重定向 URL 无效".to_string())?;
        if current.scheme() == "https" && next.scheme() != "https" {
            return Err("拒绝从 HTTPS 订阅降级重定向到非 HTTPS 地址".into());
        }
        current = next;
    }
    Err("上游订阅重定向失败".into())
}

/// POST a small JSON body to a public HTTPS endpoint. Redirects are refused so the body cannot hop.
pub async fn post_public_json(url: &str, body: &serde_json::Value) -> Result<u16, String> {
    let current = url::Url::parse(url).map_err(|_| "提醒地址 URL 格式无效".to_string())?;
    if current.scheme() != "https" {
        return Err("站外提醒只接受 HTTPS 地址".into());
    }
    crate::security::validate_subscription_url(current.as_str()).map_err(str::to_string)?;
    let addresses = resolve_public_addresses(&current).await?;
    let host = current
        .host_str()
        .ok_or_else(|| "提醒地址缺少主机名".to_string())?;
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .resolve_to_addrs(host, &addresses)
        .timeout(Duration::from_secs(8))
        .user_agent("SubHub")
        .build()
        .map_err(|err| format!("创建提醒客户端失败: {err}"))?;
    let response = client
        .post(current)
        .json(body)
        .send()
        .await
        .map_err(|err| format!("站外提醒没有送到: {err}"))?;
    if response.status().is_redirection() {
        return Err("站外提醒地址不能再跳转".into());
    }
    Ok(response.status().as_u16())
}

impl Default for SubscriptionFetcher {
    fn default() -> Self {
        Self::new()
    }
}

impl SubscriptionFetcher {
    pub fn new() -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            latency_scores: RwLock::new(HashMap::new()),
        }
    }

    /// 只从第二个有效样本开始参与排名；同一轮的重复节点不充当历史样本。
    pub async fn update_latency_scores(
        &self,
        proxies: &[ProxyNode],
        results: &[super::aggregator::ProbeResult],
    ) -> Vec<Option<u64>> {
        let samples = results
            .iter()
            .filter(|r| r.alive)
            .map(|r| (r.proxy_index, r.latency));
        self.record_samples(proxies, samples).await
    }

    async fn record_samples(
        &self,
        proxies: &[ProxyNode],
        samples: impl Iterator<Item = (usize, u64)>,
    ) -> Vec<Option<u64>> {
        let mut ranks = vec![None; proxies.len()];
        let mut groups = HashMap::<_, Vec<_>>::new();
        for (index, sample) in samples {
            if let Some(node) = proxies.get(index) {
                groups
                    .entry(proxy_fingerprint(node))
                    .or_default()
                    .push((index, sample));
            }
        }
        let mut history = self.latency_scores.write().await;
        let now = Instant::now();
        history.retain(|_, score| {
            now.duration_since(score.last_seen) < Duration::from_secs(7 * 86400)
        });
        for (key, group) in groups {
            let sample = group.iter().map(|(_, ms)| ms).sum::<u64>() / group.len() as u64;
            let score = match history.get(&key) {
                Some(old) => {
                    let smoothed = (old.ewma_ms * 3 + sample + 2) / 4;
                    for (index, _) in group {
                        ranks[index] = Some(smoothed);
                    }
                    smoothed
                }
                None => sample,
            };
            history.insert(
                key,
                LatencyScore {
                    ewma_ms: score,
                    last_seen: now,
                },
            );
        }
        const MAX_HISTORY: usize = 20_000;
        if history.len() > MAX_HISTORY {
            let mut ages: Vec<_> = history.iter().map(|(k, v)| (*k, v.last_seen)).collect();
            let excess = ages.len() - MAX_HISTORY;
            ages.select_nth_unstable_by_key(excess, |(_, seen)| *seen);
            for (key, _) in &ages[..excess] {
                history.remove(key);
            }
        }
        ranks
    }

    pub async fn clear_cache(&self, url: Option<&str>) {
        let mut map = self.cache.write().await;
        if let Some(u) = url {
            map.remove(u.trim());
        } else {
            map.clear();
        }
    }

    /// Drop cache entries for specific subscription URLs. Other users' sources stay cached.
    pub async fn clear_cache_urls(&self, urls: &[&str]) {
        let mut map = self.cache.write().await;
        for url in urls {
            let key = url.trim();
            if !key.is_empty() {
                map.remove(key);
            }
        }
    }

    pub async fn fetch(
        &self,
        sub_url: &str,
        prefix: &str,
        force_refresh: bool,
    ) -> Result<FetchResult, String> {
        let url = sub_url.trim();
        if let Err(msg) = crate::security::validate_subscription_url(url) {
            return Err(msg.to_string());
        }

        // Direct single/multiple node links (vless://, vmess://, trojan://, ss://, hy2://, tuic://, Base64)
        if !url.starts_with("http://") && !url.starts_with("https://") {
            let parsed = parse_subscription_content(url, prefix);
            if parsed.nodes.is_empty() {
                return Err(parsed.notes.first().cloned().unwrap_or_else(|| {
                    "无法从输入的链接中解析出有效的代理节点，请检查节点链接格式是否正确".into()
                }));
            }
            let nodes = parsed.nodes;
            let import_dropped = parsed.dropped;
            let import_notes = parsed.notes;
            let source_type = if nodes.len() == 1 {
                format!("自建单节点 ({})", nodes[0].node_type.to_uppercase())
            } else {
                format!("自定义节点池 ({} 个节点)", nodes.len())
            };
            return Ok(FetchResult {
                url: url.to_string(),
                prefix: prefix.to_string(),
                nodes,
                user_info: None,
                source_type,
                updated_at: chrono::Utc::now().to_rfc3339(),
                refresh_error: None,
                import_dropped,
                import_notes,
            });
        }

        if !force_refresh {
            let map = self.cache.read().await;
            if let Some(entry) = map.get(url) {
                if entry.cached_at.elapsed() < Duration::from_secs(600) {
                    return Ok(entry.result.clone().with_prefix(prefix));
                }
            }
        }

        let resp = match fetch_with_safe_redirects(url).await {
            Ok(r) if r.status().is_success() => r,
            Ok(r) => {
                let err_msg = format!("上游订阅响应错误 (HTTP {})", r.status());
                return self.stale_or_error(url, prefix, err_msg).await;
            }
            Err(e) => {
                return self.stale_or_error(url, prefix, e).await;
            }
        };

        let headers = resp.headers().clone();
        let userinfo_header = headers
            .get("subscription-userinfo")
            .or_else(|| headers.get("Subscription-Userinfo"))
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();

        let user_info = parse_user_info(userinfo_header);

        // Security: Prevent memory exhaustion via oversized responses (10MB max)
        let max_size: usize = 10 * 1024 * 1024;
        if let Some(len) = resp.content_length() {
            if len as usize > max_size {
                let err_msg = format!(
                    "上游响应数据超出大小限制 (最大 10MB，当前 {} MB)",
                    len / (1024 * 1024)
                );
                return self.stale_or_error(url, prefix, err_msg).await;
            }
        }

        let bytes = match resp.bytes().await {
            Ok(bytes) => bytes,
            Err(e) => {
                return self
                    .stale_or_error(url, prefix, format!("读取订阅响应正文失败: {e}"))
                    .await
            }
        };
        if bytes.len() > max_size {
            return self
                .stale_or_error(
                    url,
                    prefix,
                    "上游响应数据超出大小限制 (最大 10MB)".to_string(),
                )
                .await;
        }

        let body_text = String::from_utf8_lossy(&bytes).to_string();
        // Cache canonical names; the same URL can be configured with several prefixes.
        let parsed = parse_subscription_content(&body_text, "");
        let nodes = parsed.nodes;
        let import_dropped = parsed.dropped;
        let import_notes = parsed.notes;
        if nodes.is_empty() {
            return self
                .stale_or_error(
                    url,
                    prefix,
                    "上游返回内容中没有解析到有效节点，已保留上次成功结果".to_string(),
                )
                .await;
        }
        let source_type = detect_source_type(url, &body_text, &nodes);

        let result = FetchResult {
            url: url.to_string(),
            prefix: String::new(),
            nodes,
            user_info,
            source_type,
            updated_at: chrono::Utc::now().to_rfc3339(),
            refresh_error: None,
            import_dropped,
            import_notes,
        };

        {
            let mut map = self.cache.write().await;
            map.insert(
                url.to_string(),
                CacheEntry {
                    result: result.clone(),
                    cached_at: Instant::now(),
                },
            );
        }

        Ok(result.with_prefix(prefix))
    }

    async fn stale_or_error(
        &self,
        url: &str,
        prefix: &str,
        error: String,
    ) -> Result<FetchResult, String> {
        let map = self.cache.read().await;
        if let Some(entry) = map.get(url) {
            let mut result = entry.result.clone().with_prefix(prefix);
            result.refresh_error = Some(error);
            return Ok(result);
        }
        Err(error)
    }
}

pub fn parse_user_info(header: &str) -> Option<serde_json::Value> {
    if header.trim().is_empty() {
        return None;
    }

    let mut upload: u64 = 0;
    let mut download: u64 = 0;
    let mut total: u64 = 0;
    let mut expire: Option<u64> = None;

    for part in header.split(';') {
        if let Some((k, v)) = part.split_once('=') {
            let key = k.trim().to_lowercase();
            let val = v.trim();
            if let Ok(num) = val.parse::<u64>() {
                match key.as_str() {
                    "upload" => upload = num,
                    "download" => download = num,
                    "total" => total = num,
                    "expire" => expire = Some(num.saturating_mul(1000)),
                    _ => {}
                }
            }
        }
    }

    let used = upload.saturating_add(download);
    let remaining = total.saturating_sub(used);
    let percent_used = if total > 0 {
        ((used as f64 / total as f64) * 100.0).round() as u32
    } else {
        0
    };

    Some(serde_json::json!({
        "upload": upload,
        "download": download,
        "total": total,
        "used": used,
        "remaining": remaining,
        "percentUsed": percent_used,
        "expire": expire
    }))
}

pub struct SubscriptionParse {
    pub nodes: Vec<ProxyNode>,
    pub dropped: usize,
    pub notes: Vec<String>,
}

fn finish_parse(
    mut nodes: Vec<ProxyNode>,
    dropped: usize,
    mut notes: Vec<String>,
) -> SubscriptionParse {
    for node in &mut nodes {
        node.extra.remove("name");
    }
    notes.truncate(8);
    SubscriptionParse {
        nodes,
        dropped,
        notes,
    }
}

fn remember_drop(notes: &mut Vec<String>, dropped: &mut usize, reason: String) {
    *dropped += 1;
    if notes.len() < 8 {
        notes.push(reason);
    }
}

pub fn parse_subscription_content(content: &str, prefix: &str) -> SubscriptionParse {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return finish_parse(Vec::new(), 0, Vec::new());
    }

    // 1. Try parse as Clash YAML
    if trimmed.contains("proxies:")
        || trimmed.starts_with("port:")
        || trimmed.starts_with("mixed-port:")
    {
        if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(trimmed) {
            if let Some(proxies_arr) = val.get("proxies").and_then(|p| p.as_sequence()) {
                let mut nodes = Vec::new();
                let mut notes = Vec::new();
                let mut dropped = 0usize;
                for item in proxies_arr {
                    if let Ok(mut node) = serde_yaml::from_value::<ProxyNode>(item.clone()) {
                        if is_announcement_node(&node.name, &node.server, node.port) {
                            remember_drop(
                                &mut notes,
                                &mut dropped,
                                format!("「{}」像是公告或占位节点，已跳过。", node.name),
                            );
                            continue;
                        }
                        if !prefix.is_empty() {
                            node.name = format!("[{}] {}", prefix, node.name);
                        }
                        nodes.push(node);
                    } else {
                        remember_drop(
                            &mut notes,
                            &mut dropped,
                            "有一条 YAML 节点字段读不出来，已跳过。".into(),
                        );
                    }
                }
                if !nodes.is_empty() || dropped > 0 {
                    return finish_parse(nodes, dropped, notes);
                }
            }
        }
    }

    // 2. Try parse as Sing-Box JSON
    if (trimmed.starts_with('{') && trimmed.ends_with('}')) && trimmed.contains("\"outbounds\"") {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) {
            let sb_nodes = crate::engine::protocol_parser::parse_singbox_outbounds(&val, prefix);
            if !sb_nodes.is_empty() {
                return finish_parse(sb_nodes, 0, Vec::new());
            }
        }
    }

    // 3. Try Base64 decoding
    let mut target_text = trimmed.to_string();
    let clean_b64 = trimmed.replace(&['\r', '\n', ' ', '\t'][..], "");
    if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(&clean_b64) {
        if let Ok(decoded_str) = String::from_utf8(decoded) {
            if decoded_str.contains("://") || decoded_str.contains("vmess://") {
                target_text = decoded_str;
            }
        }
    }

    let mut nodes = Vec::new();
    let mut notes = Vec::new();
    let mut dropped = 0usize;
    for line in target_text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match classify_node_link(line, prefix) {
            Ok(node) => {
                if is_announcement_node(&node.name, &node.server, node.port) {
                    remember_drop(
                        &mut notes,
                        &mut dropped,
                        format!("「{}」像是公告或占位节点，已跳过。", node.name),
                    );
                } else {
                    nodes.push(node);
                }
            }
            Err(Some(reason)) => remember_drop(&mut notes, &mut dropped, reason),
            Err(None) => {}
        }
    }

    finish_parse(nodes, dropped, notes)
}

pub fn detect_source_type(sub_url: &str, body_text: &str, nodes: &[ProxyNode]) -> String {
    let url = sub_url.to_lowercase();
    if url.contains(":2096")
        || url.contains(":2053")
        || url.contains(":54321")
        || url.contains("/sub/")
        || url.contains("/clash/")
        || url.contains("/xui")
        || url.contains("3x-ui")
    {
        return "3X-UI / X-UI".into();
    }
    if url.contains("v2board")
        || url.contains("/api/v1/client/subscribe")
        || url.contains("sspanel")
        || url.contains("mod_sub")
    {
        return "商业机场 (V2board/SSPanel)".into();
    }
    if url.contains("github.com")
        || url.contains("raw.githubusercontent.com")
        || url.contains("gitlab.com")
    {
        return "GitHub 托管源".into();
    }
    if url.contains("sub?target=") || url.contains("subconverter") {
        return "Subconverter 转换".into();
    }

    let trimmed = body_text.trim();
    if trimmed.starts_with("proxies:")
        || trimmed.contains("proxy-groups:")
        || trimmed.starts_with("port:")
    {
        return "Clash YAML".into();
    }

    if let Some(first) = nodes.first() {
        return format!("{} 节点池", first.node_type.to_uppercase());
    }

    "标准代理订阅".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_info_arithmetic_saturates_instead_of_overflowing() {
        let parsed = parse_user_info("upload=18446744073709551615; download=1; total=18446744073709551615; expire=18446744073709551615")
            .expect("header should parse");
        assert_eq!(parsed["used"], u64::MAX);
        assert_eq!(parsed["expire"], u64::MAX);
    }

    #[tokio::test]
    async fn rejects_private_and_mapped_loopback_dns_targets() {
        for address in ["127.0.0.1", "::1", "::ffff:127.0.0.1"] {
            let url = url::Url::parse(&format!(
                "http://{}/sub",
                if address.contains(':') {
                    format!("[{}]", address)
                } else {
                    address.to_string()
                }
            ))
            .expect("test URL should parse");
            assert!(
                resolve_public_addresses(&url).await.is_err(),
                "{} must be blocked",
                address
            );
        }
    }

    #[tokio::test]
    async fn latency_score_smooths_spikes_and_ignores_renames() {
        let fetcher = SubscriptionFetcher::new();
        let proxy = ProxyNode {
            name: "Airport A · Tokyo".into(),
            node_type: "vless".into(),
            server: "node.example.com".into(),
            port: 443,
            uuid: Some("user-id".into()),
            ..Default::default()
        };
        let duplicates = [proxy.clone(), proxy.clone()];
        assert_eq!(
            fetcher
                .record_samples(&duplicates, [(0, 100), (1, 100)].into_iter())
                .await,
            [None, None]
        );
        let mut renamed = proxy;
        renamed.name = "Airport B · Tokyo".into();
        let scores = fetcher
            .record_samples(&[renamed], [(0, 500)].into_iter())
            .await;
        assert_eq!(scores, [Some(200)]);
    }

    #[tokio::test]
    async fn stale_result_preserves_cached_nodes_and_reports_refresh_error() {
        let fetcher = SubscriptionFetcher::new();
        let cached = FetchResult {
            url: "https://example.com/sub".into(),
            prefix: String::new(),
            nodes: vec![ProxyNode {
                name: "cached-node".into(),
                node_type: "vless".into(),
                server: "127.0.0.1".into(),
                port: 443,
                ..Default::default()
            }],
            user_info: None,
            source_type: "test".into(),
            updated_at: "2026-12-04T00:00:00Z".into(),
            refresh_error: None,
            import_dropped: 0,
            import_notes: Vec::new(),
        };
        fetcher.cache.write().await.insert(
            cached.url.clone(),
            CacheEntry {
                result: cached,
                cached_at: Instant::now(),
            },
        );

        let stale = fetcher
            .stale_or_error(
                "https://example.com/sub",
                "new-prefix",
                "upstream failed".into(),
            )
            .await
            .expect("cached result should be retained");

        assert_eq!(stale.nodes.len(), 1);
        assert_eq!(stale.nodes[0].name, "[new-prefix] cached-node");
        let fresh = fetcher
            .fetch("https://example.com/sub", "other", false)
            .await
            .unwrap();
        assert_eq!(fresh.nodes[0].name, "[other] cached-node");
        assert_eq!(stale.prefix, "new-prefix");
        assert_eq!(stale.refresh_error.as_deref(), Some("upstream failed"));
    }

    #[tokio::test]
    async fn clear_cache_urls_keeps_other_subscription_sources() {
        let fetcher = SubscriptionFetcher::new();
        for url in ["https://a.example/sub", "https://b.example/sub"] {
            fetcher.cache.write().await.insert(
                url.to_string(),
                CacheEntry {
                    result: FetchResult {
                        url: url.into(),
                        prefix: String::new(),
                        nodes: Vec::new(),
                        user_info: None,
                        source_type: "test".into(),
                        updated_at: String::new(),
                        refresh_error: None,
                        import_dropped: 0,
                        import_notes: Vec::new(),
                    },
                    cached_at: Instant::now(),
                },
            );
        }
        fetcher.clear_cache_urls(&["https://a.example/sub"]).await;
        let map = fetcher.cache.read().await;
        assert!(!map.contains_key("https://a.example/sub"));
        assert!(map.contains_key("https://b.example/sub"));
    }

    #[tokio::test]
    async fn test_fetch_direct_vless_node_link() {
        let fetcher = SubscriptionFetcher::new();
        let raw_vless = "vless://5935302c-3d1c-4063-9b90-8b66fbb6d71d@154.36.179.51:443?type=tcp&security=reality&pbk=JNB0fv4NYiJr4etyNEu7S7b_hGdhxbPJz2yo0ALhaTw&fp=chrome&sni=www.cloudflare.com&sid=ee1a1954#%E9%80%90%E7%BB%B4%E4%BA%91JP";
        let res = fetcher
            .fetch(raw_vless, "", false)
            .await
            .expect("Should parse vless node directly");
        assert_eq!(res.nodes.len(), 1);
        assert_eq!(res.nodes[0].name, "逐维云JP");
        assert_eq!(res.nodes[0].server, "154.36.179.51");
        assert_eq!(res.nodes[0].port, 443);
        assert_eq!(res.nodes[0].node_type, "vless");
    }
}
