//! Offline GeoIP lookup for node naming / region grouping.
//!
//! Uses the same MetaCubeX `country.mmdb` already referenced by the ruleset
//! engine. The database is downloaded once into `{cache_dir}/country.mmdb` and
//! reused. When the DB is unavailable, hostname / literal-IP heuristics still
//! return nothing rather than inventing a country — callers fall through to the
//! unrecognized region group.

use maxminddb::{geoip2, Reader};
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};
use tokio::sync::Mutex as AsyncMutex;

/// Same MMDB used by Clash Meta / ruleset geodata.
pub const COUNTRY_MMDB_URL: &str =
    "https://testingcf.jsdelivr.net/gh/MetaCubeX/meta-rules-dat@release/country.mmdb";

static GEOIP_CACHE: OnceLock<RwLock<Option<Arc<GeoIpDb>>>> = OnceLock::new();
static GEOIP_FETCH_LOCK: OnceLock<AsyncMutex<()>> = OnceLock::new();

fn geoip_cache() -> &'static RwLock<Option<Arc<GeoIpDb>>> {
    GEOIP_CACHE.get_or_init(|| RwLock::new(None))
}

fn fetch_lock() -> &'static AsyncMutex<()> {
    GEOIP_FETCH_LOCK.get_or_init(|| AsyncMutex::new(()))
}

pub struct GeoIpDb {
    reader: Reader<Vec<u8>>,
}

impl GeoIpDb {
    pub fn open(path: &Path) -> Result<Self, String> {
        let reader =
            Reader::open_readfile(path).map_err(|e| format!("打开 GeoIP 数据库失败: {e}"))?;
        Ok(Self { reader })
    }

    pub fn open_bytes(bytes: Vec<u8>) -> Result<Self, String> {
        let reader =
            Reader::from_source(bytes).map_err(|e| format!("解析 GeoIP 数据库失败: {e}"))?;
        Ok(Self { reader })
    }

    /// Returns ISO 3166-1 alpha-2 country code when known.
    ///
    /// MetaCubeX `country.mmdb` also encodes special Clash codes (`GOOGLE`,
    /// `CLOUDFLARE`, `PRIVATE`, …). Those are filtered out — only real
    /// two-letter ISO codes are returned for node naming.
    pub fn lookup_ip(&self, ip: IpAddr) -> Option<String> {
        let country: geoip2::Country = self.reader.lookup(ip).ok()?;
        let code = country.country.and_then(|c| c.iso_code)?;
        normalize_country_code(code)
    }

    pub fn lookup_host_literal(&self, host: &str) -> Option<String> {
        let host = host.trim().trim_matches(|c| c == '[' || c == ']');
        let ip: IpAddr = host.parse().ok()?;
        if ip.is_loopback() || ip.is_unspecified() || is_private_ip(ip) {
            return None;
        }
        self.lookup_ip(ip)
    }
}

fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private() || v4.is_link_local() || v4.is_broadcast(),
        IpAddr::V6(v6) => v6.is_loopback() || (v6.segments()[0] & 0xfe00) == 0xfc00,
    }
}

fn normalize_country_code(raw: &str) -> Option<String> {
    let code = raw.trim().to_uppercase();
    // Clash Meta geodata uses vendor / category labels alongside ISO codes.
    if code.len() != 2 || !code.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some(code)
}

pub fn mmdb_path(cache_dir: &Path) -> PathBuf {
    cache_dir.join("country.mmdb")
}

/// Load a cached GeoIP DB from memory or disk; download when missing.
pub async fn ensure_geoip_db(cache_dir: &Path) -> Option<Arc<GeoIpDb>> {
    if let Ok(guard) = geoip_cache().read() {
        if let Some(db) = guard.as_ref() {
            return Some(db.clone());
        }
    }

    let _guard = fetch_lock().lock().await;

    if let Ok(guard) = geoip_cache().read() {
        if let Some(db) = guard.as_ref() {
            return Some(db.clone());
        }
    }

    let path = mmdb_path(cache_dir);
    if path.is_file() {
        match GeoIpDb::open(&path) {
            Ok(db) => {
                let arc = Arc::new(db);
                if let Ok(mut slot) = geoip_cache().write() {
                    *slot = Some(arc.clone());
                }
                return Some(arc);
            }
            Err(err) => {
                tracing::warn!("本地 GeoIP 数据库损坏，将重新下载: {}", err);
                let _ = tokio::fs::remove_file(&path).await;
            }
        }
    }

    match download_country_mmdb(cache_dir).await {
        Ok(db) => {
            let arc = Arc::new(db);
            if let Ok(mut slot) = geoip_cache().write() {
                *slot = Some(arc.clone());
            }
            Some(arc)
        }
        Err(err) => {
            tracing::warn!("GeoIP 数据库不可用，跳过离线定位: {}", err);
            None
        }
    }
}

/// Atomically download + validate + swap country.mmdb and the in-memory cache.
pub async fn refresh_geoip_db(cache_dir: &Path) -> Result<Arc<GeoIpDb>, String> {
    let _guard = fetch_lock().lock().await;
    let db = download_country_mmdb(cache_dir).await?;
    let arc = Arc::new(db);
    if let Ok(mut slot) = geoip_cache().write() {
        *slot = Some(arc.clone());
    }
    Ok(arc)
}

pub fn geoip_cache_needs_refresh(cache_dir: &Path) -> bool {
    crate::engine::geosite::cache_file_missing_or_stale(
        &mmdb_path(cache_dir),
        crate::engine::geosite::GEODATA_CACHE_MAX_AGE,
    )
}

async fn download_country_mmdb(cache_dir: &Path) -> Result<GeoIpDb, String> {
    crate::storage::ensure_private_directory(cache_dir)
        .await
        .map_err(|e| format!("创建 GeoIP 缓存目录失败: {e}"))?;

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {e}"))?;

    let response = client
        .get(COUNTRY_MMDB_URL)
        .send()
        .await
        .map_err(|e| format!("下载 country.mmdb 失败: {e}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "下载 country.mmdb 失败: HTTP {}",
            response.status()
        ));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("读取 country.mmdb 失败: {e}"))?;

    install_country_mmdb_bytes(cache_dir, bytes.to_vec()).await
}

pub async fn install_country_mmdb_bytes(
    cache_dir: &Path,
    bytes: Vec<u8>,
) -> Result<GeoIpDb, String> {
    if bytes.len() < 1024 {
        return Err(format!(
            "country.mmdb 过小 ({} bytes)，可能不是有效数据库",
            bytes.len()
        ));
    }
    let db = GeoIpDb::open_bytes(bytes.clone())?;

    crate::storage::ensure_private_directory(cache_dir)
        .await
        .map_err(|e| format!("创建 GeoIP 缓存目录失败: {e}"))?;

    let path = mmdb_path(cache_dir);
    let tmp = path.with_extension("mmdb.part");

    tokio::fs::write(&tmp, &bytes)
        .await
        .map_err(|e| format!("写入 GeoIP 临时文件失败: {e}"))?;
    tokio::fs::rename(&tmp, &path)
        .await
        .map_err(|e| format!("落盘 GeoIP 数据库失败: {e}"))?;

    Ok(db)
}

/// Resolve a server hostname or IP to an ISO country code via GeoIP (+ DNS).
pub async fn lookup_server_country(db: &GeoIpDb, server: &str) -> Option<String> {
    let host = server.trim();
    if host.is_empty() {
        return None;
    }
    if let Some(code) = db.lookup_host_literal(host) {
        return Some(code);
    }

    use tokio::net::lookup_host;
    use tokio::time::{timeout, Duration};

    let lookup = lookup_host((host, 0u16));
    let Ok(Ok(addrs)) = timeout(Duration::from_millis(800), lookup).await else {
        return None;
    };

    for addr in addrs {
        if let Some(code) = db.lookup_ip(addr.ip()) {
            return Some(code);
        }
    }
    None
}

/// Batch-resolve unique servers. Empty map when GeoIP is disabled or DB missing.
pub async fn resolve_server_countries(
    cache_dir: Option<&Path>,
    servers: impl IntoIterator<Item = String>,
    enabled: bool,
) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if !enabled {
        return out;
    }
    let Some(dir) = cache_dir else {
        return out;
    };
    let Some(db) = ensure_geoip_db(dir).await else {
        return out;
    };

    let mut unique: Vec<String> = servers
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    unique.sort();
    unique.dedup();

    use futures::stream::{self, StreamExt};
    let resolved = stream::iter(unique)
        .map(|server| {
            let db = db.clone();
            async move {
                let code = lookup_server_country(&db, &server).await;
                (server, code)
            }
        })
        .buffer_unordered(32)
        .collect::<Vec<_>>()
        .await;

    for (server, code) in resolved {
        if let Some(code) = code {
            out.insert(server, code);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_ip_not_looked_up_without_db() {
        let ip: IpAddr = "10.0.0.1".parse().unwrap();
        assert!(is_private_ip(ip));
        let loopback: IpAddr = "127.0.0.1".parse().unwrap();
        assert!(loopback.is_loopback());
    }

    #[test]
    fn mmdb_path_joins_cache_dir() {
        let path = mmdb_path(Path::new("/tmp/subhub-cache"));
        assert!(path.ends_with("country.mmdb"));
    }

    #[test]
    fn geoip_cache_needs_refresh_when_missing() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(super::geoip_cache_needs_refresh(dir.path()));
    }

    #[tokio::test]
    async fn install_mmdb_invalid_bytes_keeps_existing_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let candidates = [
            PathBuf::from("/tmp/subhub-geoip-test/country.mmdb"),
            PathBuf::from("country.mmdb"),
        ];
        let Some(fixture) = candidates.into_iter().find(|p| p.is_file()) else {
            eprintln!("skip: country.mmdb fixture not present");
            return;
        };
        let bytes = tokio::fs::read(&fixture).await.expect("read fixture");
        install_country_mmdb_bytes(dir.path(), bytes.clone())
            .await
            .expect("install");
        let path = mmdb_path(dir.path());
        let before = tokio::fs::read(&path).await.expect("read");
        assert!(install_country_mmdb_bytes(dir.path(), vec![0u8; 8])
            .await
            .is_err());
        let after = tokio::fs::read(&path).await.expect("read after");
        assert_eq!(before, after);
    }

    #[test]
    fn country_mmdb_lookup_known_public_ip() {
        let candidates = [
            PathBuf::from("/tmp/subhub-geoip-test/country.mmdb"),
            PathBuf::from("country.mmdb"),
        ];
        let Some(path) = candidates.into_iter().find(|p| p.is_file()) else {
            eprintln!("skip: country.mmdb fixture not present");
            return;
        };
        let db = GeoIpDb::open(&path).expect("open country.mmdb");
        // MetaCubeX maps 8.8.8.8 → GOOGLE (filtered); use a plain US address.
        let us_ip: IpAddr = "9.9.9.9".parse().unwrap();
        assert_eq!(db.lookup_ip(us_ip).as_deref(), Some("US"));
        assert_eq!(db.lookup_ip("8.8.8.8".parse().unwrap()), None);
        assert_eq!(db.lookup_host_literal("10.0.0.1"), None);
        assert_eq!(normalize_country_code("GOOGLE"), None);
        assert_eq!(normalize_country_code("jp").as_deref(), Some("JP"));
    }
}
