//! Clash/Mihomo proxy JSON cleanup.

use crate::models::ProxyNode;

pub fn sanitize_proxy_node_for_clash(node: &ProxyNode) -> serde_json::Value {
    if let Ok(mut val) = serde_json::to_value(node) {
        if let Some(obj) = val.as_object_mut() {
            // Force name to strictly match node.name (overriding any stale name in extra)
            obj.insert("name".into(), serde_json::Value::String(node.name.clone()));

            // 1. Remove all null values
            obj.retain(|_, v| !v.is_null());

            // 2. Remove legacy snake_case keys if kebab-case exists
            for (snake, kebab) in &[
                ("reality_opts", "reality-opts"),
                ("ws_opts", "ws-opts"),
                ("grpc_opts", "grpc-opts"),
                ("h2_opts", "h2-opts"),
                ("http_opts", "http-opts"),
                ("client_fingerprint", "client-fingerprint"),
                ("skip_cert_verify", "skip-cert-verify"),
                ("alter_id", "alterId"),
            ] {
                if obj.contains_key(*kebab) {
                    obj.remove(*snake);
                }
            }

            // 3. Clean reality-opts internal keys
            if let Some(r_opts) = obj.get_mut("reality-opts").and_then(|v| v.as_object_mut()) {
                r_opts.retain(|_, v| !v.is_null());
                if let Some(pbk) = r_opts.remove("public_key") {
                    r_opts.insert("public-key".into(), pbk);
                }
                if let Some(sid) = r_opts.remove("short_id") {
                    r_opts.insert("short-id".into(), sid);
                }
            }

            // 4. Clean ws-opts internal keys
            if let Some(w_opts) = obj.get_mut("ws-opts").and_then(|v| v.as_object_mut()) {
                w_opts.retain(|_, v| !v.is_null());
            }

            // 5. Clean grpc-opts internal keys
            if let Some(g_opts) = obj.get_mut("grpc-opts").and_then(|v| v.as_object_mut()) {
                g_opts.retain(|_, v| !v.is_null());
                if let Some(svc) = g_opts
                    .remove("service_name")
                    .or_else(|| g_opts.remove("grpc_service_name"))
                {
                    g_opts.insert("grpc-service-name".into(), svc);
                }
            }

            // 6. Clean uTLS fingerprint: only allow standard browser fingerprints
            let valid_fp = [
                "chrome",
                "firefox",
                "safari",
                "ios",
                "android",
                "edge",
                "360",
                "qq",
                "random",
                "randomized",
            ];
            if let Some(fp) = obj.get("fingerprint").and_then(|v| v.as_str()) {
                if !valid_fp.contains(&fp.to_lowercase().as_str()) {
                    obj.remove("fingerprint");
                }
            }
            if let Some(fp) = obj.get("client-fingerprint").and_then(|v| v.as_str()) {
                if !valid_fp.contains(&fp.to_lowercase().as_str()) {
                    obj.remove("client-fingerprint");
                }
            }

            // 7. Clean protocol specific illegal fields
            let node_type = obj
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if node_type == "hysteria2" || node_type == "hy2" {
                obj.insert("type".into(), serde_json::Value::String("hysteria2".into()));
                if let Some(mport) = obj.remove("mport") {
                    let non_empty =
                        mport.as_str().is_some_and(|s| !s.trim().is_empty()) || mport.is_number();
                    if non_empty && !obj.contains_key("ports") {
                        obj.insert("ports".into(), mport);
                    }
                }
                if let Some(auth) = obj.remove("auth") {
                    let non_empty = auth.as_str().is_some_and(|s| !s.trim().is_empty());
                    if non_empty && !obj.contains_key("password") {
                        obj.insert("password".into(), auth);
                    }
                }
                if let Some(insecure) = obj.remove("insecure") {
                    if !obj.contains_key("skip-cert-verify") {
                        obj.insert("skip-cert-verify".into(), insecure);
                    }
                }
                obj.remove("tls");
                obj.remove("fingerprint");
                obj.remove("client-fingerprint");
                obj.remove("pinSHA256");
                obj.remove("hpkp");
            }

            // 8. Remove duplicate client-fingerprint if fingerprint is same
            if obj.contains_key("client-fingerprint") && obj.contains_key("fingerprint") {
                obj.remove("fingerprint");
            }

            return serde_json::Value::Object(obj.clone());
        }
    }
    serde_json::to_value(node).unwrap_or_default()
}
