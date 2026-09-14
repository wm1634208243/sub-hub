use axum::{
    extract::{ConnectInfo, Request, State},
    http::{HeaderMap, HeaderValue, Method},
    middleware::Next,
    response::Response,
};
use lazy_static::lazy_static;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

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

        if entry
            .locked_until
            .is_some_and(|locked_until| now >= locked_until)
        {
            entry.attempts = 0;
            entry.window_start = now;
            entry.locked_until = None;
        } else if entry.locked_until.is_none() && now.duration_since(entry.window_start) > window {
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

    /// Clear failed attempts upon successful authentication
    pub async fn record_success(&self, key: &str) {
        let mut map = self.entries.write().await;
        map.remove(key);
    }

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
    let password = if password.len() <= 72 {
        password
    } else {
        "invalid-password-length"
    };
    let _ = bcrypt::verify(password, *DUMMY_BCRYPT_HASH);
}

// ── Input & Path Validation ───────────────────────────────────────────────────

/// Validate username against path traversal, control characters, and injection
pub fn validate_username(username: &str) -> Result<(), &'static str> {
    let uname = username.trim();
    if uname != username {
        return Err("用户名首尾不能包含空格");
    }
    if uname.is_empty() {
        return Err("用户名不能为空");
    }
    if uname.len() < 3 {
        return Err("用户名长度不能少于 3 个字符");
    }
    if uname.len() > 64 {
        return Err("用户名长度不能超过 64 个字符");
    }
    if uname.contains('/') || uname.contains('\\') || uname.contains("..") || uname.contains('\0') {
        return Err("用户名包含非法路径字符");
    }
    if !uname
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '@' || c == '.')
    {
        return Err("用户名仅支持 ASCII 字母、数字、下划线、中划线、@ 和点号");
    }
    Ok(())
}

/// bcrypt only considers the first 72 bytes, so accepting longer passwords is unsafe.
pub fn validate_password(password: &str) -> Result<(), &'static str> {
    let length = password.len();
    if length < 12 {
        return Err("密码至少需要 12 个字节");
    }
    if length > 72 {
        return Err("密码不能超过 72 个字节");
    }
    Ok(())
}

/// Validate subscription URL or raw node links
pub fn validate_subscription_url(url: &str) -> Result<(), &'static str> {
    let u = url.trim();
    if u.is_empty() {
        return Err("订阅链接或节点内容不能为空");
    }
    if u.len() > 65_536 {
        return Err("订阅链接或节点内容长度超出安全限制");
    }
    if u.starts_with("http://") || u.starts_with("https://") {
        let parsed = url::Url::parse(u).map_err(|_| "HTTP/HTTPS 订阅 URL 格式无效")?;
        if !matches!(parsed.scheme(), "http" | "https")
            || parsed.host_str().is_none()
            || !parsed.username().is_empty()
            || parsed.password().is_some()
        {
            return Err("HTTP/HTTPS 订阅 URL 缺少主机名或包含不允许的凭据");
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
    {
        return Ok(());
    }
    // Also allow multi-line node links or raw base64 content
    if u.lines().any(|l| l.trim().contains("://")) || u.len() > 20 {
        return Ok(());
    }
    Err("请输入有效的 HTTP/HTTPS 订阅链接或单节点链接 (vless://, vmess://, trojan://, ss:// 等)")
}

// ── Client IP & UA Extractor ──────────────────────────────────────────────────

pub fn extract_client_ip(
    headers: &HeaderMap,
    peer: std::net::SocketAddr,
    trust_proxy: bool,
) -> String {
    if !trust_proxy {
        return peer.ip().to_string();
    }

    let candidates = [
        "cf-connecting-ip",
        "true-client-ip",
        "x-real-ip",
        "x-forwarded-for",
    ];

    for name in &candidates {
        if let Some(val) = headers.get(*name).and_then(|v| v.to_str().ok()) {
            let first_ip = val.split(',').next().unwrap_or(val).trim();
            if let Ok(ip) = first_ip.parse::<std::net::IpAddr>() {
                return ip.to_string();
            }
        }
    }

    peer.ip().to_string()
}

fn audit_action(method: &Method, path: &str) -> Option<(&'static str, String)> {
    let segments = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();
    let user_target = || {
        segments.get(3).map_or_else(
            || "new-user".to_string(),
            |value| bounded_audit_target(value),
        )
    };
    match (method, path) {
        (&Method::POST, "/api/admin/users") => Some(("user.create", user_target())),
        (&Method::DELETE, _) if path.starts_with("/api/admin/users/") => {
            Some(("user.delete", user_target()))
        }
        (&Method::POST, _)
            if path.ends_with("/status") && path.starts_with("/api/admin/users/") =>
        {
            Some(("user.status", user_target()))
        }
        (&Method::POST, _) if path.ends_with("/role") && path.starts_with("/api/admin/users/") => {
            Some(("user.role", user_target()))
        }
        (&Method::POST, _)
            if path.ends_with("/reset-password") && path.starts_with("/api/admin/users/") =>
        {
            Some(("user.password_reset", user_target()))
        }
        (&Method::POST, _)
            if path.ends_with("/reset-config") && path.starts_with("/api/admin/users/") =>
        {
            Some(("user.config_reset", user_target()))
        }
        (&Method::DELETE, "/api/config/purge") => Some(("config.reset", "current-user".into())),
        (&Method::POST, "/api/regenerate-token") => {
            Some(("subscription_token.regenerate", "current-user".into()))
        }
        (&Method::POST, "/api/set-token-expiry") => {
            Some(("subscription_token.expiry", "current-user".into()))
        }
        (&Method::GET, "/api/admin/backup/export") => Some(("backup.export", "system".into())),
        (&Method::POST, "/api/admin/backup/settings") => Some(("backup.settings", "system".into())),
        (&Method::POST, "/api/admin/backup/create") => Some(("backup.create", "system".into())),
        (&Method::POST, "/api/admin/backup/restore") => {
            Some(("backup.restore_upload", "system".into()))
        }
        (&Method::POST, "/api/admin/backup/restore-file") => {
            Some(("backup.restore_archive", "system".into()))
        }
        (&Method::GET, _) if path.starts_with("/api/admin/backups/download/") => Some((
            "backup.download",
            bounded_audit_target(segments.last().unwrap_or(&"archive")),
        )),
        (&Method::DELETE, _) if path.starts_with("/api/admin/backups/") => Some((
            "backup.delete",
            bounded_audit_target(segments.last().unwrap_or(&"archive")),
        )),
        (&Method::POST, "/api/admin/backups/batch-delete") => {
            Some(("backup.delete_batch", "selected-archives".into()))
        }
        (&Method::POST, "/api/admin/backups/clear-all") => {
            Some(("backup.delete_all", "all-archives".into()))
        }
        _ => None,
    }
}

fn bounded_audit_target(value: &str) -> String {
    value.chars().take(256).collect()
}

fn canonical_api_path(path: &str) -> Option<&'static str> {
    match path {
        "/api/auth/login" => Some("/api/login"),
        "/api/auth/register" => Some("/api/register"),
        "/api/auth/me" => Some("/api/me"),
        "/api/auth/logout" => Some("/api/logout"),
        "/api/auth/change-password" => Some("/api/change-password"),
        "/api/subscription" => Some("/api/sub"),
        "/api/singbox" | "/api/sb.json" => Some("/api/sing-box.json"),
        "/api/surge" => Some("/api/surge.list"),
        "/api/sub.txt" | "/api/nodes.txt" => Some("/api/base64"),
        "/api/subconverter" => Some("/api/convert"),
        "/api/js" | "/api/rules" => Some("/api/rules.js"),
        "/api/system/versions" => Some("/api/system/version"),
        _ => None,
    }
}

fn request_id(headers: &HeaderMap) -> String {
    if let Some(value) = headers
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .filter(|value| {
            (8..=128).contains(&value.len())
                && value
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || "._-".contains(character))
        })
    {
        return value.to_string();
    }
    format!("{:032x}", rand::random::<u128>())
}

pub async fn audit_middleware(
    State(state): State<crate::api::auth_handlers::AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let id = request_id(request.headers());
    request.headers_mut().insert(
        "x-request-id",
        id.parse().expect("generated request ID is valid"),
    );
    let path = request.uri().path().to_string();
    if let Some(canonical_path) = canonical_api_path(&path) {
        let mut alias_hits = state.alias_hits.write().await;
        *alias_hits.entry(path.clone()).or_default() += 1;
        tracing::info!(alias_path = %path, canonical_path, "公开 API 别名命中");
    }
    let action = audit_action(request.method(), &path);
    let actor = if action.is_some() {
        if let Some(token) = crate::api::auth_handlers::session_token(request.headers()) {
            state.sessions.read().await.get(token).map_or_else(
                || "anonymous".to_string(),
                |session| session.username.clone(),
            )
        } else {
            "anonymous".to_string()
        }
    } else {
        String::new()
    };
    let source_ip = action.as_ref().map(|_| {
        let peer = request
            .extensions()
            .get::<ConnectInfo<std::net::SocketAddr>>()
            .map(|value| value.0)
            .unwrap_or_else(|| std::net::SocketAddr::from(([0, 0, 0, 0], 0)));
        extract_client_ip(request.headers(), peer, state.trust_proxy)
    });

    let mut response = next.run(request).await;
    response.headers_mut().insert(
        "x-request-id",
        id.parse().expect("generated request ID is valid"),
    );
    if let Some((action, target)) = action {
        let status = response.status();
        let source_ip = source_ip.unwrap_or_else(|| "unknown".into());
        if !status.is_success()
            && state
                .rate_limiter
                .check_and_record(
                    &format!("audit_failure_ip:{source_ip}"),
                    61,
                    Duration::from_secs(60),
                    Duration::from_secs(60),
                )
                .await
                .is_err()
        {
            tracing::warn!(%source_ip, "高风险操作失败事件过于频繁，跳过重复审计写入");
            return response;
        }
        let event = crate::audit::AuditEvent {
            timestamp: chrono::Utc::now().to_rfc3339(),
            request_id: id,
            actor,
            target,
            action: action.to_string(),
            result: if status.is_success() {
                "success".into()
            } else {
                "failure".into()
            },
            status: status.as_u16(),
            source_ip,
        };
        if let Err(error) = crate::audit::record_event(&state, event).await {
            tracing::error!(audit_write_failure = true, %error, "管理员审计日志写入失败，操作结果按 fail-open 策略返回");
        }
    }
    response
}

// ── Security Headers Middleware ───────────────────────────────────────────────

pub async fn security_headers_middleware(req: Request, next: Next) -> Response {
    let path = req.uri().path();
    let is_api = path == "/api" || path.starts_with("/api/");
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();

    if is_api {
        headers.insert(
            "cache-control",
            HeaderValue::from_static("no-store, max-age=0"),
        );
        headers.insert("pragma", HeaderValue::from_static("no-cache"));
        headers.insert("expires", HeaderValue::from_static("0"));
    }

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
    headers.insert(
        "content-security-policy",
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; font-src 'self' data:; object-src 'none'; base-uri 'self'; frame-ancestors 'self'",
        ),
    );

    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_storage_safe_usernames_and_bcrypt_password_lengths() {
        assert!(validate_username("alice-01@example.com").is_ok());
        assert!(validate_username(" alice").is_err());
        assert!(validate_username("alice ").is_err());
        assert!(validate_username("用户123").is_err());
        assert!(validate_username("ab").is_err());
        assert!(validate_password("123456789012").is_ok());
        assert!(validate_password(&"x".repeat(73)).is_err());
    }

    #[test]
    fn rejects_malformed_or_credentialed_subscription_urls() {
        assert!(validate_subscription_url("https://").is_err());
        assert!(validate_subscription_url("https://user:secret@example.com/sub").is_err());
        assert!(validate_subscription_url("https://example.com/sub").is_ok());
    }

    #[test]
    fn maps_every_supported_api_alias_without_query_values() {
        let expected = [
            ("/api/auth/login", "/api/login"),
            ("/api/auth/register", "/api/register"),
            ("/api/auth/me", "/api/me"),
            ("/api/auth/logout", "/api/logout"),
            ("/api/auth/change-password", "/api/change-password"),
            ("/api/subscription", "/api/sub"),
            ("/api/singbox", "/api/sing-box.json"),
            ("/api/sb.json", "/api/sing-box.json"),
            ("/api/surge", "/api/surge.list"),
            ("/api/sub.txt", "/api/base64"),
            ("/api/nodes.txt", "/api/base64"),
            ("/api/subconverter", "/api/convert"),
            ("/api/js", "/api/rules.js"),
            ("/api/rules", "/api/rules.js"),
            ("/api/system/versions", "/api/system/version"),
        ];
        for (alias, canonical) in expected {
            assert_eq!(canonical_api_path(alias), Some(canonical));
        }
        assert_eq!(canonical_api_path("/api/sub?token=secret"), None);
    }

    #[test]
    fn bounds_untrusted_audit_targets() {
        let path = format!("/api/admin/users/{}", "a".repeat(1_024));
        let (_, target) = audit_action(&Method::DELETE, &path).unwrap();
        assert_eq!(target.len(), 256);
    }

    #[tokio::test]
    async fn expired_rate_limit_lock_starts_a_fresh_window() {
        let limiter = RateLimiter::new();
        assert!(limiter
            .record_failure("test", 1, Duration::from_secs(60), Duration::from_millis(1),)
            .await
            .is_some());
        tokio::time::sleep(Duration::from_millis(5)).await;
        assert!(limiter
            .record_failure("test", 2, Duration::from_secs(60), Duration::from_millis(1),)
            .await
            .is_none());
    }

    #[tokio::test]
    async fn login_pair_lock_does_not_lock_the_same_username_on_another_ip() {
        let limiter = RateLimiter::new();
        let attacked_pair = "login_pair:192.0.2.1:alice";
        let legitimate_pair = "login_pair:198.51.100.2:alice";
        for _ in 0..5 {
            limiter
                .record_failure(
                    attacked_pair,
                    5,
                    Duration::from_secs(900),
                    Duration::from_secs(900),
                )
                .await;
        }
        assert!(limiter.check(attacked_pair).await.is_err());
        assert!(limiter.check(legitimate_pair).await.is_ok());
    }

    #[tokio::test]
    async fn successful_login_clears_only_its_pair_failure_state() {
        let limiter = RateLimiter::new();
        let first_pair = "login_pair:192.0.2.1:alice";
        let second_pair = "login_pair:198.51.100.2:alice";
        for pair in [first_pair, second_pair] {
            limiter
                .record_failure(pair, 1, Duration::from_secs(900), Duration::from_secs(900))
                .await;
        }
        limiter.record_success(first_pair).await;
        assert!(limiter.check(first_pair).await.is_ok());
        assert!(limiter.check(second_pair).await.is_err());
    }
}
