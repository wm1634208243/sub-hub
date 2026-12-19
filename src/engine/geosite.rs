//! Loyalsoldier `geosite.dat` loader and lightweight V2Ray protobuf parser.
//!
//! Parses `GeoSiteList` / `GeoSite` / `Domain` without pulling in `prost`.
//! Used by panel rule-hit preview; clients still use their own geodata at runtime.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};

use regex::Regex;
use tokio::sync::Mutex as AsyncMutex;

pub const LOYALSOLDIER_GEOSITE_URL: &str =
    "https://testingcf.jsdelivr.net/gh/Loyalsoldier/v2ray-rules-dat@release/geosite.dat";

static GEOSITE_CACHE: OnceLock<RwLock<Option<Arc<GeoSiteDb>>>> = OnceLock::new();
static GEOSITE_FETCH_LOCK: OnceLock<AsyncMutex<()>> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainType {
    Plain,
    Regex,
    RootDomain,
    Full,
}

#[derive(Debug, Clone)]
pub struct DomainEntry {
    pub ty: DomainType,
    pub value: String,
    /// Compiled only for Regex entries; built lazily on first match attempt.
    regex: Option<Regex>,
}

#[derive(Debug)]
pub struct GeoSiteDb {
    pub categories: HashMap<String, Vec<DomainEntry>>,
}

impl GeoSiteDb {
    pub fn category_matches_host(&self, category: &str, host: &str) -> bool {
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        let Some(entries) = self.categories.get(category) else {
            return false;
        };
        for entry in entries {
            if entry_matches_host(entry, &host) {
                return true;
            }
        }
        false
    }

    pub fn find_categories_for_host(&self, host: &str) -> Vec<String> {
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        let mut hits = Vec::new();
        for (name, entries) in &self.categories {
            if entries.iter().any(|e| entry_matches_host(e, &host)) {
                hits.push(name.clone());
            }
        }
        hits
    }
}

fn entry_matches_host(entry: &DomainEntry, host: &str) -> bool {
    match entry.ty {
        DomainType::Full => host == entry.value.to_ascii_lowercase(),
        DomainType::RootDomain => domain_suffix_match(host, &entry.value),
        DomainType::Plain => {
            let needle = entry.value.to_ascii_lowercase();
            host.contains(&needle)
        }
        DomainType::Regex => {
            if let Some(re) = &entry.regex {
                return re.is_match(host);
            }
            Regex::new(&entry.value)
                .ok()
                .is_some_and(|re| re.is_match(host))
        }
    }
}

pub fn domain_suffix_match(host: &str, suffix: &str) -> bool {
    let suffix = suffix.trim_start_matches('.').to_ascii_lowercase();
    let host = host.to_ascii_lowercase();
    host == suffix || host.ends_with(&format!(".{suffix}"))
}

pub fn parse_geosite_dat(bytes: &[u8]) -> Result<GeoSiteDb, String> {
    let mut categories = HashMap::new();
    let mut reader = ProtoReader::new(bytes);
    while reader.has_remaining() {
        let (field, wire) = reader.read_tag()?;
        if field != 1 || wire != WireType::Len {
            reader.skip_field(wire)?;
            continue;
        }
        let chunk = reader.read_len_delimited()?;
        let mut site_reader = ProtoReader::new(chunk);
        let mut country_code = String::new();
        let mut domains = Vec::new();
        while site_reader.has_remaining() {
            let (sf, sw) = site_reader.read_tag()?;
            match (sf, sw) {
                (1, WireType::Len) => {
                    country_code = site_reader.read_string()?;
                }
                (2, WireType::Len) => {
                    let domain_chunk = site_reader.read_len_delimited()?;
                    if let Ok(entry) = parse_domain_message(domain_chunk) {
                        domains.push(entry);
                    }
                }
                _ => site_reader.skip_field(sw)?,
            }
        }
        if !country_code.is_empty() && !domains.is_empty() {
            categories.insert(country_code, domains);
        }
    }
    if categories.is_empty() {
        return Err("geosite.dat 解析结果为空".into());
    }
    Ok(GeoSiteDb { categories })
}

fn parse_domain_message(bytes: &[u8]) -> Result<DomainEntry, String> {
    let mut reader = ProtoReader::new(bytes);
    let mut ty = DomainType::Plain;
    let mut value = String::new();
    while reader.has_remaining() {
        let (field, wire) = reader.read_tag()?;
        match (field, wire) {
            (1, WireType::Varint) => {
                let v = reader.read_varint()? as u32;
                ty = match v {
                    0 => DomainType::Plain,
                    1 => DomainType::Regex,
                    2 => DomainType::RootDomain,
                    3 => DomainType::Full,
                    _ => DomainType::Plain,
                };
            }
            (2, WireType::Len) => value = reader.read_string()?,
            _ => reader.skip_field(wire)?,
        }
    }
    if value.is_empty() {
        return Err("empty domain value".into());
    }
    let regex = if ty == DomainType::Regex {
        Regex::new(&value).ok()
    } else {
        None
    };
    Ok(DomainEntry {
        ty,
        value,
        regex,
    })
}

pub fn geosite_path(cache_dir: &Path) -> PathBuf {
    cache_dir.join("geosite.dat")
}

pub fn clear_geosite_memory_cache() {
    if let Ok(mut guard) = geosite_cache().write() {
        *guard = None;
    }
}

fn geosite_cache() -> &'static RwLock<Option<Arc<GeoSiteDb>>> {
    GEOSITE_CACHE.get_or_init(|| RwLock::new(None))
}

fn fetch_lock() -> &'static AsyncMutex<()> {
    GEOSITE_FETCH_LOCK.get_or_init(|| AsyncMutex::new(()))
}

/// Load cached geosite.dat from disk; optionally download when missing.
pub async fn ensure_geosite_db(cache_dir: &Path, allow_download: bool) -> Option<Arc<GeoSiteDb>> {
    if let Ok(guard) = geosite_cache().read() {
        if let Some(db) = guard.as_ref() {
            return Some(db.clone());
        }
    }

    let _guard = fetch_lock().lock().await;

    if let Ok(guard) = geosite_cache().read() {
        if let Some(db) = guard.as_ref() {
            return Some(db.clone());
        }
    }

    let path = geosite_path(cache_dir);
    if path.is_file() {
        match tokio::fs::read(&path).await {
            Ok(bytes) => match parse_geosite_dat(&bytes) {
                Ok(db) => {
                    let arc = Arc::new(db);
                    if let Ok(mut slot) = geosite_cache().write() {
                        *slot = Some(arc.clone());
                    }
                    return Some(arc);
                }
                Err(err) => {
                    tracing::warn!("本地 geosite.dat 损坏，将重新下载: {}", err);
                    let _ = tokio::fs::remove_file(&path).await;
                }
            },
            Err(err) => tracing::warn!("读取 geosite.dat 失败: {}", err),
        }
    }

    if !allow_download {
        return None;
    }

    match download_geosite_dat(cache_dir).await {
        Ok(db) => {
            let arc = Arc::new(db);
            if let Ok(mut slot) = geosite_cache().write() {
                *slot = Some(arc.clone());
            }
            Some(arc)
        }
        Err(err) => {
            tracing::warn!("geosite.dat 不可用，规则预览将使用内置样例: {}", err);
            None
        }
    }
}

pub async fn refresh_geosite_db(cache_dir: &Path) -> Result<Arc<GeoSiteDb>, String> {
    clear_geosite_memory_cache();
    let path = geosite_path(cache_dir);
    let _ = tokio::fs::remove_file(&path).await;
    download_geosite_dat(cache_dir).await.map(Arc::new)
}

async fn download_geosite_dat(cache_dir: &Path) -> Result<GeoSiteDb, String> {
    crate::storage::ensure_private_directory(cache_dir)
        .await
        .map_err(|e| format!("创建 geosite 缓存目录失败: {e}"))?;

    let path = geosite_path(cache_dir);
    let tmp = path.with_extension("dat.part");

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(90))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {e}"))?;

    let response = client
        .get(LOYALSOLDIER_GEOSITE_URL)
        .send()
        .await
        .map_err(|e| format!("下载 geosite.dat 失败: {e}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "下载 geosite.dat 失败: HTTP {}",
            response.status()
        ));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("读取 geosite.dat 失败: {e}"))?;

    if bytes.len() < 256 {
        return Err(format!(
            "geosite.dat 过小 ({} bytes)，可能不是有效数据库",
            bytes.len()
        ));
    }

    let db = parse_geosite_dat(&bytes)?;

    tokio::fs::write(&tmp, &bytes)
        .await
        .map_err(|e| format!("写入 geosite 临时文件失败: {e}"))?;
    tokio::fs::rename(&tmp, &path)
        .await
        .map_err(|e| format!("落盘 geosite.dat 失败: {e}"))?;

    Ok(db)
}

// --- Minimal protobuf wire decoder -----------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WireType {
    Varint = 0,
    Len = 2,
    I32 = 5,
    I64 = 1,
}

impl WireType {
    fn from_u8(v: u8) -> Result<Self, String> {
        match v {
            0 => Ok(WireType::Varint),
            1 => Ok(WireType::I64),
            2 => Ok(WireType::Len),
            5 => Ok(WireType::I32),
            _ => Err(format!("unsupported wire type {v}")),
        }
    }
}

struct ProtoReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> ProtoReader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn has_remaining(&self) -> bool {
        self.pos < self.buf.len()
    }

    fn read_tag(&mut self) -> Result<(u32, WireType), String> {
        let v = self.read_varint()?;
        let wire = (v & 0x07) as u8;
        let field = (v >> 3) as u32;
        Ok((field, WireType::from_u8(wire)?))
    }

    fn read_varint(&mut self) -> Result<u64, String> {
        let mut result = 0u64;
        let mut shift = 0;
        for _ in 0..10 {
            if self.pos >= self.buf.len() {
                return Err("unexpected EOF reading varint".into());
            }
            let byte = self.buf[self.pos];
            self.pos += 1;
            result |= ((byte & 0x7f) as u64) << shift;
            if byte & 0x80 == 0 {
                return Ok(result);
            }
            shift += 7;
            if shift >= 64 {
                return Err("varint overflow".into());
            }
        }
        Err("varint too long".into())
    }

    fn read_len_delimited(&mut self) -> Result<&'a [u8], String> {
        let len = self.read_varint()? as usize;
        if self.pos + len > self.buf.len() {
            return Err("length-delimited field exceeds buffer".into());
        }
        let slice = &self.buf[self.pos..self.pos + len];
        self.pos += len;
        Ok(slice)
    }

    fn read_string(&mut self) -> Result<String, String> {
        let bytes = self.read_len_delimited()?;
        String::from_utf8(bytes.to_vec()).map_err(|e| format!("invalid UTF-8: {e}"))
    }

    fn skip_field(&mut self, wire: WireType) -> Result<(), String> {
        match wire {
            WireType::Varint => {
                let _ = self.read_varint()?;
            }
            WireType::Len => {
                let _ = self.read_len_delimited()?;
            }
            WireType::I32 => {
                if self.pos + 4 > self.buf.len() {
                    return Err("unexpected EOF".into());
                }
                self.pos += 4;
            }
            WireType::I64 => {
                if self.pos + 8 > self.buf.len() {
                    return Err("unexpected EOF".into());
                }
                self.pos += 8;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_varint(mut v: u64) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            if v < 0x80 {
                out.push(v as u8);
                break;
            }
            out.push((v as u8 & 0x7f) | 0x80);
            v >>= 7;
        }
        out
    }

    fn encode_string_field(field: u32, s: &str) -> Vec<u8> {
        let tag = encode_varint(((field as u64) << 3) | 2);
        let mut body = encode_varint(s.len() as u64);
        body.extend_from_slice(s.as_bytes());
        let mut out = tag;
        out.extend(body);
        out
    }

    fn encode_domain(type_val: u32, value: &str) -> Vec<u8> {
        let mut msg = encode_varint(((1u64) << 3) | 0);
        msg.extend(encode_varint(type_val as u64));
        msg.extend(encode_string_field(2, value));
        msg
    }

    fn encode_geosite(country: &str, domains: &[(&str, u32)]) -> Vec<u8> {
        let mut inner = encode_string_field(1, country);
        for (val, ty) in domains {
            let domain_msg = encode_domain(*ty, val);
            let mut fld = encode_varint(((2u64) << 3) | 2);
            fld.extend(encode_varint(domain_msg.len() as u64));
            fld.extend(domain_msg);
            inner.extend(fld);
        }
        let mut out = encode_varint(((1u64) << 3) | 2);
        out.extend(encode_varint(inner.len() as u64));
        out.extend(inner);
        out
    }

    #[test]
    fn parses_minimal_geosite_dat() {
        let raw = encode_geosite("testcat", &[("example.com", 2), ("foo", 0)]);
        let db = parse_geosite_dat(&raw).expect("parse");
        assert!(db.category_matches_host("testcat", "www.example.com"));
        assert!(db.category_matches_host("testcat", "barfoo.com"));
        assert!(!db.category_matches_host("testcat", "other.net"));
    }

    #[test]
    fn domain_suffix_match_works() {
        assert!(domain_suffix_match("sub.wmxhub.com", "wmxhub.com"));
        assert!(!domain_suffix_match("notwmxhub.com", "wmxhub.com"));
    }

    #[test]
    fn geosite_path_joins_cache_dir() {
        let p = geosite_path(Path::new("/tmp/cache"));
        assert!(p.ends_with("geosite.dat"));
    }
}