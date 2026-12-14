//! Subscription list display-order helpers mirrored from public/panel.js.

fn subscription_is_enabled(enabled: Option<bool>) -> bool {
    enabled.unwrap_or(true)
}

fn sort_subscriptions_for_display(ids: &[(String, Option<bool>)]) -> Vec<String> {
    let mut enabled = Vec::new();
    let mut disabled = Vec::new();
    for (id, en) in ids {
        if subscription_is_enabled(*en) {
            enabled.push(id.clone());
        } else {
            disabled.push(id.clone());
        }
    }
    enabled.extend(disabled);
    enabled
}

fn filter_by_status(
    sorted_ids: &[String],
    flags: &[(String, Option<bool>)],
    filter: &str,
) -> Vec<String> {
    let flag_map: std::collections::HashMap<&str, Option<bool>> =
        flags.iter().map(|(id, en)| (id.as_str(), *en)).collect();
    sorted_ids
        .iter()
        .filter(|id| {
            let en = subscription_is_enabled(flag_map.get(id.as_str()).copied().flatten());
            match filter {
                "enabled" => en,
                "disabled" => !en,
                _ => true,
            }
        })
        .cloned()
        .collect()
}

#[test]
fn display_sort_keeps_relative_order_within_enabled_and_disabled_groups() {
    let raw = vec![
        ("a".into(), Some(false)),
        ("b".into(), Some(true)),
        ("c".into(), Some(false)),
        ("d".into(), Some(true)),
        ("e".into(), None),
    ];
    assert_eq!(
        sort_subscriptions_for_display(&raw),
        vec!["b", "d", "e", "a", "c"]
    );
}

#[test]
fn status_filter_slices_sorted_display_list() {
    let raw = vec![
        ("a".into(), Some(false)),
        ("b".into(), Some(true)),
        ("c".into(), Some(false)),
    ];
    let sorted = sort_subscriptions_for_display(&raw);
    assert_eq!(
        filter_by_status(&sorted, &raw, "enabled"),
        vec!["b".to_string()]
    );
    assert_eq!(
        filter_by_status(&sorted, &raw, "disabled"),
        vec!["a".to_string(), "c".to_string()]
    );
}