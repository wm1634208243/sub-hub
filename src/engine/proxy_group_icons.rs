//! Clash / Mihomo proxy-group `icon` URLs for Clash Verge Rev.

pub const QURE_COLOR_BASE: &str =
    "https://fastly.jsdelivr.net/gh/Koolson/Qure@master/IconSet/Color";
pub const CIRCLE_FLAGS_BASE: &str =
    "https://fastly.jsdelivr.net/gh/HatScripts/circle-flags@gh-pages/flags";

#[inline]
pub fn qure(file: &str) -> String {
    format!("{QURE_COLOR_BASE}/{file}.png")
}

#[inline]
pub fn circle_flag(iso2: &str) -> String {
    format!("{CIRCLE_FLAGS_BASE}/{}.svg", iso2.trim().to_lowercase())
}

/// Region url-test groups: circle-flags for ISO codes; unrecognized (`UN`) uses Qure Global.
pub fn region_auto(iso_code: &str) -> String {
    if iso_code.eq_ignore_ascii_case("UN") {
        qure("Global")
    } else {
        circle_flag(iso_code)
    }
}

#[cfg(test)]
pub fn global_auto() -> String {
    qure("Auto")
}

#[cfg(test)]
pub fn subscription_auto() -> String {
    qure("Airport")
}

pub fn master_select() -> String {
    qure("Rocket")
}

pub fn manual_select() -> String {
    qure("Proxy")
}

pub fn scenario_ai() -> String {
    qure("Bot")
}

pub fn scenario_media() -> String {
    qure("Netflix")
}

pub fn scenario_telegram() -> String {
    qure("Telegram")
}

pub fn scenario_game() -> String {
    qure("Game")
}

pub fn scenario_apple() -> String {
    qure("Apple")
}

pub fn scenario_final() -> String {
    qure("Final")
}
