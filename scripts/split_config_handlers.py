#!/usr/bin/env python3
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "src" / "api"
path = ROOT / "config_handlers.rs"
lines = path.read_text().splitlines(keepends=True)


def part(a: int, b: int) -> str:
    return "".join(lines[a - 1 : b])


auth = """use crate::api::auth_handlers::AppState;
use axum::{
    http::{HeaderMap, StatusCode},
    response::Json,
};

""" + part(25, 67)

validation = """use crate::engine::aggregator::aggregate_clash_yaml_with_cache;
use crate::models::UserConfig;

""" + part(386, 499).replace(
    "async fn validate_generated_config", "pub async fn validate_generated_config", 1
)

loader = """use crate::api::auth_handlers::save_user_config_to_disk;
use crate::engine::crypto::decrypt_user_config_bundle;
use crate::models::{User, UserConfig};
use std::path::Path as FilePath;

""" + part(1891, 2039)

tokens = """use crate::api::config_auth::get_authenticated_user;
use crate::api::config_loader::load_user_config;
use crate::api::auth_handlers::{save_user_config_to_disk, AppState};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
};
use serde::Deserialize;

""" + part(639, 860)

subscriptions = """use crate::api::config_auth::get_authenticated_user;
use crate::api::config_loader::load_user_config;
use crate::api::auth_handlers::{save_user_config_to_disk, AppState};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Json,
};
use serde::Deserialize;

""" + part(862, 1353)

access_logs = """use crate::api::config_auth::get_authenticated_user;
use crate::api::auth_handlers::AppState;
use axum::{
    extract::{ConnectInfo, State},
    http::{HeaderMap, StatusCode},
    response::Json,
};
use std::collections::HashMap;
use std::net::SocketAddr;

lazy_static::lazy_static! {
    static ref ACCESS_LOG_LOCKS: tokio::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<tokio::sync::Mutex<()>>>> = tokio::sync::Mutex::new(std::collections::HashMap::new());
}

""" + part(1637, 1785)

compile_handlers = """use crate::api::config_auth::get_authenticated_user;
use crate::api::config_loader::load_user_config;
use crate::api::auth_handlers::AppState;
use crate::engine::compiler::compile_config_to_js;
use crate::models::UserConfig;
use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
};
use serde::Deserialize;

""" + part(1787, 1887)

# Remaining core file: header + history + main handlers + tests, minus extracted ranges
head = part(1, 22)
core = (
    head
    + "pub use crate::api::config_auth::get_authenticated_user;\n"
    + "pub use crate::api::config_loader::load_user_config;\n"
    + "pub use crate::api::config_validation::{validate_generated_config, summarize_proxy_groups};\n\n"
    + part(69, 385)
    + part(501, 638)
    + part(1355, 1636)
    + part(1889, 1890)
    + part(2041, len(lines))
)

(ROOT / "config_auth.rs").write_text(auth.replace("async fn get_authenticated_user", "pub async fn get_authenticated_user", 1))
(ROOT / "config_validation.rs").write_text(validation)
(ROOT / "config_loader.rs").write_text(loader.replace("pub async fn load_user_config", "pub async fn load_user_config", 1))
(ROOT / "config_tokens.rs").write_text(tokens)
(ROOT / "config_subscriptions.rs").write_text(subscriptions)
(ROOT / "config_access_logs.rs").write_text(access_logs)
(ROOT / "config_compile_handlers.rs").write_text(compile_handlers)
path.write_text(core)
print("config_handlers lines:", len(core.splitlines()))