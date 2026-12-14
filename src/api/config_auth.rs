use crate::api::auth_handlers::AppState;
use axum::{
    http::{HeaderMap, StatusCode},
    response::Json,
};

pub async fn get_authenticated_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(String, String), (StatusCode, Json<serde_json::Value>)> {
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
    let user_secret = users
        .iter()
        .find(|u| u.username.to_lowercase() == uname.to_lowercase())
        .map(|u| u.password_hash.clone())
        .unwrap_or_else(|| "subhub_master_secret_fallback_v1".to_string());

    Ok((uname, user_secret))
}
