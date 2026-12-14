use crate::api::auth_handlers::save_user_config_to_disk;
use crate::engine::crypto::decrypt_user_config_bundle;
use crate::models::{User, UserConfig};
use std::path::Path as FilePath;

pub async fn load_user_config(config_dir: &str, username: &str, user_secret: &str) -> UserConfig {
    let uname_lower = username.trim().to_lowercase();
    let is_admin = uname_lower == "admin";

    let mut candidate_secrets = vec![
        user_secret.to_string(),
        "subhub_master_secret_fallback_v1".to_string(),
    ];
    if is_admin {
        candidate_secrets.push("admin".to_string());
    }

    // Collect all known user hashes from users.json files
    let users_files = [
        FilePath::new(config_dir).join("users.json"),
        FilePath::new(config_dir).join("../data/users.json"),
        FilePath::new("data/users.json").to_path_buf(),
    ];
    for uf in users_files {
        if let Ok(content) = tokio::fs::read_to_string(&uf).await {
            if let Ok(users) = serde_json::from_str::<Vec<User>>(&content) {
                for u in users {
                    if u.username.to_lowercase() == uname_lower {
                        if !candidate_secrets.contains(&u.password_hash) {
                            candidate_secrets.push(u.password_hash);
                        }
                    }
                }
            }
        }
    }

    // STRICT USER ISOLATION: Non-admin users must ONLY search their own user files
    let candidates: Vec<std::path::PathBuf> = if is_admin {
        vec![
            FilePath::new(config_dir).join("user_admin.json"),
            FilePath::new(config_dir).join("configs").join("admin.json"),
            FilePath::new(config_dir).join("admin.json"),
            FilePath::new(config_dir)
                .join("../data/configs")
                .join("admin.json"),
            FilePath::new(config_dir).join("../data/config.json"),
            FilePath::new(config_dir).join("config.json"),
            FilePath::new("data/config.json").to_path_buf(),
            FilePath::new("data/configs/admin.json").to_path_buf(),
        ]
    } else {
        vec![
            FilePath::new(config_dir).join(format!("user_{}.json", uname_lower)),
            FilePath::new(config_dir)
                .join("configs")
                .join(format!("{}.json", uname_lower)),
            FilePath::new(config_dir).join(format!("{}.json", uname_lower)),
            FilePath::new(config_dir)
                .join("../data/configs")
                .join(format!("{}.json", uname_lower)),
            FilePath::new("data/configs").join(format!("{}.json", uname_lower)),
        ]
    };

    let mut best_fallback: Option<UserConfig> = None;

    for file in candidates {
        if file.exists() {
            if let Ok(content) = tokio::fs::read_to_string(&file).await {
                if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&content) {
                    // Check if it's already an unencrypted UserConfig
                    if json_val.get("_encrypted").and_then(|v| v.as_bool()) != Some(true) {
                        if let Ok(cfg) = serde_json::from_value::<UserConfig>(json_val.clone()) {
                            if !cfg.subscriptions.is_empty() {
                                best_fallback = Some(cfg);
                                break;
                            }
                            if best_fallback.is_none() {
                                best_fallback = Some(cfg);
                            }
                        }
                    } else {
                        // It is encrypted, try candidate secrets for this user
                        for sec in &candidate_secrets {
                            if let Ok(decrypted_val) =
                                decrypt_user_config_bundle(&json_val, sec, &uname_lower)
                            {
                                if let Ok(cfg) = serde_json::from_value::<UserConfig>(decrypted_val)
                                {
                                    if !cfg.subscriptions.is_empty() {
                                        best_fallback = Some(cfg);
                                        break;
                                    }
                                    if best_fallback.is_none() {
                                        best_fallback = Some(cfg);
                                    }
                                }
                            }
                        }
                        if best_fallback
                            .as_ref()
                            .map_or(false, |c| !c.subscriptions.is_empty())
                        {
                            break;
                        }
                    }
                }
            }
        }
    }

    // Auto-healing: If non-admin user has a config contaminated with admin's token/data from previous bug, auto-reset it
    if !is_admin {
        let admin_candidates = [
            FilePath::new(config_dir).join("user_admin.json"),
            FilePath::new(config_dir).join("configs").join("admin.json"),
            FilePath::new(config_dir).join("admin.json"),
            FilePath::new(config_dir)
                .join("../data/configs")
                .join("admin.json"),
            FilePath::new(config_dir).join("../data/config.json"),
            FilePath::new(config_dir).join("config.json"),
        ];
        let mut admin_token: Option<String> = None;
        for af in admin_candidates {
            if let Ok(content) = tokio::fs::read_to_string(&af).await {
                if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Some(t) = json_val.get("subscriptionToken").and_then(|v| v.as_str()) {
                        admin_token = Some(t.to_string());
                        break;
                    }
                }
            }
        }

        if let Some(cfg) = &best_fallback {
            let token_match = admin_token
                .as_ref()
                .map_or(false, |at| at == &cfg.subscription_token)
                || cfg.subscription_token == "rulehub_dd1e3bc5ef6388b9";
            if token_match && !cfg.subscriptions.is_empty() {
                let clean_cfg = UserConfig::default();
                if let Err(error) = save_user_config_to_disk(config_dir, username, &clean_cfg).await
                {
                    tracing::error!("自动修复用户配置失败: {}", error);
                }
                return clean_cfg;
            }
        }
    }

    best_fallback.unwrap_or_default()
}
