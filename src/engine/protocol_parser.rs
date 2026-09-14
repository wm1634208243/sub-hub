use crate::models::ProxyNode;
use base64::Engine;
use percent_encoding::percent_decode_str;
use std::collections::HashMap;
use url::Url;

pub(crate) fn decode_base64_flexible(input: &str) -> Option<Vec<u8>> {
    let compact: String = input
        .chars()
        .filter(|character| !character.is_ascii_whitespace())
        .collect();
    if compact.is_empty() {
        return None;
    }

    [
        &base64::engine::general_purpose::STANDARD,
        &base64::engine::general_purpose::STANDARD_NO_PAD,
        &base64::engine::general_purpose::URL_SAFE,
        &base64::engine::general_purpose::URL_SAFE_NO_PAD,
    ]
    .into_iter()
    .find_map(|engine| engine.decode(&compact).ok())
}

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
    } else {
        None
    }
}

fn build_name(raw_name: &str, prefix: &str) -> String {
    let clean: String = raw_name
        .replace('\u{FFFD}', "")
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    let name = clean.trim();
    let combined = if name.is_empty() {
        if prefix.is_empty() {
            "Node".to_string()
        } else {
            format!("[{prefix}] Node")
        }
    } else if prefix.is_empty() {
        name.to_string()
    } else {
        format!("[{prefix}] {name}")
    };
    combined.chars().take(512).collect()
}

fn json_u64(value: Option<&serde_json::Value>) -> Option<u64> {
    value.and_then(|value| {
        value
            .as_u64()
            .or_else(|| value.as_str()?.trim().parse::<u64>().ok())
    })
}

fn normalized_server(server: &str) -> String {
    server
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or(server)
        .to_string()
}

fn decode_url_component(value: &str) -> String {
    percent_decode_str(value).decode_utf8_lossy().to_string()
}

fn query_bool(query: &HashMap<String, String>, names: &[&str]) -> Option<bool> {
    names.iter().find_map(|name| {
        query.get(*name).map(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes"
            )
        })
    })
}

fn query_value(query: &HashMap<String, String>, names: &[&str]) -> Option<String> {
    names
        .iter()
        .find_map(|name| query.get(*name))
        .filter(|value| !value.is_empty())
        .cloned()
}

fn parse_alpn(value: &str) -> Option<Vec<String>> {
    let values = value
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    (!values.is_empty()).then_some(values)
}

fn parse_vless(link: &str, prefix: &str) -> Option<ProxyNode> {
    let url = Url::parse(link).ok()?;
    let uuid = url.username().to_string();
    if uuid.is_empty() {
        return None;
    }
    let server = normalized_server(url.host_str()?);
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
        alpn: query.get("alpn").and_then(|value| parse_alpn(value)),
        skip_cert_verify: query.get("allowInsecure").map(|v| v == "1"),
        client_fingerprint: fp,
        flow,
        ws_opts,
        grpc_opts,
        reality_opts,
        raw_name: Some(tag),
        extra: HashMap::new(),
        ..Default::default()
    })
}

fn parse_vmess(link: &str, prefix: &str) -> Option<ProxyNode> {
    let b64_str = link.strip_prefix("vmess://")?;
    let decoded = decode_base64_flexible(b64_str)?;
    let json_val: serde_json::Value = serde_json::from_slice(&decoded).ok()?;

    let server = normalized_server(json_val.get("add")?.as_str()?.trim());
    if server.is_empty() {
        return None;
    }
    let port = u16::try_from(json_u64(json_val.get("port"))?).ok()?;
    if port == 0 {
        return None;
    }
    let uuid = json_val.get("id")?.as_str()?.to_string();
    if uuid.is_empty() {
        return None;
    }
    let alter_id = u32::try_from(json_u64(json_val.get("aid")).unwrap_or(0)).ok()?;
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
    let client_fingerprint = json_val
        .get("fp")
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let alpn = json_val
        .get("alpn")
        .and_then(|value| value.as_str())
        .and_then(parse_alpn);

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

    let mut grpc_opts = None;
    if net == "grpc" {
        let mut map = serde_json::Map::new();
        if let Some(service_name) = json_val
            .get("serviceName")
            .or_else(|| json_val.get("path"))
            .and_then(|value| value.as_str())
            .filter(|value| !value.is_empty())
        {
            map.insert(
                "grpc-service-name".into(),
                serde_json::Value::String(service_name.to_string()),
            );
        }
        grpc_opts = Some(serde_json::Value::Object(map));
    }

    let mut h2_opts = None;
    if net == "h2" {
        let mut map = serde_json::Map::new();
        if let Some(path) = json_val
            .get("path")
            .and_then(|value| value.as_str())
            .filter(|value| !value.is_empty())
        {
            map.insert("path".into(), serde_json::json!(path));
        }
        if let Some(host) = json_val
            .get("host")
            .and_then(|value| value.as_str())
            .filter(|value| !value.is_empty())
        {
            map.insert(
                "host".into(),
                serde_json::json!(host.split(',').map(str::trim).collect::<Vec<_>>()),
            );
        }
        h2_opts = Some(serde_json::Value::Object(map));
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
        alpn,
        skip_cert_verify: json_val
            .get("allowInsecure")
            .and_then(|value| value.as_bool().or_else(|| value.as_str().map(|v| v == "1"))),
        client_fingerprint,
        ws_opts,
        grpc_opts,
        h2_opts,
        raw_name: Some(raw_name.to_string()),
        ..Default::default()
    })
}

fn parse_trojan(link: &str, prefix: &str) -> Option<ProxyNode> {
    let url = Url::parse(link).ok()?;
    let password = decode_url_component(url.password().unwrap_or(url.username()));
    if password.is_empty() {
        return None;
    }
    let server = normalized_server(url.host_str()?);
    let port = url.port().unwrap_or(443);
    let tag = url
        .fragment()
        .map(|f| percent_decode_str(f).decode_utf8_lossy().to_string())
        .unwrap_or_default();
    let name = build_name(&tag, prefix);

    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let sni = query.get("sni").or_else(|| query.get("peer")).cloned();
    let network = query.get("type").cloned().unwrap_or_else(|| "tcp".into());

    let ws_opts = if network == "ws" {
        let mut map = serde_json::Map::new();
        if let Some(path) = query.get("path") {
            map.insert("path".into(), serde_json::json!(path));
        }
        if let Some(host) = query.get("host") {
            map.insert("headers".into(), serde_json::json!({ "Host": host }));
        }
        Some(serde_json::Value::Object(map))
    } else {
        None
    };
    let grpc_opts = if network == "grpc" {
        let mut map = serde_json::Map::new();
        if let Some(service_name) = query_value(&query, &["serviceName", "service_name"]) {
            map.insert("grpc-service-name".into(), serde_json::json!(service_name));
        }
        Some(serde_json::Value::Object(map))
    } else {
        None
    };

    let security = query.get("security").map(String::as_str).unwrap_or("tls");
    let reality_opts = if security == "reality" {
        let mut map = serde_json::Map::new();
        if let Some(key) = query.get("pbk") {
            map.insert("public-key".into(), serde_json::json!(key));
        }
        if let Some(id) = query.get("sid") {
            map.insert("short-id".into(), serde_json::json!(id));
        }
        Some(serde_json::Value::Object(map))
    } else {
        None
    };

    Some(ProxyNode {
        name,
        node_type: "trojan".into(),
        server,
        port,
        password: Some(password),
        network: Some(network),
        tls: Some(true),
        udp: Some(true),
        servername: sni.clone(),
        sni,
        alpn: query.get("alpn").and_then(|value| parse_alpn(value)),
        skip_cert_verify: query_bool(&query, &["allowInsecure", "insecure"]),
        client_fingerprint: query.get("fp").cloned(),
        ws_opts,
        grpc_opts,
        reality_opts,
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

    let (cipher, password, server, port, query) = if main_part.contains('@') {
        let url = Url::parse(&format!("ss://{main_part}")).ok()?;
        let raw_user = percent_decode_str(url.username())
            .decode_utf8_lossy()
            .to_string();
        let decoded_user = decode_base64_flexible(&raw_user)
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .unwrap_or(raw_user);
        let (cipher, password) = decoded_user.split_once(':')?;
        (
            cipher.to_string(),
            password.to_string(),
            normalized_server(url.host_str()?),
            url.port()?,
            url.query_pairs().into_owned().collect::<HashMap<_, _>>(),
        )
    } else {
        let (encoded, query_text) = main_part.split_once('?').unwrap_or((main_part, ""));
        let decoded = decode_base64_flexible(encoded).and_then(|b| String::from_utf8(b).ok())?;
        let url = Url::parse(&format!("ss://{decoded}")).ok()?;
        (
            percent_decode_str(url.username())
                .decode_utf8_lossy()
                .to_string(),
            percent_decode_str(url.password()?)
                .decode_utf8_lossy()
                .to_string(),
            normalized_server(url.host_str()?),
            url.port()?,
            url::form_urlencoded::parse(query_text.as_bytes())
                .into_owned()
                .collect::<HashMap<_, _>>(),
        )
    };
    if cipher.is_empty() || password.is_empty() || server.is_empty() || port == 0 {
        return None;
    }

    let mut extra = HashMap::new();
    if let Some(plugin_value) = query.get("plugin").filter(|value| !value.is_empty()) {
        let mut parts = plugin_value.split(';');
        if let Some(plugin) = parts.next().filter(|value| !value.is_empty()) {
            extra.insert(
                "plugin".into(),
                serde_json::Value::String(plugin.to_string()),
            );
            let mut options = serde_json::Map::new();
            for option in parts {
                let (key, value) = option.split_once('=').unwrap_or((option, "true"));
                if !key.is_empty() {
                    options.insert(
                        key.to_string(),
                        serde_json::Value::String(value.to_string()),
                    );
                }
            }
            if !options.is_empty() {
                extra.insert("plugin-opts".into(), serde_json::Value::Object(options));
            }
        }
    }

    Some(ProxyNode {
        name,
        node_type: "ss".into(),
        server,
        port,
        password: Some(password),
        cipher: Some(cipher),
        udp: Some(true),
        raw_name: Some(tag),
        extra,
        ..Default::default()
    })
}

fn parse_hysteria2(link: &str, prefix: &str) -> Option<ProxyNode> {
    let clean = link
        .strip_prefix("hysteria2://")
        .or_else(|| link.strip_prefix("hy2://"))?;
    let url = Url::parse(&format!("hysteria2://{clean}")).ok()?;
    let username = decode_url_component(url.username());
    let auth = match url.password() {
        Some(password) => format!("{}:{}", username, decode_url_component(password)),
        None => username,
    };
    if auth.is_empty() {
        return None;
    }
    let server = normalized_server(url.host_str()?);
    let port = url.port().unwrap_or(443);
    let tag = url
        .fragment()
        .map(|f| percent_decode_str(f).decode_utf8_lossy().to_string())
        .unwrap_or_default();
    let name = build_name(&tag, prefix);

    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let sni = query.get("sni").cloned();
    let insecure = query_bool(&query, &["insecure", "allowInsecure"]);
    let mut extra = HashMap::new();
    for (target, aliases) in [
        ("obfs", &["obfs"][..]),
        ("obfs-password", &["obfs-password", "obfs_password"][..]),
        ("ports", &["mport", "ports"][..]),
        ("hop-interval", &["hop-interval", "hop_interval"][..]),
        ("up", &["up", "upmbps"][..]),
        ("down", &["down", "downmbps"][..]),
    ] {
        if let Some(value) = query_value(&query, aliases) {
            extra.insert(target.to_string(), serde_json::json!(value));
        }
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
        alpn: query.get("alpn").and_then(|value| parse_alpn(value)),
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
    let uuid = decode_url_component(url.username());
    let password = decode_url_component(url.password().unwrap_or_default());
    if uuid.is_empty() || password.is_empty() {
        return None;
    }
    let server = normalized_server(url.host_str()?);
    let port = url.port().unwrap_or(443);
    let tag = url
        .fragment()
        .map(|f| percent_decode_str(f).decode_utf8_lossy().to_string())
        .unwrap_or_default();
    let name = build_name(&tag, prefix);

    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let sni = query.get("sni").cloned();
    let mut extra = HashMap::new();
    for (target, aliases) in [
        (
            "congestion-controller",
            &["congestion_control", "congestion-controller"][..],
        ),
        ("udp-relay-mode", &["udp_relay_mode", "udp-relay-mode"][..]),
        (
            "heartbeat-interval",
            &["heartbeat", "heartbeat-interval"][..],
        ),
    ] {
        if let Some(value) = query_value(&query, aliases) {
            extra.insert(target.to_string(), serde_json::json!(value));
        }
    }
    if let Some(value) = query_bool(&query, &["reduce_rtt", "reduce-rtt"]) {
        extra.insert("reduce-rtt".into(), serde_json::json!(value));
    }
    if let Some(value) = query_bool(&query, &["udp_over_stream", "udp-over-stream"]) {
        extra.insert("udp-over-stream".into(), serde_json::json!(value));
    }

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
        alpn: query.get("alpn").and_then(|value| parse_alpn(value)),
        skip_cert_verify: query_bool(&query, &["allow_insecure", "allowInsecure", "insecure"]),
        raw_name: Some(tag),
        extra,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_url_safe_unpadded_vmess_links() {
        let payload = serde_json::json!({
            "add": "example.com",
            "port": 443,
            "id": "123e4567-e89b-12d3-a456-426614174000",
            "aid": 0,
            "ps": "URL safe",
            "net": "ws",
            "tls": "tls"
        });
        let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(serde_json::to_vec(&payload).unwrap());
        let node = parse_node_link(&format!("vmess://{encoded}"), "").unwrap();

        assert_eq!(node.server, "example.com");
        assert_eq!(node.port, 443);
        assert_eq!(node.name, "URL safe");
    }

    #[test]
    fn parses_vmess_string_port_and_alter_id() {
        let payload = serde_json::json!({
            "add": "1.1.1.1",
            "port": "8443",
            "id": "123e4567-e89b-12d3-a456-426614174000",
            "aid": "0",
            "ps": "String fields"
        });
        let encoded = base64::engine::general_purpose::STANDARD_NO_PAD
            .encode(serde_json::to_vec(&payload).unwrap());
        let node = parse_node_link(&format!("vmess://{encoded}"), "").unwrap();

        assert_eq!(node.port, 8443);
        assert_eq!(node.alter_id, Some(0));
    }

    #[test]
    fn parses_sip002_shadowsocks_ipv6_and_plugin() {
        let user_info =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode("aes-256-gcm:secret");
        let link = format!(
            "ss://{user_info}@[2606:4700:4700::1111]:8388?plugin=v2ray-plugin%3Bmode%3Dwebsocket%3Bhost%3Dcdn.example#IPv6"
        );
        let node = parse_node_link(&link, "").unwrap();

        assert_eq!(node.server, "2606:4700:4700::1111");
        assert_eq!(node.port, 8388);
        assert_eq!(
            node.extra.get("plugin").and_then(|v| v.as_str()),
            Some("v2ray-plugin")
        );
        assert_eq!(
            node.extra
                .get("plugin-opts")
                .and_then(|value| value.get("mode"))
                .and_then(|value| value.as_str()),
            Some("websocket")
        );
    }

    #[test]
    fn decodes_wrapped_unpadded_subscription_content() {
        let encoded = base64::engine::general_purpose::STANDARD_NO_PAD
            .encode(b"vless://id@example.com:443#node");
        let wrapped = format!("{}\n{}", &encoded[..8], &encoded[8..]);

        assert_eq!(
            String::from_utf8(decode_base64_flexible(&wrapped).unwrap()).unwrap(),
            "vless://id@example.com:443#node"
        );
    }
}
