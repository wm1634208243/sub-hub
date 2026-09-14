use crate::engine::protocol_parser::{decode_base64_flexible, parse_node_link};
use crate::engine::renamer::is_announcement_node;
use crate::models::ProxyNode;
use reqwest::{header::HeaderMap, Client, Url};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{RwLock, Semaphore};

#[derive(Debug, Clone)]
pub struct FetchResult {
    pub url: String,
    pub prefix: String,
    pub nodes: Vec<ProxyNode>,
    pub user_info: Option<serde_json::Value>,
    pub source_type: String,
    pub updated_at: String,
}

#[derive(Clone)]
struct CacheEntry {
    result: FetchResult,
    cached_at: Instant,
    estimated_bytes: usize,
}

pub struct SubscriptionFetcher {
    cache: Arc<RwLock<HashMap<String, CacheEntry>>>,
    outbound_semaphore: Arc<Semaphore>,
}

const MAX_CONCURRENT_OUTBOUND_FETCHES: usize = 16;

fn cache_key(url: &str, prefix: &str) -> String {
    format!("{url}\0{prefix}")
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
            outbound_semaphore: Arc::new(Semaphore::new(MAX_CONCURRENT_OUTBOUND_FETCHES)),
        }
    }

    pub async fn clear_cache(&self, url: Option<&str>) {
        let mut map = self.cache.write().await;
        if let Some(u) = url {
            map.retain(|_, entry| entry.result.url != u);
        } else {
            map.clear();
        }
    }

    pub async fn fetch(
        &self,
        sub_url: &str,
        prefix: &str,
        force_refresh: bool,
    ) -> Result<FetchResult, String> {
        self.fetch_with_cache_ttl(sub_url, prefix, force_refresh, Duration::from_secs(600))
            .await
    }

    pub async fn fetch_with_cache_ttl(
        &self,
        sub_url: &str,
        prefix: &str,
        force_refresh: bool,
        cache_ttl: Duration,
    ) -> Result<FetchResult, String> {
        let url = sub_url.trim();
        if let Err(msg) = crate::security::validate_subscription_url(url) {
            return Err(msg.to_string());
        }

        // Direct single/multiple node links (vless://, vmess://, trojan://, ss://, hy2://, tuic://, Base64)
        if !url.starts_with("http://") && !url.starts_with("https://") {
            let mut nodes = parse_subscription_content(url, prefix);
            if nodes.len() > 5_000 {
                nodes.truncate(5_000);
            }
            if nodes.is_empty() {
                return Err(
                    "无法从输入的链接中解析出有效的代理节点，请检查节点链接格式是否正确".into(),
                );
            }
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
            });
        }

        let key = cache_key(url, prefix);
        if !force_refresh {
            let map = self.cache.read().await;
            if let Some(entry) = map.get(&key) {
                if entry.cached_at.elapsed() < cache_ttl {
                    return Ok(entry.result.clone());
                }
            }
        }

        let (headers, body_bytes) = {
            let _permit = self
                .outbound_semaphore
                .acquire()
                .await
                .map_err(|_| "订阅抓取服务已停止".to_string())?;
            fetch_remote_subscription(url).await?
        };
        let userinfo_header = headers
            .get("subscription-userinfo")
            .or_else(|| headers.get("Subscription-Userinfo"))
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();

        let user_info = parse_user_info(userinfo_header);
        let body_text = String::from_utf8(body_bytes)
            .map_err(|_| "上游订阅响应不是有效的 UTF-8 文本".to_string())?;
        let mut nodes = parse_subscription_content(&body_text, prefix);
        if nodes.len() > 5_000 {
            nodes.truncate(5_000);
        }
        if nodes.is_empty() {
            return Err("上游订阅未包含有效代理节点".to_string());
        }
        let source_type = detect_source_type(url, &body_text, &nodes);

        let result = FetchResult {
            url: url.to_string(),
            prefix: prefix.to_string(),
            nodes,
            user_info,
            source_type,
            updated_at: chrono::Utc::now().to_rfc3339(),
        };

        {
            let mut map = self.cache.write().await;
            const MAX_CACHE_ENTRIES: usize = 256;
            const MAX_CACHE_BYTES: usize = 64 * 1024 * 1024;
            let estimated_bytes = serde_json::to_vec(&result.nodes)
                .map(|bytes| bytes.len())
                .unwrap_or(MAX_CACHE_BYTES);
            let mut total_bytes = map
                .values()
                .map(|entry| entry.estimated_bytes)
                .sum::<usize>();
            if let Some(previous) = map.remove(&key) {
                total_bytes = total_bytes.saturating_sub(previous.estimated_bytes);
            }
            while !map.is_empty()
                && (map.len() >= MAX_CACHE_ENTRIES
                    || total_bytes.saturating_add(estimated_bytes) > MAX_CACHE_BYTES)
            {
                let Some(oldest_key) = map
                    .iter()
                    .min_by_key(|(_, entry)| entry.cached_at)
                    .map(|(key, _)| key.clone())
                else {
                    break;
                };
                if let Some(removed) = map.remove(&oldest_key) {
                    total_bytes = total_bytes.saturating_sub(removed.estimated_bytes);
                }
            }
            if estimated_bytes <= MAX_CACHE_BYTES {
                map.insert(
                    key,
                    CacheEntry {
                        result: result.clone(),
                        cached_at: Instant::now(),
                        estimated_bytes,
                    },
                );
            }
        }

        Ok(result)
    }
}

const MAX_SUBSCRIPTION_BYTES: usize = 10 * 1024 * 1024;

async fn fetch_remote_subscription(url: &str) -> Result<(HeaderMap, Vec<u8>), String> {
    let mut current = Url::parse(url).map_err(|_| "订阅 URL 格式无效".to_string())?;

    for _ in 0..=5 {
        let (host, address) = validate_and_resolve_url(&current).await?;
        let client = Client::builder()
            .timeout(Duration::from_secs(12))
            .connect_timeout(Duration::from_secs(5))
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .user_agent("ClashMeta/v1.18.0 (Clash.Meta; Mihomo; SubHub)")
            .resolve(&host, address)
            .build()
            .map_err(|error| format!("创建安全网络客户端失败: {error}"))?;

        let mut response = client
            .get(current.clone())
            .send()
            .await
            .map_err(|_| "连接上游订阅超时或网络错误".to_string())?;

        if response.status().is_redirection() {
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|value| value.to_str().ok())
                .ok_or_else(|| "上游返回了无效的重定向".to_string())?;
            let redirected = current
                .join(location)
                .map_err(|_| "上游重定向 URL 无效".to_string())?;
            if current.scheme() == "https" && redirected.scheme() != "https" {
                return Err("HTTPS 订阅不允许重定向到明文 HTTP".to_string());
            }
            current = redirected;
            continue;
        }

        if !response.status().is_success() {
            return Err(format!("上游订阅响应错误 (HTTP {})", response.status()));
        }
        if response
            .content_length()
            .is_some_and(|length| length > MAX_SUBSCRIPTION_BYTES as u64)
        {
            return Err("上游订阅正文超过 10 MiB 限制".to_string());
        }

        let headers = response.headers().clone();
        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| "读取订阅响应正文失败".to_string())?
        {
            if body.len().saturating_add(chunk.len()) > MAX_SUBSCRIPTION_BYTES {
                return Err("上游订阅正文超过 10 MiB 限制".to_string());
            }
            body.extend_from_slice(&chunk);
        }
        return Ok((headers, body));
    }

    Err("上游订阅重定向次数超过 5 次".to_string())
}

async fn validate_and_resolve_url(url: &Url) -> Result<(String, SocketAddr), String> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err("仅允许 HTTP 或 HTTPS 订阅 URL".to_string());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("订阅 URL 不允许包含用户名或密码".to_string());
    }

    let host = url
        .host_str()
        .ok_or_else(|| "订阅 URL 缺少主机名".to_string())?
        .to_string();
    let port = url
        .port_or_known_default()
        .ok_or_else(|| "订阅 URL 端口无效".to_string())?;
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), port))
        .await
        .map_err(|error| format!("订阅域名解析失败: {error}"))?
        .collect();
    if addresses.is_empty() {
        return Err("订阅域名未解析到任何地址".to_string());
    }
    if addresses.iter().any(|address| !is_public_ip(address.ip())) {
        return Err("订阅 URL 指向内网、回环或保留地址，已拒绝访问".to_string());
    }

    Ok((host, addresses[0]))
}

pub(crate) async fn resolve_public_socket(host: &str, port: u16) -> Result<SocketAddr, String> {
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host, port))
        .await
        .map_err(|error| format!("节点域名解析失败: {error}"))?
        .collect();
    if addresses.is_empty() || addresses.iter().any(|address| !is_public_ip(address.ip())) {
        return Err("节点指向内网、回环或保留地址".to_string());
    }
    Ok(addresses[0])
}

fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_ipv4(ip),
        IpAddr::V6(ip) => is_public_ipv6(ip),
    }
}

fn is_public_ipv4(ip: Ipv4Addr) -> bool {
    let octets = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_unspecified()
        || ip.is_multicast()
        || octets[0] == 0
        || (octets[0] == 100 && (64..=127).contains(&octets[1]))
        || (octets[0] == 192 && octets[1] == 0 && octets[2] == 0)
        || (octets[0] == 192 && octets[1] == 88 && octets[2] == 99)
        || (octets[0] == 198 && matches!(octets[1], 18 | 19))
        || octets[0] >= 240)
}

fn is_public_ipv6(ip: Ipv6Addr) -> bool {
    let segments = ip.segments();
    if let Some(mapped) = ip.to_ipv4_mapped() {
        return is_public_ipv4(mapped);
    }
    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || segments[..6].iter().all(|segment| *segment == 0)
        || (segments[0] & 0xfe00) == 0xfc00
        || (segments[0] & 0xffc0) == 0xfe80
        || (segments[0] & 0xffc0) == 0xfec0
        || (segments[0] == 0x0064
            && segments[1] == 0xff9b
            && (segments[2] == 0x0001 || segments[2..6].iter().all(|segment| *segment == 0)))
        || (segments[0] == 0x0100 && segments[1] == 0 && segments[2] == 0 && segments[3] == 0)
        || (segments[0] == 0x2001
            && (segments[1] == 0x0db8 || (segments[1] == 0x0002 && segments[2] == 0)))
        || segments[0] == 0x2002
        || (segments[0] == 0x3fff && (segments[1] & 0xf000) == 0))
}

pub fn parse_user_info(header: &str) -> Option<serde_json::Value> {
    if header.trim().is_empty() {
        return None;
    }

    let mut upload: u64 = 0;
    let mut download: u64 = 0;
    let mut total: u64 = 0;
    let mut expire: Option<u64> = None;
    let mut recognized = false;

    for part in header.split(';') {
        if let Some((k, v)) = part.split_once('=') {
            let key = k.trim().to_lowercase();
            let val = v.trim();
            if let Ok(num) = val.parse::<u64>() {
                match key.as_str() {
                    "upload" => {
                        upload = num;
                        recognized = true;
                    }
                    "download" => {
                        download = num;
                        recognized = true;
                    }
                    "total" => {
                        total = num;
                        recognized = true;
                    }
                    "expire" => {
                        expire = num.checked_mul(1000);
                        recognized = true;
                    }
                    _ => {}
                }
            }
        }
    }

    if !recognized {
        return None;
    }

    let used = upload.saturating_add(download);
    let remaining = total.saturating_sub(used);
    let percent_used = if total > 0 {
        (((used as f64 / total as f64) * 100.0).round() as u32).min(100)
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

pub fn parse_subscription_content(content: &str, prefix: &str) -> Vec<ProxyNode> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return vec![];
    }

    // 1. Try parse as Sing-Box JSON
    let singbox_nodes = parse_singbox_json(trimmed, prefix);
    if !singbox_nodes.is_empty() {
        return singbox_nodes;
    }

    // 2. Try parse as Clash YAML
    if trimmed.contains("proxies:")
        || trimmed.starts_with("port:")
        || trimmed.starts_with("mixed-port:")
    {
        if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(trimmed) {
            if let Some(proxies_arr) = val.get("proxies").and_then(|p| p.as_sequence()) {
                let mut nodes = Vec::new();
                for item in proxies_arr {
                    if let Ok(mut node) = serde_yaml::from_value::<ProxyNode>(item.clone()) {
                        if !is_announcement_node(&node.name, &node.server, node.port) {
                            if !prefix.is_empty() {
                                node.name = format!("[{}] {}", prefix, node.name);
                            }
                            if is_sane_proxy_node(&node) {
                                nodes.push(node);
                            }
                        }
                    }
                }
                for n in &mut nodes {
                    n.extra.remove("name");
                }
                if !nodes.is_empty() {
                    return nodes;
                }
            }
        }
    }

    // 3. Try Base64 decoding
    let mut target_text = trimmed.to_string();
    if let Some(decoded) = decode_base64_flexible(trimmed) {
        if let Ok(decoded_str) = String::from_utf8(decoded) {
            if decoded_str.contains("://") || decoded_str.contains("vmess://") {
                target_text = decoded_str;
            }
        }
    }

    let mut nodes = Vec::new();
    for line in target_text.lines() {
        let l = line.trim();
        if !l.is_empty() {
            if let Some(node) = parse_node_link(l, prefix) {
                if !is_announcement_node(&node.name, &node.server, node.port)
                    && is_sane_proxy_node(&node)
                {
                    nodes.push(node);
                }
            }
        }
    }

    for n in &mut nodes {
        n.extra.remove("name");
    }

    nodes
}

fn parse_singbox_json(content: &str, prefix: &str) -> Vec<ProxyNode> {
    let Ok(root) = serde_json::from_str::<serde_json::Value>(content) else {
        return Vec::new();
    };
    let Some(outbounds) = root.get("outbounds").and_then(|value| value.as_array()) else {
        return Vec::new();
    };

    outbounds
        .iter()
        .filter_map(|outbound| parse_singbox_outbound(outbound, prefix))
        .filter(|node| {
            !is_announcement_node(&node.name, &node.server, node.port) && is_sane_proxy_node(node)
        })
        .take(5_000)
        .collect()
}

fn parse_singbox_outbound(value: &serde_json::Value, prefix: &str) -> Option<ProxyNode> {
    let outbound_type = value.get("type")?.as_str()?.to_ascii_lowercase();
    let node_type = match outbound_type.as_str() {
        "vless" | "vmess" | "trojan" | "tuic" => outbound_type,
        "shadowsocks" | "ss" => "ss".to_string(),
        "hysteria2" | "hy2" => "hysteria2".to_string(),
        _ => return None,
    };
    let raw_name = value
        .get("tag")
        .and_then(|item| item.as_str())
        .unwrap_or("Node");
    let name = if prefix.is_empty() {
        raw_name.to_string()
    } else {
        format!("[{prefix}] {raw_name}")
    };
    let raw_server = value.get("server")?.as_str()?.trim();
    let server = raw_server
        .strip_prefix('[')
        .and_then(|server| server.strip_suffix(']'))
        .unwrap_or(raw_server)
        .to_string();
    let parse_port = |port_value: &serde_json::Value| {
        port_value.as_u64().or_else(|| {
            let value = port_value.as_str()?.trim();
            value
                .parse::<u64>()
                .ok()
                .or_else(|| value.split([':', '-']).next()?.parse::<u64>().ok())
        })
    };
    let server_ports = value.get("server_ports").and_then(|item| item.as_array());
    let port_number = value
        .get("server_port")
        .and_then(parse_port)
        .or_else(|| server_ports?.first().and_then(parse_port))?;
    let port = u16::try_from(port_number).ok()?;

    let mut node = ProxyNode {
        name,
        node_type,
        server,
        port,
        uuid: value
            .get("uuid")
            .and_then(|item| item.as_str())
            .map(str::to_string),
        password: value
            .get("password")
            .and_then(|item| item.as_str())
            .map(str::to_string),
        flow: value
            .get("flow")
            .and_then(|item| item.as_str())
            .map(str::to_string),
        raw_name: Some(raw_name.to_string()),
        ..Default::default()
    };
    if let Some(ports) = server_ports {
        let ports = ports
            .iter()
            .filter_map(|port| {
                port.as_str()
                    .map(str::to_string)
                    .or_else(|| port.as_u64().map(|port| port.to_string()))
            })
            .collect::<Vec<_>>()
            .join(",");
        if !ports.is_empty() {
            node.extra.insert("ports".into(), serde_json::json!(ports));
        }
    }

    match node.node_type.as_str() {
        "vless" => node.cipher = Some("none".into()),
        "vmess" => {
            node.cipher = value
                .get("security")
                .and_then(|item| item.as_str())
                .map(str::to_string)
                .or_else(|| Some("auto".into()));
            node.alter_id = value
                .get("alter_id")
                .and_then(|item| item.as_u64())
                .and_then(|number| u32::try_from(number).ok());
        }
        "ss" => {
            node.cipher = value
                .get("method")
                .and_then(|item| item.as_str())
                .map(str::to_string);
            if let Some(plugin) = value.get("plugin").and_then(|item| item.as_str()) {
                node.extra
                    .insert("plugin".into(), serde_json::json!(plugin));
            }
            if let Some(options) = value.get("plugin_opts").and_then(|item| item.as_str()) {
                let options = options
                    .split(';')
                    .filter(|option| !option.is_empty())
                    .map(|option| option.split_once('=').unwrap_or((option, "true")))
                    .map(|(key, value)| (key.to_string(), serde_json::json!(value)))
                    .collect::<serde_json::Map<_, _>>();
                if !options.is_empty() {
                    node.extra
                        .insert("plugin-opts".into(), serde_json::Value::Object(options));
                }
            }
        }
        "hysteria2" => {
            node.auth = node.password.clone();
            for (source, target) in [
                ("hop_interval", "hop-interval"),
                ("up_mbps", "up"),
                ("down_mbps", "down"),
            ] {
                if let Some(item) = value.get(source) {
                    let item = item
                        .as_str()
                        .map(str::to_string)
                        .or_else(|| item.as_u64().map(|number| number.to_string()));
                    if let Some(item) = item {
                        node.extra.insert(target.into(), serde_json::json!(item));
                    }
                }
            }
            if let Some(obfs) = value.get("obfs").and_then(|item| item.as_object()) {
                if let Some(kind) = obfs.get("type").and_then(|item| item.as_str()) {
                    node.extra.insert("obfs".into(), serde_json::json!(kind));
                }
                if let Some(password) = obfs.get("password").and_then(|item| item.as_str()) {
                    node.extra
                        .insert("obfs-password".into(), serde_json::json!(password));
                }
            }
        }
        "tuic" => {
            for (source, target) in [
                ("congestion_control", "congestion-controller"),
                ("udp_relay_mode", "udp-relay-mode"),
                ("heartbeat", "heartbeat-interval"),
                ("zero_rtt_handshake", "reduce-rtt"),
                ("udp_over_stream", "udp-over-stream"),
            ] {
                if let Some(item) = value.get(source) {
                    node.extra.insert(target.into(), item.clone());
                }
            }
        }
        _ => {}
    }

    if let Some(tls) = value.get("tls").and_then(|item| item.as_object()) {
        node.tls = Some(
            tls.get("enabled")
                .and_then(|item| item.as_bool())
                .unwrap_or(false),
        );
        node.servername = tls
            .get("server_name")
            .and_then(|item| item.as_str())
            .map(str::to_string);
        node.sni = node.servername.clone();
        node.skip_cert_verify = tls.get("insecure").and_then(|item| item.as_bool());
        node.insecure = node.skip_cert_verify;
        node.alpn = tls
            .get("alpn")
            .and_then(|item| item.as_array())
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_string))
                    .collect()
            });
        node.client_fingerprint = tls
            .get("utls")
            .and_then(|item| item.get("fingerprint"))
            .and_then(|item| item.as_str())
            .map(str::to_string);
        if let Some(reality) = tls.get("reality").and_then(|item| item.as_object()) {
            let mut options = serde_json::Map::new();
            if let Some(key) = reality.get("public_key").and_then(|item| item.as_str()) {
                options.insert("public-key".into(), serde_json::json!(key));
            }
            if let Some(id) = reality.get("short_id").and_then(|item| item.as_str()) {
                options.insert("short-id".into(), serde_json::json!(id));
            }
            if !options.is_empty() {
                node.reality_opts = Some(serde_json::Value::Object(options));
            }
        }
    }

    if let Some(transport) = value.get("transport").and_then(|item| item.as_object()) {
        match transport.get("type").and_then(|item| item.as_str()) {
            Some("ws") => {
                node.network = Some("ws".into());
                let mut options = serde_json::Map::new();
                if let Some(path) = transport.get("path") {
                    options.insert("path".into(), path.clone());
                }
                if let Some(headers) = transport.get("headers") {
                    options.insert("headers".into(), headers.clone());
                }
                node.ws_opts = Some(serde_json::Value::Object(options));
            }
            Some("grpc") => {
                node.network = Some("grpc".into());
                let mut options = serde_json::Map::new();
                if let Some(service_name) = transport.get("service_name") {
                    options.insert("grpc-service-name".into(), service_name.clone());
                }
                node.grpc_opts = Some(serde_json::Value::Object(options));
            }
            Some(network) => node.network = Some(network.to_string()),
            None => {}
        }
    }

    Some(node)
}

fn json_metadata_is_sane(value: &serde_json::Value, depth: usize) -> bool {
    if depth > 8 {
        return false;
    }
    match value {
        serde_json::Value::String(value) => {
            value.len() <= 8_192 && !value.chars().any(char::is_control)
        }
        serde_json::Value::Array(values) => {
            values.len() <= 128
                && values
                    .iter()
                    .all(|value| json_metadata_is_sane(value, depth + 1))
        }
        serde_json::Value::Object(values) => {
            values.len() <= 128
                && values.iter().all(|(key, value)| {
                    key.len() <= 256
                        && !key.chars().any(char::is_control)
                        && json_metadata_is_sane(value, depth + 1)
                })
        }
        _ => true,
    }
}

fn is_sane_proxy_node(node: &ProxyNode) -> bool {
    let optional_text_is_sane = |value: &Option<String>| {
        value
            .as_ref()
            .is_none_or(|value| value.len() <= 8_192 && !value.chars().any(char::is_control))
    };
    let credentials_are_valid = match node.node_type.to_ascii_lowercase().as_str() {
        "vless" | "vmess" => node.uuid.as_ref().is_some_and(|value| !value.is_empty()),
        "trojan" => node
            .password
            .as_ref()
            .is_some_and(|value| !value.is_empty()),
        "ss" | "shadowsocks" => {
            node.password
                .as_ref()
                .is_some_and(|value| !value.is_empty())
                && node.cipher.as_ref().is_some_and(|value| !value.is_empty())
        }
        "hysteria2" | "hy2" => node
            .auth
            .as_ref()
            .or(node.password.as_ref())
            .is_some_and(|value| !value.is_empty()),
        "tuic" => {
            node.uuid.as_ref().is_some_and(|value| !value.is_empty())
                && node
                    .password
                    .as_ref()
                    .is_some_and(|value| !value.is_empty())
        }
        _ => false,
    };

    credentials_are_valid
        && !node.name.trim().is_empty()
        && node.name.len() <= 2_048
        && !node.name.chars().any(char::is_control)
        && !node.server.trim().is_empty()
        && node.server == node.server.trim()
        && node.server.len() <= 253
        && !node.server.chars().any(char::is_control)
        && node.port != 0
        && !node.node_type.trim().is_empty()
        && node.node_type.len() <= 32
        && node
            .node_type
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
        && [
            &node.uuid,
            &node.password,
            &node.cipher,
            &node.network,
            &node.servername,
            &node.sni,
            &node.client_fingerprint,
            &node.auth,
            &node.flow,
        ]
        .into_iter()
        .all(optional_text_is_sane)
        && node.alpn.as_ref().is_none_or(|values| {
            values.len() <= 32
                && values.iter().all(|value| {
                    !value.is_empty()
                        && value == value.trim()
                        && value.len() <= 256
                        && !value.chars().any(char::is_control)
                })
        })
        && [
            &node.ws_opts,
            &node.grpc_opts,
            &node.reality_opts,
            &node.h2_opts,
            &node.http_opts,
        ]
        .into_iter()
        .flatten()
        .all(|value| json_metadata_is_sane(value, 0))
        && node.extra.len() <= 128
        && node.extra.iter().all(|(key, value)| {
            key.len() <= 256
                && !key.chars().any(char::is_control)
                && json_metadata_is_sane(value, 0)
        })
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

    #[test]
    fn parses_singbox_outbounds_and_ignores_internal_outbounds() {
        let input = serde_json::json!({
            "outbounds": [
                {
                    "type": "vless",
                    "tag": "edge",
                    "server": "2606:4700:4700::1111",
                    "server_port": 443,
                    "uuid": "123e4567-e89b-12d3-a456-426614174000",
                    "flow": "xtls-rprx-vision",
                    "tls": {
                        "enabled": true,
                        "server_name": "example.com",
                        "utls": { "enabled": true, "fingerprint": "chrome" },
                        "reality": { "enabled": true, "public_key": "key", "short_id": "id" }
                    },
                    "transport": { "type": "grpc", "service_name": "service" }
                },
                { "type": "selector", "tag": "select", "outbounds": ["edge"] },
                { "type": "direct", "tag": "direct" }
            ]
        });

        let nodes = parse_subscription_content(&input.to_string(), "work");
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].name, "[work] edge");
        assert_eq!(nodes[0].network.as_deref(), Some("grpc"));
        assert_eq!(nodes[0].flow.as_deref(), Some("xtls-rprx-vision"));
        assert_eq!(
            nodes[0]
                .reality_opts
                .as_ref()
                .and_then(|item| item.get("public-key"))
                .and_then(|item| item.as_str()),
            Some("key")
        );
    }

    #[test]
    fn parses_current_singbox_hysteria2_and_tuic_fields() {
        let input = serde_json::json!({
            "outbounds": [
                {
                    "type": "hysteria2",
                    "tag": "hy2",
                    "server": "hy2.example.net",
                    "server_ports": ["20000:30000"],
                    "password": "secret",
                    "hop_interval": "30s",
                    "up_mbps": 100,
                    "down_mbps": 200,
                    "obfs": { "type": "salamander", "password": "obfs-secret" },
                    "tls": { "enabled": true, "server_name": "example.com" }
                },
                {
                    "type": "tuic",
                    "tag": "tuic",
                    "server": "example.net",
                    "server_port": 443,
                    "uuid": "123e4567-e89b-12d3-a456-426614174000",
                    "password": "secret",
                    "congestion_control": "bbr",
                    "heartbeat": "10s",
                    "zero_rtt_handshake": true,
                    "tls": { "enabled": true, "server_name": "example.net" }
                }
            ]
        });

        let nodes = parse_subscription_content(&input.to_string(), "");
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].port, 20_000);
        assert_eq!(nodes[0].extra["ports"], "20000:30000");
        assert_eq!(nodes[0].extra["obfs"], "salamander");
        assert_eq!(nodes[0].extra["down"], "200");
        assert_eq!(nodes[1].extra["congestion-controller"], "bbr");
        assert_eq!(nodes[1].extra["reduce-rtt"], true);
    }

    #[test]
    fn rejects_nodes_without_protocol_credentials() {
        let clash =
            "proxies:\n  - name: invalid\n    type: vless\n    server: 1.1.1.1\n    port: 443\n";
        assert!(parse_subscription_content(clash, "").is_empty());

        let injected = "proxies:\n  - name: injected\n    type: ss\n    server: 1.1.1.1\n    port: 8388\n    cipher: aes-256-gcm\n    password: \"secret\\ninjected\"\n";
        assert!(parse_subscription_content(injected, "").is_empty());

        let padded_server = "proxies:\n  - name: padded\n    type: vless\n    server: \" edge.example.net \"\n    port: 443\n    uuid: 123e4567-e89b-12d3-a456-426614174000\n";
        assert!(parse_subscription_content(padded_server, "").is_empty());
    }

    #[test]
    fn blocks_non_public_network_ranges() {
        for address in [
            "127.0.0.1",
            "10.0.0.1",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "::1",
            "fc00::1",
            "fe80::1",
            "fec0::1",
            "::192.168.1.1",
            "64:ff9b::c0a8:1",
            "64:ff9b:1::c0a8:1",
            "100::1",
            "2001:2::1",
            "2002:c0a8:0101::1",
            "3fff::1",
        ] {
            assert!(
                !is_public_ip(address.parse().unwrap()),
                "{address} must be blocked"
            );
        }
        assert!(is_public_ip("1.1.1.1".parse().unwrap()));
        assert!(is_public_ip("2606:4700:4700::1111".parse().unwrap()));
    }

    #[test]
    fn cache_key_isolates_node_prefixes() {
        let url = "https://example.com/subscription";
        assert_ne!(cache_key(url, "family"), cache_key(url, "work"));
    }

    #[test]
    fn user_info_arithmetic_does_not_overflow() {
        let parsed = parse_user_info(
            "upload=18446744073709551615; download=18446744073709551615; total=1; expire=18446744073709551615",
        )
        .unwrap();
        assert_eq!(
            parsed.get("used").and_then(|value| value.as_u64()),
            Some(u64::MAX)
        );
        assert_eq!(
            parsed.get("percentUsed").and_then(|value| value.as_u64()),
            Some(100)
        );
        assert_eq!(parsed.get("expire"), Some(&serde_json::Value::Null));
        assert!(parse_user_info("foo=1; note=unknown").is_none());
    }
}
