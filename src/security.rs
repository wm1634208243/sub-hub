use axum::{
    extract::Request,
    http::{header, HeaderMap, HeaderValue, Method},
    middleware::Next,
    response::Response,
};
use lazy_static::lazy_static;
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tower_http::cors::{AllowOrigin, CorsLayer};

lazy_static! {
    // Pre-computed bcrypt hash of "dummy_timing_protection_secret_salt" to equalize execution time on invalid usernames
    pub static ref DUMMY_BCRYPT_HASH: &'static str = "$2a$10$w8.mCkWpM9oDqjV3bH1tSuO8oW1/lFkR3G1eK5rY7uI9oP2aScD5e";
}

// ── Rate Limiter Engine ────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
struct RateEntry {
    attempts: u32,
    window_start: Instant,
    locked_until: Option<Instant>,
}

#[derive(Clone, Default)]
pub struct RateLimiter {
    entries: Arc<RwLock<HashMap<String, RateEntry>>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            entries: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Check if the given key is currently locked. Returns Err(remaining_duration) if locked.
    pub async fn check(&self, key: &str) -> Result<(), Duration> {
        let map = self.entries.read().await;
        if let Some(entry) = map.get(key) {
            if let Some(locked_until) = entry.locked_until {
                let now = Instant::now();
                if now < locked_until {
                    return Err(locked_until - now);
                }
            }
        }
        Ok(())
    }

    /// Record a failed attempt. If attempts exceed max_attempts within window, locks for lock_duration.
    pub async fn check_and_record(
        &self,
        key: &str,
        max_attempts: u32,
        window: Duration,
        lock_duration: Duration,
    ) -> Result<(), Duration> {
        self.check(key).await?;
        match self
            .record_failure(key, max_attempts, window, lock_duration)
            .await
        {
            Some(duration) => Err(duration),
            None => Ok(()),
        }
    }

    pub async fn record_failure(
        &self,
        key: &str,
        max_attempts: u32,
        window: Duration,
        lock_duration: Duration,
    ) -> Option<Duration> {
        let mut map = self.entries.write().await;
        let now = Instant::now();
        let entry = map.entry(key.to_string()).or_insert(RateEntry {
            attempts: 0,
            window_start: now,
            locked_until: None,
        });

        // Reset window if expired and not locked
        if entry.locked_until.is_none() && now.duration_since(entry.window_start) > window {
            entry.attempts = 0;
            entry.window_start = now;
        }

        entry.attempts += 1;

        if entry.attempts >= max_attempts {
            let lock_until = now + lock_duration;
            entry.locked_until = Some(lock_until);
            return Some(lock_duration);
        }

        None
    }

    /// Count a request inside a window and lock the key once `max_attempts` is exceeded.
    pub async fn hit(
        &self,
        key: &str,
        max_attempts: u32,
        window: Duration,
        lock_duration: Duration,
    ) -> Result<(), Duration> {
        let mut map = self.entries.write().await;
        let now = Instant::now();
        let entry = map.entry(key.to_string()).or_insert(RateEntry {
            attempts: 0,
            window_start: now,
            locked_until: None,
        });

        if let Some(locked_until) = entry.locked_until {
            if now < locked_until {
                return Err(locked_until - now);
            }
            entry.locked_until = None;
            entry.attempts = 0;
            entry.window_start = now;
        }

        if now.duration_since(entry.window_start) > window {
            entry.attempts = 0;
            entry.window_start = now;
        }

        entry.attempts += 1;
        if entry.attempts > max_attempts {
            entry.locked_until = Some(now + lock_duration);
            entry.attempts = max_attempts;
            return Err(lock_duration);
        }
        Ok(())
    }

    /// Clear failed attempts upon successful authentication
    pub async fn record_success(&self, key: &str) {
        let mut map = self.entries.write().await;
        map.remove(key);
    }

    /// Periodic cleanup of expired entries to prevent memory leak
    pub async fn cleanup(&self) {
        let mut map = self.entries.write().await;
        let now = Instant::now();
        map.retain(|_, entry| {
            if let Some(locked) = entry.locked_until {
                now < locked
            } else {
                now.duration_since(entry.window_start) < Duration::from_secs(3600)
            }
        });
    }
}

// ── Timing Attack Mitigation ──────────────────────────────────────────────────

/// Execute a dummy bcrypt verification to equalize response timing when a username does not exist
pub fn dummy_bcrypt_verify(password: &str) {
    let _ = bcrypt::verify(password, *DUMMY_BCRYPT_HASH);
}

// ── Input & Path Validation ───────────────────────────────────────────────────

/// Validate username against path traversal, control characters, and injection
pub fn validate_username(username: &str) -> Result<(), &'static str> {
    let uname = username.trim();
    if uname.is_empty() {
        return Err("用户名不能为空");
    }
    if uname.len() > 64 {
        return Err("用户名长度不能超过 64 个字符");
    }
    if uname.contains('/') || uname.contains('\\') || uname.contains("..") || uname.contains('\0') {
        return Err("用户名包含非法路径字符");
    }
    if !uname
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '-' || c == '@' || c == '.')
    {
        return Err("用户名仅支持字母、数字、下划线与中划线");
    }
    Ok(())
}

pub fn is_private_or_loopback_ip(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(ipv4) => {
            ipv4.is_loopback()
                || ipv4.is_unspecified()
                || ipv4.is_private()
                || ipv4.is_link_local()
                || ipv4.is_broadcast()
                || ipv4.is_multicast()
                || (ipv4.octets()[0] == 192 && ipv4.octets()[1] == 0 && ipv4.octets()[2] == 0)
                || (ipv4.octets()[0] == 198 && ipv4.octets()[1] == 51 && ipv4.octets()[2] == 100)
                || (ipv4.octets()[0] == 203 && ipv4.octets()[1] == 0 && ipv4.octets()[2] == 113)
                || (ipv4.octets()[0] == 240)
                || (ipv4.octets()[0] == 169 && ipv4.octets()[1] == 254) // Cloud metadata (AWS, GCP, Azure, etc.)
                || (ipv4.octets()[0] == 100 && (ipv4.octets()[1] & 0xC0) == 64) // Shared CGNAT (RFC 6598)
                || (ipv4.octets()[0] == 198 && (ipv4.octets()[1] == 18 || ipv4.octets()[1] == 19)) // Benchmark
                || ipv4.octets()[0] == 0 // Current network
        }
        IpAddr::V6(ipv6) => {
            ipv6.to_ipv4().map(|mapped| is_private_or_loopback_ip(&IpAddr::V4(mapped))).unwrap_or(false)
                || ipv6.is_loopback()
                || ipv6.is_unspecified()
                || ipv6.is_multicast()
                // Unique local address fc00::/7
                || (ipv6.segments()[0] & 0xfe00) == 0xfc00
                // Link-local address fe80::/10
                || (ipv6.segments()[0] & 0xffc0) == 0xfe80
        }
    }
}

pub fn is_ssrf_forbidden_host(host: &str) -> bool {
    let h = host.trim().to_lowercase();
    if h == "localhost"
        || h.ends_with(".localhost")
        || h.ends_with(".local")
        || h.ends_with(".internal")
    {
        return true;
    }
    // Remove brackets for IPv6
    let clean_host = h.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = clean_host.parse::<IpAddr>() {
        return is_private_or_loopback_ip(&ip);
    }
    false
}

/// Validate subscription URL or raw node links
pub fn validate_subscription_url(url: &str) -> Result<(), &'static str> {
    let u = url.trim();
    if u.is_empty() {
        return Err("订阅链接或节点内容不能为空");
    }
    if u.starts_with("http://") || u.starts_with("https://") {
        if u.len() > 65536 {
            return Err("订阅链接长度超出安全限制");
        }
        let parsed = url::Url::parse(u).map_err(|_| "订阅链接 URL 格式无效")?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err("订阅链接仅支持 HTTP 或 HTTPS");
        }
        let host_str = parsed.host_str().ok_or("订阅链接缺少有效主机名")?;
        if is_ssrf_forbidden_host(host_str) {
            return Err("禁止抓取本地回环、内网私有地址或元数据服务 (SSRF 安全拦截)");
        }
        return Ok(());
    }
    if u.starts_with("vless://")
        || u.starts_with("vmess://")
        || u.starts_with("trojan://")
        || u.starts_with("ss://")
        || u.starts_with("hysteria2://")
        || u.starts_with("hy2://")
        || u.starts_with("tuic://")
        || u.starts_with("socks5://")
    {
        if u.len() > 65536 {
            return Err("订阅链接长度超出安全限制");
        }
        return Ok(());
    }
    // Also allow multi-line node links or raw base64 content
    if u.lines().any(|l| l.trim().contains("://")) || u.len() > 20 {
        if u.len() > 65536 {
            return Err("节点内容长度超出安全限制");
        }
        return Ok(());
    }
    Err("请输入有效的 HTTP/HTTPS 订阅链接或单节点链接 (vless://, vmess://, trojan://, ss:// 等)")
}

// ── Client IP ─────────────────────────────────────────────────────────────────
//
// Proxy headers are ignored unless SUBHUB_TRUST_PROXY is enabled AND the TCP
// peer belongs to SUBHUB_TRUSTED_PROXIES. The default is off, so a client
// cannot bypass login or token rate limits by forging X-Forwarded-For.

#[derive(Clone, Debug)]
enum CidrKind {
    V4 { network: u32, prefix: u8 },
    V6 { network: u128, prefix: u8 },
}

#[derive(Clone, Debug)]
pub struct Cidr {
    kind: CidrKind,
}

impl Cidr {
    pub fn contains(&self, ip: IpAddr) -> bool {
        match (&self.kind, ip) {
            (CidrKind::V4 { network, prefix }, IpAddr::V4(ipv4)) => {
                let mask = ipv4_mask(*prefix);
                (u32::from(ipv4) & mask) == *network
            }
            (CidrKind::V6 { network, prefix }, IpAddr::V6(ipv6)) => {
                let mask = ipv6_mask(*prefix);
                (u128::from(ipv6) & mask) == *network
            }
            _ => false,
        }
    }
}

impl std::fmt::Display for Cidr {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            CidrKind::V4 { network, prefix } => {
                write!(formatter, "{}/{}", Ipv4Addr::from(network), prefix)
            }
            CidrKind::V6 { network, prefix } => {
                write!(formatter, "{}/{}", IpAddr::V6(network.into()), prefix)
            }
        }
    }
}

fn ipv4_mask(prefix: u8) -> u32 {
    if prefix == 0 {
        0
    } else {
        u32::MAX << (32 - prefix)
    }
}

fn ipv6_mask(prefix: u8) -> u128 {
    if prefix == 0 {
        0
    } else {
        u128::MAX << (128 - prefix)
    }
}

pub fn parse_cidr(raw: &str) -> Option<Cidr> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    let (addr_str, prefix) = match raw.split_once('/') {
        Some((addr, prefix)) => {
            let prefix = prefix.parse::<u8>().ok()?;
            (addr, Some(prefix))
        }
        None => (raw, None),
    };
    match addr_str.parse::<IpAddr>().ok()? {
        IpAddr::V4(ipv4) => {
            let prefix = prefix.unwrap_or(32);
            if prefix > 32 {
                return None;
            }
            let mask = ipv4_mask(prefix);
            Some(Cidr {
                kind: CidrKind::V4 {
                    network: u32::from(ipv4) & mask,
                    prefix,
                },
            })
        }
        IpAddr::V6(ipv6) => {
            let prefix = prefix.unwrap_or(128);
            if prefix > 128 {
                return None;
            }
            let mask = ipv6_mask(prefix);
            Some(Cidr {
                kind: CidrKind::V6 {
                    network: u128::from(ipv6) & mask,
                    prefix,
                },
            })
        }
    }
}

pub fn parse_trust_proxy_flag(value: Option<&str>) -> bool {
    matches!(
        value
            .map(|item| item.trim().to_ascii_lowercase())
            .as_deref(),
        Some("1") | Some("true") | Some("yes") | Some("on")
    )
}

pub fn parse_trusted_proxy_list(raw: &str) -> Vec<Cidr> {
    raw.split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter_map(parse_cidr)
        .collect()
}

fn loopback_proxies() -> Vec<Cidr> {
    vec![
        parse_cidr("127.0.0.0/8").expect("loopback v4"),
        parse_cidr("::1/128").expect("loopback v6"),
    ]
}

#[derive(Clone, Debug)]
pub struct ClientIpPolicy {
    pub trust_proxy: bool,
    pub trusted: Vec<Cidr>,
}

impl ClientIpPolicy {
    pub fn deny_proxies() -> Self {
        Self {
            trust_proxy: false,
            trusted: Vec::new(),
        }
    }

    pub fn from_env() -> Self {
        let trust_proxy =
            parse_trust_proxy_flag(std::env::var("SUBHUB_TRUST_PROXY").ok().as_deref());
        let trusted = if trust_proxy {
            match std::env::var("SUBHUB_TRUSTED_PROXIES") {
                Ok(raw) if !raw.trim().is_empty() => {
                    let parsed = parse_trusted_proxy_list(&raw);
                    if parsed.is_empty() {
                        tracing::warn!("SUBHUB_TRUSTED_PROXIES 无法解析，回退为仅信任本机回环地址");
                        loopback_proxies()
                    } else {
                        parsed
                    }
                }
                _ => loopback_proxies(),
            }
        } else {
            Vec::new()
        };
        Self {
            trust_proxy,
            trusted,
        }
    }

    pub fn ip_is_trusted(&self, ip: IpAddr) -> bool {
        self.trusted.iter().any(|cidr| cidr.contains(ip))
    }

    pub fn summary(&self) -> String {
        if !self.trust_proxy {
            return "off".to_string();
        }
        if self.trusted.is_empty() {
            return "on (no trusted peers)".to_string();
        }
        self.trusted
            .iter()
            .map(|cidr| cidr.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn parse_ip_token(raw: &str) -> Option<IpAddr> {
    let token = raw.trim().trim_matches('"').trim();
    if token.is_empty() || token.len() > 128 {
        return None;
    }
    if let Ok(ip) = token.parse::<IpAddr>() {
        return Some(ip);
    }
    if let Ok(addr) = token.parse::<SocketAddr>() {
        return Some(addr.ip());
    }
    token
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<IpAddr>()
        .ok()
}

fn client_from_forwarded_for(value: &str, policy: &ClientIpPolicy) -> Option<IpAddr> {
    let ips: Vec<IpAddr> = value.split(',').filter_map(parse_ip_token).collect();
    for ip in ips.iter().rev() {
        if !policy.ip_is_trusted(*ip) {
            return Some(*ip);
        }
    }
    None
}

fn single_header_client_ip(headers: &HeaderMap) -> Option<IpAddr> {
    for name in ["cf-connecting-ip", "true-client-ip", "x-real-ip"] {
        if let Some(value) = headers.get(name).and_then(|header| header.to_str().ok()) {
            let first = value.split(',').next().unwrap_or(value);
            if let Some(ip) = parse_ip_token(first) {
                return Some(ip);
            }
        }
    }
    None
}

/// Resolve the client address used for rate limits and audit logs.
///
/// `peer` is the TCP connection address. Forwarding headers are consulted only
/// when the policy is enabled and that peer is inside a trusted proxy range.
pub fn extract_client_ip(
    peer: Option<IpAddr>,
    headers: &HeaderMap,
    policy: &ClientIpPolicy,
) -> String {
    let peer_is_trusted = peer.map(|ip| policy.ip_is_trusted(ip)).unwrap_or(false);
    if policy.trust_proxy && peer_is_trusted {
        if let Some(forwarded) = headers
            .get("x-forwarded-for")
            .and_then(|value| value.to_str().ok())
        {
            if let Some(ip) = client_from_forwarded_for(forwarded, policy) {
                return ip.to_string();
            }
        } else if let Some(ip) = single_header_client_ip(headers) {
            return ip.to_string();
        }
    }
    match peer {
        Some(ip) => ip.to_string(),
        None => "unknown".to_string(),
    }
}

pub fn parse_cors_origins(raw: Option<&str>) -> Vec<String> {
    let Some(raw) = raw else {
        return Vec::new();
    };
    raw.split(',')
        .filter_map(|item| normalize_http_origin(item.trim()))
        .collect()
}

pub fn normalize_http_origin(raw: &str) -> Option<String> {
    if raw.is_empty() {
        return None;
    }
    let url = url::Url::parse(raw).ok()?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return None;
    }
    if !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    let host = url.host_str()?;
    match url.port() {
        Some(port) => Some(format!("{}://{}:{}", url.scheme(), host, port)),
        None => Some(format!("{}://{}", url.scheme(), host)),
    }
}

fn split_host_header(host_header: &str) -> Option<(&str, Option<u16>)> {
    let host_header = host_header.trim();
    if let Some(rest) = host_header.strip_prefix('[') {
        let (name, port) = rest.split_once(']')?;
        if name.is_empty() {
            return None;
        }
        let port = match port.strip_prefix(':') {
            Some(value) if !value.is_empty() => Some(value.parse().ok()?),
            Some(_) => return None,
            None if port.is_empty() => None,
            None => return None,
        };
        return Some((name, port));
    }
    if let Some((name, port)) = host_header.rsplit_once(':') {
        if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) && !name.contains(':') {
            return Some((name, Some(port.parse().ok()?)));
        }
    }
    if host_header.is_empty() {
        None
    } else {
        Some((host_header, None))
    }
}

pub fn origin_matches_request_host(origin: &str, host_header: &str) -> bool {
    let Ok(url) = url::Url::parse(origin) else {
        return false;
    };
    if url.scheme() != "http" && url.scheme() != "https" {
        return false;
    }
    let Some(origin_host) = url.host_str() else {
        return false;
    };
    let Some((host_name, host_port)) = split_host_header(host_header) else {
        return false;
    };
    if !host_name.eq_ignore_ascii_case(origin_host) {
        return false;
    }
    let origin_port = url.port_or_known_default();
    match (origin_port, host_port) {
        (Some(left), Some(right)) => left == right,
        (Some(port), None) => matches!(port, 80 | 443),
        _ => false,
    }
}

pub fn origin_is_allowed(
    origin: &str,
    host_header: Option<&str>,
    extra_origins: &[String],
) -> bool {
    if origin.is_empty() || origin == "null" {
        return false;
    }
    let Some(normalized) = normalize_http_origin(origin) else {
        return false;
    };
    if extra_origins
        .iter()
        .any(|allowed| allowed.eq_ignore_ascii_case(&normalized))
    {
        return true;
    }
    host_header
        .map(|host| origin_matches_request_host(origin, host))
        .unwrap_or(false)
}

pub fn build_panel_cors(extra_origins: Vec<String>) -> CorsLayer {
    CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(move |origin, parts| {
            let host = parts
                .headers
                .get(header::HOST)
                .and_then(|value| value.to_str().ok());
            origin
                .to_str()
                .map(|value| origin_is_allowed(value, host, &extra_origins))
                .unwrap_or(false)
        }))
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT])
        .max_age(Duration::from_secs(600))
}

// ── Security Headers Middleware ───────────────────────────────────────────────

pub async fn security_headers_middleware(req: Request, next: Next) -> Response {
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();

    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("x-frame-options", HeaderValue::from_static("SAMEORIGIN"));
    headers.insert(
        "x-xss-protection",
        HeaderValue::from_static("1; mode=block"),
    );
    headers.insert(
        "referrer-policy",
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        "permissions-policy",
        HeaderValue::from_static("geolocation=(), camera=(), microphone=()"),
    );
    // Tailwind browser runtime needs eval; inline styles from Vue/Tailwind classes need unsafe-inline.
    headers.insert(
        "content-security-policy",
        HeaderValue::from_static(
            "default-src 'self'; base-uri 'self'; frame-ancestors 'self'; object-src 'none'; \
             script-src 'self' 'unsafe-eval'; style-src 'self' 'unsafe-inline'; \
             img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self'; \
             worker-src 'self' blob:;",
        ),
    );

    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ssrf_forbidden_hosts() {
        assert!(is_ssrf_forbidden_host("localhost"));
        assert!(is_ssrf_forbidden_host("sub.localhost"));
        assert!(is_ssrf_forbidden_host("127.0.0.1"));
        assert!(is_ssrf_forbidden_host("10.1.2.3"));
        assert!(is_ssrf_forbidden_host("192.168.1.88"));
        assert!(is_ssrf_forbidden_host("172.16.0.1"));
        assert!(is_ssrf_forbidden_host("169.254.169.254")); // Cloud metadata IP
        assert!(is_ssrf_forbidden_host("::1"));
        assert!(is_ssrf_forbidden_host("::ffff:127.0.0.1"));
        assert!(is_ssrf_forbidden_host("224.0.0.1"));

        // Public IPs should pass
        assert!(!is_ssrf_forbidden_host("8.8.8.8"));
        assert!(!is_ssrf_forbidden_host("1.1.1.1"));
        assert!(!is_ssrf_forbidden_host("example.com"));
    }

    #[test]
    fn test_validate_subscription_url_ssrf_blocked() {
        assert!(validate_subscription_url("http://127.0.0.1:8080/sub").is_err());
        assert!(validate_subscription_url("http://localhost/sub").is_err());
        assert!(validate_subscription_url("http://169.254.169.254/latest/meta-data").is_err());
        assert!(validate_subscription_url("http://192.168.1.88/sub.yaml").is_err());
        assert!(validate_subscription_url("https://").is_err());
        assert!(validate_subscription_url("https://example.com@127.0.0.1/sub").is_err());

        assert!(validate_subscription_url("https://example.com/api/sub?token=123").is_ok());
    }

    fn headers_with(pairs: &[(&str, &str)]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for (name, value) in pairs {
            headers.insert(
                axum::http::HeaderName::from_bytes(name.as_bytes()).unwrap(),
                HeaderValue::from_str(value).unwrap(),
            );
        }
        headers
    }

    #[test]
    fn untrusted_peer_ignores_forwarded_headers() {
        let policy = ClientIpPolicy::deny_proxies();
        let headers = headers_with(&[
            ("x-forwarded-for", "1.2.3.4"),
            ("cf-connecting-ip", "8.8.8.8"),
            ("x-real-ip", "9.9.9.9"),
        ]);
        let peer = "203.0.113.10".parse().unwrap();
        assert_eq!(
            extract_client_ip(Some(peer), &headers, &policy),
            "203.0.113.10"
        );
        assert_eq!(extract_client_ip(None, &headers, &policy), "unknown");
    }

    #[test]
    fn trusted_proxy_uses_rightmost_untrusted_forwarded_hop() {
        let mut policy = ClientIpPolicy::deny_proxies();
        policy.trust_proxy = true;
        policy.trusted = parse_trusted_proxy_list("127.0.0.0/8, 10.0.0.0/8");
        let headers = headers_with(&[("x-forwarded-for", "1.2.3.4, 203.0.113.8")]);
        let peer = "127.0.0.1".parse().unwrap();
        assert_eq!(
            extract_client_ip(Some(peer), &headers, &policy),
            "203.0.113.8"
        );

        let untrusted_peer = "198.51.100.4".parse().unwrap();
        assert_eq!(
            extract_client_ip(Some(untrusted_peer), &headers, &policy),
            "198.51.100.4"
        );
    }

    #[test]
    fn trusted_proxy_without_forwarded_for_can_use_real_ip() {
        let mut policy = ClientIpPolicy::deny_proxies();
        policy.trust_proxy = true;
        policy.trusted = parse_trusted_proxy_list("10.0.0.8");
        let headers = headers_with(&[("x-real-ip", "203.0.113.50")]);
        let peer = "10.0.0.8".parse().unwrap();
        assert_eq!(
            extract_client_ip(Some(peer), &headers, &policy),
            "203.0.113.50"
        );
    }

    #[test]
    fn forwarded_for_present_does_not_fall_through_to_spoofable_single_headers() {
        let mut policy = ClientIpPolicy::deny_proxies();
        policy.trust_proxy = true;
        policy.trusted = parse_trusted_proxy_list("127.0.0.1");
        let headers = headers_with(&[
            ("x-forwarded-for", "not-an-ip"),
            ("cf-connecting-ip", "1.2.3.4"),
        ]);
        let peer = "127.0.0.1".parse().unwrap();
        assert_eq!(
            extract_client_ip(Some(peer), &headers, &policy),
            "127.0.0.1"
        );
    }

    #[test]
    fn trust_proxy_flag_defaults_off() {
        assert!(!parse_trust_proxy_flag(None));
        assert!(!parse_trust_proxy_flag(Some("false")));
        assert!(parse_trust_proxy_flag(Some("true")));
        assert!(parse_trust_proxy_flag(Some("1")));
    }

    #[test]
    fn cidr_matches_only_its_range() {
        let cidr = parse_cidr("192.168.0.0/16").unwrap();
        assert!(cidr.contains("192.168.1.20".parse().unwrap()));
        assert!(!cidr.contains("10.0.0.1".parse().unwrap()));
        assert!(parse_cidr("127.0.0.1")
            .unwrap()
            .contains("127.0.0.1".parse().unwrap()));
    }

    #[tokio::test]
    async fn rate_limiter_hit_locks_after_the_allowed_window() {
        let limiter = RateLimiter::new();
        for _ in 0..3 {
            assert!(limiter
                .hit(
                    "convert",
                    3,
                    Duration::from_secs(60),
                    Duration::from_secs(30)
                )
                .await
                .is_ok());
        }
        assert!(limiter
            .hit(
                "convert",
                3,
                Duration::from_secs(60),
                Duration::from_secs(30)
            )
            .await
            .is_err());
    }

    #[test]
    fn cors_allows_same_host_and_configured_origins_only() {
        let extra = parse_cors_origins(Some("https://panel.example.com, javascript:alert(1)"));
        assert_eq!(extra, vec!["https://panel.example.com".to_string()]);
        assert!(origin_is_allowed("https://panel.example.com", None, &extra));
        assert!(origin_is_allowed(
            "http://203.0.113.5:3000",
            Some("203.0.113.5:3000"),
            &extra
        ));
        assert!(!origin_is_allowed(
            "https://evil.example",
            Some("203.0.113.5:3000"),
            &extra
        ));
        assert!(!origin_is_allowed("null", Some("203.0.113.5:3000"), &extra));
    }
}
