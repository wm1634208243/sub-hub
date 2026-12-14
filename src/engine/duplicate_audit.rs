use crate::engine::fetcher::proxy_fingerprint;
use crate::engine::renamer::format_node_name;
use crate::models::{ProxyNode, UserConfig};
use std::collections::HashMap;

#[derive(Clone, Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateAudit {
    pub exact_duplicate_count: usize,
    pub same_name_different_config_count: usize,
    pub same_endpoint_different_protocol_count: usize,
    pub examples: Vec<DuplicateExample>,
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateExample {
    pub category: &'static str,
    pub name: String,
    pub first_source: String,
    pub duplicate_source: String,
    pub first_protocol: String,
    pub protocol: String,
    pub server: String,
    pub port: u16,
}

pub struct AuditSource<'a> {
    pub name: &'a str,
    pub nodes: &'a [ProxyNode],
    pub default_region: Option<&'a str>,
}

pub fn record_duplicate_example(
    audit: &mut DuplicateAudit,
    category: &'static str,
    name: &str,
    first_source: &str,
    first_protocol: &str,
    duplicate_source: &str,
    node: &ProxyNode,
) {
    const MAX_EXAMPLES: usize = 12;
    if audit.examples.len() < MAX_EXAMPLES {
        audit.examples.push(DuplicateExample {
            category,
            name: name.to_owned(),
            first_source: first_source.to_owned(),
            duplicate_source: duplicate_source.to_owned(),
            first_protocol: first_protocol.to_owned(),
            protocol: node.node_type.clone(),
            server: node.server.clone(),
            port: node.port,
        });
    }
}

/// Walk subscription sources in order and collect duplicate-node statistics.
pub fn audit_duplicates_across_sources(
    config: &UserConfig,
    sources: &[AuditSource<'_>],
    geoip_map: &HashMap<String, String>,
) -> DuplicateAudit {
    let mut duplicate_audit = DuplicateAudit::default();
    let mut seen_fingerprints: HashMap<[u8; 32], (String, String, String)> = HashMap::new();
    let mut seen_display_names: HashMap<String, ([u8; 32], String, String)> = HashMap::new();
    let mut seen_endpoints: HashMap<(String, u16), (String, String, [u8; 32])> = HashMap::new();

    for source in sources {
        for node in source.nodes {
            let fingerprint = proxy_fingerprint(node);
            if let Some((canonical_name, first_source, first_protocol)) =
                seen_fingerprints.get(&fingerprint)
            {
                record_duplicate_example(
                    &mut duplicate_audit,
                    "exact",
                    canonical_name,
                    first_source,
                    first_protocol,
                    source.name,
                    node,
                );
                duplicate_audit.exact_duplicate_count += 1;
            } else {
                seen_fingerprints.insert(
                    fingerprint,
                    (
                        node.name.clone(),
                        source.name.to_owned(),
                        node.node_type.clone(),
                    ),
                );
            }

            let geoip_country = geoip_map.get(&node.server).map(|s| s.as_str());
            let formatted = format_node_name(
                &node.name,
                &node.server,
                config.enable_auto_flags,
                config.enable_clean_ad_and_rate,
                &config.custom_rename_rules,
                source.default_region,
                geoip_country,
            );

            let duplicate_base_name = formatted.clone();
            if let Some((first_fingerprint, first_source, first_protocol)) =
                seen_display_names.get(&duplicate_base_name)
            {
                if first_fingerprint != &fingerprint {
                    duplicate_audit.same_name_different_config_count += 1;
                    record_duplicate_example(
                        &mut duplicate_audit,
                        "same-name",
                        &duplicate_base_name,
                        first_source,
                        first_protocol,
                        source.name,
                        node,
                    );
                }
            } else {
                seen_display_names.insert(
                    duplicate_base_name.clone(),
                    (fingerprint, source.name.to_owned(), node.node_type.clone()),
                );
            }

            let endpoint_key = (node.server.trim().to_lowercase(), node.port);
            if let Some((first_protocol, first_source, first_fingerprint)) =
                seen_endpoints.get(&endpoint_key)
            {
                if !first_protocol.eq_ignore_ascii_case(&node.node_type)
                    && first_fingerprint != &fingerprint
                {
                    duplicate_audit.same_endpoint_different_protocol_count += 1;
                    record_duplicate_example(
                        &mut duplicate_audit,
                        "same-endpoint-protocol",
                        &duplicate_base_name,
                        first_source,
                        first_protocol,
                        source.name,
                        node,
                    );
                }
            } else {
                seen_endpoints.insert(
                    endpoint_key,
                    (node.node_type.clone(), source.name.to_owned(), fingerprint),
                );
            }

            let _ = (config.deduplicate_nodes, duplicate_base_name);
        }
    }

    duplicate_audit
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ProxyNode;

    #[test]
    fn detects_exact_duplicates_across_sources() {
        let node = ProxyNode {
            name: "Tokyo".into(),
            node_type: "vless".into(),
            server: "node.example.com".into(),
            port: 443,
            uuid: Some("id".into()),
            ..Default::default()
        };
        let sources = [
            AuditSource {
                name: "A",
                nodes: std::slice::from_ref(&node),
                default_region: None,
            },
            AuditSource {
                name: "B",
                nodes: std::slice::from_ref(&node),
                default_region: None,
            },
        ];
        let audit =
            audit_duplicates_across_sources(&UserConfig::default(), &sources, &HashMap::new());
        assert_eq!(audit.exact_duplicate_count, 1);
        assert_eq!(audit.examples[0].first_source, "A");
        assert_eq!(audit.examples[0].duplicate_source, "B");
    }
}
