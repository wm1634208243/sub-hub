#![allow(
    clippy::uninlined_format_args,
    clippy::field_reassign_with_default,
    clippy::too_many_arguments,
    clippy::collapsible_if,
    clippy::vec_init_then_push,
    clippy::unnecessary_map_or,
    clippy::manual_repeat_n,
    clippy::collapsible_match,
    clippy::while_let_on_iterator,
    clippy::question_mark,
    clippy::new_without_default,
    clippy::needless_borrows_for_generic_args,
    clippy::manual_pattern_char_comparison,
    clippy::implicit_saturating_sub,
    clippy::derivable_impls
)]

mod api;
mod audit;
pub mod backup;
mod engine;
mod models;
pub mod security;
mod static_files;
mod storage;

use api::auth_handlers::{
    admin_get_system_settings_handler, admin_reset_user_config_handler,
    admin_save_system_settings_handler, change_password_handler, create_user_handler,
    delete_user_handler, list_users_handler, login_handler, logout_handler, me_handler,
    public_system_settings_handler, recover_password_change, register_handler,
    reset_password_handler, user_role_handler, user_status_handler, AppState,
};
use api::config_backup_handlers::{
    admin_backup_export_handler, admin_backup_restore_handler, admin_batch_delete_backups_handler,
    admin_clear_all_backups_handler, admin_create_backup_archive_handler,
    admin_delete_backup_archive_handler, admin_download_backup_archive_handler,
    admin_get_backups_handler, admin_restore_backup_archive_handler,
    admin_save_backup_settings_handler,
};
use api::sub_handlers::unified_sub_handler;
use api::{
    clear_access_logs_handler, compile_transient_handler, domain_test_handler,
    get_access_logs_handler, get_config_handler, get_config_history_handler,
    get_system_settings_handler, get_versions_handler, inspect_nodes_handler,
    issue_share_token_handler, nodes_health_handler, preview_config_handler,
    preview_rename_handler, purge_config_handler, refresh_subscriptions_handler,
    regenerate_token_handler, restore_config_history_handler, rules_assistant_analyze_handler,
    rules_assistant_apply_handler, rules_builtin_handler, rules_geosite_refresh_handler,
    rules_preview_handler, run_subscription_auto_refresh_scheduler, save_config_handler,
    serve_rules_js_handler, service_health_handler, set_token_expiry_handler, share_qr_handler,
    ssl_provision_handler, subscription_refresh_status_handler, system_update_handler,
    test_alert_webhook_handler, test_subscription_handler, universal_convert_handler,
    universal_convert_preview_handler, validate_config_handler,
};
use audit::{export_audit_log_handler, get_alias_usage_handler, get_audit_log_handler};
use axum::{
    extract::{Request, State},
    middleware::Next,
    routing::{delete, get, post},
    Router,
};
use clap::Parser;
use engine::SubscriptionFetcher;
use models::User;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::compression::CompressionLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value_t = 3000)]
    port: u16,

    #[arg(short, long, default_value = "./config")]
    config_dir: String,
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
    let _instance_lock = storage::acquire_instance_lock(&args.config_dir)?;
    recover_password_change(&args.config_dir).await?;

    // Load or initialize users (support multiple migration paths)
    let users_file = Path::new(&args.config_dir).join("users.json");
    let old_data_users = Path::new(&args.config_dir).join("../data/users.json");
    let old_root_data_users = Path::new("data/users.json");

    let mut initial_users = Vec::new();

    if users_file.exists() {
        if let Ok(content) = tokio::fs::read_to_string(&users_file).await {
            if let Ok(parsed) = serde_json::from_str::<Vec<User>>(&content) {
                initial_users = parsed;
            }
        }
    }

    if initial_users.is_empty() && old_data_users.exists() {
        if let Ok(content) = tokio::fs::read_to_string(&old_data_users).await {
            if let Ok(parsed) = serde_json::from_str::<Vec<User>>(&content) {
                initial_users = parsed;
                let _ = tokio::fs::write(&users_file, &content).await;
            }
        }
    }

    if initial_users.is_empty() && old_root_data_users.exists() {
        if let Ok(content) = tokio::fs::read_to_string(&old_root_data_users).await {
            if let Ok(parsed) = serde_json::from_str::<Vec<User>>(&content) {
                initial_users = parsed;
                let _ = tokio::fs::write(&users_file, &content).await;
            }
        }
    }

    if initial_users.is_empty() {
        let initial_password = std::env::var("SUBHUB_ADMIN_PASSWORD").unwrap_or_else(|_| {
            use rand::Rng;
            let s: String = (0..12)
                .map(|_| {
                    const CHARSET: &[u8] =
                        b"abcdefghjkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
                    let idx = rand::thread_rng().gen_range(0..CHARSET.len());
                    CHARSET[idx] as char
                })
                .collect();
            s
        });

        tracing::warn!("==================================================================");
        tracing::warn!("🔑 [SECURITY NOTICE] 首次初始化安装，已为您生成高强度初始管理员凭据：");
        tracing::warn!("   👉 管理员账号: admin");
        tracing::warn!("   👉 随机强密码: {}", initial_password);
        tracing::warn!("   请立即使用上述密码登录 Web 控制台并在「用户管理」中修改密码！");
        tracing::warn!("==================================================================");

        let hash = bcrypt::hash(&initial_password, 10).unwrap();
        initial_users.push(User {
            username: "admin".into(),
            password_hash: hash,
            role: "admin".into(),
            created_at: Some(chrono::Utc::now().to_rfc3339()),
            disabled: Some(false),
            disabled_until: None,
            disabled_reason: None,
        });
        let _ = tokio::fs::write(&users_file, serde_json::to_string_pretty(&initial_users)?).await;
    }

    let client_ip = security::ClientIpPolicy::from_env();
    if client_ip.trust_proxy {
        tracing::info!(
            "客户端 IP 将信任代理头，可信代理网段: {}",
            client_ip.summary()
        );
    } else {
        tracing::info!("客户端 IP 使用 TCP 连接对端地址。设置 SUBHUB_TRUST_PROXY=1 与 SUBHUB_TRUSTED_PROXIES 后才读取代理头。");
    }

    let rate_limiter = security::RateLimiter::new();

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
        users: Arc::new(RwLock::new(initial_users)),
        sessions: Arc::new(RwLock::new(HashMap::new())),
        fetcher: Arc::new(SubscriptionFetcher::new()),
        rate_limiter,
        subscription_refresh_status: Arc::new(RwLock::new(HashMap::new())),
        client_ip,
        audit_lock: Arc::new(tokio::sync::Mutex::new(())),
        alias_hits: Arc::new(RwLock::new(HashMap::new())),
    };
    tokio::spawn(run_subscription_auto_refresh_scheduler(state.clone()));

    let geodata_config_dir = args.config_dir.clone();
    tokio::spawn(async move {
        crate::engine::geosite::run_geodata_background_refresh_loop(geodata_config_dir).await;
    });

    let settings = models::load_system_settings(&args.config_dir).await;
    let mut cors_origins =
        security::parse_cors_origins(std::env::var("SUBHUB_CORS_ORIGINS").ok().as_deref());
    if let Some(origin) = security::normalize_http_origin(&settings.custom_domain) {
        if !cors_origins
            .iter()
            .any(|item| item.eq_ignore_ascii_case(&origin))
        {
            cors_origins.push(origin);
        }
    }
    let cors = security::build_panel_cors(cors_origins);

    let app = Router::new()
        // Auth APIs
        .route("/api/login", post(login_handler))
        .route("/api/auth/login", post(login_handler))
        .route("/api/register", post(register_handler))
        .route("/api/auth/register", post(register_handler))
        .route("/api/me", get(me_handler))
        .route("/api/auth/me", get(me_handler))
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
        // Config & Token APIs
        .route(
            "/api/config",
            get(get_config_handler).post(save_config_handler),
        )
        .route("/api/config/validate", post(validate_config_handler))
        .route("/api/config/history", get(get_config_history_handler))
        .route(
            "/api/config/history/restore",
            post(restore_config_history_handler),
        )
        .route("/api/config/purge", delete(purge_config_handler))
        .route("/api/regenerate-token", post(regenerate_token_handler))
        .route("/api/config/share-token", post(issue_share_token_handler))
        .route("/api/config/share-qr", post(share_qr_handler))
        .route(
            "/api/config/alert-webhook",
            post(test_alert_webhook_handler),
        )
        .route("/api/set-token-expiry", post(set_token_expiry_handler))
        // Subscription Management APIs
        .route("/api/subscriptions/:id/nodes", get(inspect_nodes_handler))
        .route(
            "/api/subscriptions/refresh",
            post(refresh_subscriptions_handler),
        )
        .route(
            "/api/subscriptions/refresh-status",
            post(subscription_refresh_status_handler),
        )
        .route("/api/subscriptions/test", post(test_subscription_handler))
        // Nodes Rename & Health APIs
        .route("/api/nodes/preview-rename", post(preview_rename_handler))
        .route("/api/nodes/health", post(nodes_health_handler))
        // Rule hit sandbox + custom vs GEOSITE conflict hints
        .route("/api/rules/preview", post(rules_preview_handler))
        .route(
            "/api/rules/assistant/analyze",
            post(rules_assistant_analyze_handler),
        )
        .route(
            "/api/rules/assistant/apply",
            post(rules_assistant_apply_handler),
        )
        .route("/api/rules/builtin", post(rules_builtin_handler))
        .route(
            "/api/rules/geosite/refresh",
            post(rules_geosite_refresh_handler),
        )
        // Access Logs APIs
        .route("/api/access-log", get(get_access_logs_handler))
        .route("/api/access-log/clear", post(clear_access_logs_handler))
        // Subscription Multi-Format Distribution APIs
        .route("/api/sub", get(unified_sub_handler))
        .route("/api/subscription", get(unified_sub_handler))
        .route("/api/clash.yaml", get(unified_sub_handler))
        .route("/api/shadowrocket.yaml", get(unified_sub_handler))
        .route("/api/sing-box.json", get(unified_sub_handler))
        .route("/api/singbox", get(unified_sub_handler))
        .route("/api/sb.json", get(unified_sub_handler))
        .route("/api/surge.list", get(unified_sub_handler))
        .route("/api/surge.conf", get(unified_sub_handler))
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
        .route(
            "/api/public/duplicate-audit",
            post(api::config_public_handlers::public_duplicate_audit_handler),
        )
        .route("/api/preview", post(preview_config_handler))
        // System Settings & Versions & Backup APIs
        .route("/healthz", get(api::system_handlers::health_handler))
        .route("/readyz", get(api::system_handlers::readiness_handler))
        .route("/api/health", get(service_health_handler))
        .route("/api/admin/audit-log", get(get_audit_log_handler))
        .route("/api/admin/audit-log/export", get(export_audit_log_handler))
        .route("/api/admin/alias-usage", get(get_alias_usage_handler))
        .route("/api/system/version", get(get_versions_handler))
        .route("/api/system/versions", get(get_versions_handler))
        .route("/api/system/update", post(system_update_handler))
        .route("/api/admin/backup/export", get(admin_backup_export_handler))
        .route(
            "/api/admin/backup/restore",
            post(admin_backup_restore_handler),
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
            "/api/admin/system/settings",
            get(admin_get_system_settings_handler).post(admin_save_system_settings_handler),
        )
        .route(
            "/api/system/public-settings",
            get(public_system_settings_handler),
        )
        .route("/api/admin/system/domain/test", post(domain_test_handler))
        .route(
            "/api/admin/system/ssl/custom-cert",
            post(ssl_provision_handler),
        )
        .route(
            "/api/admin/system/ssl/generate-self-signed",
            post(ssl_provision_handler),
        )
        .route(
            "/api/admin/system/ssl/provision",
            post(ssl_provision_handler),
        )
        .route("/api/system/settings", get(get_system_settings_handler))
        // Static Files fallback
        .fallback(static_files::static_handler)
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            track_api_alias_usage,
        ))
        .layer(axum::middleware::from_fn(
            security::security_headers_middleware,
        ))
        .layer(axum::extract::DefaultBodyLimit::max(4 * 1024 * 1024))
        .layer(cors)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());

    // Spawn Auto-Backup Scheduler Worker
    backup::spawn_backup_scheduler(args.config_dir.clone(), state);

    let addr = SocketAddr::from(([0, 0, 0, 0], args.port));
    println!("====================================================");
    println!(
        "🦀 SubHub v{} (Rust Native Engine) 已启动",
        env!("CARGO_PKG_VERSION")
    );
    println!("🌐 Web 管理端: http://localhost:{}", args.port);
    println!("👤 管理员用户名: admin（仅在首次启动且还没有用户时创建）");
    println!("🔑 初始密码: 见上方首次启动日志中的随机密码，或环境变量 SUBHUB_ADMIN_PASSWORD");
    println!("   已有用户数据时不会重置密码，请登录后立即修改。");
    println!("====================================================");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    Ok(())
}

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

fn api_route_alias(path: &str) -> Option<&'static str> {
    match path {
        "/api/auth/login"
        | "/api/auth/register"
        | "/api/auth/me"
        | "/api/auth/logout"
        | "/api/auth/change-password" => Some("auth_legacy_prefix"),
        "/api/subscription"
        | "/api/clash.yaml"
        | "/api/shadowrocket.yaml"
        | "/api/singbox"
        | "/api/sb.json"
        | "/api/surge"
        | "/api/surge.conf"
        | "/api/surge.list"
        | "/api/sub.txt"
        | "/api/nodes.txt" => Some("subscription_format_alias"),
        "/api/subconverter" | "/api/convert/preview" => Some("convert_alias"),
        "/api/js" | "/api/rules" => Some("rules_js_alias"),
        _ => None,
    }
}

async fn track_api_alias_usage(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> axum::response::Response {
    if let Some(alias) = api_route_alias(request.uri().path()) {
        let mut hits = state.alias_hits.write().await;
        *hits.entry(alias.to_string()).or_insert(0) += 1;
    }
    next.run(request).await
}
