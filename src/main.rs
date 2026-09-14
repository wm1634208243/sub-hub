mod api;
mod audit;
pub mod backup;
mod engine;
mod models;
pub mod security;
mod static_files;
mod storage;

use api::auth_handlers::{
    admin_reset_user_config_handler, change_password_handler, create_user_handler,
    delete_user_handler, list_users_handler, login_handler, logout_handler, me_handler,
    public_system_settings_handler, register_handler, reset_password_handler,
    session_status_handler, user_role_handler, user_status_handler, AppState,
};
use api::config_handlers::{
    admin_backup_export_handler, admin_backup_restore_handler, admin_batch_delete_backups_handler,
    admin_clear_all_backups_handler, admin_create_backup_archive_handler,
    admin_delete_backup_archive_handler, admin_download_backup_archive_handler,
    admin_get_backups_handler, admin_restore_backup_archive_handler,
    admin_save_backup_settings_handler, clear_access_logs_handler, compile_transient_handler,
    get_access_logs_handler, get_config_handler, inspect_nodes_handler, nodes_health_handler,
    preview_config_handler, preview_rename_handler, purge_config_handler,
    refresh_subscriptions_handler, regenerate_token_handler, save_config_handler,
    serve_rules_js_handler, set_token_expiry_handler, test_subscription_handler,
};
use api::convert_handlers::{universal_convert_handler, universal_convert_preview_handler};
use api::sub_handlers::unified_sub_handler;
use api::system_handlers::{get_versions_handler, health_handler, readiness_handler};
use audit::{export_audit_log_handler, get_alias_usage_handler, get_audit_log_handler};
use axum::{
    routing::{delete, get, post},
    Router,
};
use clap::Parser;
use engine::SubscriptionFetcher;
use models::{User, UsersDocument};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("安装 Ctrl+C 信号处理器失败");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("安装 SIGTERM 信号处理器失败")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("收到退出信号，停止接收新请求并等待在途请求完成");
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(long, default_value = "127.0.0.1")]
    host: IpAddr,

    #[arg(short, long, default_value_t = 3000)]
    port: u16,

    #[arg(long, default_value_t = false)]
    trust_proxy: bool,

    #[arg(short, long, default_value = "./config")]
    config_dir: String,
}

fn acquire_instance_lock(config_dir: &str) -> Result<std::fs::File, String> {
    use fs2::FileExt;

    let path = std::path::Path::new(config_dir).join(".subhub.lock");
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

async fn validate_storage(
    config_dir: &str,
    users: &[User],
) -> Result<HashMap<String, String>, String> {
    let mut expected_files = std::collections::HashSet::new();
    let mut subscription_tokens = HashMap::new();

    for user in users {
        let path = storage::user_config_path(config_dir, &user.username)?;
        if !path.exists() {
            return Err(format!(
                "用户 {} 缺少配置文件 {}",
                user.username,
                path.display()
            ));
        }
        let config = api::config_handlers::load_user_config(config_dir, &user.username).await?;
        if subscription_tokens
            .insert(config.subscription_token.clone(), user.username.clone())
            .is_some()
        {
            return Err(format!(
                "用户 {} 的订阅 Token 与其他用户重复",
                user.username
            ));
        }
        let filename = path
            .file_name()
            .and_then(|value| value.to_str())
            .ok_or_else(|| "用户配置文件名无效".to_string())?;
        expected_files.insert(filename.to_string());
    }

    let configs_dir = std::path::Path::new(config_dir).join("configs");
    let mut entries = tokio::fs::read_dir(&configs_dir)
        .await
        .map_err(|error| format!("读取配置目录 {} 失败: {error}", configs_dir.display()))?;
    while let Some(entry) = entries
        .next_entry()
        .await
        .map_err(|error| format!("读取配置目录项失败: {error}"))?
    {
        let file_type = entry
            .file_type()
            .await
            .map_err(|error| format!("读取配置文件类型失败: {error}"))?;
        if !file_type.is_file() {
            continue;
        }
        let filename = entry.file_name().to_string_lossy().to_string();
        if filename.ends_with(".json") && !expected_files.contains(&filename) {
            return Err(format!("发现没有对应用户的配置文件: {filename}"));
        }
    }

    let access_logs_dir = std::path::Path::new(config_dir).join("access_logs");
    if access_logs_dir.exists() {
        let mut entries = tokio::fs::read_dir(&access_logs_dir)
            .await
            .map_err(|error| format!("读取访问日志目录失败: {error}"))?;
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|error| format!("读取访问日志目录项失败: {error}"))?
        {
            let file_type = entry
                .file_type()
                .await
                .map_err(|error| format!("读取访问日志文件类型失败: {error}"))?;
            let filename = entry.file_name().to_string_lossy().to_string();
            if file_type.is_file()
                && filename.ends_with(".json")
                && !expected_files.contains(&filename)
            {
                return Err(format!("发现没有对应用户的访问日志文件: {filename}"));
            }
            if file_type.is_file() && filename.ends_with(".json") {
                let username = filename
                    .strip_suffix(".json")
                    .ok_or_else(|| "访问日志文件名无效".to_string())?;
                api::config_handlers::validate_access_log_storage(config_dir, username).await?;
            }
        }
    }

    Ok(subscription_tokens)
}

async fn ensure_clean_first_start(config_dir: &str) -> Result<(), String> {
    let root = std::path::Path::new(config_dir);
    let mut entries = tokio::fs::read_dir(root)
        .await
        .map_err(|error| format!("读取首次启动目录 {} 失败: {error}", root.display()))?;
    while let Some(entry) = entries
        .next_entry()
        .await
        .map_err(|error| format!("读取首次启动目录项失败: {error}"))?
    {
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".subhub.lock" && entry.path().is_file() {
            continue;
        }
        if matches!(name.as_str(), "configs" | "access_logs" | "backups") && entry.path().is_dir() {
            let mut directory = tokio::fs::read_dir(entry.path())
                .await
                .map_err(|error| format!("读取首次启动 {name} 目录失败: {error}"))?;
            if directory
                .next_entry()
                .await
                .map_err(|error| format!("读取首次启动 {name} 目录项失败: {error}"))?
                .is_none()
            {
                continue;
            }
        }
        return Err(format!(
            "users.json 缺失但配置目录中仍存在 {name}；为避免覆盖数据，拒绝按首次安装启动"
        ));
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "subhub=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let args = Args::parse();
    storage::ensure_private_directory(std::path::Path::new(&args.config_dir)).await?;
    let _instance_lock = acquire_instance_lock(&args.config_dir)?;
    storage::reject_known_legacy_layout(&args.config_dir).await?;
    backup::recover_interrupted_restore(&args.config_dir).await?;
    storage::recover_interrupted_password_mutation(&args.config_dir).await?;
    storage::recover_interrupted_user_mutation(&args.config_dir).await?;
    let stale_temp_count = storage::cleanup_stale_atomic_temps(&args.config_dir).await?;
    if stale_temp_count > 0 {
        tracing::warn!(stale_temp_count, "已清理上次异常退出遗留的原子写临时文件");
    }
    for directory in ["configs", "access_logs", "backups"] {
        storage::ensure_private_directory(&std::path::Path::new(&args.config_dir).join(directory))
            .await?;
    }

    let users_file = storage::users_path(&args.config_dir);

    let initial_users = if users_file.exists() {
        let content = storage::read_to_string_limited(&users_file, 4 * 1024 * 1024).await?;
        let users = serde_json::from_str::<UsersDocument>(&content)
            .map_err(|error| format!("用户文件 {} 无效: {error}", users_file.display()))?
            .into_current_users()?;
        backup::validate_users(&users)?;
        users
    } else {
        ensure_clean_first_start(&args.config_dir).await?;
        use rand::RngCore;
        let (password, generated_password) = match std::env::var("SUBHUB_ADMIN_PASSWORD") {
            Ok(value) => {
                security::validate_password(&value)?;
                (value, false)
            }
            Err(_) => {
                let mut bytes = [0_u8; 16];
                rand::rngs::OsRng.fill_bytes(&mut bytes);
                (hex::encode(bytes), true)
            }
        };
        if generated_password {
            tracing::warn!("首次启动管理员账号: admin，随机初始密码: {}", password);
        } else {
            tracing::info!("已使用 SUBHUB_ADMIN_PASSWORD 创建首次管理员账号 admin");
        }
        let hash = bcrypt::hash(&password, 10)?;
        let users = vec![User {
            username: "admin".into(),
            password_hash: hash,
            role: "admin".into(),
            created_at: Some(chrono::Utc::now().to_rfc3339()),
            disabled: Some(false),
            disabled_until: None,
            disabled_reason: None,
        }];
        let admin_config = models::UserConfig::default();
        api::auth_handlers::persist_new_user(&args.config_dir, "admin", &admin_config, &users)
            .await?;
        users
    };

    let subscription_tokens = validate_storage(&args.config_dir, &initial_users).await?;
    backup::load_backup_settings(&args.config_dir).await?;

    let rate_limiter = security::RateLimiter::new();
    let allow_registration = std::env::var("SUBHUB_ALLOW_REGISTRATION")
        .map(|value| matches!(value.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
        .unwrap_or(false);

    // Spawn background task to periodically clean up expired rate limiter entries
    let rl_clone = rate_limiter.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(600));
        loop {
            interval.tick().await;
            rl_clone.cleanup().await;
        }
    });

    let state = AppState {
        config_dir: args.config_dir.clone(),
        data_lock: Arc::new(RwLock::new(())),
        users: Arc::new(RwLock::new(initial_users)),
        sessions: Arc::new(RwLock::new(HashMap::new())),
        subscription_tokens: Arc::new(RwLock::new(subscription_tokens)),
        config_locks: Arc::new(RwLock::new(HashMap::new())),
        access_log_lock: Arc::new(RwLock::new(())),
        access_log_locks: Arc::new(RwLock::new(HashMap::new())),
        audit_lock: Arc::new(tokio::sync::Mutex::new(())),
        alias_hits: Arc::new(RwLock::new(HashMap::new())),
        backup_lock: Arc::new(tokio::sync::Mutex::new(())),
        public_job_semaphore: Arc::new(tokio::sync::Semaphore::new(
            api::auth_handlers::MAX_PUBLIC_JOBS,
        )),
        fetcher: Arc::new(SubscriptionFetcher::new()),
        rate_limiter,
        allow_registration,
        trust_proxy: args.trust_proxy,
    };

    let sessions = state.sessions.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(600));
        loop {
            interval.tick().await;
            let now = chrono::Utc::now();
            sessions
                .write()
                .await
                .retain(|_, session| session.expires_at > now);
        }
    });

    let app = Router::new()
        .route("/healthz", get(health_handler))
        .route("/readyz", get(readiness_handler))
        // Auth APIs
        .route("/api/login", post(login_handler))
        .route("/api/auth/login", post(login_handler))
        .route("/api/register", post(register_handler))
        .route("/api/auth/register", post(register_handler))
        .route("/api/me", get(me_handler))
        .route("/api/auth/me", get(me_handler))
        .route("/api/session", get(session_status_handler))
        .route("/api/logout", post(logout_handler))
        .route("/api/auth/logout", post(logout_handler))
        .route("/api/change-password", post(change_password_handler))
        .route("/api/auth/change-password", post(change_password_handler))
        // Admin User Management APIs
        .route(
            "/api/admin/users",
            get(list_users_handler).post(create_user_handler),
        )
        .route("/api/admin/users/:username", delete(delete_user_handler))
        .route(
            "/api/admin/users/:username/status",
            post(user_status_handler),
        )
        .route("/api/admin/users/:username/role", post(user_role_handler))
        .route(
            "/api/admin/users/:username/reset-password",
            post(reset_password_handler),
        )
        .route(
            "/api/admin/users/:username/reset-config",
            post(admin_reset_user_config_handler),
        )
        .route("/api/admin/audit-log", get(get_audit_log_handler))
        .route("/api/admin/audit-log/export", get(export_audit_log_handler))
        .route("/api/admin/alias-usage", get(get_alias_usage_handler))
        // Config & Token APIs
        .route(
            "/api/config",
            get(get_config_handler).post(save_config_handler),
        )
        .route("/api/config/purge", delete(purge_config_handler))
        .route("/api/regenerate-token", post(regenerate_token_handler))
        .route("/api/set-token-expiry", post(set_token_expiry_handler))
        // Subscription Management APIs
        .route("/api/subscriptions/:id/nodes", get(inspect_nodes_handler))
        .route(
            "/api/subscriptions/refresh",
            post(refresh_subscriptions_handler),
        )
        .route("/api/subscriptions/test", post(test_subscription_handler))
        // Nodes Rename & Health APIs
        .route("/api/nodes/preview-rename", post(preview_rename_handler))
        .route("/api/nodes/health", post(nodes_health_handler))
        // Access Logs APIs
        .route("/api/access-log", get(get_access_logs_handler))
        .route("/api/access-log/clear", post(clear_access_logs_handler))
        // Subscription Multi-Format Distribution APIs
        .route("/api/sub", get(unified_sub_handler))
        .route("/api/subscription", get(unified_sub_handler))
        .route("/api/clash.yaml", get(unified_sub_handler))
        .route("/api/sing-box.json", get(unified_sub_handler))
        .route("/api/singbox", get(unified_sub_handler))
        .route("/api/sb.json", get(unified_sub_handler))
        .route("/api/surge.list", get(unified_sub_handler))
        .route("/api/surge", get(unified_sub_handler))
        .route("/api/base64", get(unified_sub_handler))
        .route("/api/sub.txt", get(unified_sub_handler))
        .route("/api/nodes.txt", get(unified_sub_handler))
        // Universal Subscription Converter APIs
        .route("/api/convert", get(universal_convert_handler))
        .route("/api/subconverter", get(universal_convert_handler))
        .route(
            "/api/convert/preview",
            post(universal_convert_preview_handler),
        )
        // JavaScript Override Script & Transient Compilation APIs
        .route("/api/rules.js", get(serve_rules_js_handler))
        .route("/api/js", get(serve_rules_js_handler))
        .route("/api/rules", get(serve_rules_js_handler))
        .route(
            "/api/public/compile-transient",
            post(compile_transient_handler),
        )
        .route("/api/preview", post(preview_config_handler))
        // System Settings & Versions & Backup APIs
        .route("/api/system/version", get(get_versions_handler))
        .route("/api/system/versions", get(get_versions_handler))
        .route("/api/admin/backup/export", get(admin_backup_export_handler))
        .route(
            "/api/admin/backup/restore",
            post(admin_backup_restore_handler).layer(axum::extract::DefaultBodyLimit::max(
                backup::MAX_SNAPSHOT_BYTES,
            )),
        )
        .route("/api/admin/backups", get(admin_get_backups_handler))
        .route(
            "/api/admin/backup/settings",
            post(admin_save_backup_settings_handler),
        )
        .route(
            "/api/admin/backup/create",
            post(admin_create_backup_archive_handler),
        )
        .route(
            "/api/admin/backup/restore-file",
            post(admin_restore_backup_archive_handler),
        )
        .route(
            "/api/admin/backups/batch-delete",
            post(admin_batch_delete_backups_handler),
        )
        .route(
            "/api/admin/backups/clear-all",
            post(admin_clear_all_backups_handler),
        )
        .route(
            "/api/admin/backups/:filename",
            delete(admin_delete_backup_archive_handler),
        )
        .route(
            "/api/admin/backups/download/:filename",
            get(admin_download_backup_archive_handler),
        )
        .route(
            "/api/system/public-settings",
            get(public_system_settings_handler),
        )
        // Static Files fallback
        .fallback(static_files::static_handler)
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            security::audit_middleware,
        ))
        .layer(axum::middleware::from_fn(
            security::security_headers_middleware,
        ))
        .layer(axum::extract::DefaultBodyLimit::max(4 * 1024 * 1024))
        .layer(TraceLayer::new_for_http().make_span_with(
            |request: &axum::http::Request<axum::body::Body>| {
                tracing::info_span!(
                    "http_request",
                    method = %request.method(),
                    path = %request.uri().path()
                )
            },
        ))
        .with_state(state.clone());

    // Spawn Auto-Backup Scheduler Worker
    backup::spawn_backup_scheduler(args.config_dir.clone(), state);

    let addr = SocketAddr::new(args.host, args.port);
    println!("====================================================");
    println!(
        "🦀 SubHub v{} (Rust Native Engine) 已启动",
        env!("CARGO_PKG_VERSION")
    );
    println!("🌐 Web 管理端: http://localhost:{}", args.port);
    println!(
        "🔐 公开注册: {}",
        if allow_registration {
            "开启"
        } else {
            "关闭"
        }
    );
    println!("====================================================");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    let (shutdown_tx, _) = tokio::sync::broadcast::channel::<()>(1);
    let signal_tx = shutdown_tx.clone();
    tokio::spawn(async move {
        shutdown_signal().await;
        let _ = signal_tx.send(());
    });
    let mut graceful_rx = shutdown_tx.subscribe();
    let mut deadline_rx = shutdown_tx.subscribe();
    let server = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        let _ = graceful_rx.recv().await;
    });
    let server = std::future::IntoFuture::into_future(server);
    tokio::pin!(server);
    tokio::select! {
        result = &mut server => result?,
        () = async move {
            let _ = deadline_rx.recv().await;
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        } => tracing::error!("优雅退出超过 30 秒，强制结束剩余连接"),
    }

    Ok(())
}

#[cfg(test)]
mod instance_lock_tests {
    use super::*;

    #[test]
    fn a_data_directory_cannot_be_locked_by_two_instances() {
        let path = std::env::temp_dir().join(format!(
            "subhub-instance-lock-test-{}",
            rand::random::<u64>()
        ));
        std::fs::create_dir_all(&path).unwrap();
        let first = acquire_instance_lock(path.to_str().unwrap()).unwrap();
        let second = acquire_instance_lock(path.to_str().unwrap());
        assert!(second.is_err());
        drop(first);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[tokio::test]
    async fn startup_rejects_orphaned_current_config_files() {
        let path = std::env::temp_dir().join(format!(
            "subhub-orphan-config-test-{}",
            rand::random::<u64>()
        ));
        storage::ensure_private_directory(&path.join("configs"))
            .await
            .unwrap();
        storage::write_json_atomic(
            &path.join("configs/orphan.json"),
            &models::UserConfig::default(),
        )
        .await
        .unwrap();
        let result = validate_storage(path.to_str().unwrap(), &[]).await;
        assert!(result.unwrap_err().contains("没有对应用户"));
        tokio::fs::remove_dir_all(path).await.unwrap();
    }

    #[tokio::test]
    async fn clean_first_start_accepts_empty_current_directories() {
        let path = std::env::temp_dir().join(format!(
            "subhub-clean-first-start-test-{}",
            rand::random::<u64>()
        ));
        for directory in ["configs", "access_logs", "backups"] {
            tokio::fs::create_dir_all(path.join(directory))
                .await
                .unwrap();
        }

        ensure_clean_first_start(path.to_str().unwrap())
            .await
            .unwrap();
        tokio::fs::remove_dir_all(path).await.unwrap();
    }
}
