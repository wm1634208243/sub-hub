use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

pub async fn ensure_private_directory(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};

        let path = path.to_path_buf();
        let display_path = path.display().to_string();
        let previous_mode = tokio::task::spawn_blocking(move || -> std::io::Result<Option<u32>> {
            let mut builder = std::fs::DirBuilder::new();
            builder.recursive(true).mode(0o700).create(&path)?;
            let metadata = std::fs::metadata(&path)?;
            let mode = metadata.permissions().mode() & 0o777;
            if mode != 0o700 {
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))?;
                Ok(Some(mode))
            } else {
                Ok(None)
            }
        })
        .await
        .map_err(|error| format!("创建私有目录任务失败: {error}"))?
        .map_err(|error| format!("创建私有目录 {display_path} 失败: {error}"))?;
        if let Some(previous_mode) = previous_mode {
            tracing::warn!(
                path = %display_path,
                previous_mode = format_args!("{previous_mode:03o}"),
                "数据目录权限过宽，已自动收紧为 0700"
            );
        }
    }
    #[cfg(not(unix))]
    tokio::fs::create_dir_all(path)
        .await
        .map_err(|error| format!("创建数据目录 {} 失败: {error}", path.display()))?;
    Ok(())
}

pub fn canonical_username(username: &str) -> Result<String, String> {
    crate::security::validate_username(username).map_err(str::to_string)?;
    Ok(username.trim().to_lowercase())
}

pub fn users_path(config_dir: &str) -> PathBuf {
    Path::new(config_dir).join("users.json")
}

pub fn user_config_path(config_dir: &str, username: &str) -> Result<PathBuf, String> {
    let username = canonical_username(username)?;
    Ok(Path::new(config_dir)
        .join("configs")
        .join(format!("{username}.json")))
}

pub fn access_log_path(config_dir: &str, username: &str) -> Result<PathBuf, String> {
    let username = canonical_username(username)?;
    Ok(Path::new(config_dir)
        .join("access_logs")
        .join(format!("{username}.json")))
}

pub async fn reject_known_legacy_layout(config_dir: &str) -> Result<(), String> {
    let root = Path::new(config_dir);
    let mut entries = tokio::fs::read_dir(root)
        .await
        .map_err(|error| format!("读取数据目录 {} 失败: {error}", root.display()))?;
    while let Some(entry) = entries
        .next_entry()
        .await
        .map_err(|error| format!("读取数据目录项失败: {error}"))?
    {
        if !entry
            .file_type()
            .await
            .map_err(|error| format!("读取数据目录项类型失败: {error}"))?
            .is_file()
        {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let known_legacy = matches!(name.as_str(), "config.json" | "access_logs.json")
            || (name.starts_with("user_") && name.ends_with(".json"));
        if known_legacy {
            return Err(format!(
                "发现不受支持的旧数据文件 {name}；SubHub 不读取或迁移旧格式，请先在外部转换或移走该文件"
            ));
        }
    }
    Ok(())
}

const USER_MUTATION_SCHEMA_VERSION: u64 = 2;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UserMutationTransaction {
    schema_version: u64,
    operation: String,
    username: String,
    transaction_id: String,
}

fn user_mutation_marker_path(config_dir: &str) -> PathBuf {
    Path::new(config_dir).join(".user-mutation-transaction.json")
}

pub fn user_mutation_pending(config_dir: &str) -> bool {
    user_mutation_marker_path(config_dir).exists()
}

pub fn deleted_user_config_path(
    config_dir: &str,
    username: &str,
    transaction_id: &str,
) -> Result<PathBuf, String> {
    let username = canonical_username(username)?;
    validate_transaction_id(transaction_id)?;
    Ok(Path::new(config_dir)
        .join("configs")
        .join(format!(".deleted-{username}-{transaction_id}.json")))
}

pub fn deleted_user_access_log_path(
    config_dir: &str,
    username: &str,
    transaction_id: &str,
) -> Result<PathBuf, String> {
    let username = canonical_username(username)?;
    validate_transaction_id(transaction_id)?;
    Ok(Path::new(config_dir)
        .join("access_logs")
        .join(format!(".deleted-{username}-{transaction_id}.json")))
}

fn validate_transaction_id(transaction_id: &str) -> Result<(), String> {
    if transaction_id.len() == 16
        && transaction_id
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        Ok(())
    } else {
        Err("用户事务 ID 无效".to_string())
    }
}

pub async fn sync_directory(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        tokio::fs::File::open(path)
            .await
            .map_err(|error| format!("打开目录失败: {error}"))?
            .sync_all()
            .await
            .map_err(|error| format!("同步目录失败: {error}"))?;
    }
    Ok(())
}

pub async fn begin_user_mutation(
    config_dir: &str,
    operation: &str,
    username: &str,
) -> Result<String, String> {
    if !matches!(operation, "create" | "delete") {
        return Err("用户事务操作无效".to_string());
    }
    let username = canonical_username(username)?;
    let marker = user_mutation_marker_path(config_dir);
    if marker.exists() || password_mutation_pending(config_dir) {
        return Err("检测到未处理的用户事务，请重启服务完成恢复".to_string());
    }
    let transaction_id = format!("{:016x}", rand::random::<u64>());
    let transaction = UserMutationTransaction {
        schema_version: USER_MUTATION_SCHEMA_VERSION,
        operation: operation.to_string(),
        username,
        transaction_id: transaction_id.clone(),
    };
    write_json_atomic(&marker, &transaction).await?;
    Ok(transaction_id)
}

pub async fn finish_user_mutation(config_dir: &str) -> Result<(), String> {
    let marker = user_mutation_marker_path(config_dir);
    tokio::fs::remove_file(&marker)
        .await
        .map_err(|error| format!("移除用户事务标记失败: {error}"))?;
    sync_directory(
        marker
            .parent()
            .ok_or_else(|| "用户事务目录无效".to_string())?,
    )
    .await
}

async fn remove_file_if_exists(path: &Path) -> Result<(), String> {
    match tokio::fs::remove_file(path).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("删除文件 {} 失败: {error}", path.display())),
    }
}

pub async fn recover_interrupted_user_mutation(config_dir: &str) -> Result<(), String> {
    let marker = user_mutation_marker_path(config_dir);
    let content = match read_to_string_limited(&marker, 16 * 1024).await {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("读取用户事务标记失败: {error}")),
    };
    let transaction: UserMutationTransaction = serde_json::from_str(&content)
        .map_err(|error| format!("用户事务标记不是当前格式: {error}"))?;
    if transaction.schema_version != USER_MUTATION_SCHEMA_VERSION
        || !matches!(transaction.operation.as_str(), "create" | "delete")
    {
        return Err("用户事务标记版本或操作无效".to_string());
    }
    let username = canonical_username(&transaction.username)?;
    validate_transaction_id(&transaction.transaction_id)?;

    let users_file = users_path(config_dir);
    let user_exists = match read_to_string_limited(&users_file, 4 * 1024 * 1024).await {
        Ok(users_content) => serde_json::from_str::<crate::models::UsersDocument>(&users_content)
            .map_err(|error| format!("恢复用户事务时 users.json 无效: {error}"))?
            .into_current_users()?
            .iter()
            .any(|user| user.username.eq_ignore_ascii_case(&username)),
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                && transaction.operation == "create" =>
        {
            false
        }
        Err(error) => {
            return Err(format!("恢复用户事务时读取 users.json 失败: {error}"));
        }
    };
    let config_file = user_config_path(config_dir, &username)?;
    let deleted_file =
        deleted_user_config_path(config_dir, &username, &transaction.transaction_id)?;
    let access_log_file = access_log_path(config_dir, &username)?;
    let deleted_access_log =
        deleted_user_access_log_path(config_dir, &username, &transaction.transaction_id)?;

    match (transaction.operation.as_str(), user_exists) {
        ("create", true) => {
            if !config_file.exists() {
                return Err("已提交的用户创建事务缺少配置文件".to_string());
            }
        }
        ("create", false) => remove_file_if_exists(&config_file).await?,
        ("delete", true) => {
            if config_file.exists() && deleted_file.exists() {
                return Err("用户删除事务同时存在正式与暂存配置，拒绝自动处理".to_string());
            }
            if !config_file.exists() {
                if !deleted_file.exists() {
                    return Err("未提交的用户删除事务缺少可回滚配置".to_string());
                }
                tokio::fs::rename(&deleted_file, &config_file)
                    .await
                    .map_err(|error| format!("回滚用户配置失败: {error}"))?;
            }
            if access_log_file.exists() && deleted_access_log.exists() {
                return Err("用户删除事务同时存在正式与暂存访问日志，拒绝自动处理".to_string());
            }
            if !access_log_file.exists() && deleted_access_log.exists() {
                tokio::fs::rename(&deleted_access_log, &access_log_file)
                    .await
                    .map_err(|error| format!("回滚用户访问日志失败: {error}"))?;
            }
        }
        ("delete", false) => {
            remove_file_if_exists(&config_file).await?;
            remove_file_if_exists(&deleted_file).await?;
            remove_file_if_exists(&access_log_file).await?;
            remove_file_if_exists(&deleted_access_log).await?;
        }
        _ => unreachable!(),
    }

    let configs_dir = Path::new(config_dir).join("configs");
    if configs_dir.exists() {
        sync_directory(&configs_dir).await?;
    }
    let access_logs_dir = Path::new(config_dir).join("access_logs");
    if access_logs_dir.exists() {
        sync_directory(&access_logs_dir).await?;
    }
    finish_user_mutation(config_dir).await?;
    tracing::warn!(
        operation = %transaction.operation,
        username = %username,
        "检测到未完成的用户事务，已按 users.json 的提交状态恢复"
    );
    Ok(())
}

const PASSWORD_MUTATION_SCHEMA_VERSION: u64 = 1;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum PasswordMutationPhase {
    Prepared,
    Committed,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PasswordMutationTransaction {
    schema_version: u64,
    username: String,
    transaction_id: String,
    phase: PasswordMutationPhase,
}

fn password_mutation_marker_path(config_dir: &str) -> PathBuf {
    Path::new(config_dir).join(".password-mutation-transaction.json")
}

pub fn password_mutation_pending(config_dir: &str) -> bool {
    password_mutation_marker_path(config_dir).exists()
}

fn password_mutation_paths(
    config_dir: &str,
    username: &str,
    transaction_id: &str,
) -> Result<(PathBuf, PathBuf, PathBuf, PathBuf), String> {
    let username = canonical_username(username)?;
    validate_transaction_id(transaction_id)?;
    let root = Path::new(config_dir);
    let configs = root.join("configs");
    Ok((
        root.join(format!(".password-new-users-{transaction_id}.json")),
        root.join(format!(".password-old-users-{transaction_id}.json")),
        configs.join(format!(
            ".password-new-config-{username}-{transaction_id}.json"
        )),
        configs.join(format!(
            ".password-old-config-{username}-{transaction_id}.json"
        )),
    ))
}

async fn cleanup_password_mutation_files(
    config_dir: &str,
    username: &str,
    transaction_id: &str,
) -> Result<(), String> {
    let (new_users, old_users, new_config, old_config) =
        password_mutation_paths(config_dir, username, transaction_id)?;
    for path in [new_users, old_users, new_config, old_config] {
        remove_file_if_exists(&path).await?;
    }
    let root = Path::new(config_dir);
    sync_directory(root).await?;
    sync_directory(&root.join("configs")).await
}

pub async fn replace_password_and_config(
    config_dir: &str,
    username: &str,
    users: &crate::models::UsersDocument,
    encrypted_config: &serde_json::Value,
) -> Result<(), String> {
    if user_mutation_pending(config_dir) || password_mutation_pending(config_dir) {
        return Err("检测到未处理的用户事务，请重启服务完成恢复".to_string());
    }
    let username = canonical_username(username)?;
    let transaction_id = format!("{:016x}", rand::random::<u64>());
    let (new_users, old_users, new_config, old_config) =
        password_mutation_paths(config_dir, &username, &transaction_id)?;
    let users_file = users_path(config_dir);
    let config_file = user_config_path(config_dir, &username)?;
    if !users_file.exists() || !config_file.exists() {
        return Err("修改密码所需的用户文件或配置文件不存在".to_string());
    }

    let mut transaction = PasswordMutationTransaction {
        schema_version: PASSWORD_MUTATION_SCHEMA_VERSION,
        username: username.clone(),
        transaction_id: transaction_id.clone(),
        phase: PasswordMutationPhase::Prepared,
    };
    let marker = password_mutation_marker_path(config_dir);
    write_json_atomic(&marker, &transaction).await?;
    let stage_result = async {
        write_json_atomic(&new_users, users).await?;
        write_json_atomic(&new_config, encrypted_config).await
    }
    .await;
    if let Err(error) = stage_result {
        return match recover_interrupted_password_mutation(config_dir).await {
            Ok(()) => Err(error),
            Err(recovery_error) => Err(format!(
                "{error}; 清理密码事务暂存文件失败: {recovery_error}"
            )),
        };
    }

    let commit_result = async {
        tokio::fs::rename(&users_file, &old_users)
            .await
            .map_err(|error| format!("暂存原用户文件失败: {error}"))?;
        tokio::fs::rename(&new_users, &users_file)
            .await
            .map_err(|error| format!("提交新用户文件失败: {error}"))?;
        sync_directory(Path::new(config_dir)).await?;

        tokio::fs::rename(&config_file, &old_config)
            .await
            .map_err(|error| format!("暂存原用户配置失败: {error}"))?;
        tokio::fs::rename(&new_config, &config_file)
            .await
            .map_err(|error| format!("提交新用户配置失败: {error}"))?;
        sync_directory(
            config_file
                .parent()
                .ok_or_else(|| "用户配置目录无效".to_string())?,
        )
        .await?;

        transaction.phase = PasswordMutationPhase::Committed;
        write_json_atomic(&marker, &transaction).await
    }
    .await;

    if let Err(error) = commit_result {
        return match recover_interrupted_password_mutation(config_dir).await {
            Ok(()) => Err(format!("{error}; 已回滚密码修改事务")),
            Err(recovery_error) => Err(format!(
                "{error}; 自动回滚失败: {recovery_error}; 请重启服务完成恢复"
            )),
        };
    }

    if let Err(error) =
        cleanup_password_mutation_files(config_dir, &username, &transaction_id).await
    {
        tracing::warn!(%error, %username, "密码修改已提交，遗留事务文件将在重启时清理");
        return Ok(());
    }
    if let Err(error) = remove_file_if_exists(&marker).await {
        tracing::warn!(%error, %username, "密码修改已提交，事务标记将在重启时清理");
        return Ok(());
    }
    sync_directory(Path::new(config_dir)).await
}

pub async fn recover_interrupted_password_mutation(config_dir: &str) -> Result<(), String> {
    let marker = password_mutation_marker_path(config_dir);
    let content = match read_to_string_limited(&marker, 16 * 1024).await {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("读取密码事务标记失败: {error}")),
    };
    let transaction: PasswordMutationTransaction = serde_json::from_str(&content)
        .map_err(|error| format!("密码事务标记不是当前格式: {error}"))?;
    if transaction.schema_version != PASSWORD_MUTATION_SCHEMA_VERSION {
        return Err("密码事务标记版本无效".to_string());
    }
    let username = canonical_username(&transaction.username)?;
    validate_transaction_id(&transaction.transaction_id)?;
    let (_new_users, old_users, _new_config, old_config) =
        password_mutation_paths(config_dir, &username, &transaction.transaction_id)?;
    let users_file = users_path(config_dir);
    let config_file = user_config_path(config_dir, &username)?;

    match transaction.phase {
        PasswordMutationPhase::Prepared => {
            if old_config.exists() {
                remove_file_if_exists(&config_file).await?;
                tokio::fs::rename(&old_config, &config_file)
                    .await
                    .map_err(|error| format!("回滚原用户配置失败: {error}"))?;
            }
            if old_users.exists() {
                remove_file_if_exists(&users_file).await?;
                tokio::fs::rename(&old_users, &users_file)
                    .await
                    .map_err(|error| format!("回滚原用户文件失败: {error}"))?;
            }
        }
        PasswordMutationPhase::Committed => {
            if !users_file.exists() || !config_file.exists() {
                return Err("已提交的密码事务缺少用户文件或配置文件".to_string());
            }
        }
    }

    cleanup_password_mutation_files(config_dir, &username, &transaction.transaction_id).await?;
    remove_file_if_exists(&marker).await?;
    sync_directory(Path::new(config_dir)).await?;
    tracing::warn!(
        %username,
        phase = ?transaction.phase,
        "检测到未完成的密码修改事务，已恢复到一致状态"
    );
    Ok(())
}

pub async fn read_to_string_limited(path: &Path, max_bytes: u64) -> std::io::Result<String> {
    let metadata = tokio::fs::metadata(path).await?;
    if metadata.len() > max_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("文件超过 {max_bytes} 字节限制"),
        ));
    }
    let content = tokio::fs::read_to_string(path).await?;
    if content.len() as u64 > max_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("文件超过 {max_bytes} 字节限制"),
        ));
    }
    Ok(content)
}

fn is_atomic_temp_name(name: &str) -> bool {
    let Some(body) = name
        .strip_prefix('.')
        .and_then(|name| name.strip_suffix(".tmp"))
    else {
        return false;
    };
    let Some((filename, nonce)) = body.rsplit_once('.') else {
        return false;
    };
    !filename.is_empty()
        && nonce.len() == 16
        && nonce.chars().all(|character| character.is_ascii_hexdigit())
}

pub async fn cleanup_stale_atomic_temps(config_dir: &str) -> Result<usize, String> {
    let root = Path::new(config_dir);
    let directories = [
        root.to_path_buf(),
        root.join("configs"),
        root.join("access_logs"),
        root.join("backups"),
    ];
    let mut removed = 0_usize;
    for directory in directories {
        let mut entries = match tokio::fs::read_dir(&directory).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "读取原子写临时文件目录 {} 失败: {error}",
                    directory.display()
                ));
            }
        };
        let mut directory_changed = false;
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|error| format!("读取临时文件目录项失败: {error}"))?
        {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if !is_atomic_temp_name(name) {
                continue;
            }
            let file_type = entry
                .file_type()
                .await
                .map_err(|error| format!("读取临时文件类型失败: {error}"))?;
            if file_type.is_file() {
                tokio::fs::remove_file(entry.path())
                    .await
                    .map_err(|error| format!("清理遗留原子写临时文件失败: {error}"))?;
                removed += 1;
                directory_changed = true;
            }
        }
        if directory_changed {
            sync_directory(&directory).await?;
        }
    }
    Ok(removed)
}

pub async fn write_json_atomic<T: Serialize + ?Sized>(
    path: &Path,
    value: &T,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| format!("序列化 JSON 失败: {e}"))?;
    write_atomic(path, &bytes).await
}

pub async fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    write_atomic_with_mode(path, bytes, 0o600).await
}

pub async fn write_atomic_with_mode(
    path: &Path,
    bytes: &[u8],
    #[cfg_attr(not(unix), allow(unused_variables))] unix_mode: u32,
) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "存储路径缺少父目录".to_string())?;
    ensure_private_directory(parent).await?;

    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "存储文件名无效".to_string())?;
    let temp_path = parent.join(format!(".{filename}.{:016x}.tmp", rand::random::<u64>()));

    let result = async {
        let mut options = tokio::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            options.mode(unix_mode);
        }

        let mut file = options
            .open(&temp_path)
            .await
            .map_err(|e| format!("创建临时文件失败: {e}"))?;
        file.write_all(bytes)
            .await
            .map_err(|e| format!("写入临时文件失败: {e}"))?;
        file.flush()
            .await
            .map_err(|e| format!("刷新临时文件失败: {e}"))?;
        file.sync_all()
            .await
            .map_err(|e| format!("同步临时文件失败: {e}"))?;
        drop(file);

        tokio::fs::rename(&temp_path, path)
            .await
            .map_err(|e| format!("原子替换配置文件失败: {e}"))?;
        #[cfg(unix)]
        {
            match tokio::fs::File::open(parent).await {
                Ok(directory) => {
                    if let Err(error) = directory.sync_all().await {
                        tracing::warn!(%error, path = %parent.display(), "文件已原子替换，但同步存储目录失败");
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, path = %parent.display(), "文件已原子替换，但无法打开存储目录进行同步");
                }
            }
        }
        Ok(())
    }
    .await;

    if result.is_err() {
        let _ = tokio::fs::remove_file(&temp_path).await;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_user(username: &str) -> crate::models::User {
        crate::models::User {
            username: username.to_string(),
            password_hash: "unused-in-transaction-recovery".to_string(),
            role: if username == "admin" {
                "admin".to_string()
            } else {
                "user".to_string()
            },
            created_at: Some(chrono::Utc::now().to_rfc3339()),
            disabled: Some(false),
            disabled_until: None,
            disabled_reason: None,
        }
    }

    #[tokio::test]
    async fn concurrent_atomic_writes_leave_valid_json() {
        let directory =
            std::env::temp_dir().join(format!("subhub_atomic_{}", rand::random::<u64>()));
        let path = std::sync::Arc::new(directory.join("value.json"));
        let mut tasks = tokio::task::JoinSet::new();
        for value in 0..32_u64 {
            let path = path.clone();
            tasks.spawn(async move {
                write_json_atomic(&path, &serde_json::json!({ "value": value })).await
            });
        }
        while let Some(result) = tasks.join_next().await {
            result.unwrap().unwrap();
        }

        let content = tokio::fs::read_to_string(path.as_ref()).await.unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();
        assert!(parsed
            .get("value")
            .and_then(|value| value.as_u64())
            .is_some());
        let _ = tokio::fs::remove_dir_all(directory).await;
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn private_directories_and_sensitive_files_use_restrictive_modes() {
        use std::os::unix::fs::PermissionsExt;

        let root = std::env::temp_dir().join(format!(
            "subhub_private_permissions_{}",
            rand::random::<u64>()
        ));
        let configs = root.join("configs");
        ensure_private_directory(&configs).await.unwrap();
        assert_eq!(
            tokio::fs::metadata(&root)
                .await
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        assert_eq!(
            tokio::fs::metadata(&configs)
                .await
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );

        let config = configs.join("alice.json");
        write_atomic(&config, b"{}").await.unwrap();
        assert_eq!(
            tokio::fs::metadata(&config)
                .await
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        tokio::fs::remove_dir_all(root).await.unwrap();
    }

    #[tokio::test]
    async fn known_legacy_root_files_are_rejected_instead_of_loaded() {
        for filename in ["config.json", "access_logs.json", "user_alice.json"] {
            let root = std::env::temp_dir().join(format!(
                "subhub_reject_old_layout_{}_{}",
                rand::random::<u64>(),
                filename.replace('.', "_")
            ));
            ensure_private_directory(&root).await.unwrap();
            write_atomic(&root.join(filename), b"{}").await.unwrap();
            let error = reject_known_legacy_layout(root.to_str().unwrap())
                .await
                .unwrap_err();
            assert!(error.contains("不受支持的旧数据文件"));
            tokio::fs::remove_dir_all(root).await.unwrap();
        }
    }

    #[tokio::test]
    async fn cleans_only_atomic_write_temp_files() {
        let directory =
            std::env::temp_dir().join(format!("subhub_temp_cleanup_{}", rand::random::<u64>()));
        let configs = directory.join("configs");
        tokio::fs::create_dir_all(&configs).await.unwrap();
        let stale = configs.join(".alice.json.0123456789abcdef.tmp");
        let unrelated = configs.join(".notes.tmp");
        let wrong_nonce = configs.join(".alice.json.not-a-nonce.tmp");
        tokio::fs::write(&stale, b"stale").await.unwrap();
        tokio::fs::write(&unrelated, b"keep").await.unwrap();
        tokio::fs::write(&wrong_nonce, b"keep").await.unwrap();

        assert_eq!(
            cleanup_stale_atomic_temps(directory.to_str().unwrap())
                .await
                .unwrap(),
            1
        );
        assert!(!stale.exists());
        assert!(unrelated.exists());
        assert!(wrong_nonce.exists());
        tokio::fs::remove_dir_all(directory).await.unwrap();
    }

    #[tokio::test]
    async fn recovers_create_and_delete_user_transactions() {
        let directory =
            std::env::temp_dir().join(format!("subhub_user_tx_{}", rand::random::<u64>()));
        tokio::fs::create_dir_all(directory.join("configs"))
            .await
            .unwrap();
        let config_dir = directory.to_str().unwrap();
        let admin = test_user("admin");
        let bob = test_user("bob");
        write_json_atomic(
            &users_path(config_dir),
            &crate::models::UsersDocument::new(vec![admin.clone()]),
        )
        .await
        .unwrap();

        begin_user_mutation(config_dir, "create", "bob")
            .await
            .unwrap();
        tokio::fs::write(user_config_path(config_dir, "bob").unwrap(), b"partial")
            .await
            .unwrap();
        recover_interrupted_user_mutation(config_dir).await.unwrap();
        assert!(!user_config_path(config_dir, "bob").unwrap().exists());

        write_json_atomic(
            &users_path(config_dir),
            &crate::models::UsersDocument::new(vec![admin.clone(), bob.clone()]),
        )
        .await
        .unwrap();
        begin_user_mutation(config_dir, "create", "bob")
            .await
            .unwrap();
        tokio::fs::write(user_config_path(config_dir, "bob").unwrap(), b"committed")
            .await
            .unwrap();
        recover_interrupted_user_mutation(config_dir).await.unwrap();
        assert!(user_config_path(config_dir, "bob").unwrap().exists());

        let transaction_id = begin_user_mutation(config_dir, "delete", "bob")
            .await
            .unwrap();
        let deleted = deleted_user_config_path(config_dir, "bob", &transaction_id).unwrap();
        let access_log = access_log_path(config_dir, "bob").unwrap();
        tokio::fs::create_dir_all(access_log.parent().unwrap())
            .await
            .unwrap();
        tokio::fs::write(&access_log, b"old-access-log")
            .await
            .unwrap();
        let deleted_log = deleted_user_access_log_path(config_dir, "bob", &transaction_id).unwrap();
        tokio::fs::rename(user_config_path(config_dir, "bob").unwrap(), &deleted)
            .await
            .unwrap();
        tokio::fs::rename(&access_log, &deleted_log).await.unwrap();
        recover_interrupted_user_mutation(config_dir).await.unwrap();
        assert!(user_config_path(config_dir, "bob").unwrap().exists());
        assert_eq!(
            tokio::fs::read(&access_log).await.unwrap(),
            b"old-access-log"
        );

        let transaction_id = begin_user_mutation(config_dir, "delete", "bob")
            .await
            .unwrap();
        let deleted = deleted_user_config_path(config_dir, "bob", &transaction_id).unwrap();
        let deleted_log = deleted_user_access_log_path(config_dir, "bob", &transaction_id).unwrap();
        tokio::fs::rename(user_config_path(config_dir, "bob").unwrap(), &deleted)
            .await
            .unwrap();
        tokio::fs::rename(&access_log, &deleted_log).await.unwrap();
        write_json_atomic(
            &users_path(config_dir),
            &crate::models::UsersDocument::new(vec![admin]),
        )
        .await
        .unwrap();
        recover_interrupted_user_mutation(config_dir).await.unwrap();
        assert!(!deleted.exists());
        assert!(!deleted_log.exists());
        assert!(!access_log.exists());
        assert!(!user_config_path(config_dir, "bob").unwrap().exists());

        tokio::fs::remove_dir_all(directory).await.unwrap();
    }

    #[tokio::test]
    async fn password_transaction_commits_and_prepared_recovery_rolls_back() {
        let directory =
            std::env::temp_dir().join(format!("subhub_password_tx_{}", rand::random::<u64>()));
        ensure_private_directory(&directory.join("configs"))
            .await
            .unwrap();
        let config_dir = directory.to_str().unwrap();
        let mut old_user = test_user("admin");
        old_user.password_hash = "old-hash".to_string();
        let mut new_user = old_user.clone();
        new_user.password_hash = "new-hash".to_string();
        write_json_atomic(
            &users_path(config_dir),
            &crate::models::UsersDocument::new(vec![old_user]),
        )
        .await
        .unwrap();
        write_json_atomic(
            &user_config_path(config_dir, "admin").unwrap(),
            &serde_json::json!({ "value": "old" }),
        )
        .await
        .unwrap();

        replace_password_and_config(
            config_dir,
            "admin",
            &crate::models::UsersDocument::new(vec![new_user]),
            &serde_json::json!({ "value": "new" }),
        )
        .await
        .unwrap();
        assert!(!password_mutation_pending(config_dir));
        let users: crate::models::UsersDocument = serde_json::from_str(
            &tokio::fs::read_to_string(users_path(config_dir))
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(users.users[0].password_hash, "new-hash");

        let transaction_id = "0123456789abcdef";
        let (new_users, old_users, new_config, old_config) =
            password_mutation_paths(config_dir, "admin", transaction_id).unwrap();
        write_json_atomic(&new_users, &serde_json::json!({ "replacement": true }))
            .await
            .unwrap();
        write_json_atomic(&new_config, &serde_json::json!({ "value": "replacement" }))
            .await
            .unwrap();
        write_json_atomic(
            &password_mutation_marker_path(config_dir),
            &PasswordMutationTransaction {
                schema_version: PASSWORD_MUTATION_SCHEMA_VERSION,
                username: "admin".to_string(),
                transaction_id: transaction_id.to_string(),
                phase: PasswordMutationPhase::Prepared,
            },
        )
        .await
        .unwrap();
        tokio::fs::rename(users_path(config_dir), &old_users)
            .await
            .unwrap();
        tokio::fs::rename(&new_users, users_path(config_dir))
            .await
            .unwrap();
        tokio::fs::rename(user_config_path(config_dir, "admin").unwrap(), &old_config)
            .await
            .unwrap();

        recover_interrupted_password_mutation(config_dir)
            .await
            .unwrap();
        let users: crate::models::UsersDocument = serde_json::from_str(
            &tokio::fs::read_to_string(users_path(config_dir))
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(users.users[0].password_hash, "new-hash");
        let config: serde_json::Value = serde_json::from_str(
            &tokio::fs::read_to_string(user_config_path(config_dir, "admin").unwrap())
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(config["value"], "new");
        assert!(!new_config.exists());
        assert!(!password_mutation_pending(config_dir));

        tokio::fs::remove_dir_all(directory).await.unwrap();
    }
}
