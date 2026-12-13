//! Quota and expiry alerts that can leave the panel through a user-supplied HTTPS webhook.
//! The payload names the subscription and the reason. It never includes the subscription URL.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::models::UserConfig;
use crate::security::is_ssrf_forbidden_host;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelAlert {
    pub name: String,
    pub kind: &'static str,
    pub detail: String,
}

pub fn normalize_webhook_url(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if trimmed.len() > 500 {
        return Err("站外提醒地址太长");
    }
    let parsed = url::Url::parse(trimmed).map_err(|_| "站外提醒地址不是有效的 URL")?;
    if parsed.scheme() != "https" {
        return Err("站外提醒只接受 HTTPS 地址");
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("把密钥放在路径里，不要写进用户名或密码");
    }
    let host = parsed.host_str().ok_or("站外提醒地址缺少主机名")?;
    if is_ssrf_forbidden_host(host) {
        return Err("站外提醒不能指向本机、内网或云元数据地址");
    }
    Ok(trimmed.to_string())
}

pub fn collect_panel_alerts(
    config: &UserConfig,
    now: chrono::DateTime<chrono::Utc>,
) -> Vec<PanelAlert> {
    let quota_line = config.quota_alert_percent.clamp(50, 100);
    let expire_days = config.expire_alert_days.clamp(1, 60) as i64;
    let mut alerts = Vec::new();
    for sub in config.subscriptions.iter().filter(|sub| sub.enabled) {
        if let Some(info) = sub.user_info.as_ref() {
            let percent = info
                .get("percentUsed")
                .and_then(|value| value.as_u64())
                .or_else(|| {
                    let used = info.get("used").and_then(|value| value.as_u64())?;
                    let total = info.get("total").and_then(|value| value.as_u64())?;
                    if total == 0 {
                        return None;
                    }
                    Some(((used as f64 / total as f64) * 100.0).round() as u64)
                });
            if let Some(percent) = percent {
                if percent >= u64::from(quota_line) {
                    alerts.push(PanelAlert {
                        name: sub.name.clone(),
                        kind: "quota",
                        detail: if percent >= 100 {
                            "流量已用完".into()
                        } else {
                            format!("流量已用 {percent}%，超过 {quota_line}% 提醒线")
                        },
                    });
                }
            }
        }
        if let Some(exp) = subscription_expire(sub, now) {
            let days = (exp - now).num_days();
            if days <= expire_days {
                alerts.push(PanelAlert {
                    name: sub.name.clone(),
                    kind: "expire",
                    detail: if days <= 0 {
                        "已经到期".into()
                    } else {
                        format!("还剩 {days} 天，进入 {expire_days} 天提醒")
                    },
                });
            }
        }
    }
    alerts
}

fn subscription_expire(
    sub: &crate::models::SubscriptionItem,
    _now: chrono::DateTime<chrono::Utc>,
) -> Option<chrono::DateTime<chrono::Utc>> {
    if let Some(custom) = sub
        .custom_expire
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        if let Ok(date) = chrono::NaiveDate::parse_from_str(custom, "%Y-%m-%d") {
            return date.and_hms_opt(23, 59, 59).map(|time| time.and_utc());
        }
    }
    let expire = sub
        .user_info
        .as_ref()
        .and_then(|info| info.get("expire"))
        .and_then(|value| value.as_u64())
        .filter(|value| *value > 0)?;
    let millis = if expire > 10_000_000_000 {
        expire as i64
    } else {
        (expire as i64).saturating_mul(1000)
    };
    chrono::DateTime::from_timestamp_millis(millis)
}

pub fn alert_payload(alerts: &[PanelAlert], test: bool) -> serde_json::Value {
    serde_json::json!({
        "source": "subhub",
        "test": test,
        "alerts": alerts.iter().map(|alert| serde_json::json!({
            "name": alert.name,
            "kind": alert.kind,
            "detail": alert.detail
        })).collect::<Vec<_>>()
    })
}

fn fingerprint(url: &str, alerts: &[PanelAlert]) -> String {
    let mut body = String::from(url);
    for alert in alerts {
        body.push('\n');
        body.push_str(alert.kind);
        body.push('\n');
        body.push_str(&alert.name);
        body.push('\n');
        body.push_str(&alert.detail);
    }
    body
}

static SENT: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

fn sent_map() -> std::sync::MutexGuard<'static, Option<HashMap<String, String>>> {
    SENT.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// Sends the current alerts when the text changed. A test send always goes out.
pub async fn dispatch_alerts(
    username: &str,
    config: &UserConfig,
    force: bool,
) -> Result<(), String> {
    let url = normalize_webhook_url(&config.alert_webhook_url)?;
    if url.is_empty() {
        sent_map().get_or_insert_with(HashMap::new).remove(username);
        return Ok(());
    }
    let alerts = collect_panel_alerts(config, chrono::Utc::now());
    if alerts.is_empty() && !force {
        sent_map().get_or_insert_with(HashMap::new).remove(username);
        return Ok(());
    }
    let mark = fingerprint(&url, &alerts);
    if !force {
        if sent_map().get_or_insert_with(HashMap::new).get(username) == Some(&mark) {
            return Ok(());
        }
    }
    let status =
        crate::engine::fetcher::post_public_json(&url, &alert_payload(&alerts, force)).await?;
    if !(200..300).contains(&status) {
        return Err(format!("站外提醒返回 HTTP {status}"));
    }
    sent_map()
        .get_or_insert_with(HashMap::new)
        .insert(username.to_string(), mark);
    Ok(())
}

pub async fn send_test_webhook(url: &str) -> Result<(), String> {
    let url = normalize_webhook_url(url)?;
    if url.is_empty() {
        return Err("先填写 HTTPS 提醒地址".into());
    }
    let sample = [PanelAlert {
        name: "测试".into(),
        kind: "test",
        detail: "这是一条测试提醒，没有包含订阅链接".into(),
    }];
    let status =
        crate::engine::fetcher::post_public_json(&url, &alert_payload(&sample, true)).await?;
    if !(200..300).contains(&status) {
        return Err(format!("站外提醒返回 HTTP {status}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::SubscriptionItem;

    fn sub(name: &str, info: serde_json::Value) -> SubscriptionItem {
        SubscriptionItem {
            id: name.into(),
            name: name.into(),
            url: "https://example.com/sub".into(),
            prefix: None,
            default_region: None,
            custom_expire: None,
            enabled: true,
            auto_refresh_interval: 60,
            status: None,
            error: None,
            nodes_count: None,
            source_type: None,
            user_info: Some(info),
            updated_at: None,
            import_dropped: None,
            import_notes: Vec::new(),
        }
    }

    #[test]
    fn webhook_url_rejects_private_and_non_https() {
        assert!(normalize_webhook_url("").unwrap().is_empty());
        assert!(normalize_webhook_url("http://example.com/hook").is_err());
        assert!(normalize_webhook_url("https://127.0.0.1/hook").is_err());
        assert!(normalize_webhook_url("https://localhost/hook").is_err());
        assert!(normalize_webhook_url("https://user:secret@example.com/hook").is_err());
        assert_eq!(
            normalize_webhook_url("https://example.com/hooks/subhub").unwrap(),
            "https://example.com/hooks/subhub"
        );
    }

    #[test]
    fn alerts_cover_quota_and_expiry_without_the_subscription_url() {
        let mut config = UserConfig::default();
        config.quota_alert_percent = 80;
        config.expire_alert_days = 7;
        config.subscriptions = vec![sub(
            "机场",
            serde_json::json!({
                "percentUsed": 91,
                "expire": 1_700_000_000_000_u64
            }),
        )];
        let now = chrono::DateTime::from_timestamp(1_700_000_000, 0).unwrap();
        let alerts = collect_panel_alerts(&config, now);
        assert!(alerts.iter().any(|alert| alert.kind == "quota"));
        assert!(alerts.iter().any(|alert| alert.kind == "expire"));
        let payload = alert_payload(&alerts, false).to_string();
        assert!(!payload.contains("example.com/sub"));
        assert!(payload.contains("机场"));
    }
}
