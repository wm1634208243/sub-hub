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

fn display_move_neighbor_index(
    display: &[&str],
    flags: &[(String, Option<bool>)],
    idx: usize,
    delta: i32,
) -> Option<usize> {
    let neighbor = idx as i32 + delta;
    if neighbor < 0 || neighbor as usize >= display.len() {
        return None;
    }
    let flag_map: std::collections::HashMap<&str, Option<bool>> =
        flags.iter().map(|(id, en)| (id.as_str(), *en)).collect();
    let en_current = subscription_is_enabled(flag_map.get(display[idx]).copied().flatten());
    let en_neighbor =
        subscription_is_enabled(flag_map.get(display[neighbor as usize]).copied().flatten());
    if en_current != en_neighbor {
        return None;
    }
    Some(neighbor as usize)
}

fn swap_ids_in_storage_order(storage: &[String], id_a: &str, id_b: &str) -> Vec<String> {
    let i = storage.iter().position(|id| id == id_a);
    let j = storage.iter().position(|id| id == id_b);
    match (i, j) {
        (Some(i), Some(j)) if i != j => {
            let mut next = storage.to_vec();
            next[i] = storage[j].clone();
            next[j] = storage[i].clone();
            next
        }
        _ => storage.to_vec(),
    }
}

fn storage_from_pairs(pairs: &[(String, Option<bool>)]) -> Vec<String> {
    pairs.iter().map(|(id, _)| id.clone()).collect()
}

fn pairs_from_storage(
    storage: &[String],
    template: &[(String, Option<bool>)],
) -> Vec<(String, Option<bool>)> {
    let flag_map: std::collections::HashMap<_, _> = template.iter().cloned().collect();
    storage
        .iter()
        .map(|id| (id.clone(), flag_map.get(id).copied().flatten()))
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

#[test]
fn boundary_move_is_blocked_between_enabled_and_disabled_groups() {
    let raw = vec![
        ("a".into(), Some(false)),
        ("b".into(), Some(true)),
        ("c".into(), Some(false)),
        ("d".into(), Some(true)),
    ];
    let display: Vec<&str> = vec!["b", "d", "a", "c"];
    // last enabled (d) cannot move down into disabled group
    assert!(display_move_neighbor_index(&display, &raw, 1, 1).is_none());
    // first disabled (a) cannot move up into enabled group
    assert!(display_move_neighbor_index(&display, &raw, 2, -1).is_none());
}

#[test]
fn swap_in_storage_fixes_interleaved_save_order_moves() {
    let raw = vec![
        ("a".into(), Some(false)),
        ("b".into(), Some(true)),
        ("c".into(), Some(false)),
        ("d".into(), Some(true)),
    ];
    let storage = storage_from_pairs(&raw);
    let display = sort_subscriptions_for_display(&raw);
    assert_eq!(display, vec!["b", "d", "a", "c"]);

    // last enabled (d) cannot move down on initial layout
    let initial: Vec<&str> = display.iter().map(String::as_str).collect();
    assert!(display_move_neighbor_index(&initial, &raw, 1, 1).is_none());

    // B down swaps with D in display -> storage [a, d, c, b]
    let storage = swap_ids_in_storage_order(&storage, "b", "d");
    let after = sort_subscriptions_for_display(&pairs_from_storage(&storage, &raw));
    assert_eq!(after, vec!["d", "b", "a", "c"]);

    let display_after: Vec<&str> = after.iter().map(String::as_str).collect();
    // A up blocked at enabled/disabled boundary
    assert!(display_move_neighbor_index(&display_after, &raw, 2, -1).is_none());
    // C down blocked at list end
    assert!(display_move_neighbor_index(&display_after, &raw, 3, 1).is_none());
}
