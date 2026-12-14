use crate::engine::duplicate_audit::{audit_duplicates_across_sources, AuditSource};
use crate::engine::fetcher::parse_subscription_content;
use crate::models::UserConfig;
use axum::Json;
use serde::Deserialize;

const MAX_AUDIT_SOURCE_BYTES: usize = 2 * 1024 * 1024;
const MAX_AUDIT_SOURCES: usize = 64;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditSourcePayload {
    pub name: String,
    pub content: String,
    #[serde(default)]
    pub prefix: Option<String>,
    #[serde(default)]
    pub default_region: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicDuplicateAuditPayload {
    #[serde(default)]
    pub deduplicate_nodes: Option<bool>,
    #[serde(default)]
    pub enable_auto_flags: Option<bool>,
    #[serde(default)]
    pub enable_clean_ad_and_rate: Option<bool>,
    #[serde(default)]
    pub custom_rename_rules: Option<Vec<crate::models::CustomRenameRule>>,
    pub sources: Vec<AuditSourcePayload>,
}

/// Audit duplicate nodes from raw subscription bodies. URLs are not accepted:
/// local mode fetches upstream in the browser and only sends response bodies.
pub async fn public_duplicate_audit_handler(
    Json(payload): Json<PublicDuplicateAuditPayload>,
) -> Json<serde_json::Value> {
    if payload.sources.is_empty() {
        return Json(serde_json::json!({
            "valid": false,
            "error": "至少需要一个订阅内容源"
        }));
    }
    if payload.sources.len() > MAX_AUDIT_SOURCES {
        return Json(serde_json::json!({
            "valid": false,
            "error": "单次检查的订阅源过多"
        }));
    }

    let mut config = UserConfig::default();
    if let Some(v) = payload.deduplicate_nodes {
        config.deduplicate_nodes = v;
    }
    if let Some(v) = payload.enable_auto_flags {
        config.enable_auto_flags = v;
    }
    if let Some(v) = payload.enable_clean_ad_and_rate {
        config.enable_clean_ad_and_rate = v;
    }
    if let Some(rules) = payload.custom_rename_rules {
        config.custom_rename_rules = rules;
    }

    let mut parsed_sources = Vec::new();
    let mut owned_nodes = Vec::new();
    for source in &payload.sources {
        if source.content.len() > MAX_AUDIT_SOURCE_BYTES {
            return Json(serde_json::json!({
                "valid": false,
                "error": format!("订阅「{}」内容过大", source.name)
            }));
        }
        let prefix = source.prefix.as_deref().unwrap_or("");
        let parsed = parse_subscription_content(&source.content, prefix);
        if parsed.nodes.is_empty() {
            return Json(serde_json::json!({
                "valid": false,
                "error": format!("无法从「{}」解析出节点", source.name)
            }));
        }
        owned_nodes.push(parsed.nodes);
    }

    for (index, source) in payload.sources.iter().enumerate() {
        parsed_sources.push(AuditSource {
            name: &source.name,
            nodes: &owned_nodes[index],
            default_region: source.default_region.as_deref(),
        });
    }

    let audit = audit_duplicates_across_sources(
        &config,
        &parsed_sources,
        &std::collections::HashMap::new(),
    );
    Json(serde_json::json!({
        "valid": true,
        "duplicateAudit": audit
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rejects_empty_audit_payload() {
        let response = public_duplicate_audit_handler(Json(PublicDuplicateAuditPayload {
            deduplicate_nodes: None,
            enable_auto_flags: None,
            enable_clean_ad_and_rate: None,
            custom_rename_rules: None,
            sources: vec![],
        }))
        .await;
        assert_eq!(response["valid"].as_bool(), Some(false));
    }
}
