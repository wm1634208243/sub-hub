use crate::api::auth_handlers::{check_admin, AppState};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Json,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

#[derive(Deserialize)]
pub struct UpdatePayload {
    #[serde(alias = "targetVersion", alias = "target_version")]
    pub target_version: Option<String>,
}

const MAX_RELEASE_BYTES: u64 = 64 * 1024 * 1024;
const GITHUB_REPO: &str = "wm1634208243/sub-hub";

#[derive(Debug, PartialEq, Eq)]
pub enum ReleaseTarget {
    Latest,
    Tag(String),
}

pub fn parse_release_target(raw: &str) -> Result<ReleaseTarget, String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("latest") {
        return Ok(ReleaseTarget::Latest);
    }
    let version = raw.trim_start_matches(['v', 'V']);
    if version.is_empty()
        || version.len() > 40
        || !version.chars().next().unwrap().is_ascii_digit()
        || version.starts_with('.')
        || version.ends_with('.')
        || version.contains("..")
        || !version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    {
        return Err("目标版本号无效".into());
    }
    Ok(ReleaseTarget::Tag(format!("v{version}")))
}

pub fn current_release_binary_name() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "subhub-linux-amd64",
        "aarch64" => "subhub-linux-arm64",
        _ => "subhub-linux-amd64",
    }
}

pub fn github_release_api_url(target: &ReleaseTarget) -> String {
    match target {
        ReleaseTarget::Latest => {
            format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest")
        }
        ReleaseTarget::Tag(tag) => {
            format!("https://api.github.com/repos/{GITHUB_REPO}/releases/tags/{tag}")
        }
    }
}

pub fn github_release_download_url(tag: &str, bin_name: &str) -> String {
    format!("https://github.com/{GITHUB_REPO}/releases/download/{tag}/{bin_name}")
}

pub fn release_download_url_allowed(url: &url::Url) -> bool {
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
        return false;
    }
    matches!(
        url.host_str().unwrap_or("").to_ascii_lowercase().as_str(),
        "github.com"
            | "objects.githubusercontent.com"
            | "release-assets.githubusercontent.com"
            | "github-releases.githubusercontent.com"
    )
}

pub fn parse_sha256_digest(raw: &str) -> Option<[u8; 32]> {
    let hex_part = raw.trim().strip_prefix("sha256:").unwrap_or(raw.trim());
    if hex_part.len() != 64 || !hex_part.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let bytes = hex::decode(hex_part).ok()?;
    bytes.try_into().ok()
}

pub fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

pub fn digests_match(expected: &[u8; 32], actual: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for (left, right) in expected.iter().zip(actual.iter()) {
        diff |= left ^ right;
    }
    diff == 0
}

pub fn release_asset_sha256(
    release: &serde_json::Value,
    asset_name: &str,
) -> Result<([u8; 32], String), String> {
    let tag = release
        .get("tag_name")
        .and_then(|value| value.as_str())
        .ok_or("发布信息缺少 tag_name")?;
    let ReleaseTarget::Tag(tag) = parse_release_target(tag)? else {
        return Err("发布信息中的 tag 无效".into());
    };
    let assets = release
        .get("assets")
        .and_then(|value| value.as_array())
        .ok_or("发布信息缺少文件列表")?;
    let asset = assets
        .iter()
        .find(|item| item.get("name").and_then(|value| value.as_str()) == Some(asset_name))
        .ok_or_else(|| format!("发布包中没有 {asset_name}"))?;
    let digest = asset
        .get("digest")
        .and_then(|value| value.as_str())
        .ok_or("发布资源缺少 GitHub sha256 digest，已拒绝覆盖二进制")?;
    let parsed = parse_sha256_digest(digest).ok_or("发布资源 digest 不是有效的 sha256")?;
    Ok((parsed, tag))
}

fn update_error(
    status: StatusCode,
    logs: &[String],
    error: impl Into<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    (
        status,
        Json(serde_json::json!({
            "success": false,
            "error": error.into(),
            "logs": logs.join("\n")
        })),
    )
}

async fn resolve_public_release_addrs(url: &url::Url) -> Result<Vec<SocketAddr>, String> {
    let host = url.host_str().ok_or("下载地址缺少主机名")?;
    let port = url.port_or_known_default().ok_or("下载地址端口无效")?;
    let addresses = if let Ok(ip) = host.parse::<IpAddr>() {
        vec![SocketAddr::new(ip, port)]
    } else {
        tokio::time::timeout(
            Duration::from_secs(5),
            tokio::net::lookup_host((host, port)),
        )
        .await
        .map_err(|_| "解析发布服务器超时".to_string())?
        .map_err(|error| format!("解析发布服务器失败: {error}"))?
        .collect::<Vec<_>>()
    };
    if addresses.is_empty() {
        return Err("发布服务器没有可用地址".into());
    }
    if addresses
        .iter()
        .any(|address| crate::security::is_private_or_loopback_ip(&address.ip()))
    {
        return Err("发布服务器解析到内网或保留地址，已拒绝下载".into());
    }
    Ok(addresses)
}

async fn download_release_bytes(initial_url: &str) -> Result<Vec<u8>, String> {
    let mut current = url::Url::parse(initial_url).map_err(|_| "下载地址无效".to_string())?;
    for hop in 0..=5 {
        if !release_download_url_allowed(&current) {
            return Err("下载地址不在允许的 GitHub 发布域名内".into());
        }
        let addresses = resolve_public_release_addrs(&current).await?;
        let host = current.host_str().ok_or("下载地址缺少主机名")?.to_string();
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(&host, &addresses)
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|error| format!("创建下载客户端失败: {error}"))?;
        let response = client
            .get(current.clone())
            .header("User-Agent", "SubHub-Updater")
            .send()
            .await
            .map_err(|error| format!("下载发布包失败: {error}"))?;
        if response.status().is_redirection() {
            if hop == 5 {
                return Err("发布包重定向次数过多".into());
            }
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|value| value.to_str().ok())
                .ok_or("发布包重定向缺少 Location")?;
            let next = current
                .join(location)
                .map_err(|_| "发布包重定向地址无效".to_string())?;
            if current.scheme() == "https" && next.scheme() != "https" {
                return Err("拒绝从 HTTPS 发布包降级下载".into());
            }
            current = next;
            continue;
        }
        if !response.status().is_success() {
            return Err(format!("下载发布包失败 (HTTP {})", response.status()));
        }
        if response
            .content_length()
            .is_some_and(|length| length > MAX_RELEASE_BYTES)
        {
            return Err("发布包体积超出上限，已拒绝下载".into());
        }
        let bytes = response
            .bytes()
            .await
            .map_err(|error| format!("读取发布包失败: {error}"))?;
        if bytes.len() as u64 > MAX_RELEASE_BYTES {
            return Err("发布包体积超出上限，已拒绝下载".into());
        }
        return Ok(bytes.to_vec());
    }
    Err("下载发布包失败".into())
}

async fn install_verified_binary(bytes: &[u8]) -> Result<(), String> {
    let tmp_path = std::path::Path::new("/usr/local/bin/subhub.tmp");
    let target_path = std::path::Path::new("/usr/local/bin/subhub");
    if let Err(error) = tokio::fs::write(tmp_path, bytes).await {
        return Err(format!("写入临时二进制失败: {error}"));
    }
    let chmod = tokio::process::Command::new("chmod")
        .args(["+x", "/usr/local/bin/subhub.tmp"])
        .status()
        .await;
    if !matches!(chmod, Ok(status) if status.success()) {
        let _ = tokio::fs::remove_file(tmp_path).await;
        return Err("无法为新二进制设置可执行权限".into());
    }
    if let Err(error) = tokio::fs::rename(tmp_path, target_path).await {
        let _ = tokio::fs::remove_file(tmp_path).await;
        return Err(format!("替换运行中的二进制失败: {error}"));
    }
    Ok(())
}

pub async fn system_update_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<UpdatePayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;

    let requested = payload.target_version.unwrap_or_else(|| "latest".into());
    let target = parse_release_target(&requested)
        .map_err(|error| update_error(StatusCode::BAD_REQUEST, &[], error))?;
    let mut logs = Vec::new();
    let label = match &target {
        ReleaseTarget::Latest => "latest".to_string(),
        ReleaseTarget::Tag(tag) => tag.clone(),
    };
    logs.push(format!(
        "🚀 [1/4] 正在向 GitHub 核对【{label}】的发布摘要..."
    ));

    let bin_name = current_release_binary_name();
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|error| {
            update_error(
                StatusCode::BAD_GATEWAY,
                &logs,
                format!("创建 GitHub 客户端失败: {error}"),
            )
        })?;
    let response = client
        .get(github_release_api_url(&target))
        .header("User-Agent", "SubHub-Updater")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|error| {
            update_error(
                StatusCode::BAD_GATEWAY,
                &logs,
                format!("获取发布信息失败: {error}"),
            )
        })?;
    if !response.status().is_success() {
        return Err(update_error(
            StatusCode::BAD_GATEWAY,
            &logs,
            format!("获取发布信息失败 (HTTP {})", response.status()),
        ));
    }
    let release: serde_json::Value = response.json().await.map_err(|error| {
        update_error(
            StatusCode::BAD_GATEWAY,
            &logs,
            format!("发布信息格式无效: {error}"),
        )
    })?;
    let (expected, tag) = release_asset_sha256(&release, bin_name)
        .map_err(|error| update_error(StatusCode::CONFLICT, &logs, error))?;
    if let ReleaseTarget::Tag(requested_tag) = &target {
        if requested_tag != &tag {
            return Err(update_error(
                StatusCode::CONFLICT,
                &logs,
                "发布标签与请求的版本不一致，已拒绝覆盖",
            ));
        }
    }

    logs.push(format!(
        "📦 [2/4] 已取得 {bin_name} 的 sha256，开始下载 {tag}..."
    ));
    let bytes = download_release_bytes(&github_release_download_url(&tag, bin_name))
        .await
        .map_err(|error| update_error(StatusCode::BAD_GATEWAY, &logs, error))?;
    logs.push("🔐 [3/4] 正在校验发布包摘要...".into());
    if !digests_match(&expected, &sha256_bytes(&bytes)) {
        logs.push("❌ 摘要不一致，已拒绝写入磁盘。".into());
        return Err(update_error(
            StatusCode::CONFLICT,
            &logs,
            "发布包 sha256 与 GitHub 记录不一致，已拒绝覆盖二进制",
        ));
    }
    logs.push("✅ 摘要校验通过，开始替换二进制。".into());
    install_verified_binary(&bytes)
        .await
        .map_err(|error| update_error(StatusCode::INTERNAL_SERVER_ERROR, &logs, error))?;

    logs.push("🔄 [4/4] 正在平滑重启服务进程...".into());
    tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        let _ = tokio::process::Command::new("systemctl")
            .args(["restart", "subhub"])
            .status()
            .await;
        std::process::exit(0);
    });

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("版本已通过摘要校验并切换至【{tag}】。系统正在重启，请稍候刷新页面。"),
        "logs": logs.join("\n")
    })))
}

#[cfg(test)]
mod update_tests {
    use super::*;
    use crate::api::system_handlers::normalize_test_domain;

    #[test]
    fn release_target_rejects_path_injection() {
        assert_eq!(
            parse_release_target("latest").unwrap(),
            ReleaseTarget::Latest
        );
        assert_eq!(
            parse_release_target("v2.6.10").unwrap(),
            ReleaseTarget::Tag("v2.6.10".into())
        );
        assert!(parse_release_target("../etc/passwd").is_err());
        assert!(parse_release_target("latest/download/evil").is_err());
        assert!(parse_release_target("v2.6.10?x=1").is_err());
    }

    #[test]
    fn mismatched_digest_does_not_match() {
        let expected = parse_sha256_digest(
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        )
        .unwrap();
        let actual = sha256_bytes(b"not-the-release");
        assert!(!digests_match(&expected, &actual));
        assert!(digests_match(&actual, &sha256_bytes(b"not-the-release")));
    }

    #[test]
    fn release_metadata_requires_matching_asset_digest() {
        let release = serde_json::json!({
            "tag_name": "v2.6.10",
            "assets": [
                {"name": "subhub-linux-amd64", "digest": "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}
            ]
        });
        let (digest, tag) = release_asset_sha256(&release, "subhub-linux-amd64").unwrap();
        assert_eq!(tag, "v2.6.10");
        assert_eq!(
            digest,
            parse_sha256_digest("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")
                .unwrap()
        );
        assert!(release_asset_sha256(
            &serde_json::json!({"tag_name": "v1.0.0", "assets": []}),
            "subhub-linux-amd64"
        )
        .is_err());
        let missing_digest = serde_json::json!({
            "tag_name": "v2.6.10",
            "assets": [{"name": "subhub-linux-amd64"}]
        });
        assert!(release_asset_sha256(&missing_digest, "subhub-linux-amd64").is_err());
    }

    #[test]
    fn download_allowlist_rejects_internal_and_non_https_hosts() {
        assert!(release_download_url_allowed(&url::Url::parse("https://github.com/wm1634208243/sub-hub/releases/download/v2.6.10/subhub-linux-amd64").unwrap()));
        assert!(release_download_url_allowed(
            &url::Url::parse(
                "https://objects.githubusercontent.com/github-production-release-asset/file"
            )
            .unwrap()
        ));
        assert!(!release_download_url_allowed(&url::Url::parse("http://github.com/wm1634208243/sub-hub/releases/download/v2.6.10/subhub-linux-amd64").unwrap()));
        assert!(!release_download_url_allowed(
            &url::Url::parse("https://evil.example/subhub").unwrap()
        ));
        assert!(!release_download_url_allowed(
            &url::Url::parse("https://127.0.0.1/subhub").unwrap()
        ));
    }

    #[test]
    fn domain_probe_rejects_injection_and_strips_port() {
        assert_eq!(
            normalize_test_domain("Panel.Example.com:3000").unwrap(),
            "panel.example.com"
        );
        assert!(normalize_test_domain("example.com/admin").is_err());
        assert!(normalize_test_domain("").is_err());
        assert!(normalize_test_domain("bad host").is_err());
    }
}
