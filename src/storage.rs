use serde::Serialize;
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

#[cfg(unix)]
fn ensure_private_directory_unix(path: &Path) -> std::io::Result<Option<u32>> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};

    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true).mode(0o700).create(path)?;
    let metadata = std::fs::metadata(path)?;
    let mode = metadata.permissions().mode() & 0o777;
    if mode != 0o700 {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))?;
        Ok(Some(mode))
    } else {
        Ok(None)
    }
}

/// Create missing path segments with mode 0700 (blocking). Used before sync file I/O.
pub fn ensure_private_directory_blocking(path: &Path) -> Result<(), String> {
    let display_path = path.display().to_string();
    #[cfg(unix)]
    {
        let previous_mode = ensure_private_directory_unix(path)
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
    std::fs::create_dir_all(path)
        .map_err(|error| format!("创建数据目录 {display_path} 失败: {error}"))?;
    Ok(())
}

pub async fn ensure_private_directory(path: &Path) -> Result<(), String> {
    let path = path.to_path_buf();
    let display_path = path.display().to_string();
    tokio::task::spawn_blocking(move || ensure_private_directory_blocking(&path))
        .await
        .map_err(|error| format!("创建私有目录任务失败: {error}"))?
        .map_err(|error| {
            if error.contains(&display_path) {
                error
            } else {
                format!("创建私有目录 {display_path} 失败: {error}")
            }
        })
}

pub fn instance_lock_path(config_dir: &str) -> PathBuf {
    Path::new(config_dir).join(".subhub.lock")
}

pub fn acquire_instance_lock(config_dir: &str) -> Result<std::fs::File, String> {
    use fs2::FileExt;

    let path = instance_lock_path(config_dir);
    if let Some(parent) = path.parent() {
        ensure_private_directory_blocking(parent)?;
    }
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(|error| format!("打开数据目录进程锁 {} 失败: {error}", path.display()))?;
    file.try_lock_exclusive()
        .map_err(|error| format!("数据目录 {config_dir} 已被另一个 SubHub 进程占用: {error}"))?;
    Ok(file)
}

pub async fn read_to_string_limited(path: &Path, max_bytes: u64) -> std::io::Result<String> {
    let metadata = tokio::fs::metadata(path).await?;
    if metadata.len() > max_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("文件超过 {max_bytes} 字节限制"),
        ));
    }
    tokio::fs::read_to_string(path).await
}

pub async fn write_json_atomic<T: Serialize + ?Sized>(
    path: &Path,
    value: &T,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| format!("序列化 JSON 失败: {e}"))?;
    write_atomic(path, &bytes).await
}

pub async fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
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
            #[allow(unused_imports)]
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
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
            .map_err(|e| format!("原子替换文件失败: {e}"))?;
        Ok(())
    }
    .await;

    if result.is_err() {
        let _ = tokio::fs::remove_file(&temp_path).await;
    }
    result
}
