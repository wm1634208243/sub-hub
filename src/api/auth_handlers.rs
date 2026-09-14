use crate::models::{PublicUserView, User, UserConfig};
use axum::{
    extract::{ConnectInfo, Path, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Json, Response},
};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::{
    Mutex, OwnedMutexGuard, OwnedRwLockReadGuard, OwnedSemaphorePermit, RwLock, Semaphore,
    TryAcquireError,
};

pub const MAX_PUBLIC_JOBS: usize = 4;

#[derive(Clone)]
pub struct AppState {
    pub config_dir: String,
    /// Coordinates operations spanning users.json and multiple user configs.
    pub data_lock: Arc<RwLock<()>>,
    pub users: Arc<RwLock<Vec<User>>>,
    pub sessions: Arc<RwLock<std::collections::HashMap<String, Session>>>,
    pub subscription_tokens: Arc<RwLock<std::collections::HashMap<String, String>>>,
    pub config_locks: Arc<RwLock<std::collections::HashMap<String, Arc<Mutex<()>>>>>,
    pub access_log_lock: Arc<RwLock<()>>,
    pub access_log_locks: Arc<RwLock<std::collections::HashMap<String, Arc<Mutex<()>>>>>,
    pub audit_lock: Arc<Mutex<()>>,
    pub alias_hits: Arc<RwLock<std::collections::HashMap<String, u64>>>,
    pub backup_lock: Arc<Mutex<()>>,
    pub public_job_semaphore: Arc<Semaphore>,
    pub fetcher: Arc<crate::engine::SubscriptionFetcher>,
    pub rate_limiter: crate::security::RateLimiter,
    pub allow_registration: bool,
    pub trust_proxy: bool,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub username: String,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

pub struct UserConfigGuard {
    _data_guard: OwnedRwLockReadGuard<()>,
    _config_guard: OwnedMutexGuard<()>,
}

impl AppState {
    async fn config_mutex(&self, username: &str) -> Arc<Mutex<()>> {
        let key = username.trim().to_lowercase();
        {
            let mut locks = self.config_locks.write().await;
            locks
                .entry(key)
                .or_insert_with(|| Arc::new(Mutex::new(())))
                .clone()
        }
    }

    pub async fn lock_user_config(&self, username: &str) -> UserConfigGuard {
        let data_guard = self.data_lock.clone().read_owned().await;
        let config_guard = self.config_mutex(username).await.lock_owned().await;
        UserConfigGuard {
            _data_guard: data_guard,
            _config_guard: config_guard,
        }
    }

    pub async fn lock_user_config_exclusive(&self, username: &str) -> OwnedMutexGuard<()> {
        self.config_mutex(username).await.lock_owned().await
    }

    pub async fn lock_access_log(&self, username: &str) -> OwnedMutexGuard<()> {
        let key = username.trim().to_lowercase();
        let lock = {
            let mut locks = self.access_log_locks.write().await;
            locks
                .entry(key)
                .or_insert_with(|| Arc::new(Mutex::new(())))
                .clone()
        };
        lock.lock_owned().await
    }

    pub fn try_acquire_public_job(&self) -> Result<OwnedSemaphorePermit, TryAcquireError> {
        self.public_job_semaphore.clone().try_acquire_owned()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginPayload {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RegisterPayload {
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub initial_config: Option<UserConfig>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateUserPayload {
    pub username: String,
    pub password: String,
    #[serde(default = "default_role")]
    pub role: String,
}

fn default_role() -> String {
    "user".to_string()
}

fn internal_error(error: impl std::fmt::Display) -> (StatusCode, Json<serde_json::Value>) {
    tracing::error!(%error, "用户数据持久化失败");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(serde_json::json!({ "error": "服务器保存数据失败" })),
    )
}

fn validate_password_input(password: &str) -> Result<(), (StatusCode, Json<serde_json::Value>)> {
    crate::security::validate_password(password).map_err(|message| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": message })),
        )
    })
}

async fn hash_password(password: &str) -> Result<String, (StatusCode, Json<serde_json::Value>)> {
    let password = password.to_string();
    tokio::task::spawn_blocking(move || bcrypt::hash(password, 10))
        .await
        .map_err(internal_error)?
        .map_err(internal_error)
}

async fn verify_password(password: &str, password_hash: &str) -> bool {
    let password = password.to_string();
    let password_hash = password_hash.to_string();
    tokio::task::spawn_blocking(move || bcrypt::verify(password, &password_hash).unwrap_or(false))
        .await
        .unwrap_or(false)
}

async fn persisted_user_exists(config_dir: &str, username: &str) -> Result<bool, String> {
    let users_file = crate::storage::users_path(config_dir);
    let content = crate::storage::read_to_string_limited(&users_file, 4 * 1024 * 1024)
        .await
        .map_err(|error| format!("读取 users.json 失败: {error}"))?;
    let users = serde_json::from_str::<crate::models::UsersDocument>(&content)
        .map_err(|error| format!("users.json 不是当前格式: {error}"))?
        .into_current_users()?;
    Ok(users
        .iter()
        .any(|user| user.username.eq_ignore_ascii_case(username)))
}

pub(crate) async fn persist_new_user(
    config_dir: &str,
    username: &str,
    config: &UserConfig,
    updated_users: &[User],
) -> Result<(), String> {
    let user_secret = updated_users
        .iter()
        .find(|user| user.username.eq_ignore_ascii_case(username))
        .map(|user| user.password_hash.as_str())
        .ok_or_else(|| "新用户不在待提交用户列表中".to_string())?;
    crate::storage::begin_user_mutation(config_dir, "create", username).await?;
    if let Err(error) =
        save_user_config_to_disk_with_secret(config_dir, username, config, user_secret).await
    {
        let cleanup = crate::storage::finish_user_mutation(config_dir).await.err();
        return Err(format!(
            "{error}; 清理用户创建事务: {}",
            cleanup.unwrap_or_else(|| "成功".to_string())
        ));
    }
    if let Err(error) = save_users_to_disk(config_dir, updated_users).await {
        match persisted_user_exists(config_dir, username).await {
            Ok(true) => {
                tracing::warn!(%error, %username, "users.json 已替换但目录同步曾失败，正在提交用户创建事务");
                if let Err(cleanup_error) = crate::storage::finish_user_mutation(config_dir).await {
                    tracing::warn!(%cleanup_error, %username, "用户创建已提交，事务标记将在重启时清理");
                }
                return Ok(());
            }
            Ok(false) => {}
            Err(verification_error) => {
                return Err(format!(
                    "{error}; 无法确认 users.json 是否已提交: {verification_error}; 已保留事务标记"
                ));
            }
        }
        let config_file = crate::storage::user_config_path(config_dir, username)?;
        let config_cleanup = tokio::fs::remove_file(&config_file).await.err();
        let directory_cleanup = if config_cleanup.is_none() {
            if let Some(parent) = config_file.parent() {
                crate::storage::sync_directory(parent).await.err()
            } else {
                None
            }
        } else {
            None
        };
        let marker_cleanup = if config_cleanup.is_none() && directory_cleanup.is_none() {
            crate::storage::finish_user_mutation(config_dir).await.err()
        } else {
            Some("保留事务标记以供重启恢复".to_string())
        };
        return Err(format!(
            "{error}; 清理新配置: {}; 同步配置目录: {}; 清理事务标记: {}",
            config_cleanup
                .map(|value| value.to_string())
                .unwrap_or_else(|| "成功".to_string()),
            directory_cleanup.unwrap_or_else(|| "成功".to_string()),
            marker_cleanup.unwrap_or_else(|| "成功".to_string())
        ));
    }
    if let Err(error) = crate::storage::finish_user_mutation(config_dir).await {
        tracing::warn!(%error, %username, "用户创建已提交，但事务标记将在重启时清理");
    }
    Ok(())
}

async fn rollback_deleted_user_files(
    config_file: &std::path::Path,
    deleted_config: &std::path::Path,
    access_log_file: &std::path::Path,
    deleted_access_log: &std::path::Path,
) -> Result<(), String> {
    let mut errors = Vec::new();
    if deleted_config.exists() && !config_file.exists() {
        if let Err(error) = tokio::fs::rename(deleted_config, config_file).await {
            errors.push(format!("回滚用户配置失败: {error}"));
        }
    }
    if deleted_access_log.exists() && !access_log_file.exists() {
        if let Err(error) = tokio::fs::rename(deleted_access_log, access_log_file).await {
            errors.push(format!("回滚访问日志失败: {error}"));
        }
    }
    for parent in [config_file.parent(), access_log_file.parent()]
        .into_iter()
        .flatten()
    {
        if parent.exists() {
            if let Err(error) = crate::storage::sync_directory(parent).await {
                errors.push(error);
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

async fn persist_deleted_user(
    config_dir: &str,
    username: &str,
    updated_users: &[User],
) -> Result<(), String> {
    let transaction_id =
        crate::storage::begin_user_mutation(config_dir, "delete", username).await?;
    let config_file = crate::storage::user_config_path(config_dir, username)?;
    let deleted_file =
        crate::storage::deleted_user_config_path(config_dir, username, &transaction_id)?;
    let access_log_file = crate::storage::access_log_path(config_dir, username)?;
    let deleted_access_log =
        crate::storage::deleted_user_access_log_path(config_dir, username, &transaction_id)?;
    if let Err(error) = tokio::fs::rename(&config_file, &deleted_file).await {
        let cleanup = crate::storage::finish_user_mutation(config_dir).await.err();
        return Err(format!(
            "暂存待删除用户配置失败: {error}; 清理事务标记: {}",
            cleanup.unwrap_or_else(|| "成功".to_string())
        ));
    }
    match tokio::fs::rename(&access_log_file, &deleted_access_log).await {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            let rollback = rollback_deleted_user_files(
                &config_file,
                &deleted_file,
                &access_log_file,
                &deleted_access_log,
            )
            .await;
            if rollback.is_ok() {
                let _ = crate::storage::finish_user_mutation(config_dir).await;
            }
            return Err(format!(
                "暂存待删除访问日志失败: {error}; 回滚结果: {}",
                rollback.err().unwrap_or_else(|| "成功".to_string())
            ));
        }
    }
    let mut sync_errors = Vec::new();
    for parent in [config_file.parent(), access_log_file.parent()]
        .into_iter()
        .flatten()
    {
        if parent.exists() {
            if let Err(error) = crate::storage::sync_directory(parent).await {
                sync_errors.push(error);
            }
        }
    }
    if !sync_errors.is_empty() {
        let rollback = rollback_deleted_user_files(
            &config_file,
            &deleted_file,
            &access_log_file,
            &deleted_access_log,
        )
        .await;
        if rollback.is_ok() {
            let _ = crate::storage::finish_user_mutation(config_dir).await;
        }
        return Err(format!(
            "同步待删除文件失败: {}; 回滚结果: {}",
            sync_errors.join("; "),
            rollback.err().unwrap_or_else(|| "成功".to_string())
        ));
    }

    if let Err(error) = save_users_to_disk(config_dir, updated_users).await {
        match persisted_user_exists(config_dir, username).await {
            Ok(false) => {
                tracing::warn!(%error, %username, "users.json 已替换但目录同步曾失败，正在提交用户删除事务");
            }
            Ok(true) => {
                let rollback = rollback_deleted_user_files(
                    &config_file,
                    &deleted_file,
                    &access_log_file,
                    &deleted_access_log,
                )
                .await;
                if rollback.is_ok() {
                    let _ = crate::storage::finish_user_mutation(config_dir).await;
                }
                return Err(format!(
                    "{error}; 回滚配置与访问日志: {}",
                    rollback.err().unwrap_or_else(|| "成功".to_string())
                ));
            }
            Err(verification_error) => {
                return Err(format!(
                    "{error}; 无法确认 users.json 是否已提交: {verification_error}; 已保留事务标记"
                ));
            }
        }
    }

    if let Err(error) = tokio::fs::remove_file(&deleted_file).await {
        tracing::warn!(%error, %username, "用户删除已提交，暂存配置将在重启时清理");
        return Ok(());
    }
    match tokio::fs::remove_file(&deleted_access_log).await {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            tracing::warn!(%error, %username, "用户删除已提交，暂存访问日志将在重启时清理");
            return Ok(());
        }
    }
    for parent in [config_file.parent(), access_log_file.parent()]
        .into_iter()
        .flatten()
    {
        if parent.exists() {
            if let Err(error) = crate::storage::sync_directory(parent).await {
                tracing::warn!(%error, %username, "用户删除已提交，但同步存储目录失败");
                return Ok(());
            }
        }
    }
    if let Err(error) = crate::storage::finish_user_mutation(config_dir).await {
        tracing::warn!(%error, %username, "用户删除已提交，但事务标记将在重启时清理");
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangePwdPayload {
    pub old_password: String,
    pub new_password: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResetPwdPayload {
    pub new_password: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateRolePayload {
    pub role: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateStatusPayload {
    #[serde(default)]
    pub disabled: bool,
    pub disabled_until: Option<String>,
    pub duration_minutes: Option<i64>,
    pub reason: Option<String>,
}

// ── Auth Helpers ─────────────────────────────────────────────────────────────

pub(crate) fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|token| !token.is_empty())
}

const SESSION_COOKIE_NAME: &str = "subhub_session";

fn cookie_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())?
        .split(';')
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find_map(|(name, value)| {
            (name == SESSION_COOKIE_NAME && !value.is_empty()).then_some(value)
        })
}

pub(crate) fn session_token(headers: &HeaderMap) -> Option<&str> {
    bearer_token(headers).or_else(|| cookie_token(headers))
}

fn request_uses_https(headers: &HeaderMap, trust_proxy: bool) -> bool {
    trust_proxy
        && (headers
            .get("x-forwarded-proto")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(',').next())
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("https"))
            || headers
                .get("forwarded")
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| {
                    value.split([',', ';']).any(|part| {
                        part.trim().split_once('=').is_some_and(|(name, proto)| {
                            name.trim().eq_ignore_ascii_case("proto")
                                && proto.trim().trim_matches('"').eq_ignore_ascii_case("https")
                        })
                    })
                }))
}

fn session_cookie_header(
    token: &str,
    headers: &HeaderMap,
    trust_proxy: bool,
    max_age_seconds: u64,
) -> Result<HeaderValue, (StatusCode, Json<serde_json::Value>)> {
    let secure = if request_uses_https(headers, trust_proxy) {
        "; Secure"
    } else {
        ""
    };
    HeaderValue::from_str(&format!(
        "{SESSION_COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={max_age_seconds}{secure}"
    ))
    .map_err(internal_error)
}

pub async fn check_auth(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<User, (StatusCode, Json<serde_json::Value>)> {
    let _data_guard = state.data_lock.read().await;
    check_auth_with_data_lock(state, headers).await
}

pub(crate) async fn check_auth_with_data_lock(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<User, (StatusCode, Json<serde_json::Value>)> {
    let token = session_token(headers).unwrap_or_default();

    let session = state
        .sessions
        .read()
        .await
        .get(token)
        .cloned()
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "error": "未登录或会话已过期" })),
            )
        })?;

    if session.expires_at <= chrono::Utc::now() {
        state.sessions.write().await.remove(token);
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "会话已过期，请重新登录" })),
        ));
    }

    let users = state.users.read().await;
    let user = users
        .iter()
        .find(|u| u.username.to_lowercase() == session.username.to_lowercase())
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "error": "用户不存在" })),
            )
        })?;

    if is_user_disabled(user) {
        return Err((
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "error": "账号已被禁用" })),
        ));
    }

    Ok(user.clone())
}

pub async fn check_admin(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<User, (StatusCode, Json<serde_json::Value>)> {
    let user = check_auth(state, headers).await?;
    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "error": "权限不足，仅管理员可操作" })),
        ));
    }
    Ok(user)
}

pub(crate) async fn check_admin_with_data_lock(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<User, (StatusCode, Json<serde_json::Value>)> {
    let user = check_auth_with_data_lock(state, headers).await?;
    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "error": "权限不足，仅管理员可操作" })),
        ));
    }
    Ok(user)
}

pub(crate) async fn validate_admin_session_with_data_lock(
    state: &AppState,
    token: &str,
    expected_username: &str,
) -> Result<(), String> {
    let session = state
        .sessions
        .read()
        .await
        .get(token)
        .cloned()
        .ok_or_else(|| "管理员会话已失效，请重新登录".to_string())?;
    if session.expires_at <= chrono::Utc::now()
        || !session.username.eq_ignore_ascii_case(expected_username)
    {
        return Err("管理员会话已失效，请重新登录".to_string());
    }
    let users = state.users.read().await;
    let user = users
        .iter()
        .find(|user| user.username.eq_ignore_ascii_case(expected_username))
        .ok_or_else(|| "管理员账号已不存在".to_string())?;
    if user.role != "admin" || is_user_disabled(user) {
        return Err("管理员权限已失效，请重新登录".to_string());
    }
    Ok(())
}

pub fn is_user_disabled(user: &User) -> bool {
    if !user.disabled.unwrap_or(false) {
        return false;
    }
    match user.disabled_until.as_deref() {
        Some(until) => chrono::DateTime::parse_from_rfc3339(until)
            .map(|value| value.with_timezone(&chrono::Utc) > chrono::Utc::now())
            .unwrap_or(true),
        None => true,
    }
}

fn create_session() -> (String, chrono::DateTime<chrono::Utc>) {
    use rand::RngCore;
    let mut bytes = [0_u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    (
        hex::encode(bytes),
        chrono::Utc::now() + chrono::Duration::hours(24),
    )
}

const MAX_SESSIONS_PER_USER: usize = 20;

async fn insert_user_session(
    state: &AppState,
    token: String,
    username: String,
    expires_at: chrono::DateTime<chrono::Utc>,
) {
    let now = chrono::Utc::now();
    let mut sessions = state.sessions.write().await;
    sessions.retain(|_, session| session.expires_at > now);

    let mut existing: Vec<_> = sessions
        .iter()
        .filter(|(_, session)| session.username.eq_ignore_ascii_case(&username))
        .map(|(token, session)| (token.clone(), session.expires_at))
        .collect();
    if existing.len() >= MAX_SESSIONS_PER_USER {
        existing.sort_by_key(|(_, expiry)| *expiry);
        let remove_count = existing.len() + 1 - MAX_SESSIONS_PER_USER;
        for (old_token, _) in existing.into_iter().take(remove_count) {
            sessions.remove(&old_token);
        }
    }
    sessions.insert(
        token,
        Session {
            username,
            expires_at,
        },
    );
}

pub async fn invalidate_user_sessions(state: &AppState, username: &str) {
    state
        .sessions
        .write()
        .await
        .retain(|_, session| !session.username.eq_ignore_ascii_case(username));
}

// ── Auth APIs ────────────────────────────────────────────────────────────────

pub async fn login_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<LoginPayload>,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    let client_ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let ip_key = format!("login_ip:{client_ip}");
    let requested_username = payload.username.trim();
    let uname = if crate::security::validate_username(requested_username).is_ok() {
        requested_username.to_lowercase()
    } else {
        "__invalid__".to_string()
    };
    let pair_key = format!("login_pair:{client_ip}:{uname}");

    state
        .rate_limiter
        .check_and_record(
            &format!("login_request_ip:{client_ip}"),
            61,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(60),
        )
        .await
        .map_err(|remaining| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({
                    "error": format!("登录请求过于频繁，请等待 {} 秒后再试", remaining.as_secs().max(1))
                })),
            )
        })?;

    // 1. Check IP-wide and IP/username pair limits (anti-brute-force without cross-IP lockout)
    if let Err(remaining) = state.rate_limiter.check(&ip_key).await {
        let secs = remaining.as_secs().max(1);
        tracing::warn!(client_ip = %client_ip, remaining_seconds = secs, user_agent = %ua, "登录 IP 因密码错误次数过多被临时锁定");

        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({
                "error": format!("密码错误次数过多，IP已被安全锁定！请等待 {} 秒后再试", secs)
            })),
        ));
    }

    if let Err(remaining) = state.rate_limiter.check(&pair_key).await {
        let secs = remaining.as_secs().max(1);
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({
                "error": format!("密码错误次数过多，请等待 {} 秒后再试", secs)
            })),
        ));
    }

    // 2. Lookup User
    let _data_guard = state.data_lock.read().await;
    let user = state
        .users
        .read()
        .await
        .iter()
        .find(|u| u.username.to_lowercase() == uname)
        .cloned();

    let (is_valid, user_data) = match user {
        Some(u) => {
            let valid = payload.password.len() <= 72
                && verify_password(&payload.password, &u.password_hash).await;
            if valid && is_user_disabled(&u) {
                let msg = u
                    .disabled_reason
                    .clone()
                    .unwrap_or_else(|| "账号已被封禁".into());
                return Err((
                    StatusCode::FORBIDDEN,
                    Json(serde_json::json!({ "error": format!("该账号已被禁用: {}", msg) })),
                ));
            }
            (valid, Some(u))
        }
        None => {
            let password = payload.password.clone();
            let _ = tokio::task::spawn_blocking(move || {
                crate::security::dummy_bcrypt_verify(&password)
            })
            .await;
            (false, None)
        }
    };

    // 3. Handle Failure (5 failed attempts within 15 min -> 15 min lock)
    if !is_valid || user_data.is_none() {
        use std::time::Duration;
        let lock_ip = state
            .rate_limiter
            .record_failure(
                &ip_key,
                5,
                Duration::from_secs(900),
                Duration::from_secs(900),
            )
            .await;

        let _ = state
            .rate_limiter
            .record_failure(
                &pair_key,
                5,
                Duration::from_secs(900),
                Duration::from_secs(900),
            )
            .await;

        let detail = if let Some(lock_dur) = lock_ip {
            format!(
                "连续 5 次密码错误，已自动触发 IP 封锁 {} 秒",
                lock_dur.as_secs()
            )
        } else {
            "用户名或密码错误".to_string()
        };

        if let Some(user) = user_data.as_ref() {
            crate::api::config_handlers::record_access_log(
                &state,
                &user.username,
                &client_ip,
                ua,
                "❌ 登录失败",
                401,
                &detail,
            )
            .await;
        } else {
            tracing::warn!(client_ip = %client_ip, user_agent = %ua, "不存在的用户名登录失败");
        }

        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "用户名或密码错误" })),
        ));
    }

    let user = user_data.unwrap();

    // 4. Success -> Reset failed counters
    state.rate_limiter.record_success(&ip_key).await;
    state.rate_limiter.record_success(&pair_key).await;

    let (token, expires_at) = create_session();

    insert_user_session(&state, token.clone(), user.username.clone(), expires_at).await;

    crate::api::config_handlers::record_access_log(
        &state,
        &user.username,
        &client_ip,
        ua,
        "🔑 账号登录成功",
        200,
        "身份鉴权通过，颁发安全 Session 令牌",
    )
    .await;

    let mut response = Json(serde_json::json!({
        "success": true,
        "username": user.username,
        "role": user.role
    }))
    .into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        session_cookie_header(&token, &headers, state.trust_proxy, 24 * 60 * 60)?,
    );
    Ok(response)
}

pub async fn register_handler(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<RegisterPayload>,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    if !state.allow_registration {
        return Err((
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "error": "管理员已关闭公开注册" })),
        ));
    }
    let client_ip = crate::security::extract_client_ip(&headers, peer, state.trust_proxy);
    state
        .rate_limiter
        .check_and_record(
            &format!("register_ip:{client_ip}"),
            6,
            std::time::Duration::from_secs(3600),
            std::time::Duration::from_secs(3600),
        )
        .await
        .map_err(|remaining| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({
                    "error": format!("注册请求过于频繁，请在 {} 秒后重试", remaining.as_secs().max(1))
                })),
            )
        })?;
    let uname = payload.username.trim().to_string();
    if let Err(msg) = crate::security::validate_username(&uname) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": msg })),
        ));
    }
    if uname.len() < 3 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "用户名至少 3 个字符" })),
        ));
    }
    validate_password_input(&payload.password)?;

    let mut user_cfg = payload.initial_config.unwrap_or_default();
    let fresh_config = UserConfig::default();
    user_cfg.revision = 0;
    user_cfg.subscription_token = fresh_config.subscription_token;
    user_cfg.token_expires_at = None;
    crate::api::config_handlers::validate_user_config(&user_cfg)?;

    let password_hash = hash_password(&payload.password).await?;
    let _data_guard = state.data_lock.write().await;
    let _config_guard = state.lock_user_config_exclusive(&uname).await;
    let mut users = state.users.write().await;
    if users.len() >= 1_000 {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "用户数量已达到 1000 个上限" })),
        ));
    }
    if users
        .iter()
        .any(|u| u.username.to_lowercase() == uname.to_lowercase())
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "用户名已存在" })),
        ));
    }

    let new_user = User {
        username: uname.clone(),
        password_hash,
        role: "user".to_string(),
        created_at: Some(chrono::Utc::now().to_rfc3339()),
        disabled: Some(false),
        disabled_until: None,
        disabled_reason: None,
    };

    let mut updated_users = users.clone();
    updated_users.push(new_user);
    let config_path =
        crate::storage::user_config_path(&state.config_dir, &uname).map_err(internal_error)?;
    if config_path.exists() {
        return Err(internal_error("用户配置文件已存在，存储状态不一致"));
    }
    persist_new_user(&state.config_dir, &uname, &user_cfg, &updated_users)
        .await
        .map_err(internal_error)?;
    *users = updated_users;
    state
        .subscription_tokens
        .write()
        .await
        .insert(user_cfg.subscription_token.clone(), uname.clone());

    let (token, expires_at) = create_session();
    insert_user_session(&state, token.clone(), uname.clone(), expires_at).await;

    let mut response = Json(serde_json::json!({
        "success": true,
        "message": "注册成功",
        "username": uname,
        "role": "user"
    }))
    .into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        session_cookie_header(&token, &headers, state.trust_proxy, 24 * 60 * 60)?,
    );
    Ok(response)
}

pub async fn me_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let user = check_auth(&state, &headers).await?;
    Ok(Json(serde_json::json!({
        "success": true,
        "username": user.username,
        "role": user.role
    })))
}

pub async fn session_status_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Json<serde_json::Value> {
    match check_auth(&state, &headers).await {
        Ok(user) => Json(serde_json::json!({
            "success": true,
            "authenticated": true,
            "username": user.username,
            "role": user.role
        })),
        Err(_) => Json(serde_json::json!({
            "success": true,
            "authenticated": false
        })),
    }
}

pub async fn logout_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    let token = session_token(&headers).unwrap_or_default();
    if !token.is_empty() {
        let mut sessions = state.sessions.write().await;
        sessions.remove(token);
    }
    let mut response =
        Json(serde_json::json!({ "success": true, "message": "已成功退出登录" })).into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        session_cookie_header("", &headers, state.trust_proxy, 0)?,
    );
    Ok(response)
}

pub async fn change_password_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<ChangePwdPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let curr_user = check_auth(&state, &headers).await?;
    state
        .rate_limiter
        .check_and_record(
            &format!("change_password_user:{}", curr_user.username.to_lowercase()),
            11,
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(300),
        )
        .await
        .map_err(|remaining| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({
                    "error": format!("修改密码请求过于频繁，请等待 {} 秒后再试", remaining.as_secs().max(1))
                })),
            )
        })?;

    let is_valid = payload.old_password.len() <= 72
        && verify_password(&payload.old_password, &curr_user.password_hash).await;
    if !is_valid {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "原密码错误" })),
        ));
    }

    validate_password_input(&payload.new_password)?;

    let new_hash = hash_password(&payload.new_password).await?;

    let _data_guard = state.data_lock.write().await;
    let current_user = check_auth_with_data_lock(&state, &headers).await?;
    if !current_user
        .username
        .eq_ignore_ascii_case(&curr_user.username)
    {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "登录身份已变化，请重新登录" })),
        ));
    }
    let _config_guard = state
        .lock_user_config_exclusive(&current_user.username)
        .await;
    let mut users = state.users.write().await;
    let mut updated_users = users.clone();
    let user = updated_users
        .iter_mut()
        .find(|u| u.username.to_lowercase() == curr_user.username.to_lowercase())
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "error": "用户不存在" })),
            )
        })?;
    if user.password_hash != curr_user.password_hash
        && !verify_password(&payload.old_password, &user.password_hash).await
    {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "error": "密码已在其他会话中修改，请重新登录后再试"
            })),
        ));
    }
    let old_secret = user.password_hash.clone();
    let config = crate::api::config_handlers::load_user_config_with_secret(
        &state.config_dir,
        &current_user.username,
        &old_secret,
    )
    .await
    .map_err(internal_error)?;
    user.password_hash = new_hash.clone();
    let encrypted_config = encrypt_user_config(&current_user.username, &config, &new_hash)
        .await
        .map_err(internal_error)?;
    let document = crate::models::UsersDocument::new(updated_users.clone());
    crate::storage::replace_password_and_config(
        &state.config_dir,
        &current_user.username,
        &document,
        &encrypted_config,
    )
    .await
    .map_err(internal_error)?;
    *users = updated_users;

    invalidate_user_sessions(&state, &curr_user.username).await;

    Ok(Json(
        serde_json::json!({ "success": true, "message": "密码修改成功" }),
    ))
}

// ── Admin User Management APIs ────────────────────────────────────────────────

pub async fn list_users_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<PublicUserView>>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let _data_guard = state.data_lock.read().await;
    check_admin_with_data_lock(&state, &headers).await?;
    let users = state.users.read().await;
    let list = users
        .iter()
        .map(|u| PublicUserView {
            username: u.username.clone(),
            role: u.role.clone(),
            created_at: u.created_at.clone(),
            disabled: is_user_disabled(u),
            disabled_until: u.disabled_until.clone(),
            disabled_reason: u.disabled_reason.clone(),
        })
        .collect();

    Ok(Json(list))
}

pub async fn create_user_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateUserPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;

    if !matches!(payload.role.as_str(), "admin" | "user") {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "角色只能是 admin 或 user" })),
        ));
    }

    let uname = payload.username.trim().to_string();
    if let Err(msg) = crate::security::validate_username(&uname) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": msg })),
        ));
    }
    if uname.len() < 3 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "用户名至少 3 个字符" })),
        ));
    }
    validate_password_input(&payload.password)?;

    let password_hash = hash_password(&payload.password).await?;
    let user_cfg = UserConfig::default();
    let _data_guard = state.data_lock.write().await;
    check_admin_with_data_lock(&state, &headers).await?;
    let _config_guard = state.lock_user_config_exclusive(&uname).await;
    let mut users = state.users.write().await;
    if users.len() >= 1_000 {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "用户数量已达到 1000 个上限" })),
        ));
    }
    if users
        .iter()
        .any(|u| u.username.to_lowercase() == uname.to_lowercase())
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "用户名已存在" })),
        ));
    }

    let new_user = User {
        username: uname.clone(),
        password_hash,
        role: payload.role,
        created_at: Some(chrono::Utc::now().to_rfc3339()),
        disabled: Some(false),
        disabled_until: None,
        disabled_reason: None,
    };

    let mut updated_users = users.clone();
    updated_users.push(new_user);
    let config_path =
        crate::storage::user_config_path(&state.config_dir, &uname).map_err(internal_error)?;
    if config_path.exists() {
        return Err(internal_error("用户配置文件已存在，存储状态不一致"));
    }
    persist_new_user(&state.config_dir, &uname, &user_cfg, &updated_users)
        .await
        .map_err(internal_error)?;
    *users = updated_users;
    state
        .subscription_tokens
        .write()
        .await
        .insert(user_cfg.subscription_token.clone(), uname.clone());

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("用户 {} 创建成功", uname)
    })))
}

pub async fn delete_user_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_username): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let curr_user = check_admin(&state, &headers).await?;

    if let Err(msg) = crate::security::validate_username(&target_username) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": msg })),
        ));
    }

    if curr_user.username.to_lowercase() == target_username.to_lowercase() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "无法删除当前登录的管理员自身" })),
        ));
    }

    let _data_guard = state.data_lock.write().await;
    let locked_admin = check_admin_with_data_lock(&state, &headers).await?;
    if locked_admin.username.eq_ignore_ascii_case(&target_username) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "无法删除当前登录的管理员自身" })),
        ));
    }
    let _config_guard = state.lock_user_config_exclusive(&target_username).await;
    let mut users = state.users.write().await;
    let mut updated_users = users.clone();
    let canonical_username = updated_users
        .iter()
        .find(|user| user.username.eq_ignore_ascii_case(&target_username))
        .map(|user| user.username.clone())
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "用户不存在" })),
            )
        })?;
    updated_users.retain(|u| u.username.to_lowercase() != target_username.to_lowercase());

    let _access_log_global_guard = state.access_log_lock.read().await;
    let _access_log_guard = state.lock_access_log(&canonical_username).await;

    persist_deleted_user(&state.config_dir, &canonical_username, &updated_users)
        .await
        .map_err(internal_error)?;
    *users = updated_users;
    drop(users);

    state
        .subscription_tokens
        .write()
        .await
        .retain(|_, username| !username.eq_ignore_ascii_case(&canonical_username));
    invalidate_user_sessions(&state, &canonical_username).await;
    drop(_config_guard);
    drop(_access_log_guard);
    state
        .config_locks
        .write()
        .await
        .remove(&canonical_username.to_lowercase());
    state
        .access_log_locks
        .write()
        .await
        .remove(&canonical_username.to_lowercase());
    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("用户 {} 已删除", canonical_username)
    })))
}

pub async fn user_status_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_username): Path<String>,
    Json(payload): Json<UpdateStatusPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let curr_user = check_admin(&state, &headers).await?;

    if let Err(msg) = crate::security::validate_username(&target_username) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": msg })),
        ));
    }

    if curr_user.username.to_lowercase() == target_username.to_lowercase() && payload.disabled {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "无法禁用当前管理员账号" })),
        ));
    }

    if payload
        .reason
        .as_ref()
        .is_some_and(|reason| reason.len() > 512 || reason.contains('\0'))
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "禁用原因过长或包含非法内容" })),
        ));
    }
    if payload.disabled {
        if payload.disabled_until.is_some() && payload.duration_minutes.is_some() {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "禁用截止时间和禁用时长只能提供一个" })),
            ));
        }
        if let Some(until) = payload.disabled_until.as_deref() {
            let until = chrono::DateTime::parse_from_rfc3339(until).map_err(|_| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": "禁用截止时间格式无效" })),
                )
            })?;
            let until = until.with_timezone(&chrono::Utc);
            let now = chrono::Utc::now();
            if until <= now || until > now + chrono::Duration::days(365) {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": "禁用截止时间必须在未来一年内" })),
                ));
            }
        }
        if payload
            .duration_minutes
            .is_some_and(|minutes| minutes <= 0 || minutes > 525_600)
        {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "禁用时长必须在 1 分钟到 1 年之间" })),
            ));
        }
    } else if payload.disabled_until.is_some()
        || payload.duration_minutes.is_some()
        || payload.reason.is_some()
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "启用用户时不能携带禁用参数" })),
        ));
    }

    let _data_guard = state.data_lock.read().await;
    check_admin_with_data_lock(&state, &headers).await?;
    let mut users = state.users.write().await;
    let mut updated_users = users.clone();
    let user = updated_users
        .iter_mut()
        .find(|u| u.username.to_lowercase() == target_username.to_lowercase())
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "用户不存在" })),
            )
        })?;

    user.disabled = Some(payload.disabled);

    if payload.disabled {
        if let Some(until) = payload.disabled_until {
            user.disabled_until = Some(until);
        } else if let Some(mins) = payload.duration_minutes {
            let until = chrono::Utc::now() + chrono::Duration::minutes(mins);
            user.disabled_until = Some(until.to_rfc3339());
        } else {
            user.disabled_until = None; // permanent
        }
        user.disabled_reason = payload.reason;
    } else {
        user.disabled_until = None;
        user.disabled_reason = None;
    }

    save_users_to_disk(&state.config_dir, &updated_users)
        .await
        .map_err(internal_error)?;
    *users = updated_users;

    if payload.disabled {
        invalidate_user_sessions(&state, &target_username).await;
    }

    let msg = if payload.disabled {
        format!("已成功禁用用户【{target_username}】")
    } else {
        format!("已成功解禁用户【{target_username}】")
    };

    Ok(Json(serde_json::json!({ "success": true, "message": msg })))
}

pub async fn user_role_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_username): Path<String>,
    Json(payload): Json<UpdateRolePayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let curr_user = check_admin(&state, &headers).await?;

    if !matches!(payload.role.as_str(), "admin" | "user") {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "角色只能是 admin 或 user" })),
        ));
    }

    if let Err(msg) = crate::security::validate_username(&target_username) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": msg })),
        ));
    }

    if curr_user.username.to_lowercase() == target_username.to_lowercase()
        && payload.role != "admin"
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "无法取消当前登录管理员的 admin 身份" })),
        ));
    }

    let new_role = if payload.role == "admin" {
        "admin".to_string()
    } else {
        "user".to_string()
    };

    let _data_guard = state.data_lock.read().await;
    check_admin_with_data_lock(&state, &headers).await?;
    let mut users = state.users.write().await;
    let mut updated_users = users.clone();
    let user = updated_users
        .iter_mut()
        .find(|u| u.username.to_lowercase() == target_username.to_lowercase())
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "用户不存在" })),
            )
        })?;

    user.role = new_role.clone();
    save_users_to_disk(&state.config_dir, &updated_users)
        .await
        .map_err(internal_error)?;
    *users = updated_users;
    invalidate_user_sessions(&state, &target_username).await;

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("已成功更新【{}】权限为 {}", target_username, new_role)
    })))
}

pub async fn reset_password_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_username): Path<String>,
    Json(payload): Json<ResetPwdPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;

    if let Err(msg) = crate::security::validate_username(&target_username) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": msg })),
        ));
    }

    validate_password_input(&payload.new_password)?;

    let new_hash = hash_password(&payload.new_password).await?;
    let _data_guard = state.data_lock.write().await;
    check_admin_with_data_lock(&state, &headers).await?;
    let _config_guard = state.lock_user_config_exclusive(&target_username).await;
    let mut users = state.users.write().await;
    let mut updated_users = users.clone();
    let user = updated_users
        .iter_mut()
        .find(|u| u.username.to_lowercase() == target_username.to_lowercase())
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "用户不存在" })),
            )
        })?;

    let old_secret = user.password_hash.clone();
    let config = crate::api::config_handlers::load_user_config_with_secret(
        &state.config_dir,
        &target_username,
        &old_secret,
    )
    .await
    .map_err(internal_error)?;
    user.password_hash = new_hash.clone();
    let encrypted_config = encrypt_user_config(&target_username, &config, &new_hash)
        .await
        .map_err(internal_error)?;
    let document = crate::models::UsersDocument::new(updated_users.clone());
    crate::storage::replace_password_and_config(
        &state.config_dir,
        &target_username,
        &document,
        &encrypted_config,
    )
    .await
    .map_err(internal_error)?;
    *users = updated_users;

    invalidate_user_sessions(&state, &target_username).await;

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("用户【{}】密码已重置", target_username)
    })))
}

pub async fn admin_reset_user_config_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_username): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;

    if let Err(msg) = crate::security::validate_username(&target_username) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": msg })),
        ));
    }
    let _guard = state.lock_user_config(&target_username).await;
    check_admin_with_data_lock(&state, &headers).await?;
    let clean_uname = state
        .users
        .read()
        .await
        .iter()
        .find(|user| user.username.eq_ignore_ascii_case(&target_username))
        .map(|user| user.username.clone())
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "用户不存在" })),
            )
        })?;
    let current = crate::api::config_handlers::load_user_config(&state.config_dir, &clean_uname)
        .await
        .map_err(internal_error)?;
    let next_revision = current.revision.checked_add(1).ok_or_else(|| {
        (
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "error": "配置 revision 已达到上限，无法重置"
            })),
        )
    })?;
    let empty_cfg = UserConfig {
        revision: next_revision,
        ..UserConfig::default()
    };
    save_user_config_to_disk(&state.config_dir, &clean_uname, &empty_cfg)
        .await
        .map_err(internal_error)?;
    let mut token_index = state.subscription_tokens.write().await;
    token_index.remove(&current.subscription_token);
    token_index.insert(empty_cfg.subscription_token.clone(), clean_uname.clone());

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("用户【{}】的配置已成功重置初始化", clean_uname)
    })))
}

pub async fn public_system_settings_handler(
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "success": true,
        "allowRegistration": state.allow_registration
    }))
}

// ── Persistence Helpers ──────────────────────────────────────────────────────

pub async fn save_users_to_disk(config_dir: &str, users: &[User]) -> Result<(), String> {
    let document = crate::models::UsersDocument::new(users.to_vec());
    crate::storage::write_json_atomic(&crate::storage::users_path(config_dir), &document).await
}

pub(crate) async fn load_user_secret_from_disk(
    config_dir: &str,
    username: &str,
) -> Result<String, String> {
    let users_file = crate::storage::users_path(config_dir);
    let content = crate::storage::read_to_string_limited(&users_file, 4 * 1024 * 1024)
        .await
        .map_err(|error| format!("读取 users.json 失败: {error}"))?;
    serde_json::from_str::<crate::models::UsersDocument>(&content)
        .map_err(|error| format!("users.json 不是当前格式: {error}"))?
        .into_current_users()?
        .into_iter()
        .find(|user| user.username.eq_ignore_ascii_case(username))
        .map(|user| user.password_hash)
        .ok_or_else(|| format!("用户 {username} 不存在，无法读写其配置"))
}

pub async fn save_user_config_to_disk(
    config_dir: &str,
    username: &str,
    config: &UserConfig,
) -> Result<(), String> {
    let user_secret = load_user_secret_from_disk(config_dir, username).await?;
    save_user_config_to_disk_with_secret(config_dir, username, config, &user_secret).await
}

async fn encrypt_user_config(
    username: &str,
    config: &UserConfig,
    user_secret: &str,
) -> Result<serde_json::Value, String> {
    crate::api::config_handlers::validate_user_config_data(config)?;
    let config_json =
        serde_json::to_value(config).map_err(|error| format!("序列化用户配置失败: {error}"))?;
    let secret = user_secret.to_string();
    let username_owned = username.to_string();
    tokio::task::spawn_blocking(move || {
        crate::engine::crypto::encrypt_user_config_bundle(&config_json, &secret, &username_owned)
    })
    .await
    .map_err(|error| format!("配置加密任务失败: {error}"))?
}

pub(crate) async fn save_user_config_to_disk_with_secret(
    config_dir: &str,
    username: &str,
    config: &UserConfig,
    user_secret: &str,
) -> Result<(), String> {
    let encrypted = encrypt_user_config(username, config, user_secret).await?;
    let file = crate::storage::user_config_path(config_dir, username)?;
    crate::storage::write_json_atomic(&file, &encrypted).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with_user(user: User, expires_at: chrono::DateTime<chrono::Utc>) -> AppState {
        let mut sessions = std::collections::HashMap::new();
        sessions.insert(
            "session-token".to_string(),
            Session {
                username: user.username.clone(),
                expires_at,
            },
        );
        AppState {
            config_dir: std::env::temp_dir().to_string_lossy().to_string(),
            data_lock: Arc::new(RwLock::new(())),
            users: Arc::new(RwLock::new(vec![user])),
            sessions: Arc::new(RwLock::new(sessions)),
            subscription_tokens: Arc::new(RwLock::new(std::collections::HashMap::new())),
            config_locks: Arc::new(RwLock::new(std::collections::HashMap::new())),
            access_log_lock: Arc::new(RwLock::new(())),
            access_log_locks: Arc::new(RwLock::new(std::collections::HashMap::new())),
            audit_lock: Arc::new(Mutex::new(())),
            alias_hits: Arc::new(RwLock::new(std::collections::HashMap::new())),
            backup_lock: Arc::new(Mutex::new(())),
            public_job_semaphore: Arc::new(Semaphore::new(MAX_PUBLIC_JOBS)),
            fetcher: Arc::new(crate::engine::SubscriptionFetcher::new()),
            rate_limiter: crate::security::RateLimiter::new(),
            allow_registration: false,
            trust_proxy: false,
        }
    }

    fn user(role: &str, disabled: bool) -> User {
        User {
            username: "test-user".to_string(),
            password_hash: "$2b$10$123456789012345678901u12345678901234567890123456789012"
                .to_string(),
            role: role.to_string(),
            created_at: None,
            disabled: Some(disabled),
            disabled_until: None,
            disabled_reason: None,
        }
    }

    fn auth_headers() -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("authorization", "Bearer session-token".parse().unwrap());
        headers
    }

    #[tokio::test]
    async fn normal_user_cannot_pass_admin_check() {
        let state = state_with_user(
            user("user", false),
            chrono::Utc::now() + chrono::Duration::hours(1),
        );
        let error = check_admin(&state, &auth_headers()).await.unwrap_err();
        assert_eq!(error.0, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn accepts_cookie_sessions_and_marks_https_cookies_secure() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            "theme=dark; subhub_session=session-token; other=value"
                .parse()
                .unwrap(),
        );
        assert_eq!(session_token(&headers), Some("session-token"));

        let state = state_with_user(
            user("user", false),
            chrono::Utc::now() + chrono::Duration::hours(1),
        );
        assert_eq!(
            check_auth(&state, &headers).await.unwrap().username,
            "test-user"
        );

        headers.insert(
            "forwarded",
            "for=192.0.2.10; Proto=\"HTTPS\"".parse().unwrap(),
        );
        let untrusted_cookie = session_cookie_header("session-token", &headers, false, 86_400)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(!untrusted_cookie.contains("Secure"));

        let cookie = session_cookie_header("session-token", &headers, true, 86_400)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(cookie.contains("HttpOnly"));
        assert!(cookie.contains("SameSite=Strict"));
        assert!(cookie.contains("Secure"));
        assert!(cookie.contains("Max-Age=86400"));
    }

    #[tokio::test]
    async fn disabled_user_session_is_rejected() {
        let state = state_with_user(
            user("user", true),
            chrono::Utc::now() + chrono::Duration::hours(1),
        );
        let error = check_auth(&state, &auth_headers()).await.unwrap_err();
        assert_eq!(error.0, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn expired_session_is_removed() {
        let state = state_with_user(
            user("admin", false),
            chrono::Utc::now() - chrono::Duration::seconds(1),
        );
        let error = check_auth(&state, &auth_headers()).await.unwrap_err();
        assert_eq!(error.0, StatusCode::UNAUTHORIZED);
        assert!(state.sessions.read().await.is_empty());
    }

    #[tokio::test]
    async fn session_status_is_always_successful_without_exposing_auth_errors() {
        let state = state_with_user(
            user("user", false),
            chrono::Utc::now() + chrono::Duration::hours(1),
        );

        let anonymous = session_status_handler(State(state.clone()), HeaderMap::new()).await;
        assert_eq!(anonymous.0["success"], true);
        assert_eq!(anonymous.0["authenticated"], false);
        assert!(anonymous.0.get("username").is_none());

        let authenticated = session_status_handler(State(state), auth_headers()).await;
        assert_eq!(authenticated.0["success"], true);
        assert_eq!(authenticated.0["authenticated"], true);
        assert_eq!(authenticated.0["username"], "test-user");
        assert_eq!(authenticated.0["role"], "user");
    }

    #[tokio::test]
    async fn restore_authorization_rejects_a_cleared_session() {
        let state = state_with_user(
            user("admin", false),
            chrono::Utc::now() + chrono::Duration::hours(1),
        );
        assert!(
            validate_admin_session_with_data_lock(&state, "session-token", "test-user")
                .await
                .is_ok()
        );

        state.sessions.write().await.clear();
        assert!(
            validate_admin_session_with_data_lock(&state, "session-token", "test-user")
                .await
                .is_err()
        );
    }
}
