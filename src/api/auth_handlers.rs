use crate::models::{PublicUserView, User, UserConfig};
use axum::{
    extract::{ConnectInfo, Path, State},
    http::{HeaderMap, StatusCode},
    response::Json,
};
use serde::Deserialize;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::AsyncWriteExt;
use tokio::sync::RwLock;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SessionInfo {
    pub username: String,
    pub created_at: u64,
    pub expires_at: u64,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct PasswordChangeJournal {
    files: Vec<JournalFile>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct JournalFile {
    path: String,
    content: Vec<u8>,
}

#[derive(Clone)]
pub struct AppState {
    pub config_dir: String,
    pub users: Arc<RwLock<Vec<User>>>,
    pub sessions: Arc<RwLock<std::collections::HashMap<String, SessionInfo>>>, // token -> SessionInfo
    pub fetcher: Arc<crate::engine::SubscriptionFetcher>,
    pub rate_limiter: crate::security::RateLimiter,
    pub subscription_refresh_status:
        Arc<RwLock<std::collections::HashMap<String, serde_json::Value>>>,
    pub client_ip: crate::security::ClientIpPolicy,
    pub audit_lock: Arc<tokio::sync::Mutex<()>>,
    pub alias_hits: Arc<RwLock<std::collections::HashMap<String, u64>>>,
}

pub fn is_account_disabled(user: &User) -> bool {
    if user.disabled.unwrap_or(false) {
        return true;
    }
    if let Some(until) = &user.disabled_until {
        if let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(until) {
            if parsed.with_timezone(&chrono::Utc) > chrono::Utc::now() {
                return true;
            }
        }
    }
    false
}

#[derive(Deserialize)]
pub struct LoginPayload {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct RegisterPayload {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct CreateUserPayload {
    pub username: String,
    pub password: String,
    #[serde(default = "default_role")]
    pub role: String,
}

fn default_role() -> String {
    "user".to_string()
}

#[derive(Deserialize)]
pub struct ChangePwdPayload {
    #[serde(alias = "oldPassword", alias = "old_password")]
    pub old_password: String,
    #[serde(alias = "newPassword", alias = "new_password")]
    pub new_password: String,
}

#[derive(Deserialize)]
pub struct ResetPwdPayload {
    #[serde(alias = "newPassword", alias = "new_password", alias = "password")]
    pub new_password: String,
}

#[derive(Deserialize)]
pub struct UpdateRolePayload {
    pub role: String,
}

#[derive(Deserialize)]
pub struct UpdateStatusPayload {
    #[serde(default)]
    pub disabled: bool,
    #[serde(alias = "disabledUntil", alias = "disabled_until")]
    pub disabled_until: Option<String>,
    #[serde(alias = "durationMinutes", alias = "duration_minutes")]
    pub duration_minutes: Option<i64>,
    pub reason: Option<String>,
}

// ── Auth Helpers ─────────────────────────────────────────────────────────────

pub async fn check_auth(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<User, (StatusCode, Json<serde_json::Value>)> {
    let auth_header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let token = auth_header
        .strip_prefix("Bearer ")
        .unwrap_or_default()
        .trim();

    let sessions = state.sessions.read().await;
    let session = sessions.get(token).ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "未登录或会话已过期" })),
        )
    })?;

    let now = chrono::Utc::now().timestamp() as u64;
    if now > session.expires_at {
        drop(sessions);
        let mut write_sessions = state.sessions.write().await;
        write_sessions.remove(token);
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "会话已过期，请重新登录" })),
        ));
    }
    let uname = session.username.clone();
    drop(sessions);

    let users = state.users.read().await;
    let user = users
        .iter()
        .find(|u| u.username.to_lowercase() == uname.to_lowercase())
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "error": "用户不存在" })),
            )
        })?;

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

#[derive(Debug, PartialEq, Eq)]
pub enum LoginDecision {
    Success,
    BadCredentials,
    Disabled { reason: String },
}

/// Password verification comes first so a disabled account is indistinguishable
/// from a wrong password until the password itself is correct.
pub fn decide_login(
    password_ok: bool,
    disabled: bool,
    disabled_reason: Option<&str>,
) -> LoginDecision {
    if !password_ok {
        LoginDecision::BadCredentials
    } else if disabled {
        LoginDecision::Disabled {
            reason: disabled_reason.unwrap_or("账号已被封禁").to_string(),
        }
    } else {
        LoginDecision::Success
    }
}

pub async fn find_user_by_subscription_token(state: &AppState, token: &str) -> Option<User> {
    let token = token.trim();
    if token.len() < 8 || token.len() > 128 {
        return None;
    }
    if !token
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return None;
    }
    let users = state.users.read().await.clone();
    for user in users {
        let cfg = crate::api::config_handlers::load_user_config(
            &state.config_dir,
            &user.username,
            &user.password_hash,
        )
        .await;
        if cfg.subscription_token == token {
            return Some(user);
        }
    }
    None
}

async fn verify_password_async(password: String, hash: String) -> bool {
    tokio::task::spawn_blocking(move || bcrypt::verify(password, &hash).unwrap_or(false))
        .await
        .unwrap_or(false)
}

async fn hash_password_async(password: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || bcrypt::hash(password, 10))
        .await
        .map_err(|e| format!("密码哈希任务失败: {e}"))?
        .map_err(|e| format!("密码哈希失败: {e}"))
}

async fn run_dummy_bcrypt_async(password: String) {
    let _ =
        tokio::task::spawn_blocking(move || crate::security::dummy_bcrypt_verify(&password)).await;
}

fn validate_password_length(password: &str) -> Result<(), &'static str> {
    if password.len() < 4 {
        return Err("密码至少 4 个字节");
    }
    if password.len() > 72 {
        return Err("密码不能超过 72 个字节");
    }
    Ok(())
}

// ── Auth APIs ────────────────────────────────────────────────────────────────

pub async fn login_handler(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let client_ip = crate::security::extract_client_ip(Some(addr.ip()), &headers, &state.client_ip);
    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let ip_key = format!("login_ip:{client_ip}");
    let uname = payload.username.trim().to_lowercase();
    if payload.password.len() > 72 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "密码不能超过 72 个字节" })),
        ));
    }
    let pair_key = format!("login_pair:{client_ip}:{uname}");

    use std::time::Duration;
    if let Err(remaining) = state
        .rate_limiter
        .check_and_record(
            &format!("login_request_ip:{client_ip}"),
            61,
            Duration::from_secs(60),
            Duration::from_secs(60),
        )
        .await
    {
        let secs = remaining.as_secs().max(1);
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({
                "error": format!("登录请求过于频繁，请等待 {} 秒后再试", secs)
            })),
        ));
    }

    // 1. Check IP + IP/username pair limits (anti brute force, no global username lockout)
    if let Err(remaining) = state.rate_limiter.check(&ip_key).await {
        let secs = remaining.as_secs().max(1);
        crate::api::record_access_log(
            &state.config_dir,
            &uname,
            &client_ip,
            ua,
            "🚫 登录爆破拦截",
            429,
            &format!("该 IP 密码错误次数过多，触发系统防护，剩余锁定 {secs} 秒"),
        )
        .await;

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
                "error": format!("该来源的登录尝试已被临时锁定，请等待 {} 秒后再试", secs)
            })),
        ));
    }

    // 2. Lookup User
    let user = {
        let users = state.users.read().await;
        users
            .iter()
            .find(|u| u.username.to_lowercase() == uname)
            .cloned()
    };

    let (password_ok, user_data) = match user {
        Some(user) => {
            let valid =
                verify_password_async(payload.password.clone(), user.password_hash.clone()).await;
            (valid, Some(user))
        }
        None => {
            // 保持用户名不存在时的耗时均衡，同时避免 bcrypt 阻塞异步运行时。
            run_dummy_bcrypt_async(payload.password.clone()).await;
            (false, None)
        }
    };

    let decision = decide_login(
        password_ok && user_data.is_some(),
        user_data
            .as_ref()
            .and_then(|user| user.disabled)
            .unwrap_or(false),
        user_data
            .as_ref()
            .and_then(|user| user.disabled_reason.as_deref()),
    );

    if let LoginDecision::Disabled { reason } = decision {
        state.rate_limiter.record_success(&pair_key).await;
        return Err((
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "error": format!("该账号已被禁用: {}", reason) })),
        ));
    }

    // 3. Handle Failure (5 failed attempts within 15 min -> 15 min lock)
    if !matches!(decision, LoginDecision::Success) {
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

        crate::api::record_access_log(
            &state.config_dir,
            &uname,
            &client_ip,
            ua,
            "❌ 登录失败",
            401,
            &detail,
        )
        .await;

        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "用户名或密码错误" })),
        ));
    }

    let user = user_data.unwrap();

    // 4. Success -> Reset failed counters
    state.rate_limiter.record_success(&ip_key).await;
    state.rate_limiter.record_success(&pair_key).await;

    use rand::Rng;
    let token: String = (0..32)
        .map(|_| format!("{:02x}", rand::thread_rng().gen::<u8>()))
        .collect();

    let now = chrono::Utc::now().timestamp() as u64;
    let expires_at = now + 7 * 86400; // 7-day session lifetime

    let mut sessions = state.sessions.write().await;
    sessions.insert(
        token.clone(),
        SessionInfo {
            username: user.username.clone(),
            created_at: now,
            expires_at,
        },
    );

    crate::api::record_access_log(
        &state.config_dir,
        &user.username,
        &client_ip,
        ua,
        "🔑 账号登录成功",
        200,
        "身份鉴权通过，颁发安全 Session 令牌",
    )
    .await;

    Ok(Json(serde_json::json!({
        "success": true,
        "token": token,
        "username": user.username,
        "role": user.role
    })))
}

pub async fn register_handler(
    State(state): State<AppState>,
    Json(payload): Json<RegisterPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let uname = payload.username.trim().to_string();
    let settings = crate::models::load_system_settings(&state.config_dir).await;
    let existing_users = state.users.read().await.len();
    if !crate::models::registration_is_open(&settings, existing_users) {
        return Err((
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "error": "管理员已关闭公开注册" })),
        ));
    }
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
    if let Err(error) = validate_password_length(&payload.password) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": error })),
        ));
    }

    let mut users = state.users.write().await;
    if users
        .iter()
        .any(|u| u.username.to_lowercase() == uname.to_lowercase())
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "用户名已存在" })),
        ));
    }

    let is_first_user = users.is_empty();
    let role = if is_first_user { "admin" } else { "user" };

    let password_hash = hash_password_async(payload.password.clone())
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    let new_user = User {
        username: uname.clone(),
        password_hash,
        role: role.to_string(),
        created_at: Some(chrono::Utc::now().to_rfc3339()),
        disabled: Some(false),
        disabled_until: None,
        disabled_reason: None,
    };

    users.push(new_user);
    save_users_to_disk(&state.config_dir, &users)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    let user_cfg = UserConfig::default();
    save_user_config_to_disk(&state.config_dir, &uname, &user_cfg)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    use rand::Rng;
    let token: String = (0..32)
        .map(|_| format!("{:02x}", rand::thread_rng().gen::<u8>()))
        .collect();

    let now = chrono::Utc::now().timestamp() as u64;
    let expires_at = now + 7 * 86400; // 7-day session lifetime

    let mut sessions = state.sessions.write().await;
    sessions.insert(
        token.clone(),
        SessionInfo {
            username: uname.clone(),
            created_at: now,
            expires_at,
        },
    );

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "注册成功并已自动登录",
        "token": token,
        "username": uname,
        "role": role
    })))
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

pub async fn logout_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let auth_header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let token = auth_header
        .strip_prefix("Bearer ")
        .unwrap_or_default()
        .trim();
    if !token.is_empty() {
        let mut sessions = state.sessions.write().await;
        sessions.remove(token);
    }
    Ok(Json(
        serde_json::json!({ "success": true, "message": "已成功退出登录" }),
    ))
}

pub async fn change_password_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<ChangePwdPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let curr_user = check_auth(&state, &headers).await?;

    let is_valid = verify_password_async(
        payload.old_password.clone(),
        curr_user.password_hash.clone(),
    )
    .await;
    if !is_valid {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "原密码错误" })),
        ));
    }

    if let Err(error) = validate_password_length(&payload.new_password) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": error })),
        ));
    }

    // 1. Load user config with the OLD secret BEFORE updating hash!
    let user_cfg = crate::api::config_handlers::load_user_config(
        &state.config_dir,
        &curr_user.username,
        &curr_user.password_hash,
    )
    .await;

    let new_hash = hash_password_async(payload.new_password.clone())
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    let mut users = state.users.write().await;
    let mut updated_users = users.clone();
    let Some(user) = updated_users
        .iter_mut()
        .find(|u| u.username.eq_ignore_ascii_case(&curr_user.username))
    else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "用户不存在" })),
        ));
    };
    user.password_hash = new_hash.clone();
    persist_password_change(
        &state.config_dir,
        &updated_users,
        &curr_user.username,
        &new_hash,
        &user_cfg,
    )
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        )
    })?;
    *users = updated_users;

    // 3. Invalidate existing sessions for this user
    let mut sessions = state.sessions.write().await;
    sessions.retain(|_, u| u.username.to_lowercase() != curr_user.username.to_lowercase());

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

    let users = state.users.read().await;
    let list = users
        .iter()
        .map(|u| PublicUserView {
            username: u.username.clone(),
            role: u.role.clone(),
            created_at: u.created_at.clone(),
            disabled: u.disabled.unwrap_or(false),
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
    let admin = check_admin(&state, &headers).await?;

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
    if let Err(error) = validate_password_length(&payload.password) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": error })),
        ));
    }

    let mut users = state.users.write().await;
    if users
        .iter()
        .any(|u| u.username.to_lowercase() == uname.to_lowercase())
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "用户名已存在" })),
        ));
    }

    let password_hash = hash_password_async(payload.password.clone())
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;
    let new_user = User {
        username: uname.clone(),
        password_hash,
        role: if payload.role == "admin" {
            "admin".into()
        } else {
            "user".into()
        },
        created_at: Some(chrono::Utc::now().to_rfc3339()),
        disabled: Some(false),
        disabled_until: None,
        disabled_reason: None,
    };

    users.push(new_user);
    save_users_to_disk(&state.config_dir, &users)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    let user_cfg = UserConfig::default();
    save_user_config_to_disk(&state.config_dir, &uname, &user_cfg)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    crate::audit::record_admin_action(
        &state,
        &admin.username,
        &headers,
        None,
        "user.create",
        &uname,
        "success",
        200,
    )
    .await;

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

    let mut users = state.users.write().await;
    let initial_len = users.len();
    users.retain(|u| u.username.to_lowercase() != target_username.to_lowercase());

    if users.len() == initial_len {
        return Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "用户不存在" })),
        ));
    }

    save_users_to_disk(&state.config_dir, &users)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    // Delete user config files across all candidate directories
    let uname_lower = target_username.to_lowercase();
    let _ = tokio::fs::remove_file(
        std::path::Path::new(&state.config_dir).join(format!("user_{uname_lower}.json")),
    )
    .await;
    let _ = tokio::fs::remove_file(
        std::path::Path::new(&state.config_dir)
            .join("configs")
            .join(format!("{uname_lower}.json")),
    )
    .await;
    let _ = tokio::fs::remove_file(
        std::path::Path::new(&state.config_dir).join(format!("{uname_lower}.json")),
    )
    .await;

    crate::audit::record_admin_action(
        &state,
        &curr_user.username,
        &headers,
        None,
        "user.delete",
        &target_username,
        "success",
        200,
    )
    .await;

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("用户 {} 已删除", target_username)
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

    let mut users = state.users.write().await;
    let user = users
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

    save_users_to_disk(&state.config_dir, &users)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    // Invalidate sessions for banned user
    if payload.disabled {
        let mut sessions = state.sessions.write().await;
        sessions.retain(|_, s| s.username.to_lowercase() != target_username.to_lowercase());
    }

    let msg = if payload.disabled {
        format!("已成功禁用用户【{target_username}】")
    } else {
        format!("已成功解禁用户【{target_username}】")
    };

    crate::audit::record_admin_action(
        &state,
        &curr_user.username,
        &headers,
        None,
        if payload.disabled {
            "user.disable"
        } else {
            "user.enable"
        },
        &target_username,
        "success",
        200,
    )
    .await;

    Ok(Json(serde_json::json!({ "success": true, "message": msg })))
}

pub async fn user_role_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_username): Path<String>,
    Json(payload): Json<UpdateRolePayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let curr_user = check_admin(&state, &headers).await?;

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

    let mut users = state.users.write().await;
    let user = users
        .iter_mut()
        .find(|u| u.username.to_lowercase() == target_username.to_lowercase())
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "用户不存在" })),
            )
        })?;

    user.role = new_role.clone();
    save_users_to_disk(&state.config_dir, &users)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    crate::audit::record_admin_action(
        &state,
        &curr_user.username,
        &headers,
        None,
        "user.role_update",
        &target_username,
        "success",
        200,
    )
    .await;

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
    let admin = check_admin(&state, &headers).await?;

    if let Err(msg) = crate::security::validate_username(&target_username) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": msg })),
        ));
    }

    if let Err(error) = validate_password_length(&payload.new_password) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": error })),
        ));
    }

    let current_user = {
        let users = state.users.read().await;
        users
            .iter()
            .find(|u| u.username.eq_ignore_ascii_case(&target_username))
            .cloned()
    }
    .ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "用户不存在" })),
        )
    })?;
    let old_hash = current_user.password_hash.clone();
    let user_cfg = crate::api::config_handlers::load_user_config(
        &state.config_dir,
        &target_username,
        &old_hash,
    )
    .await;
    let new_hash = hash_password_async(payload.new_password.clone())
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    let mut users = state.users.write().await;
    let mut updated_users = users.clone();
    let Some(user) = updated_users
        .iter_mut()
        .find(|u| u.username.eq_ignore_ascii_case(&target_username))
    else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "用户不存在" })),
        ));
    };
    if user.password_hash != old_hash {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "用户密码已被其他操作更新，请重试" })),
        ));
    }
    user.password_hash = new_hash.clone();
    persist_password_change(
        &state.config_dir,
        &updated_users,
        &target_username,
        &new_hash,
        &user_cfg,
    )
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        )
    })?;
    *users = updated_users;

    // Invalidate existing sessions for this user
    let mut sessions = state.sessions.write().await;
    sessions.retain(|_, s| s.username.to_lowercase() != target_username.to_lowercase());

    crate::audit::record_admin_action(
        &state,
        &admin.username,
        &headers,
        None,
        "user.reset_password",
        &target_username,
        "success",
        200,
    )
    .await;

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
    let admin = check_admin(&state, &headers).await?;

    let clean_uname = target_username.trim().to_string();
    let mut empty_cfg = UserConfig::default();
    empty_cfg.subscriptions = Vec::new();
    empty_cfg.subscription_token = crate::models::default_token();
    save_user_config_to_disk(&state.config_dir, &clean_uname, &empty_cfg)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    crate::audit::record_admin_action(
        &state,
        &admin.username,
        &headers,
        None,
        "user.reset_config",
        &clean_uname,
        "success",
        200,
    )
    .await;

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("用户【{}】订阅与节点配置已成功清空归零！", clean_uname)
    })))
}

pub async fn admin_get_system_settings_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let settings = crate::models::load_system_settings(&state.config_dir).await;
    Ok(Json(
        serde_json::to_value(settings).unwrap_or(serde_json::Value::Null),
    ))
}

pub async fn admin_save_system_settings_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(patch): Json<crate::models::SystemSettingsPatch>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let mut settings = crate::models::load_system_settings(&state.config_dir).await;
    crate::models::apply_system_settings_patch(&mut settings, patch).map_err(|error| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": error })),
        )
    })?;
    crate::models::save_system_settings(&state.config_dir, &settings)
        .await
        .map_err(|error| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": error })),
            )
        })?;
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "系统设置保存成功",
        "settings": settings
    })))
}

pub fn public_settings_view(settings: &crate::models::SystemSettings) -> serde_json::Value {
    serde_json::json!({
        "success": true,
        "serverPort": settings.server_port,
        "allowRegistration": settings.allow_registration,
        "customDomain": settings.custom_domain,
        "enableHttpsRedirect": settings.enable_https_redirect,
        "runtime": settings.runtime
    })
}

pub async fn public_system_settings_handler(
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    let settings = crate::models::load_system_settings(&state.config_dir).await;
    Json(public_settings_view(&settings))
}

// ── Persistence Helpers ──────────────────────────────────────────────────────

pub async fn save_users_to_disk(config_dir: &str, users: &[User]) -> Result<(), String> {
    let file = std::path::Path::new(config_dir).join("users.json");
    let content =
        serde_json::to_vec_pretty(users).map_err(|e| format!("序列化用户列表失败: {e}"))?;
    atomic_write_file(&file, &content)
        .await
        .map_err(|e| format!("保存用户列表失败: {e}"))
}

pub async fn save_user_config_to_disk(
    config_dir: &str,
    username: &str,
    config: &UserConfig,
) -> Result<(), String> {
    let uname_lower = username.trim().to_lowercase();
    let users_file = std::path::Path::new(config_dir).join("users.json");
    let content = tokio::fs::read_to_string(&users_file)
        .await
        .map_err(|e| format!("读取用户列表失败，拒绝以明文保存配置: {e}"))?;
    let users: Vec<User> = serde_json::from_str(&content)
        .map_err(|e| format!("用户列表格式无效，拒绝保存配置: {e}"))?;
    let secret = users
        .iter()
        .find(|u| u.username.to_lowercase() == uname_lower)
        .map(|u| u.password_hash.as_str())
        .ok_or_else(|| "用户不存在，拒绝保存配置".to_string())?;
    save_user_config_with_secret(config_dir, &uname_lower, config, secret).await
}

fn serialize_user_config_with_secret(
    username: &str,
    config: &UserConfig,
    secret: &str,
) -> Result<Vec<u8>, String> {
    let config_value =
        serde_json::to_value(config).map_err(|e| format!("序列化用户配置失败: {e}"))?;
    let encrypted =
        crate::engine::crypto::encrypt_user_config_bundle(&config_value, secret, username)?;
    serde_json::to_vec_pretty(&encrypted).map_err(|e| format!("序列化加密配置失败: {e}"))
}

pub async fn save_user_config_with_secret(
    config_dir: &str,
    username: &str,
    config: &UserConfig,
    secret: &str,
) -> Result<(), String> {
    let uname_lower = username.trim().to_lowercase();
    let serialized = serialize_user_config_with_secret(&uname_lower, config, secret)?;

    let root_file = std::path::Path::new(config_dir).join(format!("user_{uname_lower}.json"));
    let configs_dir = std::path::Path::new(config_dir).join("configs");
    crate::storage::ensure_private_directory(&configs_dir)
        .await
        .map_err(|e| format!("创建配置目录失败: {e}"))?;
    let legacy_file = configs_dir.join(format!("{uname_lower}.json"));

    // 主文件先原子替换；兼容副本失败只告警，不覆盖已经成功保存的主数据结果。
    atomic_write_file(&root_file, &serialized)
        .await
        .map_err(|e| format!("写入用户配置失败: {e}"))?;
    if let Err(error) = atomic_write_file(&legacy_file, &serialized).await {
        tracing::warn!("更新用户配置兼容副本失败 ({}): {}", uname_lower, error);
    }
    Ok(())
}

async fn persist_password_change(
    config_dir: &str,
    updated_users: &[User],
    username: &str,
    new_hash: &str,
    config: &UserConfig,
) -> Result<(), String> {
    let uname_lower = username.trim().to_lowercase();
    let users_content =
        serde_json::to_vec_pretty(updated_users).map_err(|e| format!("序列化用户列表失败: {e}"))?;
    let config_content = serialize_user_config_with_secret(&uname_lower, config, new_hash)?;
    let journal = PasswordChangeJournal {
        files: vec![
            JournalFile {
                path: "users.json".to_string(),
                content: users_content,
            },
            JournalFile {
                path: format!("user_{uname_lower}.json"),
                content: config_content.clone(),
            },
            JournalFile {
                path: format!("configs/{uname_lower}.json"),
                content: config_content,
            },
        ],
    };
    let journal_content =
        serde_json::to_vec(&journal).map_err(|e| format!("序列化密码变更事务失败: {e}"))?;
    let journal_path = std::path::Path::new(config_dir).join(".password_change_journal.json");

    // 事务日志先持久化；崩溃恢复统一向前完成整组文件更新，避免密钥状态不一致。
    atomic_write_file(&journal_path, &journal_content)
        .await
        .map_err(|e| format!("写入密码变更事务日志失败: {e}"))?;
    apply_password_change_journal(config_dir).await
}

pub async fn recover_password_change(config_dir: &str) -> Result<(), String> {
    apply_password_change_journal(config_dir).await
}

async fn apply_password_change_journal(config_dir: &str) -> Result<(), String> {
    let journal_path = std::path::Path::new(config_dir).join(".password_change_journal.json");
    let content = match tokio::fs::read(&journal_path).await {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("读取密码变更事务日志失败: {error}")),
    };
    let journal: PasswordChangeJournal = serde_json::from_slice(&content)
        .map_err(|e| format!("密码变更事务日志损坏，拒绝启动: {e}"))?;
    for file in journal.files {
        let relative = std::path::Path::new(&file.path);
        if relative
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
        {
            return Err("密码变更事务日志包含非法路径，拒绝恢复".into());
        }
        atomic_write_file(
            &std::path::Path::new(config_dir).join(relative),
            &file.content,
        )
        .await
        .map_err(|e| format!("恢复密码变更文件失败 ({}): {}", file.path, e))?;
    }
    tokio::fs::remove_file(&journal_path)
        .await
        .map_err(|e| format!("清理密码变更事务日志失败: {e}"))?;
    Ok(())
}

async fn atomic_write_file(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io;
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "配置文件缺少父目录"))?;
    tokio::fs::create_dir_all(parent).await?;
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("config.json");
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

#[cfg(test)]
mod password_recovery_tests {
    use super::*;

    #[tokio::test]
    async fn pending_password_journal_completes_all_file_updates() {
        let dir = std::env::temp_dir().join(format!(
            "subhub_password_recovery_{}",
            rand::random::<u64>()
        ));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        tokio::fs::write(dir.join("users.json"), b"old-users")
            .await
            .unwrap();
        tokio::fs::write(dir.join("user_admin.json"), b"old-config")
            .await
            .unwrap();
        let journal = PasswordChangeJournal {
            files: vec![
                JournalFile {
                    path: "users.json".into(),
                    content: b"new-users".to_vec(),
                },
                JournalFile {
                    path: "user_admin.json".into(),
                    content: b"new-config".to_vec(),
                },
                JournalFile {
                    path: "configs/admin.json".into(),
                    content: b"new-config".to_vec(),
                },
            ],
        };
        let journal_bytes = serde_json::to_vec(&journal).unwrap();
        atomic_write_file(&dir.join(".password_change_journal.json"), &journal_bytes)
            .await
            .unwrap();

        recover_password_change(dir.to_str().unwrap())
            .await
            .unwrap();

        assert_eq!(
            tokio::fs::read(dir.join("users.json")).await.unwrap(),
            b"new-users"
        );
        assert_eq!(
            tokio::fs::read(dir.join("user_admin.json")).await.unwrap(),
            b"new-config"
        );
        assert_eq!(
            tokio::fs::read(dir.join("configs/admin.json"))
                .await
                .unwrap(),
            b"new-config"
        );
        assert!(!dir.join(".password_change_journal.json").exists());
        let _ = tokio::fs::remove_dir_all(dir).await;
    }

    #[test]
    fn disabled_account_is_hidden_until_the_password_matches() {
        assert_eq!(
            decide_login(false, true, Some("违规")),
            LoginDecision::BadCredentials
        );
        assert_eq!(
            decide_login(false, false, None),
            LoginDecision::BadCredentials
        );
        assert_eq!(
            decide_login(true, true, Some("违规")),
            LoginDecision::Disabled {
                reason: "违规".into()
            }
        );
        assert_eq!(decide_login(true, false, None), LoginDecision::Success);
    }
}
