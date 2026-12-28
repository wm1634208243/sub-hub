use crate::models::ProxyNode;
use base64::Engine;
use percent_encoding::percent_decode_str;
use std::collections::HashMap;
use url::Url;

pub fn parse_node_link(link: &str, prefix: &str) -> Option<ProxyNode> {
    let raw = link.trim();
    if raw.is_empty() {
        return None;
    }

    if raw.starts_with("vless://") {
        parse_vless(raw, prefix)
    } else if raw.starts_with("vmess://") {
        parse_vmess(raw, prefix)
    } else if raw.starts_with("trojan://") {
        parse_trojan(raw, prefix)
    } else if raw.starts_with("ss://") {
        parse_shadowsocks(raw, prefix)
    } else if raw.starts_with("hysteria2://") || raw.starts_with("hy2://") {
        parse_hysteria2(raw, prefix)
    } else if raw.starts_with("tuic://") {
        parse_tuic(raw, prefix)
    } else if raw.starts_with("anytls://") {
        parse_anytls(raw, prefix)
    } else if raw.starts_with("socks5://") || raw.starts_with("socks://") {
        parse_socks(raw, prefix)
    } else if raw.starts_with("http://") || raw.starts_with("https://") {
        parse_http_proxy(raw, prefix)
    } else {
        None
    }
}

pub fn classify_node_link(link: &str, prefix: &str) -> Result<ProxyNode, Option<String>> {
    let raw = link.trim();
    if raw.is_empty() || raw.starts_with('#') || raw.starts_with("//") {
        return Err(None);
    }
    if let Some(node) = parse_node_link(raw, prefix) {
        return Ok(node);
    }
    Err(drop_reason(raw))
}

fn drop_reason(raw: &str) -> Option<String> {
    let Some((scheme, _)) = raw.split_once("://") else {
        return None;
    };
    let scheme = scheme.to_ascii_lowercase();
    let reason = match scheme.as_str() {
        "vless" | "vmess" | "trojan" | "ss" | "hysteria2" | "hy2" | "tuic" | "anytls"
        | "socks" | "socks5" => "这条链接格式不完整，没有导入。".to_string(),
        "ssr" => "SSR 不导入。请让机场改成 SS、VLESS 或 Trojan。".to_string(),
        "hysteria" => "Hysteria1 不导入。请换成 hysteria2:// 链接。".to_string(),
        "wireguard" | "wg" => "WireGuard 不进订阅。请在客户端单独导入配置。".to_string(),
        "http" | "https" => {
            "这行是网页地址，不是节点。HTTP 代理要写成 http://账号:密码@主机:端口。".to_string()
        }
        other => format!(
            "不认识的协议 {other}。能导入的是 vless、vmess、trojan、ss、hysteria2、tuic、anytls、socks5、http。"
        ),
    };
    Some(reason)
}

fn parse_anytls(link: &str, prefix: &str) -> Option<ProxyNode> {
    let mut node = parse_trojan(link, prefix)?;
    node.node_type = "anytls".into();
    Some(node)
}

fn parse_socks(link: &str, prefix: &str) -> Option<ProxyNode> {
    let url = Url::parse(link).ok()?;
    let server = url.host_str()?.to_string();
    let port = url.port().unwrap_or(1080);
    let tag = url
        .fragment()
        .map(|f| percent_decode_str(f).decode_utf8_lossy().to_string())
        .unwrap_or_default();
    let mut node = ProxyNode {
        name: build_name(&tag, prefix),
        node_type: "socks5".into(),
        server,
        port,
        password: url.password().map(|value| value.to_string()),
        udp: Some(true),
        raw_name: Some(tag),
        ..Default::default()
    };
    if !url.username().is_empty() {
        node.extra.insert(
            "username".into(),
            serde_json::Value::String(
                percent_decode_str(url.username())
                    .decode_utf8_lossy()
                    .to_string(),
            ),
        );
    }
    Some(node)
}

fn parse_http_proxy(link: &str, prefix: &str) -> Option<ProxyNode> {
    let url = Url::parse(link).ok()?;
    if url.username().is_empty() && url.password().is_none() {
        return None;
    }
    let server = url.host_str()?.to_string();
    let port = url
        .port()
        .unwrap_or(if url.scheme() == "https" { 443 } else { 80 });
    let tag = url
        .fragment()
        .map(|f| percent_decode_str(f).decode_utf8_lossy().to_string())
        .unwrap_or_else(|| "HTTP".into());
    let mut node = ProxyNode {
        name: build_name(&tag, prefix),
        node_type: "http".into(),
        server,
        port,
        password: url.password().map(|value| value.to_string()),
        udp: Some(false),
        tls: Some(url.scheme() == "https"),
        raw_name: Some(tag),
        ..Default::default()
    };
    if !url.username().is_empty() {
        node.extra.insert(
            "username".into(),
            serde_json::Value::String(
                percent_decode_str(url.username())
                    .decode_utf8_lossy()
                    .to_string(),
            ),
        );
    }
    Some(node)
}

fn build_name(raw_name: &str, prefix: &str) -> String {
    let clean: String = raw_name
        .replace('\u{FFFD}', "")
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    let name = clean.trim();
    if name.is_empty() {
        if prefix.is_empty() {
            "Node".to_string()
        } else {
            format!("[{prefix}] Node")
        }
    } else if prefix.is_empty() {
        name.to_string()
    } else {
        format!("[{prefix}] {name}")
    }
}

fn parse_vless(link: &str, prefix: &str) -> Option<ProxyNode> {
    let url = Url::parse(link).ok()?;
    let uuid = url.username().to_string();
    let server = url.host_str()?.to_string();
    let port = url.port().unwrap_or(443);
    let tag = url
        .fragment()
        .map(|f| percent_decode_str(f).decode_utf8_lossy().to_string())
        .unwrap_or_default();
    let name = build_name(&tag, prefix);

    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let network = query.get("type").cloned().unwrap_or_else(|| "tcp".into());
    let security = query.get("security").cloned().unwrap_or_default();
    let is_tls = security == "tls" || security == "reality";
    let sni = query.get("sni").cloned();
    let flow = query.get("flow").cloned();
    let fp = query.get("fp").cloned();

    let mut reality_opts = None;
    if security == "reality" {
        let mut map = serde_json::Map::new();
        if let Some(pbk) = query.get("pbk") {
            map.insert("public-key".into(), serde_json::Value::String(pbk.clone()));
        }
        if let Some(sid) = query.get("sid") {
            map.insert("short-id".into(), serde_json::Value::String(sid.clone()));
        }
        reality_opts = Some(serde_json::Value::Object(map));
    }

    let mut ws_opts = None;
    if network == "ws" {
        let mut map = serde_json::Map::new();
        if let Some(path) = query.get("path") {
            map.insert("path".into(), serde_json::Value::String(path.clone()));
        }
        if let Some(host) = query.get("host") {
            let mut headers = serde_json::Map::new();
            headers.insert("Host".into(), serde_json::Value::String(host.clone()));
            map.insert("headers".into(), serde_json::Value::Object(headers));
        }
        ws_opts = Some(serde_json::Value::Object(map));
    }

    let mut grpc_opts = None;
    if network == "grpc" {
        let mut map = serde_json::Map::new();
        if let Some(service_name) = query.get("serviceName") {
            map.insert(
                "grpc-service-name".into(),
                serde_json::Value::String(service_name.clone()),
            );
        }
        grpc_opts = Some(serde_json::Value::Object(map));
    }

    Some(ProxyNode {
        name,
        node_type: "vless".into(),
        server,
        port,
        uuid: Some(uuid),
        cipher: Some("none".into()),
        network: Some(network),
        tls: Some(is_tls),
        udp: Some(true),
        servername: sni.clone(),
        sni,
        alpn: query
            .get("alpn")
            .map(|a| a.split(',').map(|s| s.trim().to_string()).collect()),
        skip_cert_verify: query.get("allowInsecure").map(|v| v == "1"),
        client_fingerprint: fp,
        ws_opts,
        grpc_opts,
        reality_opts,
        flow,
        raw_name: Some(tag),
        ..Default::default()
    })
}

fn parse_vmess(link: &str, prefix: &str) -> Option<ProxyNode> {
    let b64_str = link.strip_prefix("vmess://")?;
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(b64_str.trim())
        .ok()?;
    let json_val: serde_json::Value = serde_json::from_slice(&decoded).ok()?;

    let server = json_val.get("add")?.as_str()?.to_string();
    let port = json_val.get("port")?.as_u64()? as u16;
    let uuid = json_val.get("id")?.as_str()?.to_string();
    let alter_id = json_val.get("aid").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let raw_name = json_val
        .get("ps")
        .and_then(|v| v.as_str())
        .unwrap_or("VMess");
    let name = build_name(raw_name, prefix);

    let net = json_val
        .get("net")
        .and_then(|v| v.as_str())
        .unwrap_or("tcp")
        .to_string();
    let tls = json_val
        .get("tls")
        .and_then(|v| v.as_str())
        .map(|t| t == "tls")
        .unwrap_or(false);
    let cipher = json_val
        .get("scy")
        .and_then(|v| v.as_str())
        .unwrap_or("auto")
        .to_string();
    let sni = json_val
        .get("sni")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let mut ws_opts = None;
    if net == "ws" {
        let mut map = serde_json::Map::new();
        if let Some(path) = json_val.get("path").and_then(|v| v.as_str()) {
            map.insert("path".into(), serde_json::Value::String(path.to_string()));
        }
        if let Some(host) = json_val.get("host").and_then(|v| v.as_str()) {
            let mut headers = serde_json::Map::new();
            headers.insert("Host".into(), serde_json::Value::String(host.to_string()));
            map.insert("headers".into(), serde_json::Value::Object(headers));
        }
        ws_opts = Some(serde_json::Value::Object(map));
    }

    Some(ProxyNode {
        name,
        node_type: "vmess".into(),
        server,
        port,
        uuid: Some(uuid),
        cipher: Some(cipher),
        alter_id: Some(alter_id),
        network: Some(net),
        tls: Some(tls),
        udp: Some(true),
        servername: sni.clone(),
        sni,
        ws_opts,
        raw_name: Some(raw_name.to_string()),
        ..Default::default()
    })
}

fn parse_trojan(link: &str, prefix: &str) -> Option<ProxyNode> {
    let url = Url::parse(link).ok()?;
    let password = url.password().unwrap_or(url.username()).to_string();
    let server = url.host_str()?.to_string();
    let port = url.port().unwrap_or(443);
    let tag = url
        .fragment()
        .map(|f| percent_decode_str(f).decode_utf8_lossy().to_string())
        .unwrap_or_default();
    let name = build_name(&tag, prefix);

    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let sni = query.get("sni").or_else(|| query.get("peer")).cloned();

    Some(ProxyNode {
        name,
        node_type: "trojan".into(),
        server,
        port,
        password: Some(password),
        network: query.get("type").cloned(),
        tls: Some(true),
        udp: Some(true),
        servername: sni.clone(),
        sni,
        alpn: query
            .get("alpn")
            .map(|a| a.split(',').map(|s| s.trim().to_string()).collect()),
        skip_cert_verify: query.get("allowInsecure").map(|v| v == "1"),
        raw_name: Some(tag),
        ..Default::default()
    })
}

fn parse_shadowsocks(link: &str, prefix: &str) -> Option<ProxyNode> {
    let body = link.strip_prefix("ss://")?;
    let (main_part, tag) = match body.split_once('#') {
        Some((m, t)) => (m, percent_decode_str(t).decode_utf8_lossy().to_string()),
        None => (body, "SS".to_string()),
    };
    let name = build_name(&tag, prefix);

    let (cipher, password, server, port) = if main_part.contains('@') {
        let (user_info, host_port) = main_part.split_once('@')?;
        let decoded_user = base64::engine::general_purpose::STANDARD
            .decode(user_info)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_else(|| user_info.to_string());
        let (c, p) = decoded_user.split_once(':')?;
        let (s, port_str) = host_port.split_once(':')?;
        (
            c.to_string(),
            p.to_string(),
            s.to_string(),
            port_str.parse::<u16>().ok()?,
        )
    } else {
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(main_part)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())?;
        let (user_info, host_port) = decoded.split_once('@')?;
        let (c, p) = user_info.split_once(':')?;
        let (s, port_str) = host_port.split_once(':')?;
        (
            c.to_string(),
            p.to_string(),
            s.to_string(),
            port_str.parse::<u16>().ok()?,
        )
    };

    Some(ProxyNode {
        name,
        node_type: "ss".into(),
        server,
        port,
        password: Some(password),
        cipher: Some(cipher),
        udp: Some(true),
        raw_name: Some(tag),
        ..Default::default()
    })
}

fn parse_hysteria2(link: &str, prefix: &str) -> Option<ProxyNode> {
    let clean = link
        .strip_prefix("hysteria2://")
        .or_else(|| link.strip_prefix("hy2://"))?;
    let url = Url::parse(&format!("hysteria2://{clean}")).ok()?;
    let auth = url.username().to_string();
    let server = url.host_str()?.to_string();
    let port = url.port().unwrap_or(443);
    let tag = url
        .fragment()
        .map(|f| percent_decode_str(f).decode_utf8_lossy().to_string())
        .unwrap_or_default();
    let name = build_name(&tag, prefix);

    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let sni = query.get("sni").cloned();
    let insecure = query.get("insecure").map(|v| v == "1");

    let mut extra = HashMap::new();
    if let Some(obfs) = query.get("obfs").filter(|s| !s.trim().is_empty()) {
        extra.insert("obfs".into(), serde_json::Value::String(obfs.clone()));
    }
    if let Some(obfs_pw) = query
        .get("obfs-password")
        .or_else(|| query.get("obfs_password"))
        .filter(|s| !s.trim().is_empty())
    {
        extra.insert(
            "obfs-password".into(),
            serde_json::Value::String(obfs_pw.clone()),
        );
    }

    Some(ProxyNode {
        name,
        node_type: "hysteria2".into(),
        server,
        port,
        password: Some(auth.clone()),
        tls: Some(true),
        udp: Some(true),
        servername: sni.clone(),
        sni,
        alpn: query
            .get("alpn")
            .map(|a| a.split(',').map(|s| s.trim().to_string()).collect()),
        skip_cert_verify: insecure,
        auth: Some(auth),
        insecure,
        raw_name: Some(tag),
        extra,
        ..Default::default()
    })
}

fn parse_tuic(link: &str, prefix: &str) -> Option<ProxyNode> {
    let url = Url::parse(link).ok()?;
    let uuid = url.username().to_string();
    let password = url.password().unwrap_or_default().to_string();
    let server = url.host_str()?.to_string();
    let port = url.port().unwrap_or(443);
    let tag = url
        .fragment()
        .map(|f| percent_decode_str(f).decode_utf8_lossy().to_string())
        .unwrap_or_default();
    let name = build_name(&tag, prefix);

    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let sni = query.get("sni").cloned();

    Some(ProxyNode {
        name,
        node_type: "tuic".into(),
        server,
        port,
        uuid: Some(uuid),
        password: Some(password),
        tls: Some(true),
        udp: Some(true),
        servername: sni.clone(),
        sni,
        alpn: query
            .get("alpn")
            .map(|a| a.split(',').map(|s| s.trim().to_string()).collect()),
        skip_cert_verify: query.get("allow_insecure").map(|v| v == "1"),
        raw_name: Some(tag),
        ..Default::default()
    })
}

pub fn parse_singbox_outbounds(val: &serde_json::Value, prefix: &str) -> Vec<ProxyNode> {
    let outbounds = match val.get("outbounds").and_then(|v| v.as_array()) {
        Some(arr) => arr,
        None => return vec![],
    };

    let mut nodes = Vec::new();
    for ob in outbounds {
        let ob_type = ob
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_lowercase();
        // Skip routing, non-proxy outbounds
        if ob_type == "direct"
            || ob_type == "block"
            || ob_type == "dns"
            || ob_type == "selector"
            || ob_type == "urltest"
        {
            continue;
        }

        let tag = ob.get("tag").and_then(|v| v.as_str()).unwrap_or("Node");
        let server = match ob.get("server").and_then(|v| v.as_str()) {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => continue,
        };
        let port = ob
            .get("server_port")
            .and_then(|v| v.as_u64())
            .unwrap_or(443) as u16;

        let name = build_name(tag, prefix);

        let mut node = ProxyNode {
            name,
            node_type: if ob_type == "shadowsocks" {
                "ss".into()
            } else {
                ob_type.clone()
            },
            server,
            port,
            raw_name: Some(tag.to_string()),
            ..Default::default()
        };

        if let Some(uuid) = ob.get("uuid").and_then(|v| v.as_str()) {
            node.uuid = Some(uuid.to_string());
        }
        if let Some(pwd) = ob.get("password").and_then(|v| v.as_str()) {
            node.password = Some(pwd.to_string());
        }
        if let Some(method) = ob.get("method").and_then(|v| v.as_str()) {
            node.cipher = Some(method.to_string());
        }
        if let Some(flow) = ob.get("flow").and_then(|v| v.as_str()) {
            node.flow = Some(flow.to_string());
        }

        if let Some(tls) = ob.get("tls").and_then(|v| v.as_object()) {
            node.tls = Some(tls.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true));
            if let Some(sni) = tls.get("server_name").and_then(|v| v.as_str()) {
                node.sni = Some(sni.to_string());
                node.servername = Some(sni.to_string());
            }
            if let Some(insecure) = tls.get("insecure").and_then(|v| v.as_bool()) {
                node.skip_cert_verify = Some(insecure);
            }
            if let Some(reality) = tls.get("reality").and_then(|v| v.as_object()) {
                let mut ropts = serde_json::Map::new();
                if let Some(pbk) = reality.get("public_key").and_then(|v| v.as_str()) {
                    ropts.insert(
                        "public-key".into(),
                        serde_json::Value::String(pbk.to_string()),
                    );
                }
                if let Some(sid) = reality.get("short_id").and_then(|v| v.as_str()) {
                    ropts.insert(
                        "short-id".into(),
                        serde_json::Value::String(sid.to_string()),
                    );
                }
                node.reality_opts = Some(serde_json::Value::Object(ropts));
            }
        }

        if let Some(transport) = ob.get("transport").and_then(|v| v.as_object()) {
            let t_type = transport
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("tcp");
            node.network = Some(t_type.to_string());
            if t_type == "ws" {
                let mut ws_opts = serde_json::Map::new();
                if let Some(path) = transport.get("path").and_then(|v| v.as_str()) {
                    ws_opts.insert("path".into(), serde_json::Value::String(path.to_string()));
                }
                if let Some(headers) = transport.get("headers").and_then(|v| v.as_object()) {
                    ws_opts.insert("headers".into(), serde_json::Value::Object(headers.clone()));
                }
                node.ws_opts = Some(serde_json::Value::Object(ws_opts));
            } else if t_type == "grpc" {
                let mut grpc_opts = serde_json::Map::new();
                if let Some(sn) = transport.get("service_name").and_then(|v| v.as_str()) {
                    grpc_opts.insert(
                        "grpc-service-name".into(),
                        serde_json::Value::String(sn.to_string()),
                    );
                }
                node.grpc_opts = Some(serde_json::Value::Object(grpc_opts));
            }
        }

        nodes.push(node);
    }
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_singbox_outbounds() {
        let sb_json = serde_json::json!({
            "outbounds": [
                {
                    "type": "direct",
                    "tag": "direct"
                },
                {
                    "type": "vless",
                    "tag": "US-Vless-Reality",
                    "server": "us.example.com",
                    "server_port": 443,
                    "uuid": "a8790b0e-f00e-436f-b1e0-4a81050e50f3",
                    "tls": {
                        "enabled": true,
                        "server_name": "gateway.icloud.com",
                        "reality": {
                            "public_key": "some-public-key",
                            "short_id": "abcd"
                        }
                    }
                },
                {
                    "type": "shadowsocks",
                    "tag": "HK-SS",
                    "server": "hk.example.com",
                    "server_port": 8388,
                    "method": "aes-256-gcm",
                    "password": "ss-password"
                }
            ]
        });

        let nodes = parse_singbox_outbounds(&sb_json, "");
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].name, "US-Vless-Reality");
        assert_eq!(nodes[0].node_type, "vless");
        assert_eq!(nodes[0].server, "us.example.com");
        assert_eq!(nodes[0].port, 443);
        assert_eq!(
            nodes[0].uuid,
            Some("a8790b0e-f00e-436f-b1e0-4a81050e50f3".into())
        );

        assert_eq!(nodes[1].name, "HK-SS");
        assert_eq!(nodes[1].node_type, "ss");
        assert_eq!(nodes[1].port, 8388);
        assert_eq!(nodes[1].cipher, Some("aes-256-gcm".into()));
    }

    #[test]
    fn socks_http_and_anytls_import_while_old_protocols_explain_the_drop() {
        let socks = classify_node_link("socks5://ada:secret@10.0.0.8:1080#家用", "").unwrap();
        assert_eq!(socks.node_type, "socks5");
        assert_eq!(socks.server, "10.0.0.8");
        assert_eq!(
            socks.extra.get("username").and_then(|v| v.as_str()),
            Some("ada")
        );
        let http = classify_node_link("http://ada:secret@10.0.0.9:8080#网页", "").unwrap();
        assert_eq!(http.node_type, "http");
        assert_eq!(http.port, 8080);
        let anytls = classify_node_link(
            "anytls://secret@edge.example:443?sni=www.cloudflare.com#边缘",
            "",
        )
        .unwrap();
        assert_eq!(anytls.node_type, "anytls");
        assert_eq!(anytls.sni.as_deref(), Some("www.cloudflare.com"));
        assert_eq!(
            classify_node_link("ssr://abc", "").unwrap_err().as_deref(),
            Some("SSR 不导入。请让机场改成 SS、VLESS 或 Trojan。")
        );
        assert_eq!(
            classify_node_link("hysteria://host:443", "")
                .unwrap_err()
                .as_deref(),
            Some("Hysteria1 不导入。请换成 hysteria2:// 链接。")
        );
        assert!(classify_node_link("https://example.com/sub", "")
            .unwrap_err()
            .unwrap()
            .contains("网页地址"));
        assert!(classify_node_link("# comment", "").unwrap_err().is_none());
    }

    #[test]
    fn parse_vless_populates_flow_field() {
        let node = parse_node_link(
            "vless://11111111-2222-3333-4444-555555555555@1.2.3.4:443?encryption=none&type=tcp&flow=xtls-rprx-vision&security=reality&pbk=test-pbk&sid=abcd&sni=example.com&fp=chrome#US-Vision",
            "",
        )
        .unwrap();
        assert_eq!(node.flow.as_deref(), Some("xtls-rprx-vision"));
        assert!(!node.extra.contains_key("flow"));
        assert_eq!(node.sni.as_deref(), Some("example.com"));
        assert_eq!(node.client_fingerprint.as_deref(), Some("chrome"));
    }

    #[test]
    fn parse_hysteria2_preserves_obfs_fields() {
        let node = parse_node_link(
            "hy2://secret@jp.example.com:443?sni=jp.example.com&insecure=1&obfs=salamander&obfs-password=my-obfs#JP-HY2",
            "",
        )
        .unwrap();
        assert_eq!(node.node_type, "hysteria2");
        assert_eq!(
            node.extra.get("obfs").and_then(|v| v.as_str()),
            Some("salamander")
        );
        assert_eq!(
            node.extra.get("obfs-password").and_then(|v| v.as_str()),
            Some("my-obfs")
        );
    }
}
