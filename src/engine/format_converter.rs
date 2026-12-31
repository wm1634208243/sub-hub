use crate::engine::renamer::{detect_node_primary_region, OTHER_REGION, REGION_FLAGS};
use crate::models::ProxyNode;
use base64::Engine;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use std::collections::{HashMap, HashSet};

fn is_virtual_info_node(proxy: &ProxyNode) -> bool {
    proxy.name.starts_with('📊')
        || proxy.name.starts_with('📅')
        || proxy.name.starts_with('⏰')
        || proxy.server == "127.0.0.1"
        || proxy.server == "198.18.0.1"
}

/// Region url-test groups aligned with Clash aggregator naming (`🇭🇰 香港 · 自动切换`).
fn collect_region_auto_groups(proxies: &[ProxyNode]) -> Vec<(String, Vec<String>)> {
    let mut groups = Vec::new();
    let mut matched_names = HashSet::new();
    for reg in REGION_FLAGS {
        let matched: Vec<String> = proxies
            .iter()
            .filter(|p| !is_virtual_info_node(p))
            .filter(|p| {
                detect_node_primary_region(&p.name, &p.server, p.default_region.as_deref(), None)
                    .is_some_and(|info| info.code == reg.code)
            })
            .map(|p| p.name.clone())
            .collect();
        if !matched.is_empty() {
            for name in &matched {
                matched_names.insert(name.clone());
            }
            groups.push((format!("{} {} · 自动切换", reg.flag, reg.name), matched));
        }
    }
    let unmatched: Vec<String> = proxies
        .iter()
        .filter(|p| !is_virtual_info_node(p))
        .map(|p| p.name.clone())
        .filter(|name| !matched_names.contains(name))
        .collect();
    if !unmatched.is_empty() {
        groups.push((
            format!("{} {} · 自动切换", OTHER_REGION.flag, OTHER_REGION.name),
            unmatched,
        ));
    }
    groups
}

fn real_proxy_names(proxies: &[ProxyNode]) -> Vec<String> {
    proxies
        .iter()
        .filter(|p| !is_virtual_info_node(p))
        .map(|p| p.name.clone())
        .collect()
}

pub fn build_clash_yaml_from_nodes(
    nodes: &[ProxyNode],
    enable_udp: bool,
    _template: &str,
) -> String {
    let mut cleaned_proxies = Vec::new();
    let mut node_names = Vec::new();
    let mut auto_test_names = Vec::new();

    for p in nodes {
        node_names.push(p.name.clone());
        if !p.name.starts_with("📊") && !p.name.starts_with("⏰") && p.server != "127.0.0.1" {
            auto_test_names.push(p.name.clone());
        }
        if let Ok(val) = serde_json::to_value(p) {
            if let serde_json::Value::Object(mut map) = val {
                map.remove("extra");
                if enable_udp {
                    map.insert("udp".into(), serde_json::json!(true));
                }
                cleaned_proxies.push(serde_json::Value::Object(map));
            }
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
        "GEOSITE,category-ads-all,REJECT",
        "AND,((NETWORK,udp),(DST-PORT,443),(GEOSITE,cn)),DIRECT",
        "AND,((NETWORK,udp),(DST-PORT,443),(GEOIP,CN,no-resolve)),DIRECT",
        "AND,((NETWORK,udp),(DST-PORT,443)),REJECT",
        "GEOSITE,category-ai-!cn,🤖 AI 专线",
        "GEOSITE,youtube,🎬 国际流媒体",
        "GEOSITE,netflix,🎬 国际流媒体",
        "GEOSITE,disney,🎬 国际流媒体",
        "GEOSITE,spotify,🎬 国际流媒体",
        "GEOSITE,private,DIRECT",
        "GEOSITE,cn,DIRECT",
        "GEOSITE,geolocation-!cn,🚀 节点选择",
        "GEOIP,LAN,DIRECT,no-resolve",
        "GEOIP,CN,DIRECT,no-resolve",
        "MATCH,🐟 漏网之鱼"
    ]);

    let clash_obj = serde_json::json!({
        "mixed-port": 7890,
        "allow-lan": true,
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

const URI_COMPONENT: &percent_encoding::AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

fn format_uri_host(server: &str) -> String {
    let trimmed = server.trim();
    if trimmed.contains(':') && !(trimmed.starts_with('[') && trimmed.ends_with(']')) {
        format!("[{trimmed}]")
    } else {
        trimmed.to_string()
    }
}

fn is_domain_host(server: &str) -> bool {
    let host = server.trim().trim_start_matches('[').trim_end_matches(']');
    !host.is_empty() && host.parse::<std::net::IpAddr>().is_err()
}

fn extra_str_or_num(extra: &HashMap<String, serde_json::Value>, keys: &[&str]) -> Option<String> {
    for &key in keys {
        if let Some(val) = extra.get(key) {
            match val {
                serde_json::Value::String(s) => {
                    let trimmed = s.trim();
                    if !trimmed.is_empty() {
                        return Some(trimmed.to_string());
                    }
                }
                serde_json::Value::Number(n) => return Some(n.to_string()),
                _ => {}
            }
        }
    }
    None
}

fn parse_bandwidth_mbps(val: &serde_json::Value) -> Option<u64> {
    match val {
        serde_json::Value::Number(n) => n
            .as_u64()
            .or_else(|| n.as_f64().filter(|f| *f > 0.0).map(|f| f.round() as u64))
            .filter(|&v| v > 0),
        serde_json::Value::String(s) => {
            let lower = s.trim().to_ascii_lowercase().replace(' ', "");
            if lower.is_empty() {
                return None;
            }
            let (num_str, multiplier_gb, is_kb) = if let Some(prefix) = lower
                .strip_suffix("gbps")
                .or_else(|| lower.strip_suffix('g'))
            {
                (prefix, true, false)
            } else if let Some(prefix) = lower
                .strip_suffix("kbps")
                .or_else(|| lower.strip_suffix('k'))
            {
                (prefix, false, true)
            } else if let Some(prefix) = lower
                .strip_suffix("mbps")
                .or_else(|| lower.strip_suffix('m'))
            {
                (prefix, false, false)
            } else {
                (lower.as_str(), false, false)
            };
            let parsed = num_str.trim().parse::<f64>().ok()?;
            if parsed <= 0.0 {
                return None;
            }
            let mbps = if multiplier_gb {
                (parsed * 1000.0).round() as u64
            } else if is_kb {
                (parsed / 1000.0).round() as u64
            } else {
                parsed.round() as u64
            };
            (mbps > 0).then_some(mbps)
        }
        _ => None,
    }
}

fn is_sha256_hex_pin(s: &str) -> bool {
    let cleaned: String = s.chars().filter(|&c| c != ':' && c != '-').collect();
    cleaned.len() == 64 && cleaned.chars().all(|c| c.is_ascii_hexdigit())
}

fn extract_cert_pin_sha256(extra: &HashMap<String, serde_json::Value>) -> Option<String> {
    if let Some(pin) = extra_str_or_num(
        extra,
        &[
            "pinSHA256",
            "pin-sha256",
            "hpkp",
            "tls-fingerprint",
            "server-cert-fingerprint",
        ],
    ) {
        return Some(pin);
    }
    extra
        .get("fingerprint")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| is_sha256_hex_pin(s))
        .map(str::to_string)
}

fn extract_hysteria2_sni(proxy: &ProxyNode) -> Option<String> {
    let explicit = proxy
        .servername
        .as_deref()
        .or(proxy.sni.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| extra_str_or_num(&proxy.extra, &["peer", "sni", "servername"]));
    if let Some(sni) = explicit {
        return (!sni.eq_ignore_ascii_case("off")).then_some(sni);
    }
    is_domain_host(&proxy.server).then(|| {
        proxy
            .server
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .to_string()
    })
}

fn extract_hysteria2_alpn(proxy: &ProxyNode) -> Vec<String> {
    if let Some(alpn) = &proxy.alpn {
        let list: Vec<String> = alpn
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        if !list.is_empty() {
            return list;
        }
    }
    if let Some(val) = proxy.extra.get("alpn") {
        if let Some(arr) = val.as_array() {
            return arr
                .iter()
                .filter_map(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
        }
        if let Some(s) = val.as_str() {
            return s
                .split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(str::to_string)
                .collect();
        }
    }
    Vec::new()
}

fn extra_bool_true(extra: &HashMap<String, serde_json::Value>, keys: &[&str]) -> bool {
    keys.iter().any(|&key| match extra.get(key) {
        Some(serde_json::Value::Bool(b)) => *b,
        Some(serde_json::Value::Number(n)) => n.as_u64() == Some(1),
        Some(serde_json::Value::String(s)) => {
            let trimmed = s.trim();
            trimmed == "1" || trimmed.eq_ignore_ascii_case("true")
        }
        _ => false,
    })
}

fn extract_hysteria2_ports(extra: &HashMap<String, serde_json::Value>) -> Option<String> {
    extra_str_or_num(extra, &["ports", "mport"])
        .map(|s| {
            s.replace(';', ",")
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
        })
        .filter(|s| !s.is_empty())
}

fn extract_hysteria2_hop_interval(extra: &HashMap<String, serde_json::Value>) -> Option<u64> {
    for &key in &["hop-interval", "hop_interval", "keepalive"] {
        if let Some(val) = extra.get(key) {
            let secs = val
                .as_u64()
                .or_else(|| {
                    val.as_str().and_then(|s| {
                        let trimmed = s.trim();
                        trimmed
                            .strip_suffix(['s', 'S'])
                            .unwrap_or(trimmed)
                            .parse::<u64>()
                            .ok()
                    })
                })
                .filter(|&n| n > 0);
            if secs.is_some() {
                return secs;
            }
        }
    }
    None
}

fn extract_hysteria2_obfs(
    extra: &HashMap<String, serde_json::Value>,
) -> (Option<String>, Option<String>) {
    let raw_obfs = extra_str_or_num(extra, &["obfs"]);
    let explicit_none = raw_obfs
        .as_deref()
        .is_some_and(|s| s.eq_ignore_ascii_case("none"));
    let obfs = raw_obfs.filter(|s| !s.eq_ignore_ascii_case("none"));
    let obfs_pw = if explicit_none {
        None
    } else {
        extra_str_or_num(
            extra,
            &["obfs-password", "obfs_password", "obfsParam", "obfs-param"],
        )
    };
    let obfs = if obfs.is_none() && obfs_pw.is_some() {
        Some("salamander".to_string())
    } else {
        obfs
    };
    (obfs, obfs_pw)
}

pub fn proxy_to_uri(proxy: &ProxyNode) -> Option<String> {
    let tag = utf8_percent_encode(&proxy.name, NON_ALPHANUMERIC).to_string();
    let host = format_uri_host(&proxy.server);

    match proxy.node_type.to_lowercase().as_str() {
        "vless" => {
            let uuid = proxy.uuid.as_deref().unwrap_or_default();
            let mut params = Vec::new();
            params.push(format!(
                "encryption={}",
                proxy.cipher.as_deref().unwrap_or("none")
            ));

            let net = proxy.network.as_deref().unwrap_or("tcp");
            params.push(format!("type={net}"));
            if let Some(flow) = proxy
                .flow
                .as_deref()
                .or_else(|| proxy.extra.get("flow").and_then(|v| v.as_str()))
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                params.push(format!("flow={flow}"));
            }

            let sni = proxy
                .servername
                .as_deref()
                .or(proxy.sni.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let fp = proxy
                .client_fingerprint
                .as_deref()
                .or_else(|| proxy.extra.get("fingerprint").and_then(|v| v.as_str()))
                .map(str::trim)
                .filter(|s| !s.is_empty());

            if let Some(ro) = &proxy.reality_opts {
                params.push("security=reality".into());
                if let Some(pbk) = ro
                    .get("public-key")
                    .or_else(|| ro.get("public_key"))
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    params.push(format!("pbk={pbk}"));
                }
                if let Some(sid) = ro
                    .get("short-id")
                    .or_else(|| ro.get("short_id"))
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    params.push(format!("sid={sid}"));
                }
                if let Some(sni) = sni {
                    params.push(format!("sni={sni}"));
                }
                if let Some(fp) = fp {
                    params.push(format!("fp={fp}"));
                }
            } else if proxy.tls.unwrap_or(false) {
                params.push("security=tls".into());
                if let Some(sni) = sni {
                    params.push(format!("sni={sni}"));
                }
                if let Some(fp) = fp {
                    params.push(format!("fp={fp}"));
                }
                if proxy.skip_cert_verify.unwrap_or(false) {
                    params.push("allowInsecure=1".into());
                }
            }

            if net == "ws" {
                if let Some(wo) = &proxy.ws_opts {
                    if let Some(path) = wo.get("path").and_then(|v| v.as_str()) {
                        params.push(format!(
                            "path={}",
                            utf8_percent_encode(path, NON_ALPHANUMERIC)
                        ));
                    }
                    if let Some(host) = wo
                        .get("headers")
                        .and_then(|h| h.get("Host"))
                        .and_then(|v| v.as_str())
                    {
                        params.push(format!("host={host}"));
                    }
                }
            } else if net == "grpc" {
                if let Some(go) = &proxy.grpc_opts {
                    if let Some(service_name) = go.get("grpc-service-name").and_then(|v| v.as_str())
                    {
                        params.push(format!("serviceName={service_name}"));
                        params.push("mode=gun".into());
                    }
                }
            }

            Some(format!(
                "vless://{}@{}:{}?{}#{}",
                uuid,
                host,
                proxy.port,
                params.join("&"),
                tag
            ))
        }

        "vmess" => {
            let mut map = serde_json::Map::new();
            map.insert("v".into(), serde_json::Value::String("2".into()));
            map.insert("ps".into(), serde_json::Value::String(proxy.name.clone()));
            map.insert(
                "add".into(),
                serde_json::Value::String(proxy.server.clone()),
            );
            map.insert("port".into(), serde_json::json!(proxy.port));
            map.insert(
                "id".into(),
                serde_json::Value::String(proxy.uuid.clone().unwrap_or_default()),
            );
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

            let host = proxy
                .ws_opts
                .as_ref()
                .and_then(|w| w.get("headers"))
                .and_then(|h| h.get("Host"))
                .and_then(|v| v.as_str())
                .or(proxy.servername.as_deref())
                .unwrap_or_default();
            map.insert("host".into(), serde_json::Value::String(host.into()));

            let path = proxy
                .ws_opts
                .as_ref()
                .and_then(|w| w.get("path"))
                .and_then(|v| v.as_str())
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

            let b64 = base64::engine::general_purpose::STANDARD
                .encode(serde_json::to_string(&map).unwrap_or_default());
            Some(format!("vmess://{b64}"))
        }

        "trojan" => {
            let pass = proxy.password.as_deref().unwrap_or_default();
            let mut params = Vec::new();
            if let Some(sni) = proxy
                .servername
                .as_deref()
                .or(proxy.sni.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                params.push(format!("sni={sni}"));
            }
            if proxy.skip_cert_verify.unwrap_or(false) {
                params.push("allowInsecure=1".into());
            }
            Some(format!(
                "trojan://{}@{}:{}?{}#{}",
                pass,
                host,
                proxy.port,
                params.join("&"),
                tag
            ))
        }

        "ss" => {
            let cipher = proxy.cipher.as_deref().unwrap_or("aes-256-gcm");
            let pass = proxy.password.as_deref().unwrap_or_default();
            let userinfo = format!("{cipher}:{pass}");
            let b64_user = base64::engine::general_purpose::STANDARD.encode(userinfo);
            Some(format!("ss://{}@{}:{}#{}", b64_user, host, proxy.port, tag))
        }

        "hysteria2" | "hy2" => {
            let auth = proxy
                .auth
                .as_deref()
                .or(proxy.password.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .or_else(|| extra_str_or_num(&proxy.extra, &["auth", "auth-str", "auth_str"]))
                .unwrap_or_default();
            let mut params = Vec::new();
            if let Some(sni) = extract_hysteria2_sni(proxy) {
                let enc_sni = utf8_percent_encode(&sni, URI_COMPONENT);
                params.push(format!("sni={enc_sni}"));
                params.push(format!("peer={enc_sni}"));
            }
            if proxy.skip_cert_verify.unwrap_or(false)
                || proxy.insecure.unwrap_or(false)
                || extra_bool_true(&proxy.extra, &["skip-cert-verify", "insecure"])
            {
                params.push("insecure=1".into());
            }
            let (obfs, obfs_pw) = extract_hysteria2_obfs(&proxy.extra);
            if let Some(obfs) = obfs {
                params.push(format!(
                    "obfs={}",
                    utf8_percent_encode(&obfs, URI_COMPONENT)
                ));
            }
            if let Some(obfs_pw) = obfs_pw {
                params.push(format!(
                    "obfs-password={}",
                    utf8_percent_encode(&obfs_pw, NON_ALPHANUMERIC)
                ));
            }
            if let Some(ports) = extract_hysteria2_ports(&proxy.extra) {
                params.push(format!("mport={ports}"));
            }
            if let Some(secs) = extract_hysteria2_hop_interval(&proxy.extra) {
                params.push(format!("hop-interval={secs}"));
                params.push(format!("keepalive={secs}"));
            }
            let alpn = extract_hysteria2_alpn(proxy);
            if !alpn.is_empty() {
                params.push(format!(
                    "alpn={}",
                    utf8_percent_encode(&alpn.join(","), URI_COMPONENT)
                ));
            }
            if let Some(up) = ["up", "up_mbps", "up-mbps", "upmbps"]
                .iter()
                .find_map(|k| proxy.extra.get(*k).and_then(parse_bandwidth_mbps))
            {
                params.push(format!("upmbps={up}"));
            }
            if let Some(down) = ["down", "down_mbps", "down-mbps", "downmbps"]
                .iter()
                .find_map(|k| proxy.extra.get(*k).and_then(parse_bandwidth_mbps))
            {
                params.push(format!("downmbps={down}"));
            }
            if let Some(pin) = extract_cert_pin_sha256(&proxy.extra) {
                let enc_pin = utf8_percent_encode(&pin, URI_COMPONENT);
                params.push(format!("pinSHA256={enc_pin}"));
                params.push(format!("hpkp={enc_pin}"));
            }
            if proxy.udp.unwrap_or(true) {
                params.push("udp=1".into());
            }
            if extra_bool_true(&proxy.extra, &["fast-open", "tfo"]) {
                params.push("fastopen=1".into());
            }
            let authority = if auth.is_empty() {
                format!("{host}:{}", proxy.port)
            } else {
                format!(
                    "{}@{}:{}",
                    utf8_percent_encode(&auth, URI_COMPONENT),
                    host,
                    proxy.port
                )
            };
            if params.is_empty() {
                Some(format!("hysteria2://{authority}#{tag}"))
            } else {
                Some(format!(
                    "hysteria2://{authority}?{}#{tag}",
                    params.join("&")
                ))
            }
        }

        "tuic" => {
            let uuid = proxy.uuid.as_deref().unwrap_or_default();
            let pass = proxy.password.as_deref().unwrap_or_default();
            let mut params = Vec::new();
            if let Some(sni) = &proxy.servername {
                params.push(format!("sni={sni}"));
            }
            Some(format!(
                "tuic://{}:{}@{}:{}?{}#{}",
                uuid,
                pass,
                host,
                proxy.port,
                params.join("&"),
                tag
            ))
        }

        _ => None,
    }
}

/// Clash Meta / Mihomo keys that Shadowrocket's Clash importer rejects or mishandles.
const SHADOWROCKET_STRIP_GROUP_KEYS: &[&str] = &["icon", "hidden", "lazy"];
const SHADOWROCKET_STRIP_ROOT_KEYS: &[&str] = &[
    "dns",
    "tun",
    "tcp-concurrent",
    "unified-delay",
    "sniffer",
    "geodata-mode",
    "geox-url",
];
const SHADOWROCKET_RESERVED_POLICIES: &[&str] =
    &["DIRECT", "REJECT", "REJECT-DROP", "PASS", "PROXY", "GLOBAL"];

/// Nested Clash/Verge copies that Shadowrocket cannot use as policy names.
const SHADOWROCKET_NESTED_GROUP_PREFIX: &str = "[内置] ";
const SHADOWROCKET_MANUAL_NESTED_NAME: &str = "[内置] 手动选择 · 固定线路";
const SHADOWROCKET_MANUAL_VISIBLE_NAME: &str = "🎯 手动选择 · 固定线路";

fn shadowrocket_visible_group_name(nested_name: &str) -> Option<String> {
    if nested_name == SHADOWROCKET_MANUAL_NESTED_NAME {
        return Some(SHADOWROCKET_MANUAL_VISIBLE_NAME.to_string());
    }
    let rest = nested_name.strip_prefix(SHADOWROCKET_NESTED_GROUP_PREFIX)?;
    let region_label = rest.strip_suffix(" · 自动切换")?;
    if region_label == OTHER_REGION.name {
        return Some(format!(
            "{} {} · 自动切换",
            OTHER_REGION.flag, OTHER_REGION.name
        ));
    }
    REGION_FLAGS
        .iter()
        .find(|region| region.name == region_label)
        .map(|region| format!("{} {} · 自动切换", region.flag, region.name))
}

fn rewrite_shadowrocket_policy_name<'a>(
    name: &'a str,
    nested_to_visible: &'a HashMap<String, String>,
) -> Option<&'a str> {
    if let Some(visible) = nested_to_visible.get(name) {
        return Some(visible.as_str());
    }
    if name.starts_with(SHADOWROCKET_NESTED_GROUP_PREFIX) {
        return None;
    }
    Some(name)
}

fn flatten_shadowrocket_nested_groups(config: &mut serde_yaml::Value) {
    let mut nested_to_visible = HashMap::new();
    if let Some(groups) = config
        .get("proxy-groups")
        .and_then(serde_yaml::Value::as_sequence)
    {
        for group in groups {
            let Some(name) = group.get("name").and_then(serde_yaml::Value::as_str) else {
                continue;
            };
            if !name.starts_with(SHADOWROCKET_NESTED_GROUP_PREFIX) {
                continue;
            }
            if let Some(visible) = shadowrocket_visible_group_name(name) {
                nested_to_visible.insert(name.to_string(), visible);
            }
        }
    }

    if let Some(groups) = config
        .get_mut("proxy-groups")
        .and_then(serde_yaml::Value::as_sequence_mut)
    {
        groups.retain(|group| {
            group
                .get("name")
                .and_then(serde_yaml::Value::as_str)
                .is_none_or(|name| !name.starts_with(SHADOWROCKET_NESTED_GROUP_PREFIX))
        });
        for group in groups {
            if let Some(candidates) = group
                .get_mut("proxies")
                .and_then(serde_yaml::Value::as_sequence_mut)
            {
                let mut rewritten = Vec::new();
                let mut seen = HashSet::new();
                for candidate in candidates.drain(..) {
                    let Some(name) = candidate.as_str() else {
                        rewritten.push(candidate);
                        continue;
                    };
                    let Some(next) = rewrite_shadowrocket_policy_name(name, &nested_to_visible)
                    else {
                        continue;
                    };
                    if seen.insert(next.to_string()) {
                        rewritten.push(serde_yaml::Value::String(next.to_string()));
                    }
                }
                *candidates = rewritten;
            }
        }
    }

    if let Some(rules) = config
        .get_mut("rules")
        .and_then(serde_yaml::Value::as_sequence_mut)
    {
        for rule in rules {
            let Some(text) = rule.as_str() else {
                continue;
            };
            let rewritten = text
                .split(',')
                .filter_map(|part| {
                    rewrite_shadowrocket_policy_name(part, &nested_to_visible).map(str::to_string)
                })
                .collect::<Vec<_>>()
                .join(",");
            *rule = serde_yaml::Value::String(rewritten);
        }
    }
}

fn strip_shadowrocket_incompatible_keys(config: &mut serde_yaml::Value) {
    if let Some(map) = config.as_mapping_mut() {
        for key in SHADOWROCKET_STRIP_ROOT_KEYS {
            map.remove(serde_yaml::Value::from(*key));
        }
    }
    if let Some(groups) = config
        .get_mut("proxy-groups")
        .and_then(serde_yaml::Value::as_sequence_mut)
    {
        for group in groups {
            if let Some(map) = group.as_mapping_mut() {
                for key in SHADOWROCKET_STRIP_GROUP_KEYS {
                    map.remove(serde_yaml::Value::from(*key));
                }
            }
        }
    }
}

fn strip_shadowrocket_name(name: &str) -> String {
    name.chars()
        .filter(|ch| !matches!(ch, '[' | ']' | ',' | '='))
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn unique_shadowrocket_name(base: &str, used: &mut HashSet<String>) -> String {
    let candidate_base = if base.is_empty() { "node" } else { base };
    if used.insert(candidate_base.to_string()) {
        return candidate_base.to_string();
    }
    let mut suffix = 2usize;
    loop {
        let candidate = format!("{candidate_base} · {suffix}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        suffix += 1;
    }
}

fn rewrite_shadowrocket_name_list(
    values: &mut serde_yaml::Sequence,
    rename: &HashMap<String, String>,
) {
    for value in values {
        let Some(name) = value.as_str() else {
            continue;
        };
        if let Some(next) = rename.get(name) {
            *value = serde_yaml::Value::String(next.clone());
        }
    }
}

fn rewrite_shadowrocket_rule_names(rule: &str, rename: &HashMap<String, String>) -> String {
    if let Some(policy) = rule.strip_prefix("MATCH,") {
        let next = rename.get(policy).map(String::as_str).unwrap_or(policy);
        return format!("MATCH,{next}");
    }
    let mut parts = rule.splitn(3, ',');
    let (Some(rule_type), Some(value), Some(rest)) = (parts.next(), parts.next(), parts.next())
    else {
        return rule.to_string();
    };
    if let Some(policy) = rest.strip_suffix(",no-resolve") {
        let next = rename.get(policy).map(String::as_str).unwrap_or(policy);
        format!("{rule_type},{value},{next},no-resolve")
    } else {
        let next = rename.get(rest).map(String::as_str).unwrap_or(rest);
        format!("{rule_type},{value},{next}")
    }
}

fn sanitize_shadowrocket_names(config: &mut serde_yaml::Value) {
    let mut used = HashSet::new();
    for reserved in SHADOWROCKET_RESERVED_POLICIES {
        used.insert((*reserved).to_string());
    }

    let mut rename = HashMap::new();
    if let Some(groups) = config
        .get_mut("proxy-groups")
        .and_then(serde_yaml::Value::as_sequence_mut)
    {
        for group in groups {
            let Some(old_name) = group
                .get("name")
                .and_then(serde_yaml::Value::as_str)
                .map(str::to_string)
            else {
                continue;
            };
            let stripped = strip_shadowrocket_name(&old_name);
            let next = if stripped == old_name && used.insert(old_name.clone()) {
                old_name.clone()
            } else {
                unique_shadowrocket_name(&stripped, &mut used)
            };
            if next != old_name {
                rename.insert(old_name, next.clone());
            }
            if let Some(map) = group.as_mapping_mut() {
                map.insert(
                    serde_yaml::Value::from("name"),
                    serde_yaml::Value::String(next),
                );
            }
        }
    }

    if let Some(proxies) = config
        .get_mut("proxies")
        .and_then(serde_yaml::Value::as_sequence_mut)
    {
        for proxy in proxies {
            let Some(old_name) = proxy
                .get("name")
                .and_then(serde_yaml::Value::as_str)
                .map(str::to_string)
            else {
                continue;
            };
            let stripped = strip_shadowrocket_name(&old_name);
            let next = if stripped == old_name && used.insert(old_name.clone()) {
                old_name.clone()
            } else {
                unique_shadowrocket_name(&stripped, &mut used)
            };
            if next != old_name {
                rename.insert(old_name, next.clone());
            }
            if let Some(map) = proxy.as_mapping_mut() {
                map.insert(
                    serde_yaml::Value::from("name"),
                    serde_yaml::Value::String(next),
                );
            }
        }
    }

    if rename.is_empty() {
        return;
    }

    if let Some(groups) = config
        .get_mut("proxy-groups")
        .and_then(serde_yaml::Value::as_sequence_mut)
    {
        for group in groups {
            if let Some(candidates) = group
                .get_mut("proxies")
                .and_then(serde_yaml::Value::as_sequence_mut)
            {
                rewrite_shadowrocket_name_list(candidates, &rename);
            }
        }
    }

    if let Some(rules) = config
        .get_mut("rules")
        .and_then(serde_yaml::Value::as_sequence_mut)
    {
        for rule in rules {
            let Some(text) = rule.as_str() else {
                continue;
            };
            *rule = serde_yaml::Value::String(rewrite_shadowrocket_rule_names(text, &rename));
        }
    }
}

const SHADOWROCKET_CLASH_RULES_BASE: &str =
    "https://testingcf.jsdelivr.net/gh/blackmatrix7/ios_rule_script@master/rule/Clash";

fn shadowrocket_provider_subpath(name: &str) -> Option<&'static str> {
    match name {
        "reject" => Some("AdvertisingLite/AdvertisingLite_Classical.yaml"),
        "private" => Some("Lan/Lan.yaml"),
        "china" => Some("China/China_Classical_No_Resolve.yaml"),
        "proxy" => Some("Proxy/Proxy_Classical_No_Resolve.yaml"),
        "global" => Some("Global/Global_Classical_No_Resolve.yaml"),
        _ => None,
    }
}

fn sync_shadowrocket_rule_providers(config: &mut serde_yaml::Value, required_providers: &[&str]) {
    let mut providers = match config
        .as_mapping_mut()
        .and_then(|map| map.remove(serde_yaml::Value::from("rule-providers")))
    {
        Some(serde_yaml::Value::Mapping(map)) => map,
        _ => serde_yaml::Mapping::new(),
    };

    providers.remove(serde_yaml::Value::from("applications"));
    for value in providers.values_mut() {
        if let Some(map) = value.as_mapping_mut() {
            // `format` is a Mihomo-only field rejected by Clash Premium / Shadowrocket.
            map.remove(serde_yaml::Value::from("format"));
        }
    }

    for &name in required_providers {
        let Some(subpath) = shadowrocket_provider_subpath(name) else {
            continue;
        };
        let key = serde_yaml::Value::from(name);
        if providers.contains_key(&key) {
            continue;
        }
        let mut entry = serde_yaml::Mapping::new();
        entry.insert(
            serde_yaml::Value::from("type"),
            serde_yaml::Value::from("http"),
        );
        entry.insert(
            serde_yaml::Value::from("behavior"),
            serde_yaml::Value::from("classical"),
        );
        entry.insert(
            serde_yaml::Value::from("url"),
            serde_yaml::Value::String(format!("{SHADOWROCKET_CLASH_RULES_BASE}/{subpath}")),
        );
        entry.insert(
            serde_yaml::Value::from("path"),
            serde_yaml::Value::String(format!("./ruleset/shadowrocket/{name}.yaml")),
        );
        entry.insert(
            serde_yaml::Value::from("interval"),
            serde_yaml::Value::from(86400u64),
        );
        providers.insert(key, serde_yaml::Value::Mapping(entry));
    }

    if !providers.is_empty() {
        if let Some(map) = config.as_mapping_mut() {
            map.insert(
                serde_yaml::Value::from("rule-providers"),
                serde_yaml::Value::Mapping(providers),
            );
        }
    }
}

pub fn convert_to_shadowrocket_config(clash_yaml: &str) -> Result<String, String> {
    let mut config: serde_yaml::Value = serde_yaml::from_str(clash_yaml)
        .map_err(|error| format!("Shadowrocket 配置解析失败: {error}"))?;
    let mut removed_names = HashSet::new();

    if let Some(proxies) = config
        .get_mut("proxies")
        .and_then(serde_yaml::Value::as_sequence_mut)
    {
        proxies.retain(|proxy| {
            let name = proxy
                .get("name")
                .and_then(serde_yaml::Value::as_str)
                .unwrap_or_default();
            let server = proxy
                .get("server")
                .and_then(serde_yaml::Value::as_str)
                .unwrap_or_default();
            let is_info_node = name.starts_with("📊")
                || name.starts_with("📅")
                || name.starts_with("⏰")
                || server == "198.18.0.1"
                || server == "127.0.0.1"
                || server == "0.0.0.0";
            if is_info_node {
                removed_names.insert(name.to_string());
            }
            !is_info_node
        });
        for proxy in proxies.iter_mut() {
            let Some(map) = proxy.as_mapping_mut() else {
                continue;
            };
            let is_hy2 = map
                .get(serde_yaml::Value::from("type"))
                .and_then(serde_yaml::Value::as_str)
                .is_some_and(|t| {
                    t.eq_ignore_ascii_case("hy2") || t.eq_ignore_ascii_case("hysteria2")
                });
            if !is_hy2 {
                continue;
            }
            map.insert(
                serde_yaml::Value::from("type"),
                serde_yaml::Value::String("hysteria2".to_string()),
            );
            if let Some(mport) = map.remove(serde_yaml::Value::from("mport")) {
                let non_empty = mport.as_str().is_some_and(|s| !s.trim().is_empty())
                    || mport.as_u64().is_some();
                let ports_key = serde_yaml::Value::from("ports");
                if non_empty && !map.contains_key(&ports_key) {
                    map.insert(ports_key, mport);
                }
            }
            if let Some(auth) = map.remove(serde_yaml::Value::from("auth")) {
                let non_empty = auth.as_str().is_some_and(|s| !s.trim().is_empty());
                let pw_key = serde_yaml::Value::from("password");
                if non_empty && !map.contains_key(&pw_key) {
                    map.insert(pw_key, auth);
                }
            }
            if let Some(insecure) = map.remove(serde_yaml::Value::from("insecure")) {
                let scv_key = serde_yaml::Value::from("skip-cert-verify");
                if !map.contains_key(&scv_key) {
                    map.insert(scv_key, insecure);
                }
            }
            for key in ["tls", "pinSHA256", "hpkp", "client-fingerprint"] {
                map.remove(serde_yaml::Value::from(key));
            }
        }
    }

    if let Some(groups) = config
        .get_mut("proxy-groups")
        .and_then(serde_yaml::Value::as_sequence_mut)
    {
        for group in groups {
            if let Some(candidates) = group
                .get_mut("proxies")
                .and_then(serde_yaml::Value::as_sequence_mut)
            {
                candidates.retain(|candidate| {
                    candidate
                        .as_str()
                        .is_none_or(|name| !removed_names.contains(name))
                });
                if candidates.is_empty() {
                    candidates.push(serde_yaml::Value::String("DIRECT".to_string()));
                }
            }
        }
    }
    strip_shadowrocket_incompatible_keys(&mut config);
    flatten_shadowrocket_nested_groups(&mut config);
    sanitize_shadowrocket_names(&mut config);

    let mut required_providers = Vec::new();
    if let Some(rules) = config.get("rules").and_then(serde_yaml::Value::as_sequence) {
        let original: Vec<String> = rules
            .iter()
            .filter_map(|rule| rule.as_str().map(str::to_string))
            .collect();
        let (rewritten, providers) = rewrite_rules_for_shadowrocket(&original);
        required_providers = providers;
        config["rules"] = serde_yaml::Value::Sequence(
            rewritten
                .into_iter()
                .map(serde_yaml::Value::String)
                .collect(),
        );
    }
    sync_shadowrocket_rule_providers(&mut config, &required_providers);

    let yaml = serde_yaml::to_string(&config)
        .map_err(|error| format!("Shadowrocket 配置序列化失败: {error}"))?;
    Ok(format!("{SHADOWROCKET_HEADER_COMMENT}\n{yaml}"))
}

const SURGE_RULES_BASE: &str =
    "https://testingcf.jsdelivr.net/gh/Loyalsoldier/surge-rules@release/ruleset";

const SHADOWROCKET_HEADER_COMMENT: &str = "\
# SubHub Shadowrocket 配置说明
# ------------------------------------------------------------
# 1. 大类分流使用标准 Clash rule-providers（behavior: classical，
#    blackmatrix7/ios_rule_script @ testingcf.jsdelivr.net）配合远程 RULE-SET。
# 2. 墙内/离线导致 RULE-SET 拉取失败时，远程规则不会生效；下方已内置常用海外
#    与国内 DOMAIN-SUFFIX 降级规则，确保核心代理与直连场景仍可用。
# 3. 完整分流请优先保证能访问 testingcf.jsdelivr.net，或改用 Clash / Sing-Box 直链。
# 4. 强制格式：订阅 URL 追加 &target=shadowrocket（勿仅依赖 UA 误判）。
# ------------------------------------------------------------";

/// Classical DOMAIN-SUFFIX fallbacks used when remote RULE-SET cannot be fetched.
const SHADOWROCKET_CN_FALLBACK_DOMAINS: &[&str] = &[
    "baidu.com",
    "qq.com",
    "weixin.qq.com",
    "taobao.com",
    "tmall.com",
    "aliyun.com",
    "163.com",
    "bilibili.com",
    "hdslb.com",
    "jd.com",
    "zhihu.com",
    "douyin.com",
    "weibo.com",
    "xiaohongshu.com",
    "meituan.com",
    "pinduoduo.com",
    "amap.com",
    "ctrip.com",
    "feishu.cn",
    "cn",
];

const SHADOWROCKET_PROXY_FALLBACK_DOMAINS: &[&str] = &[
    // Google
    "google.com",
    "google.com.hk",
    "google.co.jp",
    "googleapis.com",
    "gstatic.com",
    "googleusercontent.com",
    "gmail.com",
    "ggpht.com",
    "g.co",
    "goo.gl",
    "android.com",
    "chromium.org",
    "firebaseio.com",
    "recaptcha.net",
    "appspot.com",
    "withgoogle.com",
    "googleblog.com",
    // Video / Social / News
    "youtube.com",
    "youtu.be",
    "googlevideo.com",
    "ytimg.com",
    "x.com",
    "twitter.com",
    "twimg.com",
    "t.co",
    "facebook.com",
    "fbcdn.net",
    "fb.com",
    "instagram.com",
    "cdninstagram.com",
    "threads.net",
    "whatsapp.com",
    "whatsapp.net",
    "reddit.com",
    "redd.it",
    "redditmedia.com",
    "redditstatic.com",
    "wikipedia.org",
    "wikimedia.org",
    "discord.com",
    "discordapp.com",
    "discord.gg",
    "medium.com",
    "quora.com",
    "nytimes.com",
    "bbc.com",
    "bbc.co.uk",
    "reuters.com",
    "bloomberg.com",
    "wsj.com",
    "twitch.tv",
    "pixiv.net",
    "pximg.net",
    "line.me",
    "pinterest.com",
    "vimeo.com",
    // Dev / Cloud / AI / Messaging
    "github.com",
    "githubusercontent.com",
    "githubassets.com",
    "stackoverflow.com",
    "sstatic.net",
    "npmjs.org",
    "pypi.org",
    "docker.com",
    "docker.io",
    "cloudflare.com",
    "huggingface.co",
    "vercel.com",
    "dropbox.com",
    "notion.so",
    "slack.com",
    "zoom.us",
    "openai.com",
    "chatgpt.com",
    "oaistatic.com",
    "oaiusercontent.com",
    "anthropic.com",
    "claude.ai",
    "telegram.org",
    "t.me",
];

const SHADOWROCKET_LAN_CIDRS: &[(&str, &str)] = &[
    ("IP-CIDR", "10.0.0.0/8"),
    ("IP-CIDR", "100.64.0.0/10"),
    ("IP-CIDR", "127.0.0.0/8"),
    ("IP-CIDR", "169.254.0.0/16"),
    ("IP-CIDR", "172.16.0.0/12"),
    ("IP-CIDR", "192.168.0.0/16"),
    ("IP-CIDR", "224.0.0.0/4"),
    ("IP-CIDR6", "fc00::/7"),
    ("IP-CIDR6", "fe80::/10"),
];

fn extract_domain_suffix(rule: &str) -> Option<String> {
    let rest = rule.strip_prefix("DOMAIN-SUFFIX,")?;
    let domain = rest.split(',').next()?.trim();
    (!domain.is_empty()).then(|| domain.to_ascii_lowercase())
}

fn push_unique_rule(
    rule: String,
    out: &mut Vec<String>,
    seen_rules: &mut HashSet<String>,
    seen_domain_suffixes: &mut HashSet<String>,
) {
    if let Some(domain) = extract_domain_suffix(&rule) {
        seen_domain_suffixes.insert(domain);
    }
    if seen_rules.insert(rule.clone()) {
        out.push(rule);
    }
}

fn push_domain_suffix_fallback(
    domain: &str,
    policy: &str,
    out: &mut Vec<String>,
    seen_rules: &mut HashSet<String>,
    seen_domain_suffixes: &mut HashSet<String>,
) {
    if seen_domain_suffixes.insert(domain.to_ascii_lowercase()) {
        let rule = format!("DOMAIN-SUFFIX,{domain},{policy}");
        if seen_rules.insert(rule.clone()) {
            out.push(rule);
        }
    }
}

fn push_required_provider(name: &'static str, required: &mut Vec<&'static str>) {
    if !required.contains(&name) {
        required.push(name);
    }
}

fn inject_shadowrocket_cn_fallbacks(
    policy: &str,
    out: &mut Vec<String>,
    seen_rules: &mut HashSet<String>,
    seen_domain_suffixes: &mut HashSet<String>,
    injected: &mut bool,
) {
    if *injected {
        return;
    }
    for domain in SHADOWROCKET_CN_FALLBACK_DOMAINS {
        push_domain_suffix_fallback(domain, policy, out, seen_rules, seen_domain_suffixes);
    }
    *injected = true;
}

fn inject_shadowrocket_proxy_fallbacks(
    policy: &str,
    out: &mut Vec<String>,
    seen_rules: &mut HashSet<String>,
    seen_domain_suffixes: &mut HashSet<String>,
    injected: &mut bool,
) {
    if *injected {
        return;
    }
    for domain in SHADOWROCKET_PROXY_FALLBACK_DOMAINS {
        push_domain_suffix_fallback(domain, policy, out, seen_rules, seen_domain_suffixes);
    }
    *injected = true;
}

/// Shadowrocket does not match GEOSITE. Keep classical rules, turn large
/// compiled categories into Clash classical `rule-providers`, and inline
/// overseas + domestic fallback domains so routing still works if fetches fail.
fn rewrite_rules_for_shadowrocket(rules: &[String]) -> (Vec<String>, Vec<&'static str>) {
    let mut out = Vec::new();
    let mut seen_rules = HashSet::new();
    let mut seen_domain_suffixes = HashSet::new();
    let mut required_providers = Vec::new();
    let mut injected_cn_fallback = false;
    let mut injected_proxy_fallback = false;

    for rule in rules {
        if rule.starts_with("PROCESS-NAME,")
            || rule.starts_with("RULE-SET,applications,")
            || rule == "RULE-SET,applications"
            || rule.starts_with("AND,")
            || rule.starts_with("OR,")
            || rule.starts_with("NOT,")
            || rule.starts_with("SUB-RULE,")
        {
            continue;
        }
        if let Some(rest) = rule.strip_prefix("GEOSITE,") {
            let mut parts = rest.split(',');
            let code = parts.next().unwrap_or("").trim();
            let raw_policy = parts.next().map(str::trim).filter(|s| !s.is_empty());
            match code {
                "category-ads-all" => {
                    let policy = raw_policy.unwrap_or("REJECT");
                    push_required_provider("reject", &mut required_providers);
                    push_unique_rule(
                        format!("RULE-SET,reject,{policy}"),
                        &mut out,
                        &mut seen_rules,
                        &mut seen_domain_suffixes,
                    );
                }
                "private" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    push_required_provider("private", &mut required_providers);
                    push_unique_rule(
                        format!("RULE-SET,private,{policy}"),
                        &mut out,
                        &mut seen_rules,
                        &mut seen_domain_suffixes,
                    );
                }
                "cn" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    push_required_provider("china", &mut required_providers);
                    push_unique_rule(
                        format!("RULE-SET,china,{policy}"),
                        &mut out,
                        &mut seen_rules,
                        &mut seen_domain_suffixes,
                    );
                    inject_shadowrocket_cn_fallbacks(
                        policy,
                        &mut out,
                        &mut seen_rules,
                        &mut seen_domain_suffixes,
                        &mut injected_cn_fallback,
                    );
                }
                "geolocation-!cn" | "gfw" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    push_required_provider("proxy", &mut required_providers);
                    push_unique_rule(
                        format!("RULE-SET,proxy,{policy}"),
                        &mut out,
                        &mut seen_rules,
                        &mut seen_domain_suffixes,
                    );
                    inject_shadowrocket_proxy_fallbacks(
                        policy,
                        &mut out,
                        &mut seen_rules,
                        &mut seen_domain_suffixes,
                        &mut injected_proxy_fallback,
                    );
                }
                "tld-!cn" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    push_required_provider("global", &mut required_providers);
                    push_unique_rule(
                        format!("RULE-SET,global,{policy}"),
                        &mut out,
                        &mut seen_rules,
                        &mut seen_domain_suffixes,
                    );
                    inject_shadowrocket_proxy_fallbacks(
                        policy,
                        &mut out,
                        &mut seen_rules,
                        &mut seen_domain_suffixes,
                        &mut injected_proxy_fallback,
                    );
                }
                "category-ai-!cn" | "openai" | "anthropic" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in [
                        "openai.com",
                        "chatgpt.com",
                        "oaistatic.com",
                        "oaiusercontent.com",
                        "anthropic.com",
                        "claude.ai",
                        "claude.com",
                        "gemini.google.com",
                        "generativelanguage.googleapis.com",
                        "aistudio.google.com",
                        "perplexity.ai",
                        "x.ai",
                        "grok.com",
                        "poe.com",
                        "cursor.sh",
                        "cursor.com",
                    ] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "youtube" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in [
                        "youtube.com",
                        "youtu.be",
                        "googlevideo.com",
                        "ytimg.com",
                        "ggpht.com",
                    ] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "netflix" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in [
                        "netflix.com",
                        "nflxvideo.net",
                        "nflximg.net",
                        "nflxext.com",
                        "nflxso.net",
                    ] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "disney" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in [
                        "disneyplus.com",
                        "disney-plus.net",
                        "bamgrid.com",
                        "dssott.com",
                    ] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "spotify" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in ["spotify.com", "scdn.co", "spoti.fi"] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "hbo" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in ["hbo.com", "hbomax.com", "max.com"] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "tiktok" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in ["tiktok.com", "tiktokv.com", "tiktokcdn.com", "musical.ly"] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "telegram" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in [
                        "telegram.org",
                        "t.me",
                        "telegra.ph",
                        "tdesktop.com",
                        "telesco.pe",
                    ] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "github" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in [
                        "github.com",
                        "githubusercontent.com",
                        "githubassets.com",
                        "github.io",
                        "github.dev",
                    ] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "gitlab" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in ["gitlab.com", "gitlab.io"] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "steam" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in [
                        "steampowered.com",
                        "steamcommunity.com",
                        "steamstatic.com",
                        "steamgames.com",
                    ] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "epicgames" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in ["epicgames.com", "unrealengine.com"] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "apple" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in ["apple.com", "icloud.com", "mzstatic.com", "cdn-apple.com"] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                "microsoft" => {
                    let policy = raw_policy.unwrap_or("DIRECT");
                    for domain in [
                        "microsoft.com",
                        "live.com",
                        "office.com",
                        "office365.com",
                        "bing.com",
                    ] {
                        push_unique_rule(
                            format!("DOMAIN-SUFFIX,{domain},{policy}"),
                            &mut out,
                            &mut seen_rules,
                            &mut seen_domain_suffixes,
                        );
                    }
                }
                _ => {}
            }
        } else if let Some(rest) = rule.strip_prefix("GEOIP,") {
            let mut parts = rest.split(',');
            let code = parts.next().unwrap_or("").trim();
            let policy = parts
                .next()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("DIRECT");
            if code.eq_ignore_ascii_case("LAN") {
                for (rule_type, cidr) in SHADOWROCKET_LAN_CIDRS {
                    push_unique_rule(
                        format!("{rule_type},{cidr},{policy},no-resolve"),
                        &mut out,
                        &mut seen_rules,
                        &mut seen_domain_suffixes,
                    );
                }
            } else if code.eq_ignore_ascii_case("CN") {
                inject_shadowrocket_cn_fallbacks(
                    "DIRECT",
                    &mut out,
                    &mut seen_rules,
                    &mut seen_domain_suffixes,
                    &mut injected_cn_fallback,
                );
                // Omit `,no-resolve` so Shadowrocket resolves and matches CN domains.
                push_unique_rule(
                    format!("GEOIP,CN,{policy}"),
                    &mut out,
                    &mut seen_rules,
                    &mut seen_domain_suffixes,
                );
            } else {
                push_unique_rule(
                    rule.clone(),
                    &mut out,
                    &mut seen_rules,
                    &mut seen_domain_suffixes,
                );
            }
        } else {
            if rule.starts_with("MATCH,") {
                inject_shadowrocket_cn_fallbacks(
                    "DIRECT",
                    &mut out,
                    &mut seen_rules,
                    &mut seen_domain_suffixes,
                    &mut injected_cn_fallback,
                );
            }
            push_unique_rule(
                rule.clone(),
                &mut out,
                &mut seen_rules,
                &mut seen_domain_suffixes,
            );
        }
    }
    inject_shadowrocket_cn_fallbacks(
        "DIRECT",
        &mut out,
        &mut seen_rules,
        &mut seen_domain_suffixes,
        &mut injected_cn_fallback,
    );
    (out, required_providers)
}

pub fn convert_to_base64(proxies: &[ProxyNode]) -> String {
    let mut uris = Vec::new();
    for p in proxies {
        if is_virtual_info_node(p) {
            continue;
        }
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
        if is_virtual_info_node(p) {
            continue;
        }
        if let Some(uri) = proxy_to_uri(p) {
            uris.push(uri);
        }
    }
    uris.join("\n")
}

pub fn convert_to_clash_proxies_only(proxies: &[ProxyNode]) -> String {
    let mut cleaned = Vec::new();
    for p in proxies {
        if let Ok(val) = serde_json::to_value(p) {
            if let serde_json::Value::Object(mut map) = val {
                map.remove("extra");
                cleaned.push(serde_json::Value::Object(map));
            }
        }
    }
    let obj = serde_json::json!({ "proxies": cleaned });
    serde_yaml::to_string(&obj).unwrap_or_else(|_| "proxies: []".into())
}

pub fn convert_to_surge_list(proxies: &[ProxyNode]) -> String {
    let mut lines = Vec::new();
    for p in proxies {
        match p.node_type.to_lowercase().as_str() {
            "ss" => {
                let cipher = p.cipher.as_deref().unwrap_or("aes-256-gcm");
                let pass = p.password.as_deref().unwrap_or("0");
                lines.push(format!(
                    "{} = ss, {}, {}, encrypt-method={}, password={}, udp-relay=true",
                    p.name, p.server, p.port, cipher, pass
                ));
            }
            "trojan" => {
                let pass = p.password.as_deref().unwrap_or_default();
                let sni = p.servername.as_deref().unwrap_or(&p.server);
                let mut params = vec![
                    format!("password={}", pass),
                    format!("sni={}", sni),
                    "udp-relay=true".into(),
                ];
                if p.skip_cert_verify.unwrap_or(false) {
                    params.push("skip-cert-verify=true".into());
                }
                lines.push(format!(
                    "{} = trojan, {}, {}, {}",
                    p.name,
                    p.server,
                    p.port,
                    params.join(", ")
                ));
            }
            "vmess" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut params = vec![format!("username={}", uuid), "udp-relay=true".into()];
                if p.network.as_deref().unwrap_or("tcp") == "ws" {
                    params.push("ws=true".into());
                    if let Some(wo) = &p.ws_opts {
                        if let Some(path) = wo.get("path").and_then(|v| v.as_str()) {
                            params.push(format!("ws-path={path}"));
                        }
                        if let Some(host) = wo
                            .get("headers")
                            .and_then(|h| h.get("Host"))
                            .and_then(|v| v.as_str())
                        {
                            params.push(format!("ws-headers=Host:{host}"));
                        }
                    }
                }
                if p.tls.unwrap_or(false) {
                    params.push("tls=true".into());
                    if let Some(sni) = &p.servername {
                        params.push(format!("sni={sni}"));
                    }
                }
                lines.push(format!(
                    "{} = vmess, {}, {}, {}",
                    p.name,
                    p.server,
                    p.port,
                    params.join(", ")
                ));
            }
            "vless" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut params = vec![format!("username={}", uuid), "udp-relay=true".into()];
                if p.tls.unwrap_or(false) {
                    params.push("tls=true".into());
                    if let Some(sni) = &p.servername {
                        params.push(format!("sni={sni}"));
                    }
                }
                lines.push(format!(
                    "{} = vless, {}, {}, {}",
                    p.name,
                    p.server,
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
                let sni = p
                    .servername
                    .as_deref()
                    .or(p.sni.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&p.server);
                let mut params = vec![format!("password={pass}"), format!("sni={sni}")];
                if p.skip_cert_verify.unwrap_or(false)
                    || p.insecure.unwrap_or(false)
                    || extra_bool_true(&p.extra, &["skip-cert-verify", "insecure"])
                {
                    params.push("skip-cert-verify=true".into());
                }
                lines.push(format!(
                    "{} = hysteria2, {}, {}, {}",
                    p.name,
                    p.server,
                    p.port,
                    params.join(", ")
                ));
            }
            _ => {}
        }
    }
    lines.join("\n")
}

pub fn convert_to_surge_conf(proxies: &[ProxyNode]) -> String {
    convert_to_surge_conf_with(proxies, &crate::models::UrlTestProfile::default())
}

pub fn convert_to_surge_conf_with(
    proxies: &[ProxyNode],
    profile: &crate::models::UrlTestProfile,
) -> String {
    let mut lines = Vec::new();
    lines.push("# Generated by SubHub — Surge full config (Clash-parity groups + rules)".into());
    lines.push("# Force format: append &target=surge to the subscription URL".into());
    lines.push("[General]".into());
    lines.push("loglevel = notify".into());
    lines.push("dns-server = 223.5.5.5, 119.29.29.29".into());
    lines.push(
        "skip-proxy = 127.0.0.1, 192.168.0.0/16, 10.0.0.0/8, 172.16.0.0/12, localhost, *.local"
            .into(),
    );
    lines.push("".into());
    lines.push("[Proxy]".into());
    let proxy_list = convert_to_surge_list(proxies);
    if proxy_list.is_empty() {
        lines.push("# (no compatible proxies)".into());
    } else {
        lines.push(proxy_list);
    }
    lines.push("".into());
    lines.push("[Proxy Group]".into());

    let proxy_names = real_proxy_names(proxies);
    let region_groups = collect_region_auto_groups(proxies);
    let auto_members = if proxy_names.is_empty() {
        "DIRECT".to_string()
    } else {
        proxy_names.join(", ")
    };

    let mut master_options = vec!["⚡ 自动优选".to_string()];
    for (name, _) in &region_groups {
        master_options.push(name.clone());
    }
    master_options.push("DIRECT".into());
    master_options.extend(proxy_names.iter().cloned());
    master_options.dedup();

    lines.push(format!(
        "🚀 节点选择 = select, {}",
        master_options.join(", ")
    ));
    lines.push(format!(
        "⚡ 自动优选 = url-test, {}, {}",
        auto_members,
        profile.clash_args()
    ));
    for (name, members) in &region_groups {
        lines.push(format!(
            "{} = url-test, {}, {}",
            name,
            members.join(", "),
            profile.clash_args()
        ));
    }

    let scenario_opts = {
        let mut opts = vec!["🚀 节点选择".to_string(), "⚡ 自动优选".to_string()];
        for (name, _) in &region_groups {
            opts.push(name.clone());
        }
        opts.push("DIRECT".into());
        opts.join(", ")
    };
    lines.push(format!("🤖 AI 专线 = select, {scenario_opts}"));
    lines.push(format!("🎬 国际流媒体 = select, {scenario_opts}"));
    lines.push(format!("📲 Telegram = select, {scenario_opts}"));
    lines.push("🐟 漏网之鱼 = select, 🚀 节点选择, DIRECT".into());

    lines.push("".into());
    lines.push("[Rule]".into());
    // Scenario domains (classical, always available)
    for domain in ["openai.com", "chatgpt.com", "anthropic.com", "claude.ai"] {
        lines.push(format!("DOMAIN-SUFFIX,{domain},🤖 AI 专线"));
    }
    for domain in [
        "youtube.com",
        "googlevideo.com",
        "netflix.com",
        "disneyplus.com",
        "spotify.com",
    ] {
        lines.push(format!("DOMAIN-SUFFIX,{domain},🎬 国际流媒体"));
    }
    lines.push("DOMAIN-SUFFIX,telegram.org,📲 Telegram".into());
    lines.push("DOMAIN-SUFFIX,t.me,📲 Telegram".into());
    lines.push("DOMAIN-SUFFIX,github.com,🚀 节点选择".into());
    lines.push("DOMAIN-SUFFIX,wmxhub.com,DIRECT".into());
    // Remote RULE-SET aligned with Clash GEOSITE categories (jsDelivr/testingcf)
    lines.push(format!("RULE-SET,{SURGE_RULES_BASE}/reject.txt,REJECT"));
    lines.push(format!("RULE-SET,{SURGE_RULES_BASE}/private.txt,DIRECT"));
    lines.push(format!("RULE-SET,{SURGE_RULES_BASE}/direct.txt,DIRECT"));
    lines.push(format!("RULE-SET,{SURGE_RULES_BASE}/proxy.txt,🚀 节点选择"));
    // Classical fallbacks if RULE-SET cannot be fetched
    lines.push("DOMAIN-SUFFIX,cn,DIRECT".into());
    lines.push("GEOIP,CN,DIRECT".into());
    lines.push("FINAL,🐟 漏网之鱼".into());
    lines.join("\n")
}

pub fn convert_to_loon_conf(proxies: &[ProxyNode]) -> String {
    let mut lines = Vec::new();
    lines.push("# Generated by SubHub Universal SubConverter".into());
    lines.push("[General]".into());
    lines.push("ipv6 = false".into());
    lines.push("dns-server = 223.5.5.5, 119.29.29.29".into());
    lines.push("".into());
    lines.push("[Proxy]".into());

    let mut proxy_names = Vec::new();
    for p in proxies {
        proxy_names.push(p.name.clone());
        match p.node_type.to_lowercase().as_str() {
            "ss" => {
                let cipher = p.cipher.as_deref().unwrap_or("aes-256-gcm");
                let pass = p.password.as_deref().unwrap_or("0");
                lines.push(format!(
                    "{} = Shadowsocks,{},{},{},\"{}\",fast-open=false,udp=true",
                    p.name, p.server, p.port, cipher, pass
                ));
            }
            "vmess" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut parts = vec![format!(
                    "{} = vmess,{},{},auto,\"{}\"",
                    p.name, p.server, p.port, uuid
                )];
                if p.network.as_deref().unwrap_or("tcp") == "ws" {
                    parts.push("transport=ws".into());
                    if let Some(wo) = &p.ws_opts {
                        if let Some(path) = wo.get("path").and_then(|v| v.as_str()) {
                            parts.push(format!("path={path}"));
                        }
                        if let Some(host) = wo
                            .get("headers")
                            .and_then(|h| h.get("Host"))
                            .and_then(|v| v.as_str())
                        {
                            parts.push(format!("host={host}"));
                        }
                    }
                }
                if p.tls.unwrap_or(false) {
                    parts.push("tls=true".into());
                    if let Some(sni) = &p.servername {
                        parts.push(format!("sni={sni}"));
                    }
                }
                lines.push(parts.join(","));
            }
            "vless" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut parts = vec![format!(
                    "{} = vless,{},{},\"{}\"",
                    p.name, p.server, p.port, uuid
                )];
                if p.tls.unwrap_or(false) {
                    parts.push("tls=true".into());
                    if let Some(sni) = &p.servername {
                        parts.push(format!("sni={sni}"));
                    }
                }
                lines.push(parts.join(","));
            }
            "trojan" => {
                let pass = p.password.as_deref().unwrap_or_default();
                let sni = p.servername.as_deref().unwrap_or(&p.server);
                lines.push(format!(
                    "{} = trojan,{},{},\"{}\",tls=true,sni={}",
                    p.name, p.server, p.port, pass, sni
                ));
            }
            "hysteria2" | "hy2" => {
                let pass = p
                    .auth
                    .as_deref()
                    .or(p.password.as_deref())
                    .unwrap_or_default();
                let sni = p
                    .servername
                    .as_deref()
                    .or(p.sni.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&p.server);
                let mut parts = vec![format!(
                    "{} = Hysteria2,{},{},password=\"{}\",sni={}",
                    p.name, p.server, p.port, pass, sni
                )];
                if p.skip_cert_verify.unwrap_or(false)
                    || p.insecure.unwrap_or(false)
                    || extra_bool_true(&p.extra, &["skip-cert-verify", "insecure"])
                {
                    parts.push("skip-cert-verify=true".into());
                }
                lines.push(parts.join(","));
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
    let mut lines = Vec::new();
    lines.push("# Generated by SubHub Universal SubConverter".into());
    lines.push("[general]".into());
    lines.push("server_check_url=http://www.gstatic.com/generate_204".into());
    lines.push("".into());
    lines.push("[server_local]".into());

    let mut proxy_names = Vec::new();
    for p in proxies {
        proxy_names.push(p.name.clone());
        match p.node_type.to_lowercase().as_str() {
            "ss" => {
                let cipher = p.cipher.as_deref().unwrap_or("aes-256-gcm");
                let pass = p.password.as_deref().unwrap_or("0");
                lines.push(format!(
                    "shadowsocks={}:{}, method={}, password={}, tag={}",
                    p.server, p.port, cipher, pass, p.name
                ));
            }
            "vmess" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut parts = vec![
                    format!("vmess={}:{}", p.server, p.port),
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
                parts.push(format!("tag={}", p.name));
                lines.push(parts.join(", "));
            }
            "vless" => {
                let uuid = p.uuid.as_deref().unwrap_or_default();
                let mut parts = vec![
                    format!("vless={}:{}", p.server, p.port),
                    "method=none".into(),
                    format!("password={}", uuid),
                ];
                if p.tls.unwrap_or(false) {
                    parts.push("tls13=true".into());
                    if let Some(sni) = &p.servername {
                        parts.push(format!("tls-host={sni}"));
                    }
                }
                parts.push(format!("tag={}", p.name));
                lines.push(parts.join(", "));
            }
            "trojan" => {
                let pass = p.password.as_deref().unwrap_or_default();
                let sni = p.servername.as_deref().unwrap_or(&p.server);
                lines.push(format!(
                    "trojan={}:{}, password={}, over-tls=true, tls-host={}, tag={}",
                    p.server, p.port, pass, sni, p.name
                ));
            }
            "hysteria2" | "hy2" => {
                let pass = p
                    .auth
                    .as_deref()
                    .or(p.password.as_deref())
                    .unwrap_or_default();
                let sni = p
                    .servername
                    .as_deref()
                    .or(p.sni.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&p.server);
                lines.push(format!(
                    "hysteria2={}:{}, password={}, tls-host={}, tag={}",
                    p.server, p.port, pass, sni, p.name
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

pub fn convert_to_singbox_json(proxies: &[ProxyNode]) -> String {
    convert_to_singbox_json_with(proxies, &crate::models::UrlTestProfile::default())
}

pub fn convert_to_singbox_json_with(
    proxies: &[ProxyNode],
    profile: &crate::models::UrlTestProfile,
) -> String {
    let mut outbounds = Vec::new();
    let mut node_tags = Vec::new();
    let mut auto_test_tags = Vec::new();

    for p in proxies {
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
                let mut tls_map = serde_json::Map::new();
                tls_map.insert("enabled".into(), serde_json::Value::Bool(true));
                if let Some(sni) = &p.servername {
                    tls_map.insert("server_name".into(), serde_json::Value::String(sni.clone()));
                }
                if let Some(fp) = &p.client_fingerprint {
                    let mut utls_map = serde_json::Map::new();
                    utls_map.insert("enabled".into(), serde_json::Value::Bool(true));
                    utls_map.insert("fingerprint".into(), serde_json::Value::String(fp.clone()));
                    tls_map.insert("utls".into(), serde_json::Value::Object(utls_map));
                }
                if let Some(ro) = &p.reality_opts {
                    let mut reality_map = serde_json::Map::new();
                    reality_map.insert("enabled".into(), serde_json::Value::Bool(true));
                    if let Some(pbk) = ro
                        .get("public-key")
                        .or_else(|| ro.get("public_key"))
                        .and_then(|v| v.as_str())
                    {
                        reality_map.insert(
                            "public_key".into(),
                            serde_json::Value::String(pbk.to_string()),
                        );
                    }
                    if let Some(sid) = ro
                        .get("short-id")
                        .or_else(|| ro.get("short_id"))
                        .and_then(|v| v.as_str())
                    {
                        reality_map.insert(
                            "short_id".into(),
                            serde_json::Value::String(sid.to_string()),
                        );
                    }
                    tls_map.insert("reality".into(), serde_json::Value::Object(reality_map));
                }
                map.insert("tls".into(), serde_json::Value::Object(tls_map));
            }
            "trojan" => {
                map.insert("type".into(), serde_json::Value::String("trojan".into()));
                if let Some(pass) = &p.password {
                    map.insert("password".into(), serde_json::Value::String(pass.clone()));
                }
                let mut tls_map = serde_json::Map::new();
                tls_map.insert("enabled".into(), serde_json::Value::Bool(true));
                if let Some(sni) = &p.servername {
                    tls_map.insert("server_name".into(), serde_json::Value::String(sni.clone()));
                }
                map.insert("tls".into(), serde_json::Value::Object(tls_map));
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
                if p.tls.unwrap_or(false) {
                    let mut tls_map = serde_json::Map::new();
                    tls_map.insert("enabled".into(), serde_json::Value::Bool(true));
                    if let Some(sni) = &p.servername {
                        tls_map
                            .insert("server_name".into(), serde_json::Value::String(sni.clone()));
                    }
                    map.insert("tls".into(), serde_json::Value::Object(tls_map));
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
            }
            "hysteria2" | "hy2" => {
                map.insert("type".into(), serde_json::Value::String("hysteria2".into()));
                if let Some(pass) = p
                    .auth
                    .as_deref()
                    .or(p.password.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    map.insert(
                        "password".into(),
                        serde_json::Value::String(pass.to_string()),
                    );
                }
                let (obfs, obfs_pw) = extract_hysteria2_obfs(&p.extra);
                if let Some(obfs_type) = obfs {
                    let mut obfs_map = serde_json::Map::new();
                    obfs_map.insert("type".into(), serde_json::Value::String(obfs_type));
                    if let Some(pw) = obfs_pw {
                        obfs_map.insert("password".into(), serde_json::Value::String(pw));
                    }
                    map.insert("obfs".into(), serde_json::Value::Object(obfs_map));
                }
                if let Some(ports) = extract_hysteria2_ports(&p.extra) {
                    let server_ports: Vec<serde_json::Value> = ports
                        .split(',')
                        .filter(|s| !s.is_empty())
                        .map(|seg| {
                            let range = if seg.contains('-') {
                                seg.replace('-', ":")
                            } else {
                                format!("{seg}:{seg}")
                            };
                            serde_json::Value::String(range)
                        })
                        .collect();
                    if !server_ports.is_empty() {
                        map.insert(
                            "server_ports".into(),
                            serde_json::Value::Array(server_ports),
                        );
                    }
                }
                if let Some(secs) = extract_hysteria2_hop_interval(&p.extra) {
                    map.insert(
                        "hop_interval".into(),
                        serde_json::Value::String(format!("{secs}s")),
                    );
                }
                let mut tls_map = serde_json::Map::new();
                tls_map.insert("enabled".into(), serde_json::Value::Bool(true));
                if let Some(sni) = p
                    .servername
                    .as_deref()
                    .or(p.sni.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    tls_map.insert(
                        "server_name".into(),
                        serde_json::Value::String(sni.to_string()),
                    );
                }
                if p.skip_cert_verify.unwrap_or(false)
                    || p.insecure.unwrap_or(false)
                    || extra_bool_true(&p.extra, &["skip-cert-verify", "insecure"])
                {
                    tls_map.insert("insecure".into(), serde_json::Value::Bool(true));
                }
                let alpn = extract_hysteria2_alpn(p);
                if !alpn.is_empty() {
                    tls_map.insert(
                        "alpn".into(),
                        serde_json::Value::Array(
                            alpn.into_iter().map(serde_json::Value::String).collect(),
                        ),
                    );
                }
                map.insert("tls".into(), serde_json::Value::Object(tls_map));
            }
            _ => {
                map.insert("type".into(), serde_json::Value::String(ntype.clone()));
                if let Some(pass) = &p.password {
                    map.insert("password".into(), serde_json::Value::String(pass.clone()));
                }
            }
        }

        // WS transport
        if p.network.as_deref().unwrap_or("tcp") == "ws" {
            let mut trans_map = serde_json::Map::new();
            trans_map.insert("type".into(), serde_json::Value::String("ws".into()));
            if let Some(wo) = &p.ws_opts {
                if let Some(path) = wo.get("path").and_then(|v| v.as_str()) {
                    trans_map.insert("path".into(), serde_json::Value::String(path.to_string()));
                }
                if let Some(host) = wo
                    .get("headers")
                    .and_then(|h| h.get("Host"))
                    .and_then(|v| v.as_str())
                {
                    let mut h_map = serde_json::Map::new();
                    h_map.insert("Host".into(), serde_json::Value::String(host.to_string()));
                    trans_map.insert("headers".into(), serde_json::Value::Object(h_map));
                }
            }
            map.insert("transport".into(), serde_json::Value::Object(trans_map));
        }

        node_tags.push(p.name.clone());
        if !is_virtual_info_node(p) {
            auto_test_tags.push(p.name.clone());
        }
        outbounds.push(serde_json::Value::Object(map));
    }

    let region_groups = collect_region_auto_groups(proxies);

    // Master selector: auto + region url-test + nodes + direct (Clash-parity)
    let mut selector_outbounds = vec!["⚡ 自动优选".to_string()];
    for (name, _) in &region_groups {
        selector_outbounds.push(name.clone());
    }
    selector_outbounds.extend(node_tags.iter().cloned());
    selector_outbounds.push("direct".to_string());
    selector_outbounds.dedup();

    let mut scenario_outbounds = vec!["🚀 节点选择".to_string(), "⚡ 自动优选".to_string()];
    for (name, _) in &region_groups {
        scenario_outbounds.push(name.clone());
    }
    scenario_outbounds.push("direct".to_string());
    scenario_outbounds.dedup();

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
            "url": profile.url,
            "interval": profile.interval_label(),
            "tolerance": profile.tolerance
        }),
    ];

    for (name, members) in &region_groups {
        final_outbounds.push(serde_json::json!({
            "type": "urltest",
            "tag": name,
            "outbounds": members,
            "url": profile.url,
            "interval": profile.interval_label(),
            "tolerance": profile.tolerance
        }));
    }

    // Scenario selectors matching Clash converter / aggregator
    for (tag, outs) in [
        ("🤖 AI 专线", scenario_outbounds.clone()),
        ("🎬 国际流媒体", scenario_outbounds.clone()),
        ("📲 Telegram", scenario_outbounds.clone()),
        (
            "🐟 漏网之鱼",
            vec!["🚀 节点选择".to_string(), "direct".to_string()],
        ),
    ] {
        final_outbounds.push(serde_json::json!({
            "type": "selector",
            "tag": tag,
            "outbounds": outs
        }));
    }

    final_outbounds.extend(outbounds);
    final_outbounds.push(serde_json::json!({ "type": "direct", "tag": "direct" }));
    final_outbounds.push(serde_json::json!({ "type": "block", "tag": "block" }));
    final_outbounds.push(serde_json::json!({ "type": "dns", "tag": "dns-out" }));

    let config = serde_json::json!({
        "dns": {
            "servers": [
                { "tag": "dns-remote", "address": "https://1.1.1.1/dns-query", "detour": "🚀 节点选择" },
                { "tag": "dns-direct", "address": "223.5.5.5", "detour": "direct" },
                { "tag": "dns-block", "address": "rcode://success" }
            ],
            "rules": [
                { "outbound": "any", "server": "dns-direct" },
                { "geosite": "cn", "server": "dns-direct" }
            ],
            "strategy": "prefer_ipv4"
        },
        "outbounds": final_outbounds,
        "route": {
            "rules": [
                { "protocol": "dns", "outbound": "dns-out" },
                { "domain_suffix": ["wmxhub.com"], "outbound": "direct" },
                { "geosite": "category-ads-all", "outbound": "block" },
                { "geosite": "category-ai-!cn", "outbound": "🤖 AI 专线" },
                { "domain_suffix": ["openai.com", "chatgpt.com", "anthropic.com", "claude.ai"], "outbound": "🤖 AI 专线" },
                { "geosite": "youtube", "outbound": "🎬 国际流媒体" },
                { "geosite": "netflix", "outbound": "🎬 国际流媒体" },
                { "geosite": "disney", "outbound": "🎬 国际流媒体" },
                { "geosite": "spotify", "outbound": "🎬 国际流媒体" },
                { "domain_suffix": ["youtube.com", "netflix.com", "disneyplus.com", "spotify.com"], "outbound": "🎬 国际流媒体" },
                { "geosite": "telegram", "outbound": "📲 Telegram" },
                { "domain_suffix": ["telegram.org", "t.me"], "outbound": "📲 Telegram" },
                { "geosite": "github", "outbound": "🚀 节点选择" },
                { "geosite": "private", "outbound": "direct" },
                { "geosite": "cn", "outbound": "direct" },
                { "geosite": "geolocation-!cn", "outbound": "🚀 节点选择" },
                { "geoip": "cn", "outbound": "direct" },
                { "geoip": "private", "outbound": "direct" }
            ],
            "auto_detect_interface": true,
            "final": "🐟 漏网之鱼"
        }
    });

    serde_json::to_string_pretty(&config).unwrap_or_default()
}

/// Human-readable label for a resolved subscription target format.
pub fn describe_client_target(target: &str) -> &'static str {
    match target.to_lowercase().as_str() {
        "singbox" | "sing-box" | "sfa" | "sfi" | "sfm" => {
            "Sing-Box JSON（场景分流 + 地区 url-test）"
        }
        "surge" | "surge-conf" => "Surge 完整配置（策略组 + 规则）",
        "surge-list" => "Surge Proxy List（仅节点列表 / policy-path）",
        "shadowrocket" => "Shadowrocket YAML（远程 RULE-SET + 降级提示）",
        "base64" => "Base64 节点列表",
        "quanx" | "quantumult" | "quantumultx" => "Quantumult X",
        "loon" => "Loon",
        "clash" | "mihomo" | "clash.meta" => "Clash / Mihomo YAML",
        _ => "Clash / Mihomo YAML（默认）",
    }
}

/// Resolve delivery format from explicit query, path, or User-Agent sniff.
/// Returns `(target, source)` where source is `query` | `path` | `ua`.
pub fn resolve_client_target(
    path: &str,
    query_target: Option<&str>,
    ua: &str,
) -> (&'static str, &'static str) {
    if let Some(raw) = query_target.map(str::trim).filter(|s| !s.is_empty()) {
        let normalized = normalize_target_name(raw);
        return (normalized, "query");
    }

    let path_l = path.to_lowercase();
    if path_l.contains("singbox") || path_l.contains("sing-box") || path_l.contains("sb.json") {
        return ("singbox", "path");
    }
    if path_l.contains("surge.list") {
        return ("surge-list", "path");
    }
    if path_l.contains("surge.conf") || path_l.ends_with("/surge") || path_l.contains("/surge?") {
        return ("surge", "path");
    }
    if path_l.contains("surge") {
        // /api/surge defaults to full conf; .list is handled above
        return ("surge", "path");
    }
    if path_l.contains("shadowrocket.yaml") {
        return ("shadowrocket", "path");
    }
    if path_l.contains("shadowrocket") {
        return ("base64", "path");
    }
    if path_l.contains("base64") || path_l.contains("sub.txt") || path_l.contains("nodes.txt") {
        return ("base64", "path");
    }
    if path_l.contains("clash") {
        return ("clash", "path");
    }

    (detect_client_target(ua), "ua")
}

fn normalize_target_name(raw: &str) -> &'static str {
    match raw.to_lowercase().as_str() {
        "singbox" | "sing-box" | "sfa" | "sfi" | "sfm" => "singbox",
        "surge" | "surge-conf" => "surge",
        "surge-list" | "surgelist" => "surge-list",
        "shadowrocket" => "base64",
        "base64" | "raw" | "nodes" | "links" => "base64",
        "quanx" | "quantumult" | "quantumultx" | "quantumult_x" => "quanx",
        "loon" => "loon",
        "clash" | "mihomo" | "clash.meta" => "clash",
        other if other.contains("sing") => "singbox",
        other if other.contains("surge") => "surge",
        _ => "clash",
    }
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
    use std::path::PathBuf;
    use std::process::Command;

    fn singbox_validation_binary() -> Option<PathBuf> {
        let path = std::env::var("SUBHUB_SINGBOX_BIN").unwrap_or_else(|_| "/tmp/sing-box".into());
        let candidate = PathBuf::from(path);
        candidate.is_file().then_some(candidate)
    }

    #[test]
    fn shadowrocket_strips_mihomo_proxy_group_and_root_keys() {
        let yaml = r#"
proxies:
  - name: node1
    type: ss
    server: 1.2.3.4
    port: 443
    cipher: aes-256-gcm
    password: x
proxy-groups:
  - name: 🚀 节点选择
    type: select
    icon: https://fastly.jsdelivr.net/gh/Koolson/Qure@master/IconSet/Color/Rocket.png
    proxies: [⚡ 自动优选 · 自动切换]
  - name: ⚡ 自动优选 · 自动切换
    type: url-test
    hidden: true
    lazy: true
    url: http://www.gstatic.com/generate_204
    interval: 300
    tolerance: 50
    proxies: [node1]
rules: [MATCH,🚀 节点选择]
dns:
  enable: true
  direct-nameserver: [223.5.5.5]
  fallback: [https://1.1.1.1/dns-query]
  nameserver-policy:
    "geosite:cn,private": [223.5.5.5]
tun:
  enable: true
"#;
        let result = convert_to_shadowrocket_config(yaml).unwrap();
        let config: serde_yaml::Value = serde_yaml::from_str(&result).unwrap();
        assert!(!result.contains("\nicon:"));
        assert!(!result.contains("\nhidden:"));
        assert!(!result.contains("\nlazy:"));
        assert!(!result.contains("\ntun:"));
        assert!(config.get("dns").is_none());
        assert!(result.contains("⚡ 自动优选 · 自动切换"));
        assert!(result.contains("node1"));
    }

    #[test]
    fn shadowrocket_drops_nested_builtin_groups_and_rewrites_refs() {
        let yaml = r#"
proxies:
  - name: hk-node
    type: ss
    server: hk.example.com
    port: 443
    cipher: aes-256-gcm
    password: x
proxy-groups:
  - name: 🚀 节点选择
    type: select
    proxies:
      - ⚡ 自动优选 · 自动切换
      - "[内置] 香港 · 自动切换"
      - "[内置] 手动选择 · 固定线路"
      - DIRECT
  - name: ⚡ 自动优选 · 自动切换
    type: url-test
    proxies: [hk-node]
  - name: "[内置] 香港 · 自动切换"
    type: url-test
    hidden: true
    proxies: [hk-node]
  - name: 🇭🇰 香港 · 自动切换
    type: url-test
    proxies: [hk-node]
  - name: "[内置] 手动选择 · 固定线路"
    type: select
    hidden: true
    proxies: [hk-node]
  - name: 🎯 手动选择 · 固定线路
    type: select
    proxies: [hk-node]
rules:
  - MATCH,🚀 节点选择
  - DOMAIN-SUFFIX,example.com,[内置] 香港 · 自动切换
"#;
        let result = convert_to_shadowrocket_config(yaml).unwrap();
        let config: serde_yaml::Value = serde_yaml::from_str(&result).unwrap();
        let groups = config["proxy-groups"].as_sequence().unwrap();
        assert!(groups.iter().all(|group| {
            group["name"]
                .as_str()
                .is_none_or(|name| !name.starts_with("[内置] "))
        }));
        for group in groups {
            if let Some(members) = group["proxies"].as_sequence() {
                assert!(members.iter().all(|member| {
                    member
                        .as_str()
                        .is_none_or(|name| !name.starts_with("[内置] "))
                }));
            }
        }
        let master = groups
            .iter()
            .find(|group| group["name"] == "🚀 节点选择")
            .unwrap();
        let members: Vec<&str> = master["proxies"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();
        assert_eq!(
            members,
            vec![
                "⚡ 自动优选 · 自动切换",
                "🇭🇰 香港 · 自动切换",
                "🎯 手动选择 · 固定线路",
                "DIRECT"
            ]
        );
        assert!(result.contains("🇭🇰 香港 · 自动切换"));
        assert!(result.contains("🎯 手动选择 · 固定线路"));
        assert!(!result.contains("[内置]"));
        assert!(result.contains("DOMAIN-SUFFIX,example.com,🇭🇰 香港 · 自动切换"));
    }

    #[test]
    fn shadowrocket_config_keeps_groups_and_filters_virtual_info_nodes() {
        let yaml = r#"
proxies:
  - name: 🇭🇰 香港节点
    type: ss
    server: hk.example.com
    port: 443
  - name: 📊 流量信息
    type: ss
    server: 198.18.0.1
    port: 80
proxy-groups:
  - name: 🚀 节点选择
    type: select
    proxies: [🇭🇰 香港 · 自动切换, 📊 流量信息]
  - name: 🇭🇰 香港 · 自动切换
    type: url-test
    proxies: [🇭🇰 香港节点]
rules: [MATCH, 🚀 节点选择]
"#;

        let result = convert_to_shadowrocket_config(yaml).unwrap();
        assert!(result.contains("远程 RULE-SET"));
        let config: serde_yaml::Value = serde_yaml::from_str(&result).unwrap();
        assert_eq!(config["proxies"].as_sequence().unwrap().len(), 1);
        assert!(result.contains("🇭🇰 香港 · 自动切换"));
        assert!(!result.contains("📊 流量信息"));
    }

    #[test]
    fn shadowrocket_rewrites_geosite_into_remote_rule_sets() {
        let yaml = r#"
proxies: []
proxy-groups: []
rules:
  - GEOSITE,category-ads-all,REJECT
  - DOMAIN-SUFFIX,v2ex.com,DIRECT
  - GEOSITE,private,DIRECT
  - GEOSITE,cn,DIRECT
  - GEOSITE,geolocation-!cn,🚀 节点选择
  - GEOSITE,tld-!cn,🚀 节点选择
  - GEOIP,CN,DIRECT,no-resolve
  - AND,((NETWORK,udp),(DST-PORT,443)),REJECT
  - MATCH,🐟 漏网之鱼
"#;
        let result = convert_to_shadowrocket_config(yaml).unwrap();
        assert!(result.contains("墙内/离线导致 RULE-SET"));
        assert!(result.contains("&target=shadowrocket"));
        assert!(!result.contains("GEOSITE"));
        assert!(!result.contains("AND,"));
        assert!(!result.contains("RULE-SET,https://"));

        let config: serde_yaml::Value = serde_yaml::from_str(&result).unwrap();
        let providers = config["rule-providers"].as_mapping().unwrap();
        for name in ["reject", "private", "china", "proxy", "global"] {
            let entry = providers
                .get(serde_yaml::Value::from(name))
                .and_then(serde_yaml::Value::as_mapping)
                .unwrap_or_else(|| panic!("missing provider {name}"));
            assert_eq!(
                entry
                    .get(serde_yaml::Value::from("type"))
                    .and_then(serde_yaml::Value::as_str),
                Some("http")
            );
            assert_eq!(
                entry
                    .get(serde_yaml::Value::from("behavior"))
                    .and_then(serde_yaml::Value::as_str),
                Some("classical")
            );
            assert!(entry
                .get(serde_yaml::Value::from("url"))
                .and_then(serde_yaml::Value::as_str)
                .is_some_and(|url| url.starts_with(
                    "https://testingcf.jsdelivr.net/gh/blackmatrix7/ios_rule_script@master/rule/Clash/"
                )));
            assert_eq!(
                entry
                    .get(serde_yaml::Value::from("interval"))
                    .and_then(serde_yaml::Value::as_u64),
                Some(86400)
            );
            assert!(entry.get(serde_yaml::Value::from("format")).is_none());
        }

        let rules: Vec<&str> = config["rules"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();
        let idx = |needle: &str| {
            rules
                .iter()
                .position(|rule| *rule == needle)
                .unwrap_or_else(|| panic!("missing rule {needle}"))
        };

        assert!(rules.contains(&"RULE-SET,reject,REJECT"));
        assert!(rules.contains(&"RULE-SET,private,DIRECT"));
        assert!(rules.contains(&"RULE-SET,china,DIRECT"));
        assert!(rules.contains(&"RULE-SET,proxy,🚀 节点选择"));
        assert!(rules.contains(&"RULE-SET,global,🚀 节点选择"));
        assert!(rules.contains(&"DOMAIN-SUFFIX,v2ex.com,DIRECT"));
        assert!(rules.contains(&"DOMAIN-SUFFIX,baidu.com,DIRECT"));
        assert!(rules.contains(&"DOMAIN-SUFFIX,cn,DIRECT"));
        assert!(rules.contains(&"DOMAIN-SUFFIX,google.com,🚀 节点选择"));
        assert!(rules.contains(&"DOMAIN-SUFFIX,x.com,🚀 节点选择"));
        assert!(rules.contains(&"DOMAIN-SUFFIX,googlevideo.com,🚀 节点选择"));
        assert!(rules.contains(&"GEOIP,CN,DIRECT"));
        assert!(!rules.contains(&"GEOIP,CN,DIRECT,no-resolve"));
        assert!(rules.contains(&"MATCH,🐟 漏网之鱼"));

        let china_rule = idx("RULE-SET,china,DIRECT");
        let cn_fallback = idx("DOMAIN-SUFFIX,baidu.com,DIRECT");
        let proxy_rule = idx("RULE-SET,proxy,🚀 节点选择");
        let proxy_fallback = idx("DOMAIN-SUFFIX,google.com,🚀 节点选择");
        let geoip = idx("GEOIP,CN,DIRECT");
        let final_match = idx("MATCH,🐟 漏网之鱼");
        assert!(
            china_rule < cn_fallback
                && cn_fallback < proxy_rule
                && proxy_rule < proxy_fallback
                && proxy_fallback < geoip
                && geoip < final_match
        );
    }

    #[test]
    fn shadowrocket_drops_clash_only_rules_and_sanitizes_node_names() {
        let yaml = r#"
geodata-mode: true
geox-url:
  geoip: https://example.com/geoip.dat
  geosite: https://example.com/geosite.dat
rule-providers:
  applications:
    type: http
    behavior: classical
    format: yaml
    url: https://example.com/applications.txt
    path: ./ruleset/applications.yaml
    interval: 86400
proxies:
  - name: 🇭🇰 [HK Source] HK-Node
    type: ss
    server: hk.example.com
    port: 443
    cipher: aes-256-gcm
    password: x
  - name: 🇭🇰 HK Source HK-Node
    type: ss
    server: hk2.example.com
    port: 443
    cipher: aes-256-gcm
    password: y
proxy-groups:
  - name: ⚡ 自动优选 · 自动切换
    type: url-test
    proxies:
      - 🇭🇰 [HK Source] HK-Node
      - 🇭🇰 HK Source HK-Node
  - name: 🎯 手动选择 · 固定线路
    type: select
    proxies:
      - 🇭🇰 [HK Source] HK-Node
rules:
  - PROCESS-NAME,WeChat,DIRECT
  - RULE-SET,applications,DIRECT
  - DOMAIN-SUFFIX,example.com,🇭🇰 [HK Source] HK-Node
  - MATCH,⚡ 自动优选 · 自动切换
"#;
        let result = convert_to_shadowrocket_config(yaml).unwrap();
        let config: serde_yaml::Value = serde_yaml::from_str(&result).unwrap();
        assert!(config.get("geodata-mode").is_none());
        assert!(config.get("geox-url").is_none());
        assert!(config.get("rule-providers").is_none());
        assert!(!result.contains("PROCESS-NAME"));
        assert!(!result.contains("RULE-SET,applications"));
        assert!(!result.contains("[HK Source]"));
        assert!(!result.contains('['));
        assert!(!result.contains(']'));

        let names: Vec<&str> = config["proxies"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|proxy| proxy["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            vec!["🇭🇰 HK Source HK-Node", "🇭🇰 HK Source HK-Node · 2"]
        );

        let auto = config["proxy-groups"]
            .as_sequence()
            .unwrap()
            .iter()
            .find(|group| group["name"] == "⚡ 自动优选 · 自动切换")
            .unwrap();
        let members: Vec<&str> = auto["proxies"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();
        assert_eq!(
            members,
            vec!["🇭🇰 HK Source HK-Node", "🇭🇰 HK Source HK-Node · 2"]
        );
        assert!(result.contains("DOMAIN-SUFFIX,example.com,🇭🇰 HK Source HK-Node"));
        assert!(result.contains("⚡ 自动优选 · 自动切换"));
        assert!(result.contains("MATCH,⚡ 自动优选 · 自动切换"));
    }

    #[test]
    fn shadowrocket_expands_geoip_lan_without_premature_cn_fallbacks() {
        let yaml = r#"
proxies: []
proxy-groups: []
rules:
  - GEOIP,LAN,DIRECT,no-resolve
  - GEOSITE,category-ai-!cn,🤖 AI 专线
  - GEOSITE,youtube,🎬 国际流媒体
  - GEOSITE,geolocation-!cn,🚀 节点选择
  - GEOIP,CN,DIRECT,no-resolve
  - MATCH,🐟 漏网之鱼
"#;
        let result = convert_to_shadowrocket_config(yaml).unwrap();
        let config: serde_yaml::Value = serde_yaml::from_str(&result).unwrap();
        let rules: Vec<&str> = config["rules"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();

        assert!(!rules.iter().any(|rule| rule.starts_with("GEOIP,LAN")));
        assert!(rules.contains(&"IP-CIDR,10.0.0.0/8,DIRECT,no-resolve"));
        assert!(rules.contains(&"IP-CIDR,192.168.0.0/16,DIRECT,no-resolve"));
        assert!(rules.contains(&"IP-CIDR6,fc00::/7,DIRECT,no-resolve"));
        assert!(rules.contains(&"IP-CIDR6,fe80::/10,DIRECT,no-resolve"));

        let ai_pos = rules
            .iter()
            .position(|rule| *rule == "DOMAIN-SUFFIX,openai.com,🤖 AI 专线")
            .unwrap();
        let yt_pos = rules
            .iter()
            .position(|rule| *rule == "DOMAIN-SUFFIX,youtube.com,🎬 国际流媒体")
            .unwrap();
        let baidu_pos = rules
            .iter()
            .position(|rule| *rule == "DOMAIN-SUFFIX,baidu.com,DIRECT")
            .unwrap();
        let geoip_cn_pos = rules
            .iter()
            .position(|rule| *rule == "GEOIP,CN,DIRECT")
            .unwrap();
        assert!(ai_pos < baidu_pos && yt_pos < baidu_pos && baidu_pos < geoip_cn_pos);
        assert!(!rules.contains(&"DOMAIN-SUFFIX,openai.com,🚀 节点选择"));
        assert!(!rules.contains(&"DOMAIN-SUFFIX,youtube.com,🚀 节点选择"));
        assert!(!rules.contains(&"DOMAIN-SUFFIX,googlevideo.com,🚀 节点选择"));
        assert!(rules.contains(&"DOMAIN-SUFFIX,google.com,🚀 节点选择"));
    }

    #[test]
    fn shadowrocket_sanitizes_group_names_commas_equals_and_empty_groups() {
        let yaml = r#"
proxies:
  - name: "US, Node=1 [vip]"
    type: ss
    server: us.example.com
    port: 443
    cipher: aes-256-gcm
    password: x
  - name: "Loopback Info"
    type: ss
    server: 127.0.0.1
    port: 80
  - name: "Zero Info"
    type: ss
    server: 0.0.0.0
    port: 80
proxy-groups:
  - name: "⚡ 优选 · [源A, B=1] · 自动切换"
    type: url-test
    proxies:
      - "US, Node=1 [vip]"
  - name: "Only Info"
    type: select
    proxies:
      - "Loopback Info"
      - "Zero Info"
rules:
  - "DOMAIN-SUFFIX,example.com,US, Node=1 [vip]"
  - "IP-CIDR,1.1.1.1/32,US, Node=1 [vip],no-resolve"
  - "MATCH,⚡ 优选 · [源A, B=1] · 自动切换"
"#;
        let result = convert_to_shadowrocket_config(yaml).unwrap();
        let config: serde_yaml::Value = serde_yaml::from_str(&result).unwrap();

        let proxies = config["proxies"].as_sequence().unwrap();
        assert_eq!(proxies.len(), 1);
        assert_eq!(proxies[0]["name"].as_str(), Some("US Node1 vip"));

        let groups = config["proxy-groups"].as_sequence().unwrap();
        assert_eq!(
            groups[0]["name"].as_str(),
            Some("⚡ 优选 · 源A B1 · 自动切换")
        );
        assert_eq!(
            groups[0]["proxies"].as_sequence().unwrap()[0].as_str(),
            Some("US Node1 vip")
        );
        assert_eq!(groups[1]["name"].as_str(), Some("Only Info"));
        assert_eq!(
            groups[1]["proxies"].as_sequence().unwrap()[0].as_str(),
            Some("DIRECT")
        );

        let rules: Vec<&str> = config["rules"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();
        assert!(rules.contains(&"DOMAIN-SUFFIX,example.com,US Node1 vip"));
        assert!(rules.contains(&"IP-CIDR,1.1.1.1/32,US Node1 vip,no-resolve"));
        assert!(rules.contains(&"MATCH,⚡ 优选 · 源A B1 · 自动切换"));
    }

    #[test]
    fn shadowrocket_end_to_end_default_config_referential_integrity() {
        let yaml = r#"
mixed-port: 7890
mode: rule
tun:
  enable: true
geodata-mode: true
dns:
  enable: true
  direct-nameserver: [223.5.5.5]
  fallback: [https://1.1.1.1/dns-query]
  nameserver-policy:
    "geosite:cn,private": [223.5.5.5]
rule-providers:
  applications:
    type: http
    behavior: classical
    format: yaml
    url: https://example.com/applications.txt
    path: ./ruleset/applications.yaml
    interval: 86400
proxies:
  - name: "🇭🇰 [机场] 香港01"
    type: ss
    server: hk.example.com
    port: 443
    cipher: aes-256-gcm
    password: x
  - name: "📅 到期时间"
    type: ss
    server: 198.18.0.1
    port: 80
proxy-groups:
  - name: "🚀 节点选择"
    type: select
    icon: https://example.com/rocket.png
    proxies:
      - "⚡ 自动优选 · 自动切换"
      - "[内置] 香港 · 自动切换"
      - "[内置] 手动选择 · 固定线路"
      - DIRECT
  - name: "⚡ 自动优选 · 自动切换"
    type: url-test
    hidden: true
    proxies:
      - "🇭🇰 [机场] 香港01"
  - name: "[内置] 香港 · 自动切换"
    type: url-test
    hidden: true
    proxies:
      - "🇭🇰 [机场] 香港01"
  - name: "🇭🇰 香港 · 自动切换"
    type: url-test
    proxies:
      - "🇭🇰 [机场] 香港01"
  - name: "[内置] 手动选择 · 固定线路"
    type: select
    hidden: true
    proxies:
      - "🇭🇰 [机场] 香港01"
  - name: "🎯 手动选择 · 固定线路"
    type: select
    proxies:
      - "🇭🇰 [机场] 香港01"
  - name: "🤖 AI 专线"
    type: select
    proxies:
      - "🚀 节点选择"
      - DIRECT
  - name: "🎬 国际流媒体"
    type: select
    proxies:
      - "🚀 节点选择"
      - DIRECT
  - name: "🐟 漏网之鱼"
    type: select
    proxies:
      - DIRECT
      - "🚀 节点选择"
rules:
  - PROCESS-NAME,WeChat,DIRECT
  - RULE-SET,applications,DIRECT
  - GEOSITE,private,DIRECT
  - GEOIP,LAN,DIRECT,no-resolve
  - GEOSITE,category-ads-all,REJECT
  - GEOSITE,category-ai-!cn,🤖 AI 专线
  - GEOSITE,youtube,🎬 国际流媒体
  - GEOSITE,cn,DIRECT
  - GEOSITE,geolocation-!cn,🚀 节点选择
  - GEOSITE,tld-!cn,🚀 节点选择
  - GEOIP,CN,DIRECT,no-resolve
  - MATCH,🐟 漏网之鱼
"#;
        let result = convert_to_shadowrocket_config(yaml).unwrap();
        let config: serde_yaml::Value = serde_yaml::from_str(&result).unwrap();

        assert!(config.get("dns").is_none());
        assert!(config.get("tun").is_none());
        assert!(config.get("geodata-mode").is_none());
        assert!(!result.contains("[内置]"));
        assert!(!result.contains("PROCESS-NAME"));
        assert!(!result.contains("RULE-SET,https://"));

        let providers = config["rule-providers"].as_mapping().unwrap();
        assert!(!providers.contains_key(serde_yaml::Value::from("applications")));

        let mut valid_policies: HashSet<&str> =
            SHADOWROCKET_RESERVED_POLICIES.iter().copied().collect();
        for proxy in config["proxies"].as_sequence().unwrap() {
            valid_policies.insert(proxy["name"].as_str().unwrap());
        }
        let groups = config["proxy-groups"].as_sequence().unwrap();
        for group in groups {
            valid_policies.insert(group["name"].as_str().unwrap());
        }
        for group in groups {
            for member in group["proxies"].as_sequence().unwrap() {
                let name = member.as_str().unwrap();
                assert!(
                    valid_policies.contains(name),
                    "group member {name:?} missing from valid targets"
                );
            }
        }

        let rules: Vec<&str> = config["rules"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();
        for rule in &rules {
            if let Some(rest) = rule.strip_prefix("RULE-SET,") {
                let mut parts = rest.split(',');
                let provider = parts.next().unwrap();
                let policy = parts.next().unwrap();
                assert!(
                    providers.contains_key(serde_yaml::Value::from(provider)),
                    "RULE-SET provider {provider:?} missing"
                );
                assert!(
                    valid_policies.contains(policy),
                    "RULE-SET policy {policy:?} missing"
                );
            }
        }

        let google_pos = rules
            .iter()
            .position(|rule| *rule == "DOMAIN-SUFFIX,google.com,🚀 节点选择")
            .unwrap();
        let geoip_pos = rules
            .iter()
            .position(|rule| *rule == "GEOIP,CN,DIRECT")
            .unwrap();
        let match_pos = rules
            .iter()
            .position(|rule| *rule == "MATCH,🐟 漏网之鱼")
            .unwrap();
        assert!(google_pos < geoip_pos && geoip_pos < match_pos);
    }

    #[test]
    fn resolve_client_target_prefers_query_over_ua() {
        assert_eq!(
            resolve_client_target("/api/sub", Some("singbox"), "Surge/5.0"),
            ("singbox", "query")
        );
        assert_eq!(
            resolve_client_target("/api/surge.list", None, "Clash"),
            ("surge-list", "path")
        );
        assert_eq!(
            resolve_client_target("/api/surge", None, "Clash"),
            ("surge", "path")
        );
        assert_eq!(
            resolve_client_target("/api/sub", Some("shadowrocket"), "Clash"),
            ("base64", "query")
        );
        assert_eq!(
            resolve_client_target("/api/shadowrocket", None, "Clash"),
            ("base64", "path")
        );
        assert_eq!(
            resolve_client_target("/api/shadowrocket.yaml", None, "Shadowrocket/2.2.0"),
            ("shadowrocket", "path")
        );
        assert_eq!(
            resolve_client_target("/api/sub", None, "SFA/1.8.0"),
            ("singbox", "ua")
        );
        assert!(describe_client_target("surge").contains("完整配置"));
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
                "public-key": "yujwsdpWEsz3JcvK9xEB76bl3AsHsVZL2eLD72G24po",
                "short-id": "6ba85179e30d4fc2"
            })),
            ..Default::default()
        };

        let list = vec![node];

        // 1. Sing-box JSON test (Clash-parity scenario + route)
        let sb_json = convert_to_singbox_json(&list);
        let parsed_sb: serde_json::Value =
            serde_json::from_str(&sb_json).expect("sing-box JSON must parse");
        assert!(parsed_sb.get("outbounds").is_some());
        assert!(sb_json.contains("\"type\": \"vless\""));
        assert!(sb_json.contains("\"server_name\": \"example.com\""));
        assert!(sb_json.contains("\"public_key\": \"yujwsdpWEsz3JcvK9xEB76bl3AsHsVZL2eLD72G24po\""));
        assert!(sb_json.contains("\"tag\": \"🚀 节点选择\""));
        assert!(sb_json.contains("\"tag\": \"⚡ 自动优选\""));
        assert!(sb_json.contains("\"tag\": \"🤖 AI 专线\""));
        assert!(sb_json.contains("\"tag\": \"🎬 国际流媒体\""));
        assert!(sb_json.contains("\"tag\": \"📲 Telegram\""));
        assert!(sb_json.contains("\"tag\": \"🐟 漏网之鱼\""));
        assert!(sb_json.contains("category-ai-!cn"));
        assert!(sb_json.contains("geolocation-!cn"));
        assert!(sb_json.contains("\"final\": \"🐟 漏网之鱼\""));

        if let Some(singbox_bin) = singbox_validation_binary() {
            let tmp_path = format!("/tmp/unit_test_singbox_{}.json", std::process::id());
            std::fs::write(&tmp_path, &sb_json).unwrap();
            let output = Command::new(&singbox_bin)
                .args(["check", "-c", &tmp_path])
                .output()
                .expect("failed to execute sing-box check");
            let _ = std::fs::remove_file(&tmp_path);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success(),
                "sing-box kernel validation failed!\nSTDOUT:\n{stdout}\nSTDERR:\n{stderr}"
            );
        }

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
        let clash_yaml = build_clash_yaml_from_nodes(&list, true, "default");
        assert!(clash_yaml.contains("mixed-port: 7890"));
        assert!(clash_yaml.contains("🚀 节点选择"));
        assert!(clash_yaml.contains("US-Node"));

        // 5. Clash Proxies only test
        let proxies_yaml = convert_to_clash_proxies_only(&list);
        assert!(proxies_yaml.starts_with("proxies:"));
        assert!(proxies_yaml.contains("US-Node"));

        // 6. Surge conf test (full conf with scenario groups + RULE-SET)
        let surge_conf = convert_to_surge_conf(&list);
        assert!(surge_conf.contains("[Proxy]"));
        assert!(surge_conf.contains("US-Node = vless, 1.2.3.4, 443"));
        assert!(surge_conf.contains("🤖 AI 专线 = select"));
        assert!(surge_conf.contains("🎬 国际流媒体 = select"));
        assert!(surge_conf.contains("RULE-SET,"));
        assert!(surge_conf.contains("FINAL,🐟 漏网之鱼"));

        // 7. Loon conf test
        let loon_conf = convert_to_loon_conf(&list);
        assert!(loon_conf.contains("[Proxy]"));
        assert!(loon_conf.contains("US-Node = vless,1.2.3.4,443"));

        // 8. Quantumult X test
        let qx_conf = convert_to_quanx_conf(&list);
        assert!(qx_conf.contains("[server_local]"));
        assert!(qx_conf.contains("vless=1.2.3.4:443"));

        // 9. Raw links test
        let raw = convert_to_raw_links(&list);
        assert!(raw.starts_with("vless://"));
    }

    #[test]
    fn proxy_to_uri_includes_vless_flow_when_present() {
        let mut node = ProxyNode {
            name: "US-Vision".into(),
            node_type: "vless".into(),
            server: "1.2.3.4".into(),
            port: 443,
            uuid: Some("11111111-2222-3333-4444-555555555555".into()),
            cipher: Some("none".into()),
            network: Some("tcp".into()),
            flow: Some("xtls-rprx-vision".into()),
            servername: Some("example.com".into()),
            client_fingerprint: Some("chrome".into()),
            reality_opts: Some(serde_json::json!({
                "public-key": "test-pbk",
                "short-id": "abcd"
            })),
            ..Default::default()
        };

        let uri = proxy_to_uri(&node).unwrap();
        assert!(uri.contains("flow=xtls-rprx-vision"));
        assert!(uri.contains("security=reality"));
        assert!(uri.contains("pbk=test-pbk"));
        assert!(uri.contains("sid=abcd"));

        node.flow = Some("   ".into());
        let blank_uri = proxy_to_uri(&node).unwrap();
        assert!(!blank_uri.contains("flow="));

        node.flow = None;
        let none_uri = proxy_to_uri(&node).unwrap();
        assert!(!none_uri.contains("flow="));

        // Legacy/Clash-imported node where flow/fingerprint/reality keys live in extra or snake_case.
        let mut legacy = ProxyNode {
            name: "US-Legacy".into(),
            node_type: "vless".into(),
            server: "5.6.7.8".into(),
            port: 443,
            uuid: Some("11111111-2222-3333-4444-555555555555".into()),
            sni: Some("sni.example.com".into()),
            reality_opts: Some(serde_json::json!({
                "public_key": "legacy-pbk",
                "short_id": "1234"
            })),
            ..Default::default()
        };
        legacy
            .extra
            .insert("flow".into(), serde_json::json!("xtls-rprx-vision"));
        legacy
            .extra
            .insert("fingerprint".into(), serde_json::json!("safari"));
        let legacy_uri = proxy_to_uri(&legacy).unwrap();
        assert!(legacy_uri.contains("flow=xtls-rprx-vision"));
        assert!(legacy_uri.contains("pbk=legacy-pbk"));
        assert!(legacy_uri.contains("sid=1234"));
        assert!(legacy_uri.contains("sni=sni.example.com"));
        assert!(legacy_uri.contains("fp=safari"));

        let mut hy2 = ProxyNode {
            name: "JP-HY2".into(),
            node_type: "hy2".into(),
            server: "jp.example.com".into(),
            port: 443,
            password: Some("secret".into()),
            sni: Some("hy2.example.com".into()),
            insecure: Some(true),
            ..Default::default()
        };
        hy2.extra
            .insert("obfs".into(), serde_json::json!("salamander"));
        hy2.extra
            .insert("obfs-password".into(), serde_json::json!("my-obfs"));
        let hy2_uri = proxy_to_uri(&hy2).unwrap();
        assert!(hy2_uri.starts_with("hysteria2://"));
        assert!(hy2_uri.contains("sni=hy2.example.com"));
        assert!(hy2_uri.contains("insecure=1"));
        assert!(hy2_uri.contains("obfs=salamander"));
        assert!(hy2_uri.contains("obfs-password=my%2Dobfs"));
    }

    #[test]
    fn base64_and_raw_links_filter_virtual_info_nodes() {
        let nodes = vec![
            ProxyNode {
                name: "📊 聚合总计 | 剩余 2.30 TB".into(),
                node_type: "ss".into(),
                server: "1.2.3.4".into(),
                port: 80,
                cipher: Some("aes-256-gcm".into()),
                password: Some("x".into()),
                ..Default::default()
            },
            ProxyNode {
                name: "Loopback Info".into(),
                node_type: "ss".into(),
                server: "127.0.0.1".into(),
                port: 80,
                cipher: Some("aes-256-gcm".into()),
                password: Some("x".into()),
                ..Default::default()
            },
            ProxyNode {
                name: "US-Real".into(),
                node_type: "ss".into(),
                server: "us.example.com".into(),
                port: 443,
                cipher: Some("aes-256-gcm".into()),
                password: Some("secret".into()),
                ..Default::default()
            },
        ];

        let raw = convert_to_raw_links(&nodes);
        assert_eq!(raw.lines().count(), 1);
        assert!(raw.contains("us.example.com:443"));
        assert!(!raw.contains("127.0.0.1"));
        assert!(!raw.contains("1.2.3.4"));

        let b64 = convert_to_base64(&nodes);
        let decoded = String::from_utf8(
            base64::engine::general_purpose::STANDARD
                .decode(b64)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(decoded, raw);
    }

    #[test]
    fn hysteria2_clash_to_base64_roundtrip_and_shadowrocket_fields() {
        let fp_hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let clash_yaml = format!(
            r#"
proxies:
  - name: JP-HY2-Full
    type: hy2
    server: jp.example.com
    port: 443
    ports: "20000-50000"
    hop-interval: 30
    password: "user:pass#1"
    sni: cdn.example.com
    skip-cert-verify: true
    up: "50 Mbps"
    down: "200 Mbps"
    alpn: [h3]
    fingerprint: "{fp_hex}"
    obfs: salamander
    obfs-password: "my-obfs"
  - name: Domain-No-SNI
    type: hysteria2
    server: edge.example.com
    port: 8443
    password: "Hy2Best2024@"
    obfs: none
  - name: IPv6-No-SNI
    type: hysteria2
    server: "2001:db8::1"
    port: 443
    password: "secret"
    udp: false
"#
        );
        let parsed = crate::engine::fetcher::parse_subscription_content(&clash_yaml, "");
        assert_eq!(parsed.nodes.len(), 3);

        // 1. Clash sanitizer strips fingerprint/tls/pinSHA256/hpkp and normalizes type: hy2 -> hysteria2
        let sanitized = crate::engine::aggregator::sanitize_proxy_node_for_clash(&parsed.nodes[0]);
        assert_eq!(sanitized["type"], "hysteria2");
        assert!(sanitized.get("fingerprint").is_none());
        assert!(sanitized.get("tls").is_none());

        // 2. Base64 URI preserves every Shadowrocket-relevant Hysteria2 field
        let b64 = convert_to_base64(&parsed.nodes);
        let decoded = String::from_utf8(
            base64::engine::general_purpose::STANDARD
                .decode(b64)
                .unwrap(),
        )
        .unwrap();
        let lines: Vec<&str> = decoded.lines().collect();
        assert_eq!(lines.len(), 3);

        let full_uri = lines[0];
        assert!(full_uri.starts_with("hysteria2://user%3Apass%231@jp.example.com:443?"));
        assert!(full_uri.contains("sni=cdn.example.com"));
        assert!(full_uri.contains("peer=cdn.example.com"));
        assert!(full_uri.contains("insecure=1"));
        assert!(full_uri.contains("obfs=salamander"));
        assert!(full_uri.contains("obfs-password=my%2Dobfs"));
        assert!(full_uri.contains("mport=20000-50000"));
        assert!(full_uri.contains("hop-interval=30"));
        assert!(full_uri.contains("keepalive=30"));
        assert!(full_uri.contains("alpn=h3"));
        assert!(full_uri.contains("upmbps=50"));
        assert!(full_uri.contains("downmbps=200"));
        assert!(full_uri.contains(&format!("pinSHA256={fp_hex}")));
        assert!(full_uri.contains(&format!("hpkp={fp_hex}")));
        assert!(full_uri.contains("udp=1"));

        // Round-trip back through protocol parser
        let reparsed = crate::engine::protocol_parser::parse_node_link(full_uri, "").unwrap();
        assert_eq!(reparsed.auth.as_deref(), Some("user:pass#1"));
        assert_eq!(reparsed.sni.as_deref(), Some("cdn.example.com"));
        assert_eq!(
            reparsed.extra.get("ports").and_then(|v| v.as_str()),
            Some("20000-50000")
        );
        assert_eq!(
            reparsed.extra.get("hop-interval").and_then(|v| v.as_u64()),
            Some(30)
        );
        assert_eq!(
            reparsed.extra.get("pinSHA256").and_then(|v| v.as_str()),
            Some(fp_hex)
        );

        // Domain fallback SNI + special char password encoding + obfs=none ignored
        let domain_uri = lines[1];
        assert!(domain_uri.starts_with("hysteria2://Hy2Best2024%40@edge.example.com:8443?"));
        assert!(domain_uri.contains("sni=edge.example.com"));
        assert!(domain_uri.contains("peer=edge.example.com"));
        assert!(!domain_uri.contains("obfs="));
        assert!(domain_uri.contains("udp=1"));

        // IPv6 host bracketed, no IP SNI fallback, udp=false omits udp=1
        let v6_uri = lines[2];
        assert!(v6_uri.starts_with("hysteria2://secret@[2001:db8::1]:443"));
        assert!(!v6_uri.contains("sni="));
        assert!(!v6_uri.contains("peer="));
        assert!(!v6_uri.contains("udp=1"));
        assert!(!v6_uri.contains('?'));

        // Browser uTLS fingerprint is NOT exported as pinSHA256/hpkp
        let mut chrome_node = parsed.nodes[1].clone();
        chrome_node
            .extra
            .insert("fingerprint".into(), serde_json::json!("chrome"));
        let chrome_uri = proxy_to_uri(&chrome_node).unwrap();
        assert!(!chrome_uri.contains("pinSHA256="));
        assert!(!chrome_uri.contains("hpkp="));
    }

    #[test]
    fn shadowrocket_yaml_normalizes_hy2_and_migrates_legacy_keys() {
        let yaml = r#"
proxies:
  - name: JP-HY2
    type: hy2
    server: jp.example.com
    port: 443
    mport: "20000-50000"
    auth: "secret"
    insecure: true
    tls: true
    pinSHA256: "abcdef"
    hpkp: "abcdef"
    client-fingerprint: chrome
proxy-groups:
  - name: 🚀 节点选择
    type: select
    proxies: [JP-HY2, DIRECT]
rules:
  - MATCH,🚀 节点选择
"#;
        let out = convert_to_shadowrocket_config(yaml).unwrap();
        let cfg: serde_yaml::Value = serde_yaml::from_str(&out).unwrap();
        let p = &cfg["proxies"][0];
        assert_eq!(p["type"], "hysteria2");
        assert_eq!(p["ports"], "20000-50000");
        assert_eq!(p["password"], "secret");
        assert_eq!(p["skip-cert-verify"], true);
        assert!(p.get("mport").is_none());
        assert!(p.get("auth").is_none());
        assert!(p.get("insecure").is_none());
        assert!(p.get("tls").is_none());
        assert!(p.get("pinSHA256").is_none());
        assert!(p.get("hpkp").is_none());
        assert!(p.get("client-fingerprint").is_none());
    }
}
