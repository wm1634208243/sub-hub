use crate::api::auth_handlers::{save_user_config_to_disk, save_users_to_disk, AppState};
use crate::api::config_handlers::load_user_config;
use crate::models::{User, UserConfig};
use axum::{
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{Json, Response},
};
use serde::Deserialize;
use std::path::Path as FilePath;

// ── Backup Export & Restore ──────────────────────────────────────────────────

pub async fn admin_backup_export_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let admin_user = crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let uname = admin_user.username;

    let users = state.users.read().await;
    let mut configs = serde_json::Map::new();

    for u in users.iter() {
        let cfg = load_user_config(&state.config_dir, &u.username, &u.password_hash).await;
        configs.insert(
            u.username.clone(),
            serde_json::to_value(cfg).unwrap_or(serde_json::Value::Null),
        );
    }

    let user_count = users.len();
    Ok(Json(serde_json::json!({
        "schemaVersion": 1,
        "version": env!("CARGO_PKG_VERSION"),
        "usersCount": user_count,
        "exportedAt": chrono::Utc::now().to_rfc3339(),
        "exportedBy": uname,
        "users": *users,
        "configs": configs
    })))
}

pub async fn admin_backup_restore_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let admin = crate::api::auth_handlers::check_admin(&state, &headers).await?;

    if let Some(users_val) = payload.get("users") {
        if let Ok(new_users) = serde_json::from_value::<Vec<User>>(users_val.clone()) {
            let mut users = state.users.write().await;
            *users = new_users.clone();
            save_users_to_disk(&state.config_dir, &new_users)
                .await
                .map_err(|e| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({ "error": e })),
                    )
                })?;
        }
    }

    if let Some(configs_val) = payload.get("configs").and_then(|v| v.as_object()) {
        for (uname, cfg_val) in configs_val {
            if let Ok(cfg) = serde_json::from_value::<UserConfig>(cfg_val.clone()) {
                save_user_config_to_disk(&state.config_dir, uname, &cfg)
                    .await
                    .map_err(|e| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(serde_json::json!({ "error": e })),
                        )
                    })?;
            }
        }
    }

    crate::audit::record_admin_action(
        &state,
        &admin.username,
        &headers,
        None,
        "backup.restore_upload",
        "system",
        "success",
        200,
    )
    .await;

    Ok(Json(
        serde_json::json!({ "success": true, "message": "系统数据已成功从备份快照完全还原！" }),
    ))
}

pub async fn admin_get_backups_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let settings = crate::backup::load_backup_settings(&state.config_dir).await;
    let archives = crate::backup::list_backup_archives(&state.config_dir).await;
    Ok(Json(serde_json::json!({
        "settings": settings,
        "archives": archives
    })))
}

pub async fn admin_save_backup_settings_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<crate::backup::BackupSettings>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    crate::backup::save_backup_settings(&state.config_dir, &payload)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;
    Ok(Json(
        serde_json::json!({ "success": true, "settings": payload }),
    ))
}

pub async fn admin_create_backup_archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let info = crate::backup::create_backup_archive(&state.config_dir, &state, "manual")
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;
    Ok(Json(
        serde_json::json!({ "success": true, "archive": info }),
    ))
}

pub async fn admin_restore_backup_archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let filename = payload
        .get("filename")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "缺少 filename 参数" })),
            )
        })?;

    crate::backup::restore_backup_archive(&state.config_dir, &state, filename)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;

    Ok(Json(
        serde_json::json!({ "success": true, "message": format!("已成功从快照 {} 完整还原系统数据！", filename) }),
    ))
}

pub async fn admin_delete_backup_archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(filename): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    crate::backup::delete_backup_archive(&state.config_dir, &filename)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
        })?;
    Ok(Json(
        serde_json::json!({ "success": true, "message": "备份快照已成功删除" }),
    ))
}

#[derive(Debug, Deserialize)]
pub struct BatchDeleteBackupsPayload {
    #[serde(default)]
    pub filenames: Vec<String>,
}

pub async fn admin_batch_delete_backups_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<BatchDeleteBackupsPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let mut count = 0;
    for filename in &payload.filenames {
        if crate::backup::delete_backup_archive(&state.config_dir, filename)
            .await
            .is_ok()
        {
            count += 1;
        }
    }
    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("已成功批量删除 {} 份快照", count),
        "deletedCount": count
    })))
}

pub async fn admin_clear_all_backups_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let list = crate::backup::list_backup_archives(&state.config_dir).await;
    let total = list.len();
    for b in list {
        let _ = crate::backup::delete_backup_archive(&state.config_dir, &b.filename).await;
    }
    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("已清空全部 {} 份快照文件", total),
        "clearedCount": total
    })))
}

pub async fn admin_download_backup_archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(filename): Path<String>,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    crate::api::auth_handlers::check_admin(&state, &headers).await?;
    let clean = filename.trim();
    if clean.contains("..")
        || clean.contains('/')
        || clean.contains('\\')
        || !clean.ends_with(".json")
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "非法文件名" })),
        ));
    }
    let target = FilePath::new(&state.config_dir).join("backups").join(clean);
    if !target.exists() {
        return Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "文件不存在" })),
        ));
    }
    let bytes = tokio::fs::read(&target).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
    })?;

    let res = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{clean}\""),
        )
        .body(axum::body::Body::from(bytes))
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
        })?;

    Ok(res)
}
