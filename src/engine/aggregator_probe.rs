//! Node health probes and layered connectivity tests.

use crate::models::{ProxyNode, UrlTestProfile};
use futures::stream::{self, StreamExt};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeLayer {
    Tcp,
    Http,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeResult {
    pub proxy_index: usize,
    pub name: String,
    pub server: String,
    pub port: u16,
    /// Port accepted a TCP connection. This is not proxy usability.
    pub alive: bool,
    pub tcp_alive: bool,
    /// `Some` only when this node type can be asked to open the probe URL.
    pub usable: Option<bool>,
    /// `not-tested`, `client-only`, `open`, `closed`, or `unreachable`.
    pub usability: &'static str,
    pub latency: u64,
    pub error: Option<String>,
    pub test_method: &'static str,
    pub test_target: String,
}

pub fn probe_failed(probe: &ProbeResult, layer: ProbeLayer) -> bool {
    if !probe.tcp_alive {
        return true;
    }
    layer == ProbeLayer::Http && probe.usable == Some(false)
}

fn probe_destination(raw: &str) -> Option<(String, u16)> {
    let url = url::Url::parse(raw).ok()?;
    let host = url.host_str()?.to_string();
    let port = url
        .port()
        .unwrap_or(if url.scheme() == "https" { 443 } else { 80 });
    Some((host, port))
}

fn extra_string(node: &ProxyNode, key: &str) -> Option<String> {
    node.extra
        .get(key)
        .and_then(|value| value.as_str())
        .map(|value| value.to_string())
        .filter(|value| !value.is_empty())
}

async fn try_proxy_tunnel(
    proxy: &ProxyNode,
    host: &str,
    port: u16,
    timeout_ms: u64,
) -> Result<(), String> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;
    use tokio::time::{timeout, Duration};

    let limit = Duration::from_millis(timeout_ms.max(1));
    let mut stream = timeout(
        limit,
        TcpStream::connect((proxy.server.as_str(), proxy.port)),
    )
    .await
    .map_err(|_| "可用性探测超时".to_string())?
    .map_err(|err| format!("连不上代理端口: {err}"))?;
    let username = extra_string(proxy, "username");
    let password = proxy
        .password
        .clone()
        .or_else(|| extra_string(proxy, "password"));
    let kind = proxy.node_type.to_ascii_lowercase();
    if kind == "http" {
        let request = http_connect_request(host, port, username.as_deref(), password.as_deref());
        timeout(limit, stream.write_all(request.as_bytes()))
            .await
            .map_err(|_| "写入超时".to_string())?
            .map_err(|err| err.to_string())?;
        let mut buf = [0u8; 512];
        let read = timeout(limit, stream.read(&mut buf))
            .await
            .map_err(|_| "读取超时".to_string())?
            .map_err(|err| err.to_string())?;
        let text = String::from_utf8_lossy(&buf[..read]);
        let status = text.split_whitespace().nth(1).unwrap_or("");
        if status == "200" {
            Ok(())
        } else {
            Err(format!(
                "代理没有打开隧道: {}",
                text.lines().next().unwrap_or("空响应")
            ))
        }
    } else {
        let has_auth = username.is_some() || password.is_some();
        timeout(limit, stream.write_all(&socks5_greeting(has_auth)))
            .await
            .map_err(|_| "写入超时".to_string())?
            .map_err(|err| err.to_string())?;
        let mut reply = [0u8; 2];
        timeout(limit, stream.read_exact(&mut reply))
            .await
            .map_err(|_| "读取超时".to_string())?
            .map_err(|err| err.to_string())?;
        if reply[0] != 0x05 || (has_auth && reply[1] != 0x02) || (!has_auth && reply[1] != 0x00) {
            return Err("SOCKS 握手失败".into());
        }
        if has_auth {
            let user = username.unwrap_or_default();
            let pass = password.unwrap_or_default();
            if user.len() > 255 || pass.len() > 255 {
                return Err("SOCKS 账号过长".into());
            }
            let mut auth = vec![0x01, user.len() as u8];
            auth.extend_from_slice(user.as_bytes());
            auth.push(pass.len() as u8);
            auth.extend_from_slice(pass.as_bytes());
            timeout(limit, stream.write_all(&auth))
                .await
                .map_err(|_| "写入超时".to_string())?
                .map_err(|err| err.to_string())?;
            let mut auth_reply = [0u8; 2];
            timeout(limit, stream.read_exact(&mut auth_reply))
                .await
                .map_err(|_| "读取超时".to_string())?
                .map_err(|err| err.to_string())?;
            if auth_reply[1] != 0x00 {
                return Err("SOCKS 认证失败".into());
            }
        }
        let packet = socks5_connect_packet(host, port);
        timeout(limit, stream.write_all(&packet))
            .await
            .map_err(|_| "写入超时".to_string())?
            .map_err(|err| err.to_string())?;
        let mut connect_reply = [0u8; 2];
        timeout(limit, stream.read_exact(&mut connect_reply))
            .await
            .map_err(|_| "读取超时".to_string())?
            .map_err(|err| err.to_string())?;
        if connect_reply[1] == 0x00 {
            Ok(())
        } else {
            Err(format!("SOCKS 没能连上测速地址 ({})", connect_reply[1]))
        }
    }
}

pub fn http_connect_request(
    host: &str,
    port: u16,
    username: Option<&str>,
    password: Option<&str>,
) -> String {
    use base64::Engine;
    let mut request = format!("CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\n");
    if let (Some(user), Some(pass)) = (username.filter(|v| !v.is_empty()), password) {
        let raw = format!("{user}:{pass}");
        let token =
            base64::Engine::encode(&base64::engine::general_purpose::STANDARD, raw.as_bytes());
        request.push_str(&format!("Proxy-Authorization: Basic {token}\r\n"));
    }
    request.push_str("Proxy-Connection: close\r\n\r\n");
    request
}

pub fn socks5_greeting(has_auth: bool) -> Vec<u8> {
    if has_auth {
        vec![0x05, 0x01, 0x02]
    } else {
        vec![0x05, 0x01, 0x00]
    }
}

pub fn socks5_connect_packet(host: &str, port: u16) -> Vec<u8> {
    let host_bytes = host.as_bytes();
    let mut packet = vec![0x05, 0x01, 0x00, 0x03, host_bytes.len() as u8];
    packet.extend_from_slice(host_bytes);
    packet.push((port >> 8) as u8);
    packet.push((port & 0xff) as u8);
    packet
}

pub async fn batch_test_proxies_health(proxies: &[ProxyNode], timeout_ms: u64) -> Vec<ProbeResult> {
    batch_test_proxies_health_layered(
        proxies,
        timeout_ms,
        ProbeLayer::Tcp,
        &UrlTestProfile::default(),
    )
    .await
}

pub async fn batch_test_proxies_health_layered(
    proxies: &[ProxyNode],
    timeout_ms: u64,
    layer: ProbeLayer,
    profile: &UrlTestProfile,
) -> Vec<ProbeResult> {
    use futures::stream::{self, StreamExt};
    use std::time::Instant;
    use tokio::net::{lookup_host, TcpStream};
    use tokio::time::{timeout, Duration};

    let targets: Vec<(usize, ProxyNode)> = proxies
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            !p.name.starts_with("📊")
                && !p.name.starts_with("📅")
                && !p.name.starts_with("⏰")
                && p.server != "127.0.0.1"
                && p.server != "198.18.0.1"
        })
        .map(|(i, p)| (i, p.clone()))
        .collect();

    let destination = probe_destination(&profile.url);
    let mut results = stream::iter(targets)
        .map(|(index, proxy)| {
            let destination = destination.clone();
            async move {
                let started = Instant::now();
                let test = async {
                    let mut addresses = lookup_host((proxy.server.as_str(), proxy.port))
                        .await
                        .map_err(|e| format!("DNS 解析失败: {}", e))?;
                    let mut last_error = None;
                    while let Some(address) = addresses.next() {
                        match TcpStream::connect(address).await {
                            Ok(_) => return Ok::<(), String>(()),
                            Err(e) => last_error = Some(e.to_string()),
                        }
                    }
                    Err(last_error.unwrap_or_else(|| "DNS 未返回可连接地址".into()))
                };

                let (alive, tcp_error) =
                    match timeout(Duration::from_millis(timeout_ms.max(1)), test).await {
                        Ok(Ok(())) => (true, None),
                        Ok(Err(error)) => (false, Some(format!("TCP 连接失败: {}", error))),
                        Err(_) => (false, Some(format!("连接超时 ({} ms)", timeout_ms.max(1)))),
                    };
                let latency = if alive {
                    started.elapsed().as_millis() as u64
                } else {
                    0
                };
                let kind = proxy.node_type.to_ascii_lowercase();
                let can_tunnel = matches!(kind.as_str(), "http" | "socks5" | "socks");
                let (usable, usability, test_method, error) = if !alive {
                    (None, "unreachable", "tcp-connect", tcp_error)
                } else if layer == ProbeLayer::Tcp || !can_tunnel {
                    (
                        None,
                        if layer == ProbeLayer::Tcp {
                            "not-tested"
                        } else {
                            "client-only"
                        },
                        "tcp-connect",
                        None,
                    )
                } else if let Some((host, port)) = destination.as_ref() {
                    match try_proxy_tunnel(&proxy, host, *port, timeout_ms).await {
                        Ok(()) => (Some(true), "open", "proxy-tunnel", None),
                        Err(err) => (Some(false), "closed", "proxy-tunnel", Some(err)),
                    }
                } else {
                    (
                        Some(false),
                        "closed",
                        "proxy-tunnel",
                        Some("测速地址无效".into()),
                    )
                };
                ProbeResult {
                    proxy_index: index,
                    test_target: format!("{}:{}", proxy.server, proxy.port),
                    test_method,
                    name: proxy.name,
                    server: proxy.server,
                    port: proxy.port,
                    alive,
                    tcp_alive: alive,
                    usable,
                    usability,
                    latency,
                    error,
                }
            }
        })
        .buffer_unordered(64)
        .collect::<Vec<_>>()
        .await;

    results.sort_by_key(|result| result.proxy_index);
    results
}
