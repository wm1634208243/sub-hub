use crate::models::CustomRenameRule;
use lazy_static::lazy_static;
use regex::Regex;

/// ISO / IATA token that must not match inside longer ASCII words (e.g. `ar` in RakSmart).
macro_rules! ascii_tok {
    ($token:literal) => {
        concat!(r"\b", $token, r"\b")
    };
}

/// Ambiguous ISO codes that are also common English words (`my` / `in` / `it`).
/// Match only the uppercase form so `my-vps` / `Node in use` do not false-positive.
macro_rules! ascii_tok_upper {
    ($token:literal) => {
        concat!(r"(?-i:\b", $token, r"\b)")
    };
}

#[derive(Debug, Clone)]
pub struct RegionInfo {
    pub code: &'static str,
    pub name: &'static str,
    pub flag: &'static str,
    /// Single Unicode scalar used as the visible auto-group name prefix.
    /// Clash Verge's right-hand navigator shows `Array.from(groupName)[0]`, so this
    /// must be one code point (flags are two regional-indicator letters).
    pub glyph: &'static str,
    pub pattern: &'static str,
}

pub const REGION_FLAGS: &[RegionInfo] = &[
    RegionInfo {
        code: "HK",
        name: "香港",
        flag: "🇭🇰",
        glyph: "🥟",
        pattern: concat!(
            "(?i)(香港|HongKong|Hong Kong|",
            ascii_tok!("HK"),
            "|HKG|HKT|HKBN)"
        ),
    },
    RegionInfo {
        code: "TW",
        name: "台湾",
        flag: "🇹🇼",
        glyph: "🧋",
        pattern: concat!(
            "(?i)(台湾|臺灣|Taiwan|",
            ascii_tok!("TW"),
            "|TaiWan|TWN|Hinet)"
        ),
    },
    RegionInfo {
        code: "JP",
        name: "日本",
        flag: "🇯🇵",
        glyph: "🗻",
        pattern: concat!(
            "(?i)(日本|东京|大阪|埼玉|Japan|",
            ascii_tok!("JP"),
            "|Tokyo|Osaka|",
            ascii_tok!("NRT"),
            "|",
            ascii_tok!("HND"),
            "|",
            ascii_tok!("KIX"),
            ")"
        ),
    },
    RegionInfo {
        code: "SG",
        name: "新加坡",
        flag: "🇸🇬",
        glyph: "🦁",
        pattern: concat!(
            "(?i)(新加坡|狮城|Singapore|",
            ascii_tok!("SG"),
            "|",
            ascii_tok!("SIN"),
            "|",
            ascii_tok!("SGP"),
            ")"
        ),
    },
    RegionInfo {
        code: "US",
        name: "美国",
        flag: "🇺🇸",
        glyph: "🗽",
        pattern: concat!(
            "(?i)(美国|美國|洛杉矶|硅谷|西雅图|达拉斯|芝加哥|纽约|波特兰|United States|USA|",
            ascii_tok!("US"),
            "|",
            ascii_tok!("LA"),
            "|",
            ascii_tok!("LAX"),
            "|",
            ascii_tok!("SJC"),
            "|",
            ascii_tok!("SEA"),
            "|",
            ascii_tok!("DFW"),
            "|",
            ascii_tok!("ORD"),
            "|",
            ascii_tok!("JFK"),
            "|",
            ascii_tok!("EWR"),
            "|",
            ascii_tok!("SFO"),
            "|",
            ascii_tok!("PHX"),
            ")"
        ),
    },
    RegionInfo {
        code: "KR",
        name: "韩国",
        flag: "🇰🇷",
        glyph: "🐯",
        pattern: concat!(
            "(?i)(韩国|首尔|Korea|",
            ascii_tok!("KR"),
            "|KOR|Seoul|",
            ascii_tok!("ICN"),
            ")"
        ),
    },
    RegionInfo {
        code: "GB",
        name: "英国",
        flag: "🇬🇧",
        glyph: "👑",
        pattern: concat!(
            "(?i)(英国|伦敦|United Kingdom|",
            ascii_tok!("UK"),
            "|London|",
            ascii_tok!("LHR"),
            "|",
            ascii_tok!("GB"),
            ")"
        ),
    },
    RegionInfo {
        code: "DE",
        name: "德国",
        flag: "🇩🇪",
        glyph: "🍺",
        pattern: concat!(
            "(?i)(德国|法兰克福|Germany|",
            ascii_tok!("DE"),
            "|Frankfurt|",
            ascii_tok!("FRA"),
            ")"
        ),
    },
    RegionInfo {
        code: "FR",
        name: "法国",
        flag: "🇫🇷",
        glyph: "🥐",
        pattern: concat!(
            "(?i)(法国|巴黎|France|",
            ascii_tok!("FR"),
            "|Paris|",
            ascii_tok!("CDG"),
            ")"
        ),
    },
    RegionInfo {
        code: "CA",
        name: "加拿大",
        flag: "🇨🇦",
        glyph: "🍁",
        pattern: concat!(
            "(?i)(加拿大|温哥华|多伦多|Canada|",
            ascii_tok!("CA"),
            "|Vancouver|Toronto|",
            ascii_tok!("YVR"),
            "|",
            ascii_tok!("YYZ"),
            ")"
        ),
    },
    RegionInfo {
        code: "AU",
        name: "澳大利亚",
        flag: "🇦🇺",
        glyph: "🦘",
        pattern: concat!(
            "(?i)(澳大利亚|澳洲|悉尼|墨尔本|Australia|",
            ascii_tok!("AU"),
            "|Sydney|Melbourne|",
            ascii_tok!("SYD"),
            "|",
            ascii_tok!("MEL"),
            ")"
        ),
    },
    RegionInfo {
        code: "RU",
        name: "俄罗斯",
        flag: "🇷🇺",
        glyph: "🪆",
        pattern: concat!(
            "(?i)(俄罗斯|莫斯科|Russia|",
            ascii_tok!("RU"),
            "|Moscow|",
            ascii_tok!("SVO"),
            "|",
            ascii_tok!("DME"),
            ")"
        ),
    },
    RegionInfo {
        code: "IN",
        name: "印度",
        flag: "🇮🇳",
        glyph: "🪷",
        pattern: concat!(
            "(?i)(印度|孟买|India|Mumbai|",
            ascii_tok!("BOM"),
            "|",
            ascii_tok!("DEL"),
            ")|",
            ascii_tok_upper!("IN")
        ),
    },
    RegionInfo {
        code: "TH",
        name: "泰国",
        flag: "🇹🇭",
        glyph: "🐘",
        pattern: concat!(
            "(?i)(泰国|曼谷|Thailand|",
            ascii_tok!("TH"),
            "|Bangkok|",
            ascii_tok!("BKK"),
            ")"
        ),
    },
    RegionInfo {
        code: "VN",
        name: "越南",
        flag: "🇻🇳",
        glyph: "🍜",
        pattern: concat!(
            "(?i)(越南|河内|胡志明|Vietnam|",
            ascii_tok!("VN"),
            "|Hanoi|",
            ascii_tok!("SGN"),
            ")"
        ),
    },
    RegionInfo {
        code: "MY",
        name: "马来西亚",
        flag: "🇲🇾",
        glyph: "🌴",
        pattern: concat!(
            "(?i)(马来西亚|大马|吉隆坡|Malaysia|Kuala Lumpur|",
            ascii_tok!("KUL"),
            ")|",
            ascii_tok_upper!("MY")
        ),
    },
    RegionInfo {
        code: "PH",
        name: "菲律宾",
        flag: "🇵🇭",
        glyph: "🥭",
        pattern: concat!(
            "(?i)(菲律宾|马尼拉|Philippines|",
            ascii_tok!("PH"),
            "|Manila|",
            ascii_tok!("MNL"),
            ")"
        ),
    },
    RegionInfo {
        code: "TR",
        name: "土耳其",
        flag: "🇹🇷",
        glyph: "🧿",
        pattern: concat!(
            "(?i)(土耳其|伊斯坦布尔|Turkey|",
            ascii_tok!("TR"),
            "|Istanbul|",
            ascii_tok!("IST"),
            ")"
        ),
    },
    RegionInfo {
        code: "AR",
        name: "阿根廷",
        flag: "🇦🇷",
        glyph: "🥩",
        pattern: concat!(
            "(?i)(阿根廷|布宜诺斯艾利斯|Argentina|",
            ascii_tok!("AR"),
            "|Buenos Aires|",
            ascii_tok!("EZE"),
            ")"
        ),
    },
    RegionInfo {
        code: "BR",
        name: "巴西",
        flag: "🇧🇷",
        glyph: "⚽",
        pattern: concat!(
            "(?i)(巴西|圣保罗|Brazil|",
            ascii_tok!("BR"),
            "|Sao Paulo|",
            ascii_tok!("GRU"),
            ")"
        ),
    },
    RegionInfo {
        code: "NL",
        name: "荷兰",
        flag: "🇳🇱",
        glyph: "🌷",
        pattern: concat!(
            "(?i)(荷兰|阿姆斯特丹|Netherlands|",
            ascii_tok!("NL"),
            "|Amsterdam|",
            ascii_tok!("AMS"),
            ")"
        ),
    },
    RegionInfo {
        code: "CH",
        name: "瑞士",
        flag: "🇨🇭",
        glyph: "🧀",
        pattern: concat!(
            "(?i)(瑞士|苏黎世|Switzerland|",
            ascii_tok!("CH"),
            "|Zurich|",
            ascii_tok!("ZRH"),
            ")"
        ),
    },
    RegionInfo {
        code: "SE",
        name: "瑞典",
        flag: "🇸🇪",
        glyph: "🫎",
        pattern: concat!(
            "(?i)(瑞典|斯德哥尔摩|Sweden|",
            ascii_tok!("SE"),
            "|Stockholm|",
            ascii_tok!("ARN"),
            ")"
        ),
    },
    RegionInfo {
        code: "IT",
        name: "意大利",
        flag: "🇮🇹",
        glyph: "🍕",
        pattern: concat!(
            "(?i)(意大利|米兰|罗马|Italy|Milan|Rome|",
            ascii_tok!("MXP"),
            "|",
            ascii_tok!("FCO"),
            ")|",
            ascii_tok_upper!("IT")
        ),
    },
    RegionInfo {
        code: "ES",
        name: "西班牙",
        flag: "🇪🇸",
        glyph: "💃",
        pattern: concat!(
            "(?i)(西班牙|马德里|Spain|",
            ascii_tok!("ES"),
            "|Madrid|",
            ascii_tok!("MAD"),
            ")"
        ),
    },
    RegionInfo {
        code: "AE",
        name: "阿联酋",
        flag: "🇦🇪",
        glyph: "🐪",
        pattern: concat!(
            "(?i)(阿联酋|迪拜|",
            ascii_tok!("UAE"),
            "|Dubai|",
            ascii_tok!("DXB"),
            ")"
        ),
    },
];

/// Catch-all region for nodes with no detectable country (manual list escape hatch).
pub const OTHER_REGION: RegionInfo = RegionInfo {
    code: "UN",
    name: "未识别",
    flag: "🌐",
    glyph: "🌐",
    pattern: "",
};

/// Airport / brand tokens that look like ISO codes when lowercased inside hostnames.
const PROVIDER_NAME_MARKERS: &[&str] = &[
    "raksmart",
    "bandwagon",
    "bwh",
    "vultr",
    "linode",
    "digitalocean",
    "hetzner",
    "contabo",
    "cloudflare",
    "amazonaws",
    "aliyun",
    "alibabacloud",
    "tencent",
    "oraclecloud",
    "搬瓦工",
];

lazy_static! {
    static ref REGION_REGEXES: Vec<(RegionInfo, Regex)> = {
        REGION_FLAGS
            .iter()
            .map(|r| (r.clone(), Regex::new(r.pattern).unwrap()))
            .collect()
    };
    static ref TRAFFIC_SUFFIX_REGEX: Regex =
        Regex::new(r"(?i)-\d+(?:\.\d+)?\s*(?:KB|MB|GB|TB|PB|K|M|G|T)(?:-∞)?").unwrap();
    static ref AD_MULTIPLIER_REGEX: Regex =
        Regex::new(r"(?i)(?:\([0-9.]+x\)|\[[0-9.]+倍率?\]|-[0-9.]+x|\b[0-9.]+x\b)").unwrap();
    static ref DOMAIN_PROMO_REGEX: Regex = Regex::new(
        r"(?i)(?:https?://)?(?:www\.)?[a-zA-Z0-9-]+\.(?:com|xyz|net|org|top|vip|club|me|cc|io|cn|site|info|link|icu)(?:/[^\s]*)?"
    )
    .unwrap();
    static ref DUMMY_ANNOUNCEMENT_REGEX: Regex = Regex::new(r"(?i)^(?:剩余流量|已用流量|距离重置|套餐到期|到期时间|官网地址|官方网站|最新地址|通知公告|客服群组|使用说明|重要提示|套餐|TB|GB|MB|重置|剩余|到期|通知|公告|说明|提示)[\s:：0-9a-zA-Z._\-–—∞%]*$").unwrap();
    static ref ALL_FLAGS_REGEX: Regex = Regex::new(r"[\u{1F1E6}-\u{1F1FF}]{2}").unwrap();
}

fn region_from_code(code: &str) -> Option<RegionInfo> {
    let code = code.trim().to_uppercase();
    if code.is_empty() || code == OTHER_REGION.code {
        return None;
    }
    REGION_FLAGS.iter().find(|r| r.code == code).cloned()
}

fn name_looks_like_provider_brand(name: &str) -> bool {
    let lower = name.to_lowercase();
    PROVIDER_NAME_MARKERS
        .iter()
        .any(|marker| lower.contains(marker))
}

fn match_region_in_text(text: &str) -> Option<RegionInfo> {
    for (info, reg) in REGION_REGEXES.iter() {
        if reg.is_match(text) {
            return Some(info.clone());
        }
    }
    None
}

/// Detect the primary region for a node.
///
/// Priority: explicit default → existing flag emoji → name keywords → server
/// hostname keywords → offline GeoIP country code (when provided).
pub fn detect_node_primary_region(
    name: &str,
    server: &str,
    default_region: Option<&str>,
    geoip_country: Option<&str>,
) -> Option<RegionInfo> {
    if let Some(def) = default_region {
        if let Some(r) = region_from_code(def) {
            return Some(r);
        }
    }

    // Prefer an already-injected flag so post-rename grouping stays stable.
    for reg in REGION_FLAGS {
        if name.contains(reg.flag) {
            return Some(reg.clone());
        }
    }

    // 1. Clean name from traffic suffixes
    let clean_name = TRAFFIC_SUFFIX_REGEX.replace_all(name, "");

    // 2. Pattern matching in node name.
    // Skip known provider brands (RakSmart, Vultr, …) so embedded letter pairs
    // cannot invent a country; GeoIP / explicit region still apply below.
    if !name_looks_like_provider_brand(&clean_name) {
        if let Some(reg) = match_region_in_text(&clean_name) {
            return Some(reg);
        }
    }

    // 3. Pattern matching in server hostname
    let srv_lower = server.to_lowercase();
    if !srv_lower.is_empty() && !name_looks_like_provider_brand(&srv_lower) {
        if let Some(reg) = match_region_in_text(&srv_lower) {
            return Some(reg);
        }
    }

    // 4. Offline GeoIP country (ISO code from MMDB / resolver)
    if let Some(code) = geoip_country {
        if let Some(r) = region_from_code(code) {
            return Some(r);
        }
    }

    None
}

pub fn format_node_name(
    raw_name: &str,
    server: &str,
    enable_auto_flags: bool,
    enable_clean_ad_and_rate: bool,
    custom_rename_rules: &[CustomRenameRule],
    default_region: Option<&str>,
    geoip_country: Option<&str>,
) -> String {
    let mut name: String = raw_name
        .replace('\u{FFFD}', "")
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    name = name.trim().to_string();

    // 1. Clean ads and multipliers
    if enable_clean_ad_and_rate {
        name = TRAFFIC_SUFFIX_REGEX.replace_all(&name, "").to_string();
        name = AD_MULTIPLIER_REGEX.replace_all(&name, "").to_string();
        name = DOMAIN_PROMO_REGEX.replace_all(&name, "").to_string();
        name = name.trim().to_string();
    }

    // 2. Apply custom rename rules
    for rule in custom_rename_rules {
        if !rule.enabled || rule.search.is_empty() {
            continue;
        }
        if rule.is_regex {
            if let Ok(re) = Regex::new(&rule.search) {
                name = re.replace_all(&name, &rule.replace).to_string();
            }
        } else {
            name = name.replace(&rule.search, &rule.replace);
        }
    }

    // 3. Inject Auto Flags
    if enable_auto_flags {
        let region = detect_node_primary_region(&name, server, default_region, geoip_country);
        if let Some(reg) = region {
            // Remove existing flags and stray regional indicators first to prevent corrupted/duplicate flags
            name = ALL_FLAGS_REGEX.replace_all(&name, "").to_string();
            name = name
                .chars()
                .filter(|c| !('\u{1F1E6}'..='\u{1F1FF}').contains(c))
                .collect::<String>();
            name = name.trim().to_string();
            name = format!("{} {}", reg.flag, name);
        }
    }

    name.replace('\u{FFFD}', "").trim().to_string()
}

pub fn is_announcement_node(name: &str, server: &str, port: u16) -> bool {
    let srv = server.trim().to_lowercase();
    if [
        "127.0.0.1",
        "0.0.0.0",
        "localhost",
        "::1",
        "null",
        "example.com",
    ]
    .contains(&srv.as_str())
        || port == 0
    {
        return true;
    }

    let clean = name.trim();
    // Strip leading [prefix]
    let stripped = if let Some(idx) = clean.find(']') {
        if clean.starts_with('[') {
            clean[idx + 1..].trim()
        } else {
            clean
        }
    } else {
        clean
    };

    let keywords = [
        "剩余流量",
        "已用流量",
        "距离重置",
        "套餐到期",
        "到期时间",
        "官方网站",
        "官网地址",
        "最新地址",
        "通知公告",
        "客服群组",
        "使用说明",
        "重要提示",
        "套餐重置",
        "账号到期",
        "流量剩余",
        "官网",
        "发布页",
        "重置时间",
        "重置日",
        "公告",
        "通知",
        "维护中",
        "说明",
        "套餐",
        "客服",
        "群组",
        "剩余",
        "到期",
        "重置",
        "提示",
    ];

    for kw in keywords {
        if stripped.contains(kw)
            && (stripped.contains("剩余流量")
                || stripped.contains("已用流量")
                || stripped.contains("到期时间")
                || stripped.contains("距离重置")
                || stripped.contains("官方网站")
                || stripped.contains("官网")
                || stripped.contains("通知")
                || stripped.contains("公告")
                || stripped.contains("套餐")
                || stripped == "TB"
                || stripped == "GB"
                || stripped == "MB")
        {
            return true;
        }
    }

    let stripped_symbols = stripped
        .replace(
            &[
                '-', '_', '–', '—', ' ', ':', '：', '0', '1', '2', '3', '4', '5', '6', '7', '8',
                '9', '.', '∞', '%',
            ][..],
            "",
        )
        .to_lowercase();
    if [
        "tb", "gb", "mb", "kb", "套餐", "重置", "剩余", "到期", "通知", "公告", "官网", "提示",
        "说明", "群组", "客服",
    ]
    .contains(&stripped_symbols.as_str())
    {
        return true;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region_code(name: &str, server: &str) -> Option<&'static str> {
        detect_node_primary_region(name, server, None, None).map(|r| r.code)
    }

    #[test]
    fn raksmart_must_not_match_argentina() {
        assert_eq!(region_code("RakSmart-wm", "example.com"), None);
        assert_eq!(region_code("RakSmart-双ISP", "example.com"), None);
        assert_eq!(region_code("优选 · RakSmart · 自动切换", "1.2.3.4"), None);
        assert_eq!(region_code("线路A", "ar.raksmart.com"), None);
    }

    #[test]
    fn argentina_true_positives() {
        assert_eq!(region_code("阿根廷-01", "node.example.com"), Some("AR"));
        assert_eq!(
            region_code("Argentina · Buenos Aires", "node.example.com"),
            Some("AR")
        );
        assert_eq!(region_code("AR|专线", "node.example.com"), Some("AR"));
        assert_eq!(region_code("EZE-hy2", "node.example.com"), Some("AR"));
        assert_eq!(
            region_code("布宜诺斯艾利斯", "node.example.com"),
            Some("AR")
        );
    }

    #[test]
    fn short_code_traps_do_not_false_match() {
        assert_eq!(region_code("China-上海", "node.example.com"), None);
        assert_eq!(region_code("Stripe-payment", "node.example.com"), None);
        assert_eq!(region_code("Auto-优选", "node.example.com"), None);
        assert_eq!(region_code("Dedicated-line", "node.example.com"), None);
        assert_eq!(region_code("Admin-panel", "node.example.com"), None);
        assert_eq!(region_code("my-premium", "node.example.com"), None);
        assert_eq!(region_code("Node in use", "node.example.com"), None);
        assert_eq!(region_code("bit-relay", "node.example.com"), None);
        assert_eq!(region_code("Vultr-直连", "node.example.com"), None);
    }

    #[test]
    fn short_code_true_positives_for_us_and_au() {
        assert_eq!(region_code("美国 · LA", "node.example.com"), Some("US"));
        assert_eq!(region_code("USA-West", "node.example.com"), Some("US"));
        assert_eq!(region_code("LAX.VLESS", "node.example.com"), Some("US"));
        assert_eq!(region_code("US-Seattle", "node.example.com"), Some("US"));
        assert_eq!(region_code("Australia-SYD", "node.example.com"), Some("AU"));
        assert_eq!(region_code("AU-melbourne", "node.example.com"), Some("AU"));
        assert_eq!(region_code("MY-01", "node.example.com"), Some("MY"));
        assert_eq!(region_code("IN-01", "node.example.com"), Some("IN"));
        assert_eq!(region_code("IT-01", "node.example.com"), Some("IT"));
    }

    #[test]
    fn switzerland_ch_does_not_match_china() {
        assert_eq!(region_code("China-HK", "node.example.com"), Some("HK"));
        assert_eq!(region_code("瑞士 · CH-ZRH", "node.example.com"), Some("CH"));
    }

    #[test]
    fn geoip_country_fills_when_name_has_no_signal() {
        assert_eq!(
            detect_node_primary_region("premium-01", "1.2.3.4", None, Some("JP")).map(|r| r.code),
            Some("JP")
        );
        assert_eq!(
            detect_node_primary_region("premium-01", "1.2.3.4", None, Some("UN")).map(|r| r.code),
            None
        );
    }

    #[test]
    fn format_node_name_uses_geoip_flag() {
        let named = format_node_name("edge-01", "8.8.8.8", true, true, &[], None, Some("US"));
        assert!(named.starts_with("🇺🇸"), "{named}");
    }

    #[test]
    fn region_nav_glyphs_are_unique_single_code_points() {
        let mut seen = std::collections::HashSet::new();
        for region in REGION_FLAGS.iter().chain(std::iter::once(&OTHER_REGION)) {
            assert_eq!(
                region.glyph.chars().count(),
                1,
                "{} glyph {:?} must be one Unicode scalar so Array.from(name)[0] is the whole icon",
                region.code,
                region.glyph
            );
            let scalar = region.glyph.chars().next().unwrap() as u32;
            assert!(
                !(0x1F1E6..=0x1F1FF).contains(&scalar),
                "{} glyph {:?} must not be a regional-indicator flag letter",
                region.code,
                region.glyph
            );
            assert!(
                seen.insert(region.glyph),
                "duplicate navigator glyph {:?} for {}",
                region.glyph,
                region.code
            );
        }
    }
}
