//! Lightweight panel regression checks without a browser runtime.

#[test]
fn panel_js_exposes_traffic_and_duplicate_controls() {
    let js = include_str!("../public/panel.js");
    for needle in [
        "totalTrafficStats",
        "missingUserInfoCount",
        "scanDuplicatesLocal",
        "hasCappedTraffic",
        "createApp",
        "activeTab",
        "settingsSection",
        "settingsMenuItems",
        "visibleSettingsSection",
        "guiSection",
        "guiMenuItems",
        "visibleGuiSection",
        "selectGuiSection",
        "saveConfig",
        "showAutoUpdateDialog",
        "maybeShowAutoUpdatePrompt",
        "dismissUpdatePromptThisVisit",
        "subhub_skip_update_reminder_version",
        "triggerAdminAutoUpdateCheck",
        "pendingUpgradeVersions",
        "autoUpdateHasReleaseNotes",
        "versionHasDisplayableNotes",
        "cleanMarkdownInline",
        "parseStoredCustomDomain",
        "buildCustomDomainFromFields",
        "domainHostForReverseProxy",
        "applyStandardHttpsBinding",
        "subhubListenPort",
        "canQuickBindListenPort",
        "sortSubscriptionsForDisplay",
        "subscriptionStatusFilter",
        "displaySubscriptions",
        "canReorderSubscriptions",
        "canMoveSubscriptionInDisplay",
        "swapSubscriptionsById",
        "configHistoryPickerDialog",
        "askConfigHistoryPick",
        "formatConfigHistorySavedAt",
        "buildConfigChangeSummary",
        "commitSavedConfigBaseline",
        "savedConfigBaseline",
    ] {
        assert!(js.contains(needle), "panel.js must contain `{needle}`");
    }
    assert!(
        !js.contains("选择要恢复的版本序号"),
        "config history restore must use in-panel picker, not prompt()"
    );
}

#[test]
fn index_html_exposes_subscription_status_filters() {
    let html = include_str!("../public/index.html");
    for needle in [
        "data-testid=\"sub-filter-all\"",
        "data-testid=\"sub-filter-enabled\"",
        "data-testid=\"sub-filter-disabled\"",
        "displaySubscriptions",
    ] {
        assert!(html.contains(needle), "index.html must contain `{needle}`");
    }
}

#[test]
fn index_html_wires_panel_assets_and_vendor_scripts() {
    let html = include_str!("../public/index.html");
    assert!(html.contains("/panel.css"));
    assert!(html.contains("/panel.js"));
    assert!(html.contains("/vendor/vue.global.prod.js"));
    assert!(html.contains("/vendor/tailwind.min.js"));
    assert!(html.contains("missingUserInfoCount"));
    assert!(html.contains("data-testid=\"auto-update-dialog\""));
    assert!(html.contains("data-testid=\"auto-update-release-notes\""));
    assert!(html.contains("忽略本次"));
    assert!(!html.contains("unpkg.com"));
    assert!(html.contains("data-testid=\"domain-settings-card\""));
    assert!(html.contains("data-testid=\"allow-registration-settings\""));
    assert!(html.contains("data-testid=\"config-history-picker-dialog\""));
    assert!(html.contains("data-testid=\"save-preview-changes\""));
    assert!(html.contains("本次修改"));
    assert!(html.contains("data-testid=\"config-history-picker-item\""));
    assert!(html.contains("domain-reverse-proxy-guide"));
    assert!(!html.contains("一键配置 SSL/端口"));
}

#[test]
fn auto_update_dialog_does_not_render_highlight_pills() {
    let html = include_str!("../public/index.html");
    let start = html
        .find("data-testid=\"auto-update-release-notes\"")
        .expect("auto-update-release-notes");
    let slice = &html[start..start.saturating_add(2500)];
    assert!(
        !slice.contains("getVersionHighlights"),
        "auto update release notes should not show highlight pills"
    );
    assert!(
        !slice.contains("{{ v.name }}"),
        "auto update release notes should not repeat the release title via v.name"
    );
}

#[test]
fn readme_title_release_badge_and_cargo_version_align() {
    let readme = include_str!("../README.md");
    let cargo = include_str!("../Cargo.toml");
    let cargo_version = cargo
        .lines()
        .find_map(|line| {
            line.strip_prefix("version = \"")
                .and_then(|rest| rest.strip_suffix('"'))
        })
        .expect("Cargo.toml version");
    let title_line = readme
        .lines()
        .find(|line| line.contains("SubHub (Clash Sub Hub) v"))
        .expect("README title with version");
    assert!(
        title_line.contains(&format!("v{cargo_version}")),
        "README title should match Cargo.toml version {cargo_version}"
    );
    let badge_needle = format!("Release-v{cargo_version}");
    assert!(
        readme.contains(&badge_needle),
        "README release badge should contain `{badge_needle}`"
    );
}

#[test]
fn delete_sub_defers_persist_so_save_preview_lists_removal() {
    let js = include_str!("../public/panel.js");
    let start = js.find("const deleteSub = ").expect("deleteSub handler");
    let rest = &js[start..];
    let end = rest
        .find("const toggleSubEnabled")
        .expect("toggleSubEnabled follows deleteSub");
    let slice = &rest[..end];
    assert!(
        slice.contains("markDirty"),
        "deleteSub should mark config dirty"
    );
    assert!(
        !slice.contains("saveConfig(true)"),
        "deleteSub must not auto-save (commitSavedConfigBaseline would hide removal in save preview)"
    );
}

#[test]
fn save_sub_form_defers_persist_so_save_preview_lists_subscription_edits() {
    let js = include_str!("../public/panel.js");
    let start = js
        .find("const saveSubForm = ")
        .expect("saveSubForm handler");
    let rest = &js[start..];
    let end = rest
        .find("const deleteSub = ")
        .expect("deleteSub follows saveSubForm");
    let slice = &rest[..end];
    assert!(
        slice.contains("markDirty"),
        "saveSubForm should mark config dirty"
    );
    assert!(
        !slice.contains("saveConfig(true)"),
        "saveSubForm must not auto-save (commitSavedConfigBaseline would hide edits in save preview)"
    );
}

#[test]
fn config_change_summary_detects_subscription_removal() {
    let js = include_str!("../public/panel.js");
    for needle in [
        "删除订阅「",
        "if (!curById.has(id))",
        "subItems.push({ type: 'remove'",
    ] {
        assert!(
            js.contains(needle),
            "buildConfigChangeSummary must detect subscription removal (`{needle}`)"
        );
    }
}

#[test]
fn panel_js_renders_inline_code_in_changelog() {
    let js = include_str!("../public/panel.js");
    assert!(
        js.contains("<code class=\"px-1"),
        "renderChangelogHtml must convert inline backticks to <code>"
    );
}
