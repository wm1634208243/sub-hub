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
        "saveConfig",
        "showAutoUpdateDialog",
        "maybeShowAutoUpdatePrompt",
        "dismissUpdatePromptThisVisit",
        "subhub_skip_update_reminder_version",
        "triggerAdminAutoUpdateCheck",
        "pendingUpgradeVersions",
        "autoUpdateHasReleaseNotes",
        "versionHasDisplayableNotes",
    ] {
        assert!(js.contains(needle), "panel.js must contain `{needle}`");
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
}
