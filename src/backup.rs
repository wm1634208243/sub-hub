use crate::api::auth_handlers::{save_user_config_to_disk, save_users_to_disk};
use crate::api::config_handlers::load_user_config;
use crate::models::{User, UserConfig};
use crate::AppState;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path as FilePath;
use std::time::Duration;

pub const SNAPSHOT_SCHEMA_VERSION: u64 = 1;
pub const BACKUP_SETTINGS_SCHEMA_VERSION: u64 = 1;
pub const MAX_SNAPSHOT_BYTES: usize = 64 * 1024 * 1024;
const RESTORE_TRANSACTION_SCHEMA_VERSION: u64 = 3;
pub type SnapshotContents = (Vec<User>, Vec<(String, UserConfig)>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum RestoreTransactionPhase {
    Prepared,
    Committed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RestoreTransaction {
    schema_version: u64,
    transaction_id: String,
    had_access_logs: bool,
    phase: RestoreTransactionPhase,
}

fn restore_marker_path(config_dir: &str) -> std::path::PathBuf {
    FilePath::new(config_dir).join(".restore-transaction.json")
}

fn validate_transaction_id(transaction_id: &str) -> Result<(), String> {
    if transaction_id.len() == 16
        && transaction_id
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        Ok(())
    } else {
        Err("恢复事务 ID 无效".to_string())
    }
}

async fn remove_restore_marker(marker: &FilePath) -> Result<(), String> {
    tokio::fs::remove_file(marker)
        .await
        .map_err(|error| format!("移除恢复事务标记失败: {error}"))?;
    #[cfg(unix)]
    if let Some(parent) = marker.parent() {
        tokio::fs::File::open(parent)
            .await
            .map_err(|error| format!("打开恢复事务目录失败: {error}"))?
            .sync_all()
            .await
            .map_err(|error| format!("同步恢复事务目录失败: {error}"))?;
    }
    Ok(())
}

pub async fn recover_interrupted_restore(config_dir: &str) -> Result<(), String> {
    let marker = restore_marker_path(config_dir);
    let content = match crate::storage::read_to_string_limited(&marker, 16 * 1024).await {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("读取恢复事务标记失败: {error}")),
    };
    let transaction: RestoreTransaction = serde_json::from_str(&content)
        .map_err(|error| format!("恢复事务标记无效，拒绝启动: {error}"))?;
    if transaction.schema_version != RESTORE_TRANSACTION_SCHEMA_VERSION {
        return Err("恢复事务标记版本无效，拒绝启动".to_string());
    }
    validate_transaction_id(&transaction.transaction_id)?;

    let root = FilePath::new(config_dir);
    let configs_dir = root.join("configs");
    let users_file = crate::storage::users_path(config_dir);
    let previous_configs_dir = root.join(format!(
        ".restore-old-configs-{}",
        transaction.transaction_id
    ));
    let previous_users_file = root.join(format!(
        ".restore-old-users-{}.json",
        transaction.transaction_id
    ));
    let staging_root = root.join(format!(".restore-stage-{}", transaction.transaction_id));
    let access_logs_dir = root.join("access_logs");
    let previous_access_logs_dir = root.join(format!(
        ".restore-old-access-logs-{}",
        transaction.transaction_id
    ));

    if transaction.phase == RestoreTransactionPhase::Committed {
        for (path, label) in [
            (&previous_configs_dir, "旧配置目录"),
            (&previous_access_logs_dir, "旧访问日志目录"),
            (&staging_root, "恢复暂存目录"),
        ] {
            match tokio::fs::remove_dir_all(path).await {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(format!("清理已提交恢复的{label}失败: {error}")),
            }
        }
        match tokio::fs::remove_file(&previous_users_file).await {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("清理已提交恢复的旧用户文件失败: {error}")),
        }
        crate::storage::sync_directory(root).await?;
        remove_restore_marker(&marker).await?;
        tracing::warn!(
            transaction_id = %transaction.transaction_id,
            "检测到已提交但未完成清理的全站恢复事务，已保留新数据并清理旧副本"
        );
        return Ok(());
    }

    if previous_users_file.exists() {
        if users_file.exists() {
            tokio::fs::remove_file(&users_file)
                .await
                .map_err(|error| format!("回滚时移除新用户文件失败: {error}"))?;
        }
        tokio::fs::rename(&previous_users_file, &users_file)
            .await
            .map_err(|error| format!("回滚原用户文件失败: {error}"))?;
    }
    if previous_configs_dir.exists() {
        if configs_dir.exists() {
            tokio::fs::remove_dir_all(&configs_dir)
                .await
                .map_err(|error| format!("回滚时移除新配置目录失败: {error}"))?;
        }
        tokio::fs::rename(&previous_configs_dir, &configs_dir)
            .await
            .map_err(|error| format!("回滚原配置目录失败: {error}"))?;
    }
    if previous_access_logs_dir.exists() {
        if access_logs_dir.exists() {
            tokio::fs::remove_dir_all(&access_logs_dir)
                .await
                .map_err(|error| format!("回滚时移除新访问日志目录失败: {error}"))?;
        }
        tokio::fs::rename(&previous_access_logs_dir, &access_logs_dir)
            .await
            .map_err(|error| format!("回滚原访问日志目录失败: {error}"))?;
    } else if !transaction.had_access_logs && access_logs_dir.exists() {
        tokio::fs::remove_dir_all(&access_logs_dir)
            .await
            .map_err(|error| format!("回滚时移除新访问日志目录失败: {error}"))?;
    }
    if staging_root.exists() {
        tokio::fs::remove_dir_all(&staging_root)
            .await
            .map_err(|error| format!("清理恢复暂存目录失败: {error}"))?;
    }
    remove_restore_marker(&marker).await?;
    tracing::warn!(
        transaction_id = %transaction.transaction_id,
        "检测到未完成的全站恢复事务，已回滚到恢复前数据"
    );
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SnapshotDocument {
    schema_version: u64,
    version: String,
    exported_at: String,
    exported_by: String,
    trigger: String,
    users_count: usize,
    users: Vec<User>,
    configs: BTreeMap<String, UserConfig>,
}

pub fn validate_users(users: &[User]) -> Result<std::collections::HashSet<String>, String> {
    if users.is_empty() {
        return Err("用户数据不能为空".to_string());
    }
    if users.len() > 1_000 {
        return Err("用户数量不能超过 1000".to_string());
    }

    let mut usernames = std::collections::HashSet::new();
    for user in users {
        crate::security::validate_username(&user.username).map_err(str::to_string)?;
        if !matches!(user.role.as_str(), "admin" | "user") {
            return Err(format!("用户 {} 的角色无效", user.username));
        }
        let hash_parts: Vec<_> = user.password_hash.split('$').collect();
        let valid_hash = user.password_hash.len() == 60
            && hash_parts.len() == 4
            && hash_parts[0].is_empty()
            && matches!(hash_parts[1], "2a" | "2b" | "2y")
            && hash_parts[2] == "10"
            && hash_parts[3].len() == 53
            && hash_parts[3].chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '.' | '/')
            });
        if !valid_hash {
            return Err(format!("用户 {} 的密码哈希无效", user.username));
        }
        if user.disabled.is_none()
            || user
                .created_at
                .as_ref()
                .is_none_or(|created_at| chrono::DateTime::parse_from_rfc3339(created_at).is_err())
            || user.disabled_until.as_ref().is_some_and(|disabled_until| {
                chrono::DateTime::parse_from_rfc3339(disabled_until).is_err()
            })
            || user
                .disabled_reason
                .as_ref()
                .is_some_and(|reason| reason.len() > 512 || reason.contains('\0'))
            || user.disabled != Some(true)
                && (user.disabled_until.is_some() || user.disabled_reason.is_some())
        {
            return Err(format!("用户 {} 的状态字段无效", user.username));
        }
        if !usernames.insert(user.username.to_lowercase()) {
            return Err(format!("用户数据包含重复用户 {}", user.username));
        }
    }
    if !users
        .iter()
        .any(|user| user.role == "admin" && !crate::api::auth_handlers::is_user_disabled(user))
    {
        return Err("用户数据必须至少包含一个当前可登录的管理员".to_string());
    }
    Ok(usernames)
}

fn validate_snapshot_document(snapshot: &SnapshotDocument) -> Result<(), String> {
    if snapshot.schema_version != SNAPSHOT_SCHEMA_VERSION {
        return Err("不支持的备份格式，仅接受当前 schemaVersion".to_string());
    }
    if snapshot.version.is_empty()
        || snapshot.version.len() > 64
        || !snapshot
            .version
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-'))
    {
        return Err("备份 version 格式无效".to_string());
    }
    chrono::DateTime::parse_from_rfc3339(&snapshot.exported_at)
        .map_err(|_| "备份 exportedAt 格式无效".to_string())?;
    crate::security::validate_username(&snapshot.exported_by)
        .map_err(|error| format!("备份 exportedBy 无效: {error}"))?;
    if !matches!(snapshot.trigger.as_str(), "export" | "manual" | "auto") {
        return Err("备份 trigger 格式无效".to_string());
    }
    if snapshot.users_count != snapshot.users.len() {
        return Err("备份 usersCount 与 users 数量不一致".to_string());
    }
    let usernames = validate_users(&snapshot.users)?;

    let mut config_usernames = std::collections::HashSet::new();
    let mut subscription_tokens = std::collections::HashSet::new();
    for (username, config) in &snapshot.configs {
        crate::security::validate_username(username).map_err(str::to_string)?;
        if !usernames.contains(&username.to_lowercase()) {
            return Err(format!("配置 {username} 没有对应用户"));
        }
        if !config_usernames.insert(username.to_lowercase()) {
            return Err(format!("备份包含重复配置 {username}"));
        }
        crate::api::config_handlers::validate_user_config_data(config)
            .map_err(|error| format!("用户 {username} 的配置无效: {error}"))?;
        if config.subscription_token.len() < 16
            || !subscription_tokens.insert(config.subscription_token.clone())
        {
            return Err(format!("用户 {username} 的订阅 Token 无效或重复"));
        }
    }
    if snapshot.configs.len() != snapshot.users.len() {
        return Err("备份必须为每个用户提供一份配置".to_string());
    }
    Ok(())
}

fn new_snapshot_document(
    users: Vec<User>,
    configs: BTreeMap<String, UserConfig>,
    exported_by: String,
    trigger: String,
) -> Result<SnapshotDocument, String> {
    let snapshot = SnapshotDocument {
        schema_version: SNAPSHOT_SCHEMA_VERSION,
        version: env!("CARGO_PKG_VERSION").to_string(),
        exported_at: chrono::Utc::now().to_rfc3339(),
        exported_by,
        trigger,
        users_count: users.len(),
        users,
        configs,
    };
    validate_snapshot_document(&snapshot)?;
    Ok(snapshot)
}

pub(crate) fn create_snapshot_value(
    users: Vec<User>,
    configs: BTreeMap<String, UserConfig>,
    exported_by: String,
    trigger: String,
) -> Result<serde_json::Value, String> {
    let snapshot = new_snapshot_document(users, configs, exported_by, trigger)?;
    serde_json::to_value(snapshot).map_err(|error| format!("序列化备份失败: {error}"))
}

pub fn parse_snapshot(payload: &serde_json::Value) -> Result<SnapshotContents, String> {
    let snapshot: SnapshotDocument = serde_json::from_value(payload.clone())
        .map_err(|error| format!("备份不是当前格式: {error}"))?;
    validate_snapshot_document(&snapshot)?;

    Ok((snapshot.users, snapshot.configs.into_iter().collect()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupSettings {
    pub schema_version: u64,
    pub enable_auto_backup: bool,
    pub interval_hours: u32,
    pub max_retention: u32,
    pub last_backup_time: Option<String>,
}

impl Default for BackupSettings {
    fn default() -> Self {
        Self {
            schema_version: BACKUP_SETTINGS_SCHEMA_VERSION,
            enable_auto_backup: true,
            interval_hours: 24,
            max_retention: 10,
            last_backup_time: None,
        }
    }
}

pub fn validate_backup_settings(settings: &BackupSettings) -> Result<(), String> {
    if settings.schema_version != BACKUP_SETTINGS_SCHEMA_VERSION {
        return Err(format!(
            "备份设置 schemaVersion {} 不受支持",
            settings.schema_version
        ));
    }
    if !(1..=8_760).contains(&settings.interval_hours) {
        return Err("备份周期必须在 1 小时到 1 年之间".to_string());
    }
    if !(1..=1_000).contains(&settings.max_retention) {
        return Err("备份保留数量必须在 1 到 1000 之间".to_string());
    }
    if let Some(last_backup_time) = settings.last_backup_time.as_deref() {
        chrono::DateTime::parse_from_rfc3339(last_backup_time)
            .map_err(|_| "备份设置 lastBackupTime 格式无效".to_string())?;
    }
    Ok(())
}

fn backup_due(
    settings: &BackupSettings,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<bool, String> {
    validate_backup_settings(settings)?;
    let Some(last_backup_time) = settings.last_backup_time.as_deref() else {
        return Ok(true);
    };
    let last_backup_time = chrono::DateTime::parse_from_rfc3339(last_backup_time)
        .map_err(|_| "备份设置 lastBackupTime 格式无效".to_string())?
        .with_timezone(&chrono::Utc);
    let elapsed = now.signed_duration_since(last_backup_time).num_seconds();
    Ok(elapsed >= i64::from(settings.interval_hours) * 3600)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupArchiveInfo {
    pub filename: String,
    pub created_at: String,
    pub size_bytes: u64,
    pub trigger_type: String, // "auto" | "manual"
    pub users_count: usize,
}

pub async fn load_backup_settings(config_dir: &str) -> Result<BackupSettings, String> {
    let file = FilePath::new(config_dir).join("backup_settings.json");
    let content = match crate::storage::read_to_string_limited(&file, 64 * 1024).await {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(BackupSettings::default());
        }
        Err(error) => return Err(format!("读取备份设置失败: {error}")),
    };
    let settings: BackupSettings =
        serde_json::from_str(&content).map_err(|error| format!("备份设置不是当前格式: {error}"))?;
    validate_backup_settings(&settings)?;
    Ok(settings)
}

pub async fn save_backup_settings(
    config_dir: &str,
    settings: &BackupSettings,
) -> Result<(), String> {
    validate_backup_settings(settings)?;
    let file = FilePath::new(config_dir).join("backup_settings.json");
    crate::storage::write_json_atomic(&file, settings).await
}

pub(crate) fn sanitize_backup_filename(name: &str) -> Result<String, String> {
    let clean = name.trim();
    if clean != name
        || clean.is_empty()
        || clean.len() > 200
        || !clean.starts_with("subhub_backup_")
        || clean.contains("..")
        || clean.contains('/')
        || clean.contains('\\')
        || !clean.ends_with(".json")
        || !clean.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.')
        })
    {
        return Err("非法的文件名".into());
    }
    Ok(clean.to_string())
}

pub async fn create_backup_archive(
    config_dir: &str,
    state: &AppState,
    trigger: &str,
    authorization: Option<(&str, &str)>,
) -> Result<BackupArchiveInfo, String> {
    let _backup_guard = state.backup_lock.lock().await;
    let _data_guard = state.data_lock.write().await;
    if let Some((token, username)) = authorization {
        crate::api::auth_handlers::validate_admin_session_with_data_lock(state, token, username)
            .await?;
    }
    let backups_dir = FilePath::new(config_dir).join("backups");
    crate::storage::ensure_private_directory(&backups_dir).await?;

    let now = chrono::Utc::now();
    let time_str = now.format("%Y%m%d_%H%M%S_%3f").to_string();
    let filename = format!(
        "subhub_backup_{}_{:08x}_{}.json",
        time_str,
        rand::random::<u32>(),
        trigger
    );
    let target_file = backups_dir.join(&filename);

    let users = state.users.read().await;
    let mut configs = BTreeMap::new();

    for u in users.iter() {
        let cfg = load_user_config(config_dir, &u.username).await?;
        configs.insert(u.username.clone(), cfg);
    }

    let payload = new_snapshot_document(
        users.clone(),
        configs,
        "system".to_string(),
        trigger.to_string(),
    )?;

    let json_bytes = serde_json::to_vec_pretty(&payload).map_err(|e| e.to_string())?;
    if json_bytes.len() > MAX_SNAPSHOT_BYTES {
        return Err("备份快照超过 64 MiB 限制".to_string());
    }
    let size_bytes = json_bytes.len() as u64;

    crate::storage::write_atomic(&target_file, &json_bytes).await?;

    // Update settings
    let mut settings = load_backup_settings(config_dir).await?;
    settings.last_backup_time = Some(now.to_rfc3339());
    if let Err(error) = save_backup_settings(config_dir, &settings).await {
        if tokio::fs::remove_file(&target_file).await.is_ok() {
            let _ = crate::storage::sync_directory(&backups_dir).await;
        }
        return Err(error);
    }

    // Prune old backups exceeding max_retention
    if let Err(error) = prune_old_backups(config_dir, settings.max_retention).await {
        tracing::warn!(%error, "新备份已创建，但清理超期备份失败");
    }

    tracing::info!(
        "✅ 系统快照归档生成成功: {} ({} 字节, 触发方式: {})",
        filename,
        size_bytes,
        trigger
    );

    Ok(BackupArchiveInfo {
        filename,
        created_at: now.to_rfc3339(),
        size_bytes,
        trigger_type: trigger.to_string(),
        users_count: users.len(),
    })
}

pub async fn list_backup_archives(config_dir: &str) -> Result<Vec<BackupArchiveInfo>, String> {
    let backups_dir = FilePath::new(config_dir).join("backups");
    let mut list = Vec::new();

    let mut entries = match tokio::fs::read_dir(&backups_dir).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(list),
        Err(error) => return Err(format!("读取备份目录失败: {error}")),
    };
    while let Some(entry) = entries
        .next_entry()
        .await
        .map_err(|error| format!("读取备份目录项失败: {error}"))?
    {
        let path = entry.path();
        let file_type = entry
            .file_type()
            .await
            .map_err(|error| format!("读取备份文件类型失败: {error}"))?;
        if !file_type.is_file() {
            continue;
        }
        let filename = entry.file_name().to_string_lossy().to_string();
        if sanitize_backup_filename(&filename).is_err() {
            continue;
        }
        let metadata = entry
            .metadata()
            .await
            .map_err(|error| format!("读取备份 {filename} 信息失败: {error}"))?;
        let size_bytes = metadata.len();
        if size_bytes > MAX_SNAPSHOT_BYTES as u64 {
            return Err(format!("备份 {filename} 超过 64 MiB 限制"));
        }
        let content = crate::storage::read_to_string_limited(&path, MAX_SNAPSHOT_BYTES as u64)
            .await
            .map_err(|error| format!("读取备份 {filename} 失败: {error}"))?;
        let snapshot: SnapshotDocument = serde_json::from_str(&content)
            .map_err(|error| format!("备份 {filename} 不是当前格式: {error}"))?;
        validate_snapshot_document(&snapshot)
            .map_err(|error| format!("备份 {filename} 无效: {error}"))?;
        list.push(BackupArchiveInfo {
            filename,
            created_at: snapshot.exported_at,
            size_bytes,
            trigger_type: snapshot.trigger,
            users_count: snapshot.users_count,
        });
    }

    // Sort newest first
    list.sort_by(|a, b| b.filename.cmp(&a.filename));
    Ok(list)
}

pub async fn prune_old_backups(config_dir: &str, max_retention: u32) -> Result<(), String> {
    let limit = max_retention.max(1) as usize;
    let list = list_backup_archives(config_dir).await?;
    if list.len() > limit {
        let to_remove = &list[limit..];
        let backups_dir = FilePath::new(config_dir).join("backups");
        for item in to_remove {
            let path = backups_dir.join(&item.filename);
            tokio::fs::remove_file(path)
                .await
                .map_err(|error| format!("删除超期备份 {} 失败: {error}", item.filename))?;
            crate::storage::sync_directory(&backups_dir).await?;
            tracing::info!("🧹 自动清理超期快照文件: {}", item.filename);
        }
    }
    Ok(())
}

async fn rollback_configs(
    configs_dir: &FilePath,
    previous_configs_dir: &FilePath,
) -> Result<(), String> {
    if configs_dir.exists() {
        tokio::fs::remove_dir_all(configs_dir)
            .await
            .map_err(|error| format!("移除未完成恢复的配置目录失败: {error}"))?;
    }
    tokio::fs::rename(previous_configs_dir, configs_dir)
        .await
        .map_err(|error| format!("回滚原配置目录失败: {error}"))
}

async fn rollback_users(
    users_file: &FilePath,
    previous_users_file: &FilePath,
) -> Result<(), String> {
    if users_file.exists() {
        tokio::fs::remove_file(users_file)
            .await
            .map_err(|error| format!("移除未完成恢复的用户文件失败: {error}"))?;
    }
    tokio::fs::rename(previous_users_file, users_file)
        .await
        .map_err(|error| format!("回滚原用户文件失败: {error}"))
}

async fn rollback_access_logs(
    root: &FilePath,
    access_logs_dir: &FilePath,
    previous_access_logs_dir: &FilePath,
    had_access_logs: bool,
) -> Result<(), String> {
    if access_logs_dir.exists() {
        tokio::fs::remove_dir_all(access_logs_dir)
            .await
            .map_err(|error| format!("移除未完成恢复的访问日志目录失败: {error}"))?;
    }
    if had_access_logs {
        tokio::fs::rename(previous_access_logs_dir, access_logs_dir)
            .await
            .map_err(|error| format!("回滚原访问日志目录失败: {error}"))?;
    }
    crate::storage::sync_directory(root).await
}

pub async fn restore_snapshot_contents(
    config_dir: &str,
    state: &AppState,
    new_users: Vec<User>,
    configs: Vec<(String, UserConfig)>,
    authorization: Option<(&str, &str)>,
) -> Result<(), String> {
    if crate::storage::user_mutation_pending(config_dir)
        || crate::storage::password_mutation_pending(config_dir)
    {
        return Err("检测到未处理的用户事务，请重启服务完成恢复后再还原快照".to_string());
    }
    let new_token_index = configs
        .iter()
        .map(|(username, config)| (config.subscription_token.clone(), username.clone()))
        .collect();
    let root = FilePath::new(config_dir);
    let transaction_id = format!("{:016x}", rand::random::<u64>());
    let staging_root = root.join(format!(".restore-stage-{transaction_id}"));
    let staging_root_str = staging_root
        .to_str()
        .ok_or_else(|| "配置目录不是有效的 UTF-8 路径".to_string())?;

    crate::storage::ensure_private_directory(&staging_root.join("configs"))
        .await
        .map_err(|error| format!("创建恢复暂存目录失败: {error}"))?;
    let stage_result = async {
        save_users_to_disk(staging_root_str, &new_users).await?;
        for (username, config) in &configs {
            save_user_config_to_disk(staging_root_str, username, config).await?;
        }
        Ok::<(), String>(())
    }
    .await;
    if let Err(error) = stage_result {
        let _ = tokio::fs::remove_dir_all(&staging_root).await;
        return Err(error);
    }

    let _data_guard = state.data_lock.write().await;
    if let Some((token, username)) = authorization {
        if let Err(error) =
            crate::api::auth_handlers::validate_admin_session_with_data_lock(state, token, username)
                .await
        {
            let _ = tokio::fs::remove_dir_all(&staging_root).await;
            return Err(error);
        }
    }
    let preserved_session = if let Some((token, username)) = authorization {
        state
            .sessions
            .read()
            .await
            .get(token)
            .filter(|session| session.username.eq_ignore_ascii_case(username))
            .cloned()
            .map(|session| (token.to_string(), username.to_string(), session))
    } else {
        None
    };
    let mut users_guard = state.users.write().await;
    let _access_log_guard = state.access_log_lock.write().await;
    let configs_dir = root.join("configs");
    let users_file = crate::storage::users_path(config_dir);
    let access_logs_dir = root.join("access_logs");
    let previous_configs_dir = root.join(format!(".restore-old-configs-{transaction_id}"));
    let previous_users_file = root.join(format!(".restore-old-users-{transaction_id}.json"));
    let previous_access_logs_dir = root.join(format!(".restore-old-access-logs-{transaction_id}"));
    let had_access_logs = access_logs_dir.exists();
    let marker = restore_marker_path(config_dir);
    if marker.exists() {
        let _ = tokio::fs::remove_dir_all(&staging_root).await;
        return Err("检测到未处理的恢复事务，请重启服务完成自动回滚".to_string());
    }
    let transaction = RestoreTransaction {
        schema_version: RESTORE_TRANSACTION_SCHEMA_VERSION,
        transaction_id: transaction_id.clone(),
        had_access_logs,
        phase: RestoreTransactionPhase::Prepared,
    };
    if let Err(error) = crate::storage::write_json_atomic(&marker, &transaction).await {
        let _ = tokio::fs::remove_dir_all(&staging_root).await;
        return Err(error);
    }

    if had_access_logs {
        if let Err(error) = tokio::fs::rename(&access_logs_dir, &previous_access_logs_dir).await {
            let marker_result = remove_restore_marker(&marker).await;
            let _ = tokio::fs::remove_dir_all(&staging_root).await;
            return Err(format!(
                "暂存原访问日志目录失败: {error}; 清理事务标记: {}",
                marker_result.err().unwrap_or_else(|| "成功".to_string())
            ));
        }
    }
    if let Err(error) = crate::storage::ensure_private_directory(&access_logs_dir).await {
        let rollback_error = rollback_access_logs(
            root,
            &access_logs_dir,
            &previous_access_logs_dir,
            had_access_logs,
        )
        .await
        .err();
        if rollback_error.is_none() {
            let _ = remove_restore_marker(&marker).await;
        }
        let _ = tokio::fs::remove_dir_all(&staging_root).await;
        return Err(format!(
            "创建新访问日志目录失败: {error}; 回滚结果: {}",
            rollback_error.unwrap_or_else(|| "成功".to_string())
        ));
    }
    if let Err(error) = crate::storage::sync_directory(root).await {
        let rollback_error = rollback_access_logs(
            root,
            &access_logs_dir,
            &previous_access_logs_dir,
            had_access_logs,
        )
        .await
        .err();
        if rollback_error.is_none() {
            let _ = remove_restore_marker(&marker).await;
        }
        let _ = tokio::fs::remove_dir_all(&staging_root).await;
        return Err(format!(
            "同步访问日志目录切换失败: {error}; 回滚结果: {}",
            rollback_error.unwrap_or_else(|| "成功".to_string())
        ));
    }

    if let Err(error) = tokio::fs::rename(&configs_dir, &previous_configs_dir).await {
        let access_rollback_error = rollback_access_logs(
            root,
            &access_logs_dir,
            &previous_access_logs_dir,
            had_access_logs,
        )
        .await
        .err();
        let marker_result = if access_rollback_error.is_none() {
            remove_restore_marker(&marker).await.err()
        } else {
            Some("保留事务标记以供重启恢复".to_string())
        };
        let _ = tokio::fs::remove_dir_all(&staging_root).await;
        return Err(format!(
            "暂存原配置目录失败: {error}; 回滚访问日志: {}; 清理事务标记: {}",
            access_rollback_error.unwrap_or_else(|| "成功".to_string()),
            marker_result.unwrap_or_else(|| "成功".to_string())
        ));
    }
    if let Err(error) = tokio::fs::rename(staging_root.join("configs"), &configs_dir).await {
        let rollback_error = tokio::fs::rename(&previous_configs_dir, &configs_dir)
            .await
            .err();
        let access_rollback_error = rollback_access_logs(
            root,
            &access_logs_dir,
            &previous_access_logs_dir,
            had_access_logs,
        )
        .await
        .err();
        if rollback_error.is_none() && access_rollback_error.is_none() {
            let _ = remove_restore_marker(&marker).await;
        }
        let _ = tokio::fs::remove_dir_all(&staging_root).await;
        return Err(format!(
            "切换新配置目录失败: {error}; 配置回滚: {}; 访问日志回滚: {}",
            rollback_error
                .map(|value| value.to_string())
                .unwrap_or_else(|| "成功".to_string()),
            access_rollback_error.unwrap_or_else(|| "成功".to_string())
        ));
    }

    if let Err(error) = tokio::fs::rename(&users_file, &previous_users_file).await {
        let rollback_error = rollback_configs(&configs_dir, &previous_configs_dir)
            .await
            .err();
        let access_rollback_error = rollback_access_logs(
            root,
            &access_logs_dir,
            &previous_access_logs_dir,
            had_access_logs,
        )
        .await
        .err();
        if rollback_error.is_none() && access_rollback_error.is_none() {
            let _ = remove_restore_marker(&marker).await;
        }
        let _ = tokio::fs::remove_dir_all(&staging_root).await;
        return Err(format!(
            "暂存原用户文件失败: {error}; 配置回滚: {}; 访问日志回滚: {}",
            rollback_error.unwrap_or_else(|| "成功".to_string()),
            access_rollback_error.unwrap_or_else(|| "成功".to_string())
        ));
    }

    if let Err(error) = tokio::fs::rename(staging_root.join("users.json"), &users_file).await {
        let users_rollback_error = rollback_users(&users_file, &previous_users_file)
            .await
            .err();
        let configs_rollback_error = rollback_configs(&configs_dir, &previous_configs_dir)
            .await
            .err();
        let access_rollback_error = rollback_access_logs(
            root,
            &access_logs_dir,
            &previous_access_logs_dir,
            had_access_logs,
        )
        .await
        .err();
        if users_rollback_error.is_none()
            && configs_rollback_error.is_none()
            && access_rollback_error.is_none()
        {
            let _ = remove_restore_marker(&marker).await;
        }
        let _ = tokio::fs::remove_dir_all(&staging_root).await;
        return Err(format!(
            "切换新用户文件失败: {error}; 用户回滚: {}; 配置回滚: {}; 访问日志回滚: {}",
            users_rollback_error
                .map(|value| value.to_string())
                .unwrap_or_else(|| "成功".to_string()),
            configs_rollback_error.unwrap_or_else(|| "成功".to_string()),
            access_rollback_error.unwrap_or_else(|| "成功".to_string())
        ));
    }

    let committed_transaction = RestoreTransaction {
        phase: RestoreTransactionPhase::Committed,
        ..transaction.clone()
    };
    if let Err(error) = crate::storage::write_json_atomic(&marker, &committed_transaction).await {
        let users_rollback_error = rollback_users(&users_file, &previous_users_file)
            .await
            .err();
        let configs_rollback_error = rollback_configs(&configs_dir, &previous_configs_dir)
            .await
            .err();
        let access_rollback_error = rollback_access_logs(
            root,
            &access_logs_dir,
            &previous_access_logs_dir,
            had_access_logs,
        )
        .await
        .err();
        let staging_cleanup_error = if users_rollback_error.is_none()
            && configs_rollback_error.is_none()
            && access_rollback_error.is_none()
        {
            match tokio::fs::remove_dir_all(&staging_root).await {
                Ok(()) => None,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => Some(error.to_string()),
            }
        } else {
            Some("等待重启恢复".to_string())
        };
        let marker_cleanup_error = if staging_cleanup_error.is_none() {
            remove_restore_marker(&marker).await.err()
        } else {
            Some("保留事务标记以供重启恢复".to_string())
        };
        return Err(format!(
            "恢复数据已切换但无法标记事务提交: {error}; 用户回滚: {}; 配置回滚: {}; 访问日志回滚: {}; 清理暂存目录: {}; 清理事务标记: {}",
            users_rollback_error.unwrap_or_else(|| "成功".to_string()),
            configs_rollback_error.unwrap_or_else(|| "成功".to_string()),
            access_rollback_error.unwrap_or_else(|| "成功".to_string()),
            staging_cleanup_error.unwrap_or_else(|| "成功".to_string()),
            marker_cleanup_error.unwrap_or_else(|| "成功".to_string())
        ));
    }

    *users_guard = new_users;
    let preserved_session = preserved_session.filter(|(_, username, session)| {
        session.expires_at > chrono::Utc::now()
            && users_guard.iter().any(|user| {
                user.username.eq_ignore_ascii_case(username)
                    && user.role == "admin"
                    && !crate::api::auth_handlers::is_user_disabled(user)
            })
    });
    drop(users_guard);
    *state.subscription_tokens.write().await = new_token_index;
    let mut sessions = state.sessions.write().await;
    sessions.clear();
    if let Some((token, _, session)) = preserved_session {
        sessions.insert(token, session);
    }
    drop(sessions);
    state.config_locks.write().await.clear();
    state.access_log_locks.write().await.clear();
    state.fetcher.clear_cache(None).await;
    let mut cleanup_failed = false;
    for result in [
        tokio::fs::remove_dir_all(&previous_configs_dir).await,
        tokio::fs::remove_file(&previous_users_file).await,
        tokio::fs::remove_dir_all(&previous_access_logs_dir).await,
        tokio::fs::remove_dir_all(&staging_root).await,
    ] {
        if let Err(error) = result {
            if error.kind() != std::io::ErrorKind::NotFound {
                cleanup_failed = true;
                tracing::warn!(%error, "清理已提交恢复事务的临时文件失败");
            }
        }
    }
    if !cleanup_failed {
        if let Err(error) = crate::storage::sync_directory(root).await {
            cleanup_failed = true;
            tracing::warn!(%error, "同步已提交恢复事务的清理结果失败");
        }
    }
    if cleanup_failed {
        tracing::warn!(
            transaction_id = %transaction_id,
            "恢复已提交，事务标记将在重启时继续清理"
        );
    } else if let Err(error) = remove_restore_marker(&marker).await {
        tracing::warn!(%error, transaction_id = %transaction_id, "恢复已提交，事务标记将在重启时继续清理");
    }
    Ok(())
}

pub async fn restore_backup_archive(
    config_dir: &str,
    state: &AppState,
    filename: &str,
    authorization: Option<(&str, &str)>,
) -> Result<(), String> {
    let safe_name = sanitize_backup_filename(filename)?;
    let target_file = FilePath::new(config_dir).join("backups").join(safe_name);

    if !target_file.exists() {
        return Err("指定的备份快照文件不存在".into());
    }

    let size = tokio::fs::metadata(&target_file)
        .await
        .map_err(|error| format!("读取备份文件信息失败: {error}"))?
        .len();
    if size > MAX_SNAPSHOT_BYTES as u64 {
        return Err("备份快照超过 64 MiB 限制".into());
    }

    let content = crate::storage::read_to_string_limited(&target_file, MAX_SNAPSHOT_BYTES as u64)
        .await
        .map_err(|e| format!("读取备份文件失败: {e}"))?;

    let payload = serde_json::from_str::<serde_json::Value>(&content)
        .map_err(|e| format!("解析备份文件失败: {e}"))?;

    let (new_users, configs) = parse_snapshot(&payload)?;
    restore_snapshot_contents(config_dir, state, new_users, configs, authorization).await?;
    tracing::info!("🔄 已成功从快照 {} 还原全站数据", filename);
    Ok(())
}

pub async fn delete_backup_archive(config_dir: &str, filename: &str) -> Result<(), String> {
    let safe_name = sanitize_backup_filename(filename)?;
    let target_file = FilePath::new(config_dir).join("backups").join(safe_name);
    if !target_file.exists() {
        return Err("指定的备份快照文件不存在".to_string());
    }
    tokio::fs::remove_file(target_file)
        .await
        .map_err(|e| format!("删除失败: {e}"))?;
    crate::storage::sync_directory(&FilePath::new(config_dir).join("backups")).await?;
    Ok(())
}

pub fn spawn_backup_scheduler(config_dir: String, state: AppState) {
    tokio::spawn(async move {
        tracing::info!("⏰ 自动定时备份调度引擎已就绪，正在监听备份策略...");
        // Check every 5 minutes
        let mut interval = tokio::time::interval(Duration::from_secs(300));
        loop {
            interval.tick().await;

            let settings = match load_backup_settings(&config_dir).await {
                Ok(settings) => settings,
                Err(error) => {
                    tracing::error!(%error, "自动备份设置无效，跳过本轮调度");
                    continue;
                }
            };
            if !settings.enable_auto_backup {
                continue;
            }

            let should_run = match backup_due(&settings, chrono::Utc::now()) {
                Ok(should_run) => should_run,
                Err(error) => {
                    tracing::error!(%error, "自动备份设置无效，跳过本轮调度");
                    continue;
                }
            };

            if should_run {
                tracing::info!(
                    "🚀 触发自动定时备份 (周期: {} 小时)...",
                    settings.interval_hours
                );
                if let Err(e) = create_backup_archive(&config_dir, &state, "auto", None).await {
                    tracing::error!("❌ 自动定时备份执行失败: {}", e);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_snapshot() -> serde_json::Value {
        let user = User {
            username: "admin".to_string(),
            password_hash: bcrypt::hash("test-password", 10).unwrap(),
            role: "admin".to_string(),
            created_at: Some(chrono::Utc::now().to_rfc3339()),
            disabled: Some(false),
            disabled_until: None,
            disabled_reason: None,
        };
        let config = UserConfig::default();
        serde_json::json!({
            "schemaVersion": SNAPSHOT_SCHEMA_VERSION,
            "version": env!("CARGO_PKG_VERSION"),
            "exportedAt": chrono::Utc::now().to_rfc3339(),
            "exportedBy": "admin",
            "trigger": "export",
            "usersCount": 1,
            "users": [user],
            "configs": { "admin": config }
        })
    }

    #[test]
    fn accepts_only_current_complete_snapshot() {
        assert!(parse_snapshot(&valid_snapshot()).is_ok());

        let mut missing_version = valid_snapshot();
        missing_version
            .as_object_mut()
            .unwrap()
            .remove("schemaVersion");
        assert!(parse_snapshot(&missing_version).is_err());

        let mut missing_config = valid_snapshot();
        missing_config["configs"] = serde_json::json!({});
        assert!(parse_snapshot(&missing_config).is_err());

        let mut unknown_field = valid_snapshot();
        unknown_field["legacy"] = serde_json::json!(true);
        assert!(parse_snapshot(&unknown_field).is_err());

        let mut missing_metadata = valid_snapshot();
        missing_metadata
            .as_object_mut()
            .unwrap()
            .remove("usersCount");
        assert!(parse_snapshot(&missing_metadata).is_err());

        let mut disabled_admin = valid_snapshot();
        disabled_admin["users"][0]["disabled"] = serde_json::json!(true);
        assert!(parse_snapshot(&disabled_admin)
            .unwrap_err()
            .contains("当前可登录的管理员"));
    }

    #[test]
    fn accepts_only_canonical_backup_filenames() {
        assert_eq!(
            sanitize_backup_filename("subhub_backup_20260904_manual.json").unwrap(),
            "subhub_backup_20260904_manual.json"
        );
        for invalid in [
            " subhub_backup_20260904_manual.json",
            "subhub_backup_20260904_manual.json ",
            "subhub_backup_../users.json",
            "other_backup.json",
            "subhub_backup_manual.txt",
        ] {
            assert!(sanitize_backup_filename(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn automatic_backup_due_time_is_deterministic() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-09-04T12:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let mut settings = BackupSettings {
            enable_auto_backup: true,
            interval_hours: 24,
            ..BackupSettings::default()
        };

        assert!(backup_due(&settings, now).unwrap());

        settings.last_backup_time = Some("2026-09-05T12:00:00Z".into());
        assert!(!backup_due(&settings, now).unwrap());

        settings.last_backup_time = Some("not-a-timestamp".into());
        assert!(backup_due(&settings, now).is_err());

        settings.last_backup_time = Some("2026-09-03T12:00:00Z".into());
        assert!(backup_due(&settings, now).unwrap());
    }

    #[tokio::test]
    async fn prunes_only_the_oldest_backup_archives() {
        let root = std::env::temp_dir().join(format!(
            "subhub_backup_pruning_{:016x}",
            rand::random::<u64>()
        ));
        let backups = root.join("backups");
        crate::storage::ensure_private_directory(&backups)
            .await
            .unwrap();

        for day in [1, 2, 3] {
            let mut snapshot = valid_snapshot();
            snapshot["exportedAt"] = serde_json::json!(format!("2026-09-0{day}T00:00:00Z"));
            let filename = format!("subhub_backup_2026090{day}_000000_000_auto.json");
            crate::storage::write_json_atomic(&backups.join(filename), &snapshot)
                .await
                .unwrap();
        }

        prune_old_backups(root.to_str().unwrap(), 2).await.unwrap();
        let remaining = list_backup_archives(root.to_str().unwrap()).await.unwrap();
        assert_eq!(
            remaining
                .iter()
                .map(|archive| archive.filename.as_str())
                .collect::<Vec<_>>(),
            vec![
                "subhub_backup_20260903_000000_000_auto.json",
                "subhub_backup_20260902_000000_000_auto.json"
            ]
        );
        assert!(!backups
            .join("subhub_backup_20260901_000000_000_auto.json")
            .exists());
        tokio::fs::remove_dir_all(root).await.unwrap();
    }

    #[tokio::test]
    async fn rolls_back_an_interrupted_restore_before_startup() {
        let root = std::env::temp_dir().join(format!(
            "subhub_restore_recovery_{:016x}",
            rand::random::<u64>()
        ));
        let config_dir = root.to_str().unwrap();
        let transaction_id = "0123456789abcdef";
        let old_configs = root.join(format!(".restore-old-configs-{transaction_id}"));
        let old_users = root.join(format!(".restore-old-users-{transaction_id}.json"));
        let old_access_logs = root.join(format!(".restore-old-access-logs-{transaction_id}"));
        let staging = root.join(format!(".restore-stage-{transaction_id}"));

        tokio::fs::create_dir_all(&old_configs).await.unwrap();
        tokio::fs::write(old_configs.join("admin.json"), b"old-config")
            .await
            .unwrap();
        tokio::fs::write(&old_users, b"old-users").await.unwrap();
        tokio::fs::create_dir_all(&old_access_logs).await.unwrap();
        tokio::fs::write(old_access_logs.join("admin.json"), b"old-access-log")
            .await
            .unwrap();
        tokio::fs::create_dir_all(root.join("configs"))
            .await
            .unwrap();
        tokio::fs::write(root.join("configs/admin.json"), b"new-config")
            .await
            .unwrap();
        tokio::fs::write(root.join("users.json"), b"new-users")
            .await
            .unwrap();
        tokio::fs::create_dir_all(root.join("access_logs"))
            .await
            .unwrap();
        tokio::fs::write(root.join("access_logs/admin.json"), b"new-access-log")
            .await
            .unwrap();
        tokio::fs::create_dir_all(&staging).await.unwrap();
        crate::storage::write_json_atomic(
            &restore_marker_path(config_dir),
            &RestoreTransaction {
                schema_version: RESTORE_TRANSACTION_SCHEMA_VERSION,
                transaction_id: transaction_id.to_string(),
                had_access_logs: true,
                phase: RestoreTransactionPhase::Prepared,
            },
        )
        .await
        .unwrap();

        recover_interrupted_restore(config_dir).await.unwrap();

        assert_eq!(
            tokio::fs::read(root.join("users.json")).await.unwrap(),
            b"old-users"
        );
        assert_eq!(
            tokio::fs::read(root.join("configs/admin.json"))
                .await
                .unwrap(),
            b"old-config"
        );
        assert_eq!(
            tokio::fs::read(root.join("access_logs/admin.json"))
                .await
                .unwrap(),
            b"old-access-log"
        );
        assert!(!restore_marker_path(config_dir).exists());
        assert!(!staging.exists());
        tokio::fs::remove_dir_all(root).await.unwrap();
    }

    #[tokio::test]
    async fn finishes_committed_restore_without_rolling_back_new_data() {
        let root = std::env::temp_dir().join(format!(
            "subhub_restore_commit_recovery_{:016x}",
            rand::random::<u64>()
        ));
        let config_dir = root.to_str().unwrap();
        let transaction_id = "fedcba9876543210";
        let old_configs = root.join(format!(".restore-old-configs-{transaction_id}"));
        let old_users = root.join(format!(".restore-old-users-{transaction_id}.json"));
        let old_access_logs = root.join(format!(".restore-old-access-logs-{transaction_id}"));
        let staging = root.join(format!(".restore-stage-{transaction_id}"));

        tokio::fs::create_dir_all(root.join("configs"))
            .await
            .unwrap();
        tokio::fs::write(root.join("configs/admin.json"), b"new-config")
            .await
            .unwrap();
        tokio::fs::write(root.join("users.json"), b"new-users")
            .await
            .unwrap();
        tokio::fs::create_dir_all(root.join("access_logs"))
            .await
            .unwrap();
        tokio::fs::write(root.join("access_logs/admin.json"), b"new-access-log")
            .await
            .unwrap();
        tokio::fs::create_dir_all(&old_configs).await.unwrap();
        tokio::fs::write(old_configs.join("admin.json"), b"old-config")
            .await
            .unwrap();
        tokio::fs::write(&old_users, b"old-users").await.unwrap();
        tokio::fs::create_dir_all(&old_access_logs).await.unwrap();
        tokio::fs::write(old_access_logs.join("admin.json"), b"old-access-log")
            .await
            .unwrap();
        tokio::fs::create_dir_all(&staging).await.unwrap();
        crate::storage::write_json_atomic(
            &restore_marker_path(config_dir),
            &RestoreTransaction {
                schema_version: RESTORE_TRANSACTION_SCHEMA_VERSION,
                transaction_id: transaction_id.to_string(),
                had_access_logs: true,
                phase: RestoreTransactionPhase::Committed,
            },
        )
        .await
        .unwrap();

        recover_interrupted_restore(config_dir).await.unwrap();

        assert_eq!(
            tokio::fs::read(root.join("users.json")).await.unwrap(),
            b"new-users"
        );
        assert_eq!(
            tokio::fs::read(root.join("configs/admin.json"))
                .await
                .unwrap(),
            b"new-config"
        );
        assert_eq!(
            tokio::fs::read(root.join("access_logs/admin.json"))
                .await
                .unwrap(),
            b"new-access-log"
        );
        assert!(!old_configs.exists());
        assert!(!old_users.exists());
        assert!(!old_access_logs.exists());
        assert!(!staging.exists());
        assert!(!restore_marker_path(config_dir).exists());
        tokio::fs::remove_dir_all(root).await.unwrap();
    }
}
