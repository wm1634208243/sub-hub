use crate::models::ProxyNode;
use base64::Engine;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use std::net::Ipv6Addr;

fn uri_component(value: &str) -> String {
    utf8_percent_encode(value, NON_ALPHANUMERIC).to_string()
}

fn uri_host(server: &str) -> String {
    let normalized = server
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or(server);
    if normalized.parse::<Ipv6Addr>().is_ok() {
        format!("[{normalized}]")
    } else {
        normalized.to_string()
    }
}

fn query_scalar(value: &serde_json::Value) -> Option<String> {
    value
        .as_str()
        .map(str::to_string)
        .or_else(|| value.as_u64().map(|value| value.to_string()))
}

pub fn build_clash_yaml_from_nodes(nodes: &[ProxyNode], enable_udp: bool) -> String {
    let mut cleaned_proxies = Vec::new();
    let mut node_names = Vec::new();
    let mut auto_test_names = Vec::new();

    for p in nodes {
        node_names.push(p.name.clone());
        if !p.name.starts_with("📊") && !p.name.starts_with("⏰") && p.server != "127.0.0.1" {
            auto_test_names.push(p.name.clone());
        }
        if let Ok(serde_json::Value::Object(mut map)) = serde_json::to_value(p) {
            map.remove("extra");
            if enable_udp {
                map.insert("udp".into(), serde_json::json!(true));
            }
            cleaned_proxies.push(serde_json::Value::Object(map));
        }
    }

    let mut auto_test_proxies = auto_test_names.clone();
    if auto_test_proxies.is_empty() {
        auto_test_proxies.push("DIRECT".into());
    }

    let mut main_select_proxies = vec!["⚡ 自动优选".to_string(), "DIRECT".to_string()];
    main_select_proxies.extend(node_names.clone());
    main_select_proxies.dedup();

    let proxy_groups = serde_json::json!([
        {
            "name": "🚀 节点选择",
            "type": "select",
            "proxies": main_select_proxies
        },
        {
            "name": "⚡ 自动优选",
            "type": "url-test",
            "url": "http://www.gstatic.com/generate_204",
            "interval": 300,
            "tolerance": 50,
            "proxies": auto_test_proxies
        },
        {
            "name": "🤖 AI 专线",
            "type": "select",
            "proxies": ["🚀 节点选择", "⚡ 自动优选", "DIRECT"]
        },
        {
            "name": "🎬 国际流媒体",
            "type": "select",
            "proxies": ["🚀 节点选择", "⚡ 自动优选", "DIRECT"]
        },
        {
            "name": "🐟 漏网之鱼",
            "type": "select",
            "proxies": ["🚀 节点选择", "DIRECT"]
        }
    ]);

    let rules = serde_json::json!([
        "DOMAIN-SUFFIX,openai.com,🤖 AI 专线",
        "DOMAIN-SUFFIX,chatgpt.com,🤖 AI 专线",
        "DOMAIN-SUFFIX,claude.ai,🤖 AI 专线",
        "DOMAIN-SUFFIX,anthropic.com,🤖 AI 专线",
        "DOMAIN-SUFFIX,gemini.google.com,🤖 AI 专线",
        "DOMAIN-SUFFIX,youtube.com,🎬 国际流媒体",
        "DOMAIN-SUFFIX,googlevideo.com,🎬 国际流媒体",
        "DOMAIN-SUFFIX,netflix.com,🎬 国际流媒体",
        "DOMAIN-SUFFIX,disneyplus.com,🎬 国际流媒体",
        "DOMAIN-SUFFIX,spotify.com,🎬 国际流媒体",
        "GEOSITE,private,DIRECT",
        "GEOSITE,cn,DIRECT",
        "GEOIP,LAN,DIRECT,no-resolve",
        "GEOIP,CN,DIRECT,no-resolve",
        "GEOSITE,geolocation-!cn,🚀 节点选择",
        "MATCH,🐟 漏网之鱼"
    ]);

    let clash_obj = serde_json::json!({
        "mixed-port": 7890,
        "allow-lan": false,
        "mode": "rule",
        "log-level": "info",
        "ipv6": false,
        "tun": {
            "enable": true,
            "stack": "mixed",
            "dns-hijack": ["any:53", "tcp://any:53"],
            "auto-route": true,
            "auto-detect-interface": true,
            "strict-route": true
        },
        "dns": {
            "enable": true,
            "ipv6": false,
            "enhanced-mode": "fake-ip",
            "fake-ip-range": "198.18.0.1/16",
            "listen": "127.0.0.1:1053",
            "direct-nameserver": ["223.5.5.5", "119.29.29.29", "180.76.76.76"],
            "default-nameserver": ["223.5.5.5", "119.29.29.29", "180.76.76.76"],
            "nameserver": ["223.5.5.5", "119.29.29.29", "180.76.76.76", "https://223.5.5.5/dns-query", "https://1.12.12.12/dns-query"],
            "fallback": ["https://1.1.1.1/dns-query", "https://8.8.8.8/dns-query", "https://dns.google/dns-query"],
            "fallback-filter": { "geoip": true, "geoip-code": "CN", "ipcidr": ["240.0.0.0/4"] }
        },
        "proxies": cleaned_proxies,
        "proxy-groups": proxy_groups,
        "rules": rules
    });

    serde_yaml::to_string(&clash_obj).unwrap_or_else(|_| "proxies: []".into())
}

pub fn proxy_to_uri(proxy: &ProxyNode) -> Option<String> {
    if !uri_node_supported(proxy) {
        return None;
    }
    let tag = uri_component(&proxy.name);
    let host = uri_host(&proxy.server);

    match proxy.node_type.to_lowercase().as_str() {
        "vless" => {
            let uuid = proxy.uuid.as_deref().filter(|value| !value.is_empty())?;
            let mut params = Vec::new();
            params.push(format!(
                "encryption={}",
                uri_component(proxy.cipher.as_deref().unwrap_or("none"))
            ));

            let net = proxy.network.as_deref().unwrap_or("tcp");
            params.push(format!("type={}", uri_component(net)));

            if let Some(ro) = &proxy.reality_opts {
                params.push("security=reality".into());
                if let Some(pbk) = ro.get("public-key").and_then(|v| v.as_str()) {
                    params.push(format!("pbk={}", uri_component(pbk)));
                }
                if let Some(sid) = ro.get("short-id").and_then(|v| v.as_str()) {
                    params.push(format!("sid={}", uri_component(sid)));
                }
                if let Some(sni) = proxy.servername.as_ref().or(proxy.sni.as_ref()) {
                    params.push(format!("sni={}", uri_component(sni)));
                }
                if let Some(fp) = &proxy.client_fingerprint {
                    params.push(format!("fp={}", uri_component(fp)));
                }
            } else if proxy.tls.unwrap_or(false) {
                params.push("security=tls".into());
                if let Some(sni) = proxy.servername.as_ref().or(proxy.sni.as_ref()) {
                    params.push(format!("sni={}", uri_component(sni)));
                }
                if let Some(fp) = &proxy.client_fingerprint {
                    params.push(format!("fp={}", uri_component(fp)));
                }
            }
            if let Some(flow) = &proxy.flow {
                params.push(format!("flow={}", uri_component(flow)));
            }
            if let Some(alpn) = &proxy.alpn {
                params.push(format!("alpn={}", uri_component(&alpn.join(","))));
            }
            if proxy.skip_cert_verify.unwrap_or(false) || proxy.insecure.unwrap_or(false) {
                params.push("allowInsecure=1".into());
            }

            if net == "ws" {
                if let Some(wo) = &proxy.ws_opts {
                    if let Some(path) = wo.get("path").and_then(|v| v.as_str()) {
                        params.push(format!("path={}", uri_component(path)));
                    }
                    if let Some(host) = wo
                        .get("headers")
                        .and_then(|h| h.get("Host"))
                        .and_then(|v| v.as_str())
                    {
                        params.push(format!("host={}", uri_component(host)));
                    }
                }
            } else if net == "grpc" {
                if let Some(go) = &proxy.grpc_opts {
                    if let Some(service_name) = go.get("grpc-service-name").and_then(|v| v.as_str())
                    {
                        params.push(format!("serviceName={}", uri_component(service_name)));
                        params.push("mode=gun".into());
                    }
                }
            }

            Some(format!(
                "vless://{}@{}:{}?{}#{}",
                uri_component(uuid),
                host,
                proxy.port,
                params.join("&"),
                tag
            ))
        }

        "vmess" => {
            let uuid = proxy.uuid.as_deref().filter(|value| !value.is_empty())?;
            let mut map = serde_json::Map::new();
            map.insert("v".into(), serde_json::Value::String("2".into()));
            map.insert("ps".into(), serde_json::Value::String(proxy.name.clone()));
            map.insert(
                "add".into(),
                serde_json::Value::String(proxy.server.clone()),
            );
            map.insert("port".into(), serde_json::json!(proxy.port));
            map.insert("id".into(), serde_json::Value::String(uuid.to_string()));
            map.insert("aid".into(), serde_json::json!(proxy.alter_id.unwrap_or(0)));
            map.insert(
                "scy".into(),
                serde_json::Value::String(proxy.cipher.clone().unwrap_or_else(|| "auto".into())),
            );
            map.insert(
                "net".into(),
                serde_json::Value::String(proxy.network.clone().unwrap_or_else(|| "tcp".into())),
            );
            map.insert("type".into(), serde_json::Value::String("none".into()));

            let network = proxy.network.as_deref().unwrap_or("tcp");
            let host = match network {
                "ws" => proxy
                    .ws_opts
                    .as_ref()
                    .and_then(|options| options.get("headers"))
                    .and_then(|headers| headers.get("Host"))
                    .and_then(|value| value.as_str()),
                "h2" => proxy
                    .h2_opts
                    .as_ref()
                    .and_then(|options| options.get("host"))
                    .and_then(|value| {
                        value
                            .as_array()
                            .and_then(|items| items.first())
                            .and_then(|item| item.as_str())
                            .or_else(|| value.as_str())
                    }),
                "http" => proxy
                    .http_opts
                    .as_ref()
                    .and_then(|options| options.get("headers"))
                    .and_then(|headers| headers.get("Host"))
                    .and_then(|value| value.as_str()),
                _ => None,
            }
            .or(proxy.servername.as_deref())
            .unwrap_or_default();
            map.insert("host".into(), serde_json::Value::String(host.into()));

            let path = match network {
                "ws" => proxy.ws_opts.as_ref(),
                "h2" => proxy.h2_opts.as_ref(),
                "http" => proxy.http_opts.as_ref(),
                "grpc" => proxy.grpc_opts.as_ref(),
                _ => None,
            }
            .and_then(|options| {
                options
                    .get("path")
                    .or_else(|| options.get("grpc-service-name"))
            })
            .and_then(|value| value.as_str())
            .unwrap_or_default();
            map.insert("path".into(), serde_json::Value::String(path.into()));
            map.insert(
                "tls".into(),
                serde_json::Value::String(if proxy.tls.unwrap_or(false) {
                    "tls".into()
                } else {
                    "".into()
                }),
            );
            map.insert(
                "sni".into(),
                serde_json::Value::String(proxy.servername.clone().unwrap_or_default()),
            );
            if let Some(fingerprint) = &proxy.client_fingerprint {
                map.insert("fp".into(), serde_json::json!(fingerprint));
            }
            if let Some(alpn) = &proxy.alpn {
                map.insert("alpn".into(), serde_json::json!(alpn.join(",")));
            }
            if proxy.skip_cert_verify.unwrap_or(false) || proxy.insecure.unwrap_or(false) {
                map.insert("allowInsecure".into(), serde_json::json!(true));
            }

            let b64 = base64::engine::general_purpose::STANDARD
                .encode(serde_json::to_string(&map).unwrap_or_default());
            Some(format!("vmess://{b64}"))
        }

        "trojan" => {
            let pass = proxy
                .password
                .as_deref()
                .filter(|value| !value.is_empty())?;
            let mut params = Vec::new();
            let network = proxy.network.as_deref().unwrap_or("tcp");
            params.push(format!("type={}", uri_component(network)));
            if let Some(sni) = proxy.servername.as_ref().or(proxy.sni.as_ref()) {
                params.push(format!("sni={}", uri_component(sni)));
            }
            if let Some(fingerprint) = &proxy.client_fingerprint {
                params.push(format!("fp={}", uri_component(fingerprint)));
            }
            if let Some(alpn) = &proxy.alpn {
                params.push(format!("alpn={}", uri_component(&alpn.join(","))));
            }
            if let Some(reality) = &proxy.reality_opts {
                params.push("security=reality".into());
                if let Some(public_key) = reality
                    .get("public-key")
                    .or_else(|| reality.get("public_key"))
                    .and_then(|value| value.as_str())
                {
                    params.push(format!("pbk={}", uri_component(public_key)));
                }
                if let Some(short_id) = reality
                    .get("short-id")
                    .or_else(|| reality.get("short_id"))
                    .and_then(|value| value.as_str())
                {
                    params.push(format!("sid={}", uri_component(short_id)));
                }
            } else {
                params.push("security=tls".into());
            }
            if proxy.skip_cert_verify.unwrap_or(false) || proxy.insecure.unwrap_or(false) {
                params.push("allowInsecure=1".into());
            }
            if network == "ws" {
                if let Some(options) = &proxy.ws_opts {
                    if let Some(path) = options.get("path").and_then(|value| value.as_str()) {
                        params.push(format!("path={}", uri_component(path)));
                    }
                    if let Some(host) = options
                        .get("headers")
                        .and_then(|headers| headers.get("Host"))
                        .and_then(|value| value.as_str())
                    {
                        params.push(format!("host={}", uri_component(host)));
                    }
                }
            } else if network == "grpc" {
                if let Some(service_name) = proxy
                    .grpc_opts
                    .as_ref()
                    .and_then(|options| options.get("grpc-service-name"))
                    .and_then(|value| value.as_str())
                {
                    params.push(format!("serviceName={}", uri_component(service_name)));
                }
            }
            Some(format!(
                "trojan://{}@{}:{}?{}#{}",
                uri_component(pass),
                host,
                proxy.port,
                params.join("&"),
                tag
            ))
        }

        "ss" | "shadowsocks" => {
            let cipher = proxy.cipher.as_deref().filter(|value| !value.is_empty())?;
            let pass = proxy
                .password
                .as_deref()
                .filter(|value| !value.is_empty())?;
            let userinfo = format!("{cipher}:{pass}");
            let b64_user = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(userinfo);
            let plugin_query = proxy
                .extra
                .get("plugin")
                .and_then(|value| value.as_str())
                .map(|plugin| {
                    let mut plugin_value = plugin.to_string();
                    if let Some(options) = proxy.extra.get("plugin-opts") {
                        if let Some(options) = options.as_object() {
                            for (key, value) in options {
                                plugin_value.push(';');
                                plugin_value.push_str(key);
                                if let Some(value) = value.as_str() {
                                    plugin_value.push('=');
                                    plugin_value.push_str(value);
                                }
                            }
                        } else if let Some(options) = options.as_str() {
                            plugin_value.push(';');
                            plugin_value.push_str(options);
                        }
                    }
                    format!("?plugin={}", uri_component(&plugin_value))
                })
                .unwrap_or_default();
            Some(format!(
                "ss://{}@{}:{}{}#{}",
                b64_user, host, proxy.port, plugin_query, tag
            ))
        }

        "hysteria2" | "hy2" => {
            let auth = proxy
                .auth
                .as_deref()
                .or(proxy.password.as_deref())
                .filter(|value| !value.is_empty())?;
            let mut params = Vec::new();
            if let Some(sni) = proxy.servername.as_ref().or(proxy.sni.as_ref()) {
                params.push(format!("sni={}", uri_component(sni)));
            }
            if proxy.skip_cert_verify.unwrap_or(false) || proxy.insecure.unwrap_or(false) {
                params.push("insecure=1".into());
            }
            if let Some(alpn) = &proxy.alpn {
                params.push(format!("alpn={}", uri_component(&alpn.join(","))));
            }
            for (key, query_key) in [
                ("obfs", "obfs"),
                ("obfs-password", "obfs-password"),
                ("ports", "mport"),
                ("hop-interval", "hop-interval"),
                ("up", "up"),
                ("down", "down"),
            ] {
                if let Some(value) = proxy.extra.get(key).and_then(query_scalar) {
                    params.push(format!("{query_key}={}", uri_component(&value)));
                }
            }
            Some(format!(
                "hysteria2://{}@{}:{}?{}#{}",
                uri_component(auth),
                host,
                proxy.port,
                params.join("&"),
                tag
            ))
        }

        "tuic" => {
            let uuid = proxy.uuid.as_deref().filter(|value| !value.is_empty())?;
            let pass = proxy
                .password
                .as_deref()
                .filter(|value| !value.is_empty())?;
            let mut params = Vec::new();
            if let Some(sni) = proxy.servername.as_ref().or(proxy.sni.as_ref()) {
                params.push(format!("sni={}", uri_component(sni)));
            }
            if let Some(alpn) = &proxy.alpn {
                params.push(format!("alpn={}", uri_component(&alpn.join(","))));
            }
            if proxy.skip_cert_verify.unwrap_or(false) || proxy.insecure.unwrap_or(false) {
                params.push("allow_insecure=1".into());
            }
            for (key, query_key) in [
                ("congestion-controller", "congestion_control"),
                ("udp-relay-mode", "udp_relay_mode"),
                ("heartbeat-interval", "heartbeat"),
            ] {
                if let Some(value) = proxy.extra.get(key).and_then(|value| value.as_str()) {
                    params.push(format!("{query_key}={}", uri_component(value)));
                }
            }
            for (key, query_key) in [
                ("reduce-rtt", "reduce_rtt"),
                ("udp-over-stream", "udp_over_stream"),
            ] {
                if let Some(value) = proxy.extra.get(key).and_then(|value| value.as_bool()) {
                    params.push(format!("{query_key}={value}"));
                }
            }
            Some(format!(
                "tuic://{}:{}@{}:{}?{}#{}",
                uri_component(uuid),
                uri_component(pass),
                host,
                proxy.port,
                params.join("&"),
                tag
            ))
        }

        _ => None,
    }
}

pub fn convert_to_base64(proxies: &[ProxyNode]) -> String {
    let mut uris = Vec::new();
    for p in proxies {
        if let Some(uri) = proxy_to_uri(p) {
            uris.push(uri);
        }
    }
    let joined = uris.join("\n");
    base64::engine::general_purpose::STANDARD.encode(joined)
}

pub fn convert_to_raw_links(proxies: &[ProxyNode]) -> String {
    let mut uris = Vec::new();
    for p in proxies {
        if let Some(uri) = proxy_to_uri(p) {
            uris.push(uri);
        }
    }
    uris.join("\n")
}

pub fn convert_to_clash_proxies_only(proxies: &[ProxyNode]) -> String {
    let mut cleaned = Vec::new();
    for p in proxies {
        if let Ok(serde_json::Value::Object(mut map)) = serde_json::to_value(p) {
            map.remove("extra");
            cleaned.push(serde_json::Value::Object(map));
        }
    }
    let obj = serde_json::json!({ "proxies": cleaned });
    serde_yaml::to_string(&obj).unwrap_or_else(|_| "proxies: []".into())
}

fn legacy_value_has_control(value: &str) -> bool {
    value.chars().any(char::is_control)
}

fn legacy_token_is_safe(value: &str) -> bool {
    !value.is_empty() && !legacy_value_has_control(value) && !value.contains(',')
}

fn legacy_node_supported(proxy: &ProxyNode, target: &str) -> bool {
    let protocol = proxy.node_type.to_ascii_lowercase();
    if !matches!(
        protocol.as_str(),
        "ss" | "shadowsocks" | "trojan" | "vmess" | "vless" | "hysteria2" | "hy2"
    ) || !legacy_token_is_safe(&proxy.server)
    {
        return false;
    }
    let network = proxy.network.as_deref().unwrap_or("tcp");
    let network_supported = match protocol.as_str() {
        "vmess" => matches!(network, "tcp" | "ws"),
        _ => network == "tcp",
    };
    if !network_supported
        || proxy.reality_opts.is_some()
        || proxy.flow.is_some()
        || proxy.client_fingerprint.is_some()
        || proxy.alpn.is_some()
        || !proxy.extra.is_empty()
    {
        return false;
    }
    let insecure = proxy.skip_cert_verify.unwrap_or(false) || proxy.insecure.unwrap_or(false);
    if insecure && !(target == "surge" && protocol == "trojan") {
        return false;
    }
    for value in [
        proxy.cipher.as_deref(),
        proxy.uuid.as_deref(),
        proxy.servername.as_deref(),
        proxy.sni.as_deref(),
        proxy
            .ws_opts
            .as_ref()
            .and_then(|options| options.get("headers"))
            .and_then(|headers| headers.get("Host"))
            .and_then(serde_json::Value::as_str),
    ]
    .into_iter()
    .flatten()
    {
        if !legacy_token_is_safe(value) {
            return false;
        }
    }
    for value in [
        proxy.password.as_deref(),
        proxy.auth.as_deref(),
        proxy
            .ws_opts
            .as_ref()
            .and_then(|options| options.get("path"))
            .and_then(serde_json::Value::as_str),
    ]
    .into_iter()
    .flatten()
    {
        if legacy_value_has_control(value)
            || matches!(target, "quanx" | "quantumultx" | "quantumult_x") && value.contains(',')
        {
            return false;
        }
    }
    true
}

fn modern_protocol(proxy: &ProxyNode) -> Option<&str> {
    match proxy.node_type.to_ascii_lowercase().as_str() {
        "ss" | "shadowsocks" => Some("shadowsocks"),
        "trojan" => Some("trojan"),
        "vmess" => Some("vmess"),
        "vless" => Some("vless"),
        "hysteria2" | "hy2" => Some("hysteria2"),
        "tuic" => Some("tuic"),
        _ => None,
    }
}

fn object_has_only_keys(value: &serde_json::Value, allowed: &[&str]) -> bool {
    value
        .as_object()
        .is_some_and(|object| object.keys().all(|key| allowed.contains(&key.as_str())))
}

fn valid_port_set(value: &str) -> bool {
    let valid_port = |value: &str| value.parse::<u16>().is_ok_and(|port| port != 0);
    !value.is_empty()
        && value.split(',').all(|item| {
            let item = item.trim();
            if item.is_empty() {
                return false;
            }
            if let Some((start, end)) = item.split_once(':').or_else(|| item.split_once('-')) {
                return start
                    .parse::<u16>()
                    .ok()
                    .zip(end.parse::<u16>().ok())
                    .is_some_and(|(start, end)| start != 0 && start <= end);
            }
            valid_port(item)
        })
}

fn transport_options_supported(proxy: &ProxyNode, network: &str) -> bool {
    let host_header_supported = |headers: &serde_json::Value| {
        headers.as_object().is_some_and(|headers| {
            headers.len() <= 1 && headers.get("Host").is_none_or(serde_json::Value::is_string)
        })
    };
    let path_and_headers_supported = |value: &serde_json::Value| {
        object_has_only_keys(value, &["path", "headers"])
            && value.get("path").is_none_or(serde_json::Value::is_string)
            && value.get("headers").is_none_or(host_header_supported)
    };
    let grpc_supported = |value: &serde_json::Value| {
        object_has_only_keys(value, &["grpc-service-name"])
            && value
                .get("grpc-service-name")
                .is_none_or(serde_json::Value::is_string)
    };
    let h2_supported = |value: &serde_json::Value| {
        object_has_only_keys(value, &["path", "host"])
            && value.get("path").is_none_or(serde_json::Value::is_string)
            && value.get("host").is_none_or(|host| {
                host.is_string()
                    || host.as_array().is_some_and(|items| {
                        !items.is_empty() && items.iter().all(serde_json::Value::is_string)
                    })
            })
    };

    match network {
        "ws" => {
            proxy
                .ws_opts
                .as_ref()
                .is_none_or(path_and_headers_supported)
                && proxy.grpc_opts.is_none()
                && proxy.h2_opts.is_none()
                && proxy.http_opts.is_none()
        }
        "grpc" => {
            proxy.grpc_opts.as_ref().is_none_or(grpc_supported)
                && proxy.ws_opts.is_none()
                && proxy.h2_opts.is_none()
                && proxy.http_opts.is_none()
        }
        "h2" => {
            proxy.h2_opts.as_ref().is_none_or(h2_supported)
                && proxy.ws_opts.is_none()
                && proxy.grpc_opts.is_none()
                && proxy.http_opts.is_none()
        }
        "http" => {
            proxy
                .http_opts
                .as_ref()
                .is_none_or(path_and_headers_supported)
                && proxy.ws_opts.is_none()
                && proxy.grpc_opts.is_none()
                && proxy.h2_opts.is_none()
        }
        "tcp" => {
            proxy.ws_opts.is_none()
                && proxy.grpc_opts.is_none()
                && proxy.h2_opts.is_none()
                && proxy.http_opts.is_none()
        }
        _ => false,
    }
}

fn reality_options_supported(proxy: &ProxyNode, protocol: &str) -> bool {
    let Some(options) = &proxy.reality_opts else {
        return true;
    };
    if !matches!(protocol, "vless" | "trojan")
        || !object_has_only_keys(
            options,
            &["public-key", "public_key", "short-id", "short_id"],
        )
    {
        return false;
    }
    let public_key = options
        .get("public-key")
        .or_else(|| options.get("public_key"))
        .and_then(serde_json::Value::as_str)
        .is_some_and(|value| !value.is_empty());
    let short_id_valid = options
        .get("short-id")
        .or_else(|| options.get("short_id"))
        .is_none_or(serde_json::Value::is_string);
    public_key && short_id_valid
}

fn modern_extra_shape_supported(proxy: &ProxyNode, protocol: &str) -> bool {
    let allowed = match protocol {
        "shadowsocks" => &["plugin", "plugin-opts"][..],
        "hysteria2" => &[
            "ports",
            "hop-interval",
            "up",
            "down",
            "obfs",
            "obfs-password",
        ][..],
        "tuic" => &[
            "congestion-controller",
            "udp-relay-mode",
            "heartbeat-interval",
            "reduce-rtt",
            "udp-over-stream",
        ][..],
        _ => &[][..],
    };
    if proxy
        .extra
        .keys()
        .any(|key| !allowed.contains(&key.as_str()))
    {
        return false;
    }

    match protocol {
        "shadowsocks" => {
            let plugin_valid = proxy
                .extra
                .get("plugin")
                .is_none_or(|value| value.as_str().is_some_and(|value| !value.is_empty()));
            let options_valid = proxy.extra.get("plugin-opts").is_none_or(|value| {
                value.is_string()
                    || value
                        .as_object()
                        .is_some_and(|options| options.values().all(serde_json::Value::is_string))
            });
            plugin_valid
                && options_valid
                && (!proxy.extra.contains_key("plugin-opts") || proxy.extra.contains_key("plugin"))
        }
        "hysteria2" => {
            let string_value = |key: &str| {
                proxy
                    .extra
                    .get(key)
                    .is_none_or(|value| value.as_str().is_some_and(|value| !value.is_empty()))
            };
            let rate_value = |key: &str| {
                proxy.extra.get(key).is_none_or(|value| {
                    value.as_u64().is_some()
                        || value
                            .as_str()
                            .is_some_and(|value| value.parse::<u64>().is_ok())
                })
            };
            let has_obfs = proxy.extra.contains_key("obfs");
            let has_obfs_password = proxy.extra.contains_key("obfs-password");
            proxy
                .extra
                .get("ports")
                .is_none_or(|value| value.as_str().is_some_and(valid_port_set))
                && string_value("hop-interval")
                && string_value("obfs")
                && string_value("obfs-password")
                && rate_value("up")
                && rate_value("down")
                && has_obfs == has_obfs_password
        }
        "tuic" => {
            [
                "congestion-controller",
                "udp-relay-mode",
                "heartbeat-interval",
            ]
            .iter()
            .all(|key| {
                proxy
                    .extra
                    .get(*key)
                    .is_none_or(|value| value.as_str().is_some_and(|value| !value.is_empty()))
            }) && ["reduce-rtt", "udp-over-stream"].iter().all(|key| {
                proxy
                    .extra
                    .get(*key)
                    .is_none_or(serde_json::Value::is_boolean)
            }) && !(proxy.extra.contains_key("udp-relay-mode")
                && proxy.extra.contains_key("udp-over-stream"))
        }
        _ => true,
    }
}

fn modern_node_supported(proxy: &ProxyNode, singbox: bool) -> bool {
    let Some(protocol) = modern_protocol(proxy) else {
        return false;
    };
    if proxy.server.trim().is_empty()
        || proxy.server != proxy.server.trim()
        || proxy.server.len() > 253
        || proxy.server.chars().any(char::is_control)
        || proxy.port == 0
        || proxy.alpn.as_ref().is_some_and(|values| {
            values.is_empty()
                || values.iter().any(|value| {
                    value.is_empty()
                        || value != value.trim()
                        || value.len() > 256
                        || value.chars().any(char::is_control)
                })
        })
    {
        return false;
    }
    let has_text = |value: Option<&String>| value.is_some_and(|value| !value.is_empty());
    let credentials_are_valid = match protocol {
        "vless" | "vmess" => has_text(proxy.uuid.as_ref()),
        "trojan" => has_text(proxy.password.as_ref()),
        "shadowsocks" => has_text(proxy.password.as_ref()) && has_text(proxy.cipher.as_ref()),
        "hysteria2" => has_text(proxy.auth.as_ref().or(proxy.password.as_ref())),
        "tuic" => has_text(proxy.uuid.as_ref()) && has_text(proxy.password.as_ref()),
        _ => false,
    };
    if !credentials_are_valid {
        return false;
    }
    let network = proxy.network.as_deref().unwrap_or("tcp");
    if singbox {
        match protocol {
            "vmess" | "vless" | "trojan" if !matches!(network, "tcp" | "ws" | "grpc") => {
                return false;
            }
            "shadowsocks" | "hysteria2" | "tuic" if network != "tcp" => return false,
            _ => {}
        }
        if proxy.alter_id.unwrap_or(0) != 0 && protocol == "vmess" {
            return false;
        }
        if !reality_options_supported(proxy, protocol)
            || proxy.flow.is_some() && protocol != "vless"
            || !transport_options_supported(proxy, network)
            || !modern_extra_shape_supported(proxy, protocol)
        {
            return false;
        }
    }
    true
}

fn uri_node_supported(proxy: &ProxyNode) -> bool {
    let Some(protocol) = modern_protocol(proxy) else {
        return false;
    };
    if !modern_node_supported(proxy, false) {
        return false;
    }
    let network = proxy.network.as_deref().unwrap_or("tcp");
    let network_supported = match protocol {
        "vless" | "trojan" => matches!(network, "tcp" | "ws" | "grpc"),
        "vmess" => matches!(network, "tcp" | "ws" | "grpc" | "h2" | "http"),
        "shadowsocks" | "hysteria2" | "tuic" => network == "tcp",
        _ => false,
    };
    if !network_supported {
        return false;
    }
    (network != "h2" && network != "http" || protocol == "vmess")
        && reality_options_supported(proxy, protocol)
        && (proxy.flow.is_none() || protocol == "vless")
        && transport_options_supported(proxy, network)
        && modern_extra_shape_supported(proxy, protocol)
}

fn legacy_quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn legacy_proxy_names(proxies: &[ProxyNode], target: &str) -> Vec<Option<String>> {
    let mut seen = std::collections::HashMap::<String, usize>::new();
    proxies
        .iter()
        .map(|proxy| {
            if !legacy_node_supported(proxy, target) {
                return None;
            }
            let cleaned = proxy
                .name
                .chars()
                .map(|character| {
                    if character.is_control() || matches!(character, ',' | '=' | '"' | '\'' | '\\')
                    {
                        ' '
                    } else {
                        character
                    }
                })
                .collect::<String>();
            let base = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
            let base = if base.is_empty() {
                "Node".to_string()
            } else {
                base
            };
            let count = seen.entry(base.clone()).or_default();
            *count += 1;
            if *count == 1 {
                Some(base)
            } else {
                Some(format!("{base} ({count})"))
            }
        })
        .collect()
}

pub fn node_supported_by_target(proxy: &ProxyNode, target: &str) -> bool {
    match target {
        "clash" | "mihomo" | "clash.meta" | "clash_proxies" | "clash-proxies" | "proxies" => {
            modern_node_supported(proxy, false)
        }
        "singbox" | "sing-box" | "sfa" | "sfi" | "sfm" => modern_node_supported(proxy, true),
        "base64" | "shadowrocket" | "v2ray" | "raw" | "nodes" | "links" => {
            uri_node_supported(proxy) && proxy_to_uri(proxy).is_some()
        }
        "surge" | "loon" | "quanx" | "quantumultx" | "quantumult_x" => {
            legacy_node_supported(proxy, target)
        }
        _ => false,
    }
}

pub fn convert_to_surge_list(proxies: &[ProxyNode]) -> String {
    let mut lines = Vec::new();
    let proxy_names = legacy_proxy_names(proxies, "surge");
    for (index, p) in proxies.iter().enumerate() {
        let Some(name) = proxy_names[index].as_deref() else {
            continue;
        };
        let server = uri_host(&p.server);
        match p.node_type.to_lowercase().as_str() {
            "ss" | "shadowsocks" => {
                let cipher = p.cipher.as_deref().unwrap_or("aes-256-gcm");
                let pass = p.password.as_deref().unwrap_or("0");
                lines.push(format!(
                    "{} = ss, {}, {}, encrypt-method={}, password={}, udp-relay=true",
                    name,
                    server,
                    p.port,
                    cipher,
                    legacy_quoted(pass)
                ));
            }
            "trojan" => {
                let pass = p.password.as_deref().unwrap_or_default();
                let sni = p.servername.as_deref().unwrap_or(&p.server);
                let mut params = vec![
                    format!("password={}", legacy_quoted(pass)),
                    format!("sni={}", legacy_quoted(sni)),
                    "udp-relay=true".into(),
                ];
                if p.skip_cert_verify.unwrap_or(false) {
                    params.push("skip-cert-verify=true".into());
                }
                lines.push(format!(
                    "{} = trojan, {}, {}, {}",
                    name,
                    server,
                    p.port,
                    params.join(", ")
                ));
            }
            "vmess" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut params = vec![
                    format!("username={}", legacy_quoted(uuid)),
                    "udp-relay=true".into(),
                ];
                if p.network.as_deref().unwrap_or("tcp") == "ws" {
                    params.push("ws=true".into());
                    if let Some(wo) = &p.ws_opts {
                        if let Some(path) = wo.get("path").and_then(|v| v.as_str()) {
                            params.push(format!("ws-path={}", legacy_quoted(path)));
                        }
                        if let Some(host) = wo
                            .get("headers")
                            .and_then(|h| h.get("Host"))
                            .and_then(|v| v.as_str())
                        {
                            params.push(format!(
                                "ws-headers={}",
                                legacy_quoted(&format!("Host:{host}"))
                            ));
                        }
                    }
                }
                if p.tls.unwrap_or(false) {
                    params.push("tls=true".into());
                    if let Some(sni) = &p.servername {
                        params.push(format!("sni={}", legacy_quoted(sni)));
                    }
                }
                lines.push(format!(
                    "{} = vmess, {}, {}, {}",
                    name,
                    server,
                    p.port,
                    params.join(", ")
                ));
            }
            "vless" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut params = vec![
                    format!("username={}", legacy_quoted(uuid)),
                    "udp-relay=true".into(),
                ];
                if p.tls.unwrap_or(false) {
                    params.push("tls=true".into());
                    if let Some(sni) = &p.servername {
                        params.push(format!("sni={}", legacy_quoted(sni)));
                    }
                }
                lines.push(format!(
                    "{} = vless, {}, {}, {}",
                    name,
                    server,
                    p.port,
                    params.join(", ")
                ));
            }
            "hysteria2" | "hy2" => {
                let pass = p
                    .auth
                    .as_deref()
                    .or(p.password.as_deref())
                    .unwrap_or_default();
                let sni = p.servername.as_deref().unwrap_or(&p.server);
                lines.push(format!(
                    "{} = hysteria2, {}, {}, password={}, sni={}",
                    name,
                    server,
                    p.port,
                    legacy_quoted(pass),
                    legacy_quoted(sni)
                ));
            }
            _ => {}
        }
    }
    lines.join("\n")
}

pub fn convert_to_surge_conf(proxies: &[ProxyNode]) -> String {
    let mut lines = vec![
        "# Generated by SubHub Universal SubConverter".into(),
        "[General]".into(),
        "loglevel = notify".into(),
        "dns-server = 223.5.5.5, 119.29.29.29".into(),
        "skip-proxy = 127.0.0.1, 192.168.0.0/16, 10.0.0.0/8, 172.16.0.0/12, localhost, *.local"
            .into(),
        "".into(),
        "[Proxy]".into(),
    ];
    lines.push(convert_to_surge_list(proxies));
    lines.push("".into());
    lines.push("[Proxy Group]".into());
    let proxy_names: Vec<String> = legacy_proxy_names(proxies, "surge")
        .into_iter()
        .flatten()
        .collect();
    if !proxy_names.is_empty() {
        lines.push(format!(
            "🚀 节点选择 = select, ⚡ 自动优选, DIRECT, {}",
            proxy_names.join(", ")
        ));
        lines.push(format!("⚡ 自动优选 = url-test, {}, url=http://www.gstatic.com/generate_204, interval=300, tolerance=50", proxy_names.join(", ")));
    } else {
        lines.push("🚀 节点选择 = select, DIRECT".into());
    }
    lines.push("".into());
    lines.push("[Rule]".into());
    lines.push("DOMAIN-SUFFIX,cn,DIRECT".into());
    lines.push("GEOIP,CN,DIRECT".into());
    lines.push("FINAL,🚀 节点选择".into());
    lines.join("\n")
}

pub fn convert_to_loon_conf(proxies: &[ProxyNode]) -> String {
    let mut lines = vec![
        "# Generated by SubHub Universal SubConverter".into(),
        "[General]".into(),
        "ipv6 = false".into(),
        "dns-server = 223.5.5.5, 119.29.29.29".into(),
        "".into(),
        "[Proxy]".into(),
    ];

    let proxy_names_by_index = legacy_proxy_names(proxies, "loon");
    let proxy_names = proxy_names_by_index
        .iter()
        .filter_map(Clone::clone)
        .collect::<Vec<_>>();
    for (index, p) in proxies.iter().enumerate() {
        let Some(name) = proxy_names_by_index[index].as_deref() else {
            continue;
        };
        let server = uri_host(&p.server);
        match p.node_type.to_lowercase().as_str() {
            "ss" | "shadowsocks" => {
                let cipher = p.cipher.as_deref().unwrap_or("aes-256-gcm");
                let pass = p.password.as_deref().unwrap_or("0");
                lines.push(format!(
                    "{} = Shadowsocks,{},{},{},{},fast-open=false,udp=true",
                    name,
                    server,
                    p.port,
                    cipher,
                    legacy_quoted(pass)
                ));
            }
            "vmess" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut parts = vec![format!(
                    "{} = vmess,{},{},auto,{}",
                    name,
                    server,
                    p.port,
                    legacy_quoted(uuid)
                )];
                if p.network.as_deref().unwrap_or("tcp") == "ws" {
                    parts.push("transport=ws".into());
                    if let Some(wo) = &p.ws_opts {
                        if let Some(path) = wo.get("path").and_then(|v| v.as_str()) {
                            parts.push(format!("path={}", legacy_quoted(path)));
                        }
                        if let Some(host) = wo
                            .get("headers")
                            .and_then(|h| h.get("Host"))
                            .and_then(|v| v.as_str())
                        {
                            parts.push(format!("host={}", legacy_quoted(host)));
                        }
                    }
                }
                if p.tls.unwrap_or(false) {
                    parts.push("tls=true".into());
                    if let Some(sni) = &p.servername {
                        parts.push(format!("sni={}", legacy_quoted(sni)));
                    }
                }
                lines.push(parts.join(","));
            }
            "vless" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut parts = vec![format!(
                    "{} = vless,{},{},{}",
                    name,
                    server,
                    p.port,
                    legacy_quoted(uuid)
                )];
                if p.tls.unwrap_or(false) {
                    parts.push("tls=true".into());
                    if let Some(sni) = &p.servername {
                        parts.push(format!("sni={}", legacy_quoted(sni)));
                    }
                }
                lines.push(parts.join(","));
            }
            "trojan" => {
                let pass = p.password.as_deref().unwrap_or_default();
                let sni = p.servername.as_deref().unwrap_or(&p.server);
                lines.push(format!(
                    "{} = trojan,{},{},{},tls=true,sni={}",
                    name,
                    server,
                    p.port,
                    legacy_quoted(pass),
                    legacy_quoted(sni)
                ));
            }
            "hysteria2" | "hy2" => {
                let pass = p
                    .auth
                    .as_deref()
                    .or(p.password.as_deref())
                    .unwrap_or_default();
                let sni = p.servername.as_deref().unwrap_or(&p.server);
                lines.push(format!(
                    "{} = Hysteria2,{},{},password={},sni={}",
                    name,
                    server,
                    p.port,
                    legacy_quoted(pass),
                    legacy_quoted(sni)
                ));
            }
            _ => {}
        }
    }

    lines.push("".into());
    lines.push("[Proxy Group]".into());
    if !proxy_names.is_empty() {
        lines.push(format!(
            "🚀 节点选择 = select, ⚡ 自动优选, DIRECT, {}",
            proxy_names.join(", ")
        ));
        lines.push(format!("⚡ 自动优选 = url-test, {}, url=http://www.gstatic.com/generate_204, interval=300, tolerance=50", proxy_names.join(", ")));
    } else {
        lines.push("🚀 节点选择 = select, DIRECT".into());
    }

    lines.push("".into());
    lines.push("[Rule]".into());
    lines.push("DOMAIN-SUFFIX,cn,DIRECT".into());
    lines.push("GEOIP,CN,DIRECT".into());
    lines.push("FINAL,🚀 节点选择".into());

    lines.join("\n")
}

pub fn convert_to_quanx_conf(proxies: &[ProxyNode]) -> String {
    let mut lines = vec![
        "# Generated by SubHub Universal SubConverter".into(),
        "[general]".into(),
        "server_check_url=http://www.gstatic.com/generate_204".into(),
        "".into(),
        "[server_local]".into(),
    ];

    let proxy_names_by_index = legacy_proxy_names(proxies, "quanx");
    let proxy_names = proxy_names_by_index
        .iter()
        .filter_map(Clone::clone)
        .collect::<Vec<_>>();
    for (index, p) in proxies.iter().enumerate() {
        let Some(name) = proxy_names_by_index[index].as_deref() else {
            continue;
        };
        let server = uri_host(&p.server);
        match p.node_type.to_lowercase().as_str() {
            "ss" | "shadowsocks" => {
                let cipher = p.cipher.as_deref().unwrap_or("aes-256-gcm");
                let pass = p.password.as_deref().unwrap_or("0");
                lines.push(format!(
                    "shadowsocks={}:{}, method={}, password={}, tag={}",
                    server, p.port, cipher, pass, name
                ));
            }
            "vmess" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut parts = vec![
                    format!("vmess={}:{}", server, p.port),
                    "method=none".into(),
                    format!("password={}", uuid),
                ];
                if p.network.as_deref().unwrap_or("tcp") == "ws" {
                    parts.push("obfs=ws".into());
                    if let Some(wo) = &p.ws_opts {
                        if let Some(path) = wo.get("path").and_then(|v| v.as_str()) {
                            parts.push(format!("obfs-uri={path}"));
                        }
                        if let Some(host) = wo
                            .get("headers")
                            .and_then(|h| h.get("Host"))
                            .and_then(|v| v.as_str())
                        {
                            parts.push(format!("obfs-host={host}"));
                        }
                    }
                }
                if p.tls.unwrap_or(false) {
                    parts.push("tls13=true".into());
                    if let Some(sni) = &p.servername {
                        parts.push(format!("tls-host={sni}"));
                    }
                }
                parts.push(format!("tag={name}"));
                lines.push(parts.join(", "));
            }
            "vless" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut parts = vec![
                    format!("vless={}:{}", server, p.port),
                    "method=none".into(),
                    format!("password={}", uuid),
                ];
                if p.tls.unwrap_or(false) {
                    parts.push("tls13=true".into());
                    if let Some(sni) = &p.servername {
                        parts.push(format!("tls-host={sni}"));
                    }
                }
                parts.push(format!("tag={name}"));
                lines.push(parts.join(", "));
            }
            "trojan" => {
                let pass = p.password.as_deref().unwrap_or_default();
                let sni = p.servername.as_deref().unwrap_or(&p.server);
                lines.push(format!(
                    "trojan={}:{}, password={}, over-tls=true, tls-host={}, tag={}",
                    server, p.port, pass, sni, name
                ));
            }
            "hysteria2" | "hy2" => {
                let pass = p
                    .auth
                    .as_deref()
                    .or(p.password.as_deref())
                    .unwrap_or_default();
                let sni = p.servername.as_deref().unwrap_or(&p.server);
                lines.push(format!(
                    "hysteria2={}:{}, password={}, tls-host={}, tag={}",
                    server, p.port, pass, sni, name
                ));
            }
            _ => {}
        }
    }

    lines.push("".into());
    lines.push("[policy]".into());
    if !proxy_names.is_empty() {
        lines.push(format!("static=🚀 节点选择, direct, ⚡ 自动优选, {}, img-url=https://raw.githubusercontent.com/Koolson/Qure/master/IconSet/Color/Rocket.png", proxy_names.join(", ")));
        lines.push(format!("url-latency-benchmark=⚡ 自动优选, {}, check-interval=300, tolerance=50, img-url=https://raw.githubusercontent.com/Koolson/Qure/master/IconSet/Color/Auto.png", proxy_names.join(", ")));
    } else {
        lines.push("static=🚀 节点选择, direct".into());
    }

    lines.push("".into());
    lines.push("[filter_local]".into());
    lines.push("geoip, cn, direct".into());
    lines.push("final, 🚀 节点选择".into());

    lines.join("\n")
}

fn singbox_tls(proxy: &ProxyNode, enabled_by_default: bool) -> Option<serde_json::Value> {
    let enabled = proxy.tls.unwrap_or(enabled_by_default) || proxy.reality_opts.is_some();
    if !enabled {
        return None;
    }

    let mut tls = serde_json::Map::new();
    tls.insert("enabled".into(), serde_json::Value::Bool(true));
    if let Some(server_name) = proxy.servername.as_ref().or(proxy.sni.as_ref()) {
        tls.insert(
            "server_name".into(),
            serde_json::Value::String(server_name.clone()),
        );
    }
    if proxy.skip_cert_verify.unwrap_or(false) || proxy.insecure.unwrap_or(false) {
        tls.insert("insecure".into(), serde_json::Value::Bool(true));
    }
    if let Some(alpn) = &proxy.alpn {
        tls.insert("alpn".into(), serde_json::json!(alpn));
    }
    if let Some(fingerprint) = &proxy.client_fingerprint {
        tls.insert(
            "utls".into(),
            serde_json::json!({ "enabled": true, "fingerprint": fingerprint }),
        );
    }
    if let Some(options) = &proxy.reality_opts {
        let mut reality = serde_json::Map::new();
        reality.insert("enabled".into(), serde_json::Value::Bool(true));
        if let Some(key) = options
            .get("public-key")
            .or_else(|| options.get("public_key"))
            .and_then(|value| value.as_str())
        {
            reality.insert("public_key".into(), serde_json::json!(key));
        }
        if let Some(id) = options
            .get("short-id")
            .or_else(|| options.get("short_id"))
            .and_then(|value| value.as_str())
        {
            reality.insert("short_id".into(), serde_json::json!(id));
        }
        tls.insert("reality".into(), serde_json::Value::Object(reality));
    }
    Some(serde_json::Value::Object(tls))
}

pub fn convert_to_singbox_json(proxies: &[ProxyNode]) -> String {
    let mut outbounds = Vec::new();
    let mut node_tags = Vec::new();
    let mut auto_test_tags = Vec::new();

    for p in proxies {
        if !modern_node_supported(p, true) {
            continue;
        }
        let ntype = p.node_type.to_lowercase();
        let mut map = serde_json::Map::new();
        map.insert("tag".into(), serde_json::Value::String(p.name.clone()));
        map.insert("server".into(), serde_json::Value::String(p.server.clone()));
        map.insert("server_port".into(), serde_json::json!(p.port));

        match ntype.as_str() {
            "vless" => {
                map.insert("type".into(), serde_json::Value::String("vless".into()));
                if let Some(uuid) = &p.uuid {
                    map.insert("uuid".into(), serde_json::Value::String(uuid.clone()));
                }
                if let Some(flow) = &p.flow {
                    map.insert("flow".into(), serde_json::Value::String(flow.clone()));
                }
                if let Some(tls) = singbox_tls(p, false) {
                    map.insert("tls".into(), tls);
                }
            }
            "trojan" => {
                map.insert("type".into(), serde_json::Value::String("trojan".into()));
                if let Some(pass) = &p.password {
                    map.insert("password".into(), serde_json::Value::String(pass.clone()));
                }
                if let Some(tls) = singbox_tls(p, true) {
                    map.insert("tls".into(), tls);
                }
            }
            "vmess" => {
                map.insert("type".into(), serde_json::Value::String("vmess".into()));
                if let Some(uuid) = &p.uuid {
                    map.insert("uuid".into(), serde_json::Value::String(uuid.clone()));
                }
                map.insert(
                    "security".into(),
                    serde_json::Value::String(p.cipher.clone().unwrap_or("auto".into())),
                );
                if let Some(tls) = singbox_tls(p, false) {
                    map.insert("tls".into(), tls);
                }
            }
            "ss" | "shadowsocks" => {
                map.insert(
                    "type".into(),
                    serde_json::Value::String("shadowsocks".into()),
                );
                map.insert(
                    "method".into(),
                    serde_json::Value::String(p.cipher.clone().unwrap_or("aes-128-gcm".into())),
                );
                map.insert(
                    "password".into(),
                    serde_json::Value::String(p.password.clone().unwrap_or("0".into())),
                );
                if let Some(plugin) = p.extra.get("plugin").and_then(|value| value.as_str()) {
                    map.insert("plugin".into(), serde_json::json!(plugin));
                }
                if let Some(options) = p.extra.get("plugin-opts") {
                    let options = if let Some(options) = options.as_object() {
                        options
                            .iter()
                            .map(|(key, value)| match value.as_str() {
                                Some(value) => format!("{key}={value}"),
                                None => key.clone(),
                            })
                            .collect::<Vec<_>>()
                            .join(";")
                    } else {
                        options.as_str().unwrap_or_default().to_string()
                    };
                    if !options.is_empty() {
                        map.insert("plugin_opts".into(), serde_json::json!(options));
                    }
                }
            }
            "hysteria2" | "hy2" => {
                map.insert("type".into(), serde_json::Value::String("hysteria2".into()));
                if let Some(pass) = p.auth.as_ref().or(p.password.as_ref()) {
                    map.insert("password".into(), serde_json::Value::String(pass.clone()));
                }
                if let Some(ports) = p.extra.get("ports").and_then(|value| value.as_str()) {
                    let ports = ports
                        .split(',')
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        .map(|value| value.replace('-', ":"))
                        .collect::<Vec<_>>();
                    if !ports.is_empty() {
                        map.remove("server_port");
                        map.insert("server_ports".into(), serde_json::json!(ports));
                    }
                }
                if let Some(interval) = p.extra.get("hop-interval").and_then(|value| value.as_str())
                {
                    map.insert("hop_interval".into(), serde_json::json!(interval));
                }
                for (source, target) in [("up", "up_mbps"), ("down", "down_mbps")] {
                    if let Some(value) = p.extra.get(source).and_then(|value| {
                        value
                            .as_u64()
                            .or_else(|| value.as_str()?.trim().parse::<u64>().ok())
                    }) {
                        map.insert(target.into(), serde_json::json!(value));
                    }
                }
                if let Some(obfs_type) = p.extra.get("obfs").and_then(|value| value.as_str()) {
                    let password = p
                        .extra
                        .get("obfs-password")
                        .and_then(|value| value.as_str())
                        .unwrap_or_default();
                    map.insert(
                        "obfs".into(),
                        serde_json::json!({ "type": obfs_type, "password": password }),
                    );
                }
                if let Some(tls) = singbox_tls(p, true) {
                    map.insert("tls".into(), tls);
                }
            }
            "tuic" => {
                map.insert("type".into(), serde_json::Value::String("tuic".into()));
                if let Some(uuid) = &p.uuid {
                    map.insert("uuid".into(), serde_json::Value::String(uuid.clone()));
                }
                if let Some(password) = &p.password {
                    map.insert(
                        "password".into(),
                        serde_json::Value::String(password.clone()),
                    );
                }
                if let Some(tls) = singbox_tls(p, true) {
                    map.insert("tls".into(), tls);
                }
                for (source, target) in [
                    ("congestion-controller", "congestion_control"),
                    ("udp-relay-mode", "udp_relay_mode"),
                    ("heartbeat-interval", "heartbeat"),
                    ("reduce-rtt", "zero_rtt_handshake"),
                    ("udp-over-stream", "udp_over_stream"),
                ] {
                    if let Some(value) = p.extra.get(source) {
                        map.insert(target.into(), value.clone());
                    }
                }
            }
            _ => continue,
        }

        match p.network.as_deref().unwrap_or("tcp") {
            "ws" => {
                let mut transport = serde_json::Map::new();
                transport.insert("type".into(), serde_json::Value::String("ws".into()));
                if let Some(options) = &p.ws_opts {
                    if let Some(path) = options.get("path") {
                        transport.insert("path".into(), path.clone());
                    }
                    if let Some(headers) = options.get("headers") {
                        transport.insert("headers".into(), headers.clone());
                    }
                }
                map.insert("transport".into(), serde_json::Value::Object(transport));
            }
            "grpc" => {
                let mut transport = serde_json::Map::new();
                transport.insert("type".into(), serde_json::Value::String("grpc".into()));
                if let Some(service_name) = p
                    .grpc_opts
                    .as_ref()
                    .and_then(|options| options.get("grpc-service-name"))
                {
                    transport.insert("service_name".into(), service_name.clone());
                }
                map.insert("transport".into(), serde_json::Value::Object(transport));
            }
            _ => {}
        }

        node_tags.push(p.name.clone());
        if !p.name.starts_with("📊") && !p.name.starts_with("⏰") && p.server != "127.0.0.1" {
            auto_test_tags.push(p.name.clone());
        }
        outbounds.push(serde_json::Value::Object(map));
    }

    // Selector outbound
    let mut selector_outbounds = vec!["⚡ 自动优选".to_string()];
    selector_outbounds.extend(node_tags);
    selector_outbounds.push("direct".to_string());
    selector_outbounds.dedup();

    let mut final_outbounds = vec![
        serde_json::json!({
            "type": "selector",
            "tag": "🚀 节点选择",
            "outbounds": selector_outbounds,
            "default": "⚡ 自动优选"
        }),
        serde_json::json!({
            "type": "urltest",
            "tag": "⚡ 自动优选",
            "outbounds": if auto_test_tags.is_empty() { vec!["direct".to_string()] } else { auto_test_tags },
            "url": "http://www.gstatic.com/generate_204",
            "interval": "300s",
            "tolerance": 50
        }),
    ];

    final_outbounds.extend(outbounds);
    final_outbounds.push(serde_json::json!({ "type": "direct", "tag": "direct" }));

    let config = serde_json::json!({
        "$schema": "https://sing-box.sagernet.org/schema.json",
        "dns": {
            "servers": [
                {
                    "type": "https",
                    "tag": "dns-remote",
                    "server": "1.1.1.1",
                    "server_port": 443,
                    "path": "/dns-query",
                    "tls": { "enabled": true, "server_name": "cloudflare-dns.com" },
                    "detour": "🚀 节点选择"
                },
                { "type": "udp", "tag": "dns-direct", "server": "223.5.5.5", "server_port": 53 }
            ],
            "rules": [
                { "domain_suffix": [".cn"], "action": "route", "server": "dns-direct" }
            ],
            "final": "dns-remote",
            "strategy": "prefer_ipv4"
        },
        "outbounds": final_outbounds,
        "route": {
            "rules": [
                { "protocol": "dns", "action": "hijack-dns" },
                { "ip_is_private": true, "action": "route", "outbound": "direct" },
                { "domain_suffix": [".cn"], "action": "route", "outbound": "direct" }
            ],
            "auto_detect_interface": true,
            "default_domain_resolver": "dns-direct",
            "final": "🚀 节点选择"
        }
    });

    serde_json::to_string_pretty(&config).unwrap_or_default()
}

pub fn detect_client_target(ua: &str) -> &'static str {
    let u = ua.to_lowercase();
    if u.contains("sing-box")
        || u.contains("singbox")
        || u.contains("sfa")
        || u.contains("sfi")
        || u.contains("sfm")
    {
        "singbox"
    } else if u.contains("surge") {
        "surge"
    } else if u.contains("quantumult") || u.contains("quanx") {
        "quanx"
    } else if u.contains("shadowrocket")
        || u.contains("v2rayn")
        || u.contains("v2rayng")
        || u.contains("nekobox")
        || u.contains("karing")
    {
        "base64"
    } else {
        "clash"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires SUBHUB_SING_BOX_BIN; CI executes this test explicitly"]
    fn external_client_validation_sing_box() {
        let binary = std::env::var("SUBHUB_SING_BOX_BIN")
            .expect("SUBHUB_SING_BOX_BIN must point to the pinned Sing-Box binary");
        let node = ProxyNode {
            name: "US-Node".into(),
            node_type: "ss".into(),
            server: "1.1.1.1".into(),
            port: 8388,
            cipher: Some("aes-256-gcm".into()),
            password: Some("secret".into()),
            ..Default::default()
        };
        let path = std::env::temp_dir().join(format!(
            "subhub-sing-box-validation-{}.json",
            std::process::id()
        ));
        std::fs::write(&path, convert_to_singbox_json(&[node]))
            .expect("write Sing-Box configuration");
        let output = std::process::Command::new(binary)
            .args(["check", "-c"])
            .arg(&path)
            .output()
            .expect("execute Sing-Box validator");
        let _ = std::fs::remove_file(path);
        assert!(
            output.status.success(),
            "Sing-Box validation failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn test_format_converters_multi_platform() {
        let node = ProxyNode {
            name: "US-Node".into(),
            node_type: "vless".into(),
            server: "1.2.3.4".into(),
            port: 443,
            uuid: Some("uuid-1234".into()),
            tls: Some(true),
            servername: Some("example.com".into()),
            client_fingerprint: Some("chrome".into()),
            reality_opts: Some(serde_json::json!({
                "public-key": "pbk123",
                "short-id": "sid123"
            })),
            ..Default::default()
        };

        let list = vec![node];

        // 1. Sing-box JSON test
        let sb_json = convert_to_singbox_json(&list);
        assert!(sb_json.contains("\"type\": \"vless\""));
        assert!(sb_json.contains("\"server_name\": \"example.com\""));
        assert!(sb_json.contains("\"public_key\": \"pbk123\""));
        assert!(sb_json.contains("\"tag\": \"🚀 节点选择\""));
        assert!(sb_json.contains("\"tag\": \"⚡ 自动优选\""));
        assert!(sb_json.contains("\"action\": \"hijack-dns\""));
        assert!(!sb_json.contains("\"version\": 1"));
        assert!(!sb_json.contains("\"type\": \"block\""));
        assert!(!sb_json.contains("\"geosite\""));

        // 2. Base64 test
        let b64 = convert_to_base64(&list);
        assert!(!b64.is_empty());
        let decoded = String::from_utf8(
            base64::engine::general_purpose::STANDARD
                .decode(b64)
                .unwrap(),
        )
        .unwrap();
        assert!(decoded.starts_with("vless://"));
        assert!(decoded.contains("security=reality"));

        // 3. User-Agent detection test
        assert_eq!(
            detect_client_target(
                "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) ClashMi/1.0"
            ),
            "clash"
        );
        assert_eq!(
            detect_client_target("ClashVerge/1.5.0 Windows NT 10.0"),
            "clash"
        );
        assert_eq!(detect_client_target("SFA/1.8.0 (Android 14)"), "singbox");
        assert_eq!(detect_client_target("Surge/5.0 (macOS 14.0)"), "surge");
        assert_eq!(
            detect_client_target("Shadowrocket/2.2.0 (iOS 17.0)"),
            "base64"
        );

        // 4. Clash full YAML test
        let clash_yaml = build_clash_yaml_from_nodes(&list, true);
        assert!(clash_yaml.contains("mixed-port: 7890"));
        assert!(clash_yaml.contains("🚀 节点选择"));
        assert!(clash_yaml.contains("US-Node"));

        // 5. Clash Proxies only test
        let proxies_yaml = convert_to_clash_proxies_only(&list);
        assert!(proxies_yaml.starts_with("proxies:"));
        assert!(proxies_yaml.contains("US-Node"));

        // 6. Surge conf test
        let surge_conf = convert_to_surge_conf(&list);
        assert!(surge_conf.contains("[Proxy]"));
        assert!(!surge_conf.contains("US-Node"));

        // 7. Loon conf test
        let loon_conf = convert_to_loon_conf(&list);
        assert!(loon_conf.contains("[Proxy]"));
        assert!(!loon_conf.contains("US-Node"));

        // 8. Quantumult X test
        let qx_conf = convert_to_quanx_conf(&list);
        assert!(qx_conf.contains("[server_local]"));
        assert!(!qx_conf.contains("US-Node"));

        // 9. Raw links test
        let raw = convert_to_raw_links(&list);
        assert!(raw.starts_with("vless://"));
    }

    #[test]
    fn raw_uri_round_trip_preserves_ipv6_and_shadowsocks_plugin() {
        let node = ProxyNode {
            name: "IPv6 SS".into(),
            node_type: "ss".into(),
            server: "2606:4700:4700::1111".into(),
            port: 8388,
            cipher: Some("aes-256-gcm".into()),
            password: Some("secret".into()),
            extra: std::collections::HashMap::from([
                ("plugin".into(), serde_json::json!("v2ray-plugin")),
                (
                    "plugin-opts".into(),
                    serde_json::json!({ "mode": "websocket", "host": "cdn.example" }),
                ),
            ]),
            ..Default::default()
        };

        let uri = proxy_to_uri(&node).unwrap();
        assert!(uri.contains("@[2606:4700:4700::1111]:8388"));
        let parsed = crate::engine::protocol_parser::parse_node_link(&uri, "").unwrap();
        assert_eq!(parsed.server, "2606:4700:4700::1111");
        assert_eq!(
            parsed.extra.get("plugin").and_then(|value| value.as_str()),
            Some("v2ray-plugin")
        );
        assert!(!node_supported_by_target(&node, "quanx"));
        assert!(!convert_to_quanx_conf(std::slice::from_ref(&node)).contains("IPv6 SS"));
    }

    #[test]
    fn raw_uri_round_trip_preserves_vless_and_hysteria2_options() {
        let vless = ProxyNode {
            name: "VLESS Reality".into(),
            node_type: "vless".into(),
            server: "1.1.1.1".into(),
            port: 443,
            uuid: Some("123e4567-e89b-12d3-a456-426614174000".into()),
            network: Some("grpc".into()),
            tls: Some(true),
            sni: Some("edge.example.net".into()),
            alpn: Some(vec!["h2".into(), "http/1.1".into()]),
            skip_cert_verify: Some(true),
            flow: Some("xtls-rprx-vision".into()),
            client_fingerprint: Some("chrome".into()),
            grpc_opts: Some(serde_json::json!({ "grpc-service-name": "edge" })),
            reality_opts: Some(serde_json::json!({
                "public-key": "public-key",
                "short-id": "01234567"
            })),
            ..Default::default()
        };
        let parsed = crate::engine::protocol_parser::parse_node_link(
            &proxy_to_uri(&vless).expect("supported VLESS URI"),
            "",
        )
        .expect("parse VLESS URI");
        assert_eq!(parsed.flow.as_deref(), Some("xtls-rprx-vision"));
        assert_eq!(parsed.alpn, Some(vec!["h2".into(), "http/1.1".into()]));
        assert_eq!(parsed.skip_cert_verify, Some(true));
        assert_eq!(parsed.sni.as_deref(), Some("edge.example.net"));

        let hysteria2 = ProxyNode {
            name: "Hy2".into(),
            node_type: "hysteria2".into(),
            server: "1.0.0.1".into(),
            port: 443,
            auth: Some("secret".into()),
            extra: std::collections::HashMap::from([
                ("up".into(), serde_json::json!(100)),
                ("down".into(), serde_json::json!(200)),
                ("obfs".into(), serde_json::json!("salamander")),
                ("obfs-password".into(), serde_json::json!("obfs-secret")),
            ]),
            ..Default::default()
        };
        let parsed = crate::engine::protocol_parser::parse_node_link(
            &proxy_to_uri(&hysteria2).expect("supported Hysteria2 URI"),
            "",
        )
        .expect("parse Hysteria2 URI");
        assert_eq!(parsed.extra.get("up"), Some(&serde_json::json!("100")));
        assert_eq!(
            parsed.extra.get("obfs-password"),
            Some(&serde_json::json!("obfs-secret"))
        );
    }

    #[test]
    fn raw_and_singbox_reject_unrepresentable_or_incomplete_nodes() {
        let mut node = ProxyNode {
            name: "VLESS".into(),
            node_type: "vless".into(),
            server: "1.1.1.1".into(),
            port: 443,
            uuid: Some("123e4567-e89b-12d3-a456-426614174000".into()),
            ..Default::default()
        };
        node.extra
            .insert("packet-encoding".into(), serde_json::json!("xudp"));
        assert!(!node_supported_by_target(&node, "raw"));
        assert!(!node_supported_by_target(&node, "singbox"));
        assert!(proxy_to_uri(&node).is_none());

        node.extra.clear();
        node.uuid = None;
        assert!(!node_supported_by_target(&node, "clash"));
        assert!(proxy_to_uri(&node).is_none());

        node.node_type = "hysteria2".into();
        node.auth = Some("secret".into());
        node.extra
            .insert("ports".into(), serde_json::json!("30000:20000"));
        assert!(!node_supported_by_target(&node, "raw"));
        assert!(!node_supported_by_target(&node, "singbox"));
    }

    #[test]
    fn legacy_configs_do_not_reference_unsupported_nodes() {
        let tuic = ProxyNode {
            name: "TUIC only".into(),
            node_type: "tuic".into(),
            server: "1.1.1.1".into(),
            port: 443,
            uuid: Some("5935302c-3d1c-4063-9b90-8b66fbb6d71d".into()),
            password: Some("secret".into()),
            ..Default::default()
        };

        for config in [
            convert_to_surge_conf(std::slice::from_ref(&tuic)),
            convert_to_loon_conf(std::slice::from_ref(&tuic)),
            convert_to_quanx_conf(std::slice::from_ref(&tuic)),
        ] {
            assert!(!config.contains("TUIC only"));
            assert!(config.contains("DIRECT") || config.contains("direct"));
        }
        assert!(!node_supported_by_target(&tuic, "surge"));
        assert!(node_supported_by_target(&tuic, "singbox"));

        let mut first = ProxyNode {
            name: "US,Primary=Node".into(),
            node_type: "ss".into(),
            server: "1.1.1.1".into(),
            port: 8388,
            cipher: Some("aes-256-gcm".into()),
            password: Some("secret".into()),
            ..Default::default()
        };
        let second = first.clone();
        first.name = "US Primary Node".into();
        let surge = convert_to_surge_conf(&[first, second]);
        assert!(surge.contains("US Primary Node = ss"));
        assert!(surge.contains("US Primary Node (2) = ss"));
    }

    #[test]
    fn legacy_export_escapes_or_rejects_ambiguous_values() {
        let node = ProxyNode {
            name: "Special password".into(),
            node_type: "ss".into(),
            server: "1.1.1.1".into(),
            port: 8388,
            cipher: Some("aes-256-gcm".into()),
            password: Some("pa,ss\"\\word".into()),
            ..Default::default()
        };

        assert_eq!(legacy_quoted("pa,ss\"\\word"), r#""pa,ss\"\\word""#);
        assert!(convert_to_surge_conf(std::slice::from_ref(&node))
            .contains(r#"password="pa,ss\"\\word""#));
        assert!(convert_to_loon_conf(std::slice::from_ref(&node))
            .contains(r#",aes-256-gcm,"pa,ss\"\\word",fast-open=false"#));
        assert!(node_supported_by_target(&node, "surge"));
        assert!(node_supported_by_target(&node, "loon"));
        assert!(!node_supported_by_target(&node, "quanx"));
        assert!(!convert_to_quanx_conf(std::slice::from_ref(&node)).contains("Special password"));

        let mut injected = node;
        injected.password = Some("first\nsecond".into());
        assert!(!node_supported_by_target(&injected, "surge"));
    }
}
