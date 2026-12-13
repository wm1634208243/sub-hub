use crate::engine::ruleset::{
    allow_process_rules_for_platforms, allow_process_rules_for_ua, build_rules, fallback_is_direct,
    GeoxUrl, RuleBuildOptions, RuleProvider, SCRIPT_PROXY_POLICY,
};
use crate::models::UserConfig;

pub fn compile_config_to_js(data: &UserConfig, client_ua: &str) -> String {
    if data.mode == "custom" {
        if let Some(custom) = &data.custom_script {
            if !custom.trim().is_empty() {
                return custom.clone();
            }
        }
    }

    let mut allow_process_rules = allow_process_rules_for_platforms(&data.target_platforms);
    if data.enable_auto_platform_detect && !client_ua.is_empty() {
        allow_process_rules = allow_process_rules_for_ua(client_ua, &data.target_platforms);
    }

    let compiled = build_rules(
        data,
        &RuleBuildOptions {
            allow_process_rules,
            proxy_policy: SCRIPT_PROXY_POLICY.into(),
        },
    );

    let fake_ip_filter_json =
        serde_json::to_string_pretty(&data.fake_ip_filter).unwrap_or_else(|_| "[]".into());
    let nameservers_json = serde_json::to_string(&data.nameservers)
        .unwrap_or_else(|_| "[\"223.5.5.5\", \"119.29.29.29\"]".into());
    let fallback_dns_json = serde_json::to_string(&data.fallback_dns).unwrap_or_else(|_| {
        "[\"https://1.1.1.1/dns-query\", \"https://8.8.8.8/dns-query\"]".into()
    });

    let target_proxy_init = match &data.custom_proxy_group_name {
        Some(custom) if !custom.trim().is_empty() => format!("let targetProxyName = \"{}\";", custom.trim()),
        _ => r#"let targetProxyName = (profileName || "Proxy");
  if (config["proxy-groups"] && Array.isArray(config["proxy-groups"]) && config["proxy-groups"].length > 0) {
    const preferred = config["proxy-groups"].find(g => 
      /节点选择|手动选择|PROXY|Proxy|PROXIES|🚀|主代理|选择节点/i.test(g.name)
    );
    targetProxyName = preferred ? preferred.name : config["proxy-groups"][0].name;
  }"#.into(),
    };

    let scenario_pool_json = serde_json::json!({
        "ai": &data.scenario_ai_pool,
        "media": &data.scenario_media_pool,
        "telegram": &data.scenario_telegram_pool,
        "game": &data.scenario_game_pool,
    });
    let scenario_pool_json =
        serde_json::to_string_pretty(&scenario_pool_json).unwrap_or_else(|_| "{}".into());

    let mut scenario_groups_defs = Vec::new();
    if data.enable_ai_group {
        scenario_groups_defs.push(
            "      buildScenarioSelect(\"🤖 AI 专线\", \"⚡ AI · 自动优选\", scenarioPools.ai, [targetProxyName, \"DIRECT\", ...allProxiesList]),",
        );
    }
    if data.enable_media_group {
        scenario_groups_defs.push(
            "      buildScenarioSelect(\"🎬 国际流媒体\", \"⚡ 流媒体 · 自动优选\", scenarioPools.media, [targetProxyName, \"DIRECT\", ...allProxiesList]),",
        );
    }
    if data.enable_telegram_group {
        scenario_groups_defs.push(
            "      buildScenarioSelect(\"📲 Telegram\", \"⚡ Telegram · 自动优选\", scenarioPools.telegram, [targetProxyName, \"DIRECT\", ...allProxiesList]),",
        );
    }
    if data.enable_game_group {
        scenario_groups_defs.push(
            "      buildScenarioSelect(\"🎮 游戏平台\", \"⚡ 游戏 · 自动优选\", scenarioPools.game, [targetProxyName, \"DIRECT\", ...allProxiesList]),",
        );
    }
    if data.enable_apple_group {
        scenario_groups_defs.push("      { name: \"🍎 Apple / 微软\", type: \"select\", proxies: [\"DIRECT\", targetProxyName, ...allProxiesList] },");
    }
    if data.enable_final_group {
        if fallback_is_direct(data) {
            scenario_groups_defs.push("      { name: \"🐟 漏网之鱼\", type: \"select\", proxies: [\"DIRECT\", targetProxyName, ...allProxiesList] },");
        } else {
            scenario_groups_defs.push("      { name: \"🐟 漏网之鱼\", type: \"select\", proxies: [targetProxyName, \"DIRECT\", ...allProxiesList] },");
        }
    }

    let tcp_concurrent_str = if data.enable_tcp_concurrent {
        "  config[\"tcp-concurrent\"] = true; // 开启 TCP 并发握手连接加速\n"
    } else {
        ""
    };
    let unified_delay_str = if data.enable_unified_delay {
        "  config[\"unified-delay\"] = true;  // 统一 RTT 延迟测速标准\n"
    } else {
        ""
    };
    let process_strict_str = if data.enable_process_strict {
        "  config[\"find-process-mode\"] = \"strict\"; // 严格匹配本地进程规则\n"
    } else {
        ""
    };

    let sniffer_str = if data.enable_sniffer {
        r#"
  // 5. 域名嗅探器 (精准分流直连 IP 流量)
  config.sniffer = {
    enable: true,
    sniff: {
      TLS: { ports: [443, 8443] },
      HTTP: { ports: [80, "8080-8880"], "override-destination": true },
      QUIC: { ports: [443, 8443] }
    },
    "skip-domain": ["Mijia Cloud", "dlg.io.mi.com", "+.apple.com"]
  };"#
    } else {
        ""
    };

    let fallback_comment = if fallback_is_direct(data) {
        "DIRECT"
    } else {
        "PROXY"
    };
    let loyalsoldier_comment = if data.enable_loyalsoldier {
        "on"
    } else {
        "off"
    };
    let ad_block_comment = if data.enable_ad_block {
        "\n// 🛑 广告拦截"
    } else {
        ""
    };
    let no_resolve_comment = if data.enable_no_resolve {
        "true"
    } else {
        "false"
    };

    format!(
        r#"// =========================================================================
// Clash / Mihomo 预处理脚本 (由 Sub Hub 自动化生成)
// 生成时间: {timestamp}
// fallbackRule: {fallback_comment}
// enableNoResolve: {no_resolve_comment}
// Loyalsoldier: {loyalsoldier_comment}{ad_block_comment}
// 批量域名走 GEOSITE 编译库，不再内联数万条 DOMAIN-SUFFIX，也不再拉取重复的文本规则集。
// =========================================================================

function main(config, profileName) {{
  if (!config || typeof config !== "object") {{
    console.error("config 未正确传入");
    return config || {{}};
  }}

  // 1. 核心加速与全局配置调优
{tcp_concurrent_str}{unified_delay_str}{process_strict_str}
  // 2. 动态智能识别主代理策略组名称
  {target_proxy_init}

  // 3. 动态注入精细化场景策略组（支持独立候选池）
  if (Array.isArray(config["proxy-groups"])) {{
    const existingGroupNames = new Set(config["proxy-groups"].map(g => g.name));
    const allProxiesList = config.proxies ? config.proxies.map(p => p.name) : [];
    const scenarioPools = {scenario_pools};

    const filterScenarioPool = (names, pool) => {{
      if (!pool || !pool.enabled) return null;
      let list = names.slice();
      const regions = Array.isArray(pool.regions) ? pool.regions.map(r => String(r).toUpperCase()).filter(Boolean) : [];
      if (regions.length > 0) {{
        const regionRe = new RegExp(regions.map(code => {{
          const map = {{ HK: "香港|HK|Hong Kong", JP: "日本|JP|Japan", SG: "新加坡|SG|Singapore", US: "美国|US|United States", TW: "台湾|TW|Taiwan", KR: "韩国|KR|Korea", GB: "英国|GB|UK", DE: "德国|DE|Germany", FR: "法国|FR|France", CA: "加拿大|CA|Canada", AU: "澳大利亚|AU|Australia" }};
          return "(" + (map[code] || code) + ")";
        }}).join("|"), "i");
        list = list.filter(name => regionRe.test(name));
      }}
      if (pool.includeKeywords && String(pool.includeKeywords).trim()) {{
        try {{
          const re = new RegExp(String(pool.includeKeywords).trim(), "i");
          list = list.filter(name => re.test(name));
        }} catch (e) {{}}
      }}
      if (pool.excludeKeywords && String(pool.excludeKeywords).trim()) {{
        try {{
          const re = new RegExp(String(pool.excludeKeywords).trim(), "i");
          list = list.filter(name => !re.test(name));
        }} catch (e) {{}}
      }}
      return list;
    }};

    const buildScenarioSelect = (selectName, autoName, pool, sharedProxies) => {{
      const filtered = filterScenarioPool(allProxiesList, pool);
      if (!filtered || filtered.length === 0) {{
        return {{ name: selectName, type: "select", proxies: sharedProxies }};
      }}
      if (!existingGroupNames.has(autoName)) {{
        config["proxy-groups"].push({{
          name: autoName,
          type: "url-test",
          url: {url_test_url_js},
          interval: {url_test_interval},
          tolerance: {url_test_tolerance},
          lazy: {url_test_lazy},
          proxies: filtered
        }});
        existingGroupNames.add(autoName);
      }}
      const proxies = [targetProxyName, autoName, "DIRECT", ...filtered.filter(n => n !== targetProxyName && n !== "DIRECT")];
      return {{ name: selectName, type: "select", proxies }};
    }};

    const scenarioGroups = [
{scenario_groups}
    ].filter(Boolean);

    scenarioGroups.forEach(sg => {{
      if (!existingGroupNames.has(sg.name)) {{
        config["proxy-groups"].push(sg);
      }}
    }});
  }}

  if (!Array.isArray(config.rules)) {{
    config.rules = [];
  }}

  // 剔除原订阅里夹在半路的旧 MATCH，避免它挡住末尾的兜底规则
  config.rules = config.rules.filter(rule => typeof rule === 'string' ? !rule.startsWith("MATCH,") : true);

  const headRules = [
{head_rules}
  ].filter(Boolean);
  const tailRules = [
{tail_rules}
  ].filter(Boolean);

  config.rules.unshift(...headRules);
  config.rules.push(...tailRules);

  // 4. DNS 与 Fake-IP 防泄漏高级配置
  config.dns = config.dns || {{}};
  Object.assign(config.dns, {{
    enable: true,
    ipv6: false,
    "use-hosts": true,
    "use-system-hosts": true,
    "enhanced-mode": "fake-ip",
    "fake-ip-range": "198.18.0.1/16",
    "default-nameserver": ["223.5.5.5", "119.29.29.29", "1.1.1.1"],
    "fake-ip-filter": {fake_ip_filter_json},
    nameserver: {nameservers_json},
    fallback: {fallback_dns_json},
    "fallback-filter": {{
      geoip: true,
      "geoip-code": "CN",
      ipcidr: ["240.0.0.0/4"],
    }},
    "nameserver-policy": {{
      "geosite:cn,private": {nameservers_json},
      "+.wmxhub.com": ["https://223.5.5.5/dns-query", "https://1.12.12.12/dns-query", "https://1.1.1.1/dns-query"],
    }},
  }});
  config.hosts = config.hosts || {{}};
  config.hosts["subhub.wmxhub.com"] = "64.186.237.84";{sniffer_str}{geox_str}{providers_str}

  return config;
}}
"#,
        timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
        fallback_comment = fallback_comment,
        no_resolve_comment = no_resolve_comment,
        loyalsoldier_comment = loyalsoldier_comment,
        ad_block_comment = ad_block_comment,
        tcp_concurrent_str = tcp_concurrent_str,
        unified_delay_str = unified_delay_str,
        process_strict_str = process_strict_str,
        target_proxy_init = target_proxy_init,
        scenario_pools = scenario_pool_json,
        scenario_groups = scenario_groups_defs.join("\n"),
        head_rules = render_js_rules(&compiled.head),
        tail_rules = render_js_rules(&compiled.tail),
        fake_ip_filter_json = fake_ip_filter_json,
        nameservers_json = nameservers_json,
        fallback_dns_json = fallback_dns_json,
        sniffer_str = sniffer_str,
        geox_str = render_geox(&compiled.geox_url),
        providers_str = render_providers(&compiled.providers),
        url_test_url_js = serde_json::to_string(&data.url_test_profile().url)
            .unwrap_or_else(|_| "\"http://cp.cloudflare.com/generate_204\"".into()),
        url_test_interval = data.url_test_profile().interval,
        url_test_tolerance = data.url_test_profile().tolerance,
        url_test_lazy = if data.url_test_profile().lazy {
            "true"
        } else {
            "false"
        },
    )
}

fn render_js_rules(rules: &[String]) -> String {
    rules
        .iter()
        .map(|rule| {
            if rule.contains('$') {
                format!("    `{rule}`,")
            } else {
                format!("    \"{rule}\",")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_geox(geox: &Option<GeoxUrl>) -> String {
    match geox {
        Some(geox) => format!(
            r#"
  // Loyalsoldier geodata：一份 dat 覆盖广告、国内、境外域名，替代多份文本规则集
  config["geodata-mode"] = true;
  config["geox-url"] = {{
    geoip: "{geoip}",
    geosite: "{geosite}",
    mmdb: "{mmdb}",
  }};"#,
            geoip = geox.geoip,
            geosite = geox.geosite,
            mmdb = geox.mmdb,
        ),
        None => String::new(),
    }
}

fn render_providers(providers: &[RuleProvider]) -> String {
    if providers.is_empty() {
        return String::new();
    }
    let mut body = String::from(
        "\n  config[\"rule-providers\"] = config[\"rule-providers\"] || {};\n  Object.assign(config[\"rule-providers\"], {\n",
    );
    for provider in providers {
        body.push_str(&format!(
            "    {name}: {{\n      type: \"http\",\n      behavior: \"{behavior}\",\n      format: \"{format}\",\n      url: \"{url}\",\n      path: \"{path}\",\n      interval: {interval},\n    }},\n",
            name = provider.name,
            behavior = provider.behavior,
            format = provider.format,
            url = provider.url,
            path = provider.path,
            interval = provider.interval,
        ));
    }
    body.push_str("  });");
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_script_uses_geosite_instead_of_text_rule_dumps() {
        let script = compile_config_to_js(&UserConfig::default(), "ClashVerge/1.5.0");
        assert!(script.contains("fallbackRule: DIRECT"));
        assert!(script.contains("Loyalsoldier: on"));
        assert!(script.contains("🛑 广告拦截"));
        assert!(script.contains("GEOSITE,category-ads-all,REJECT"));
        assert!(script.contains("GEOSITE,cn,DIRECT"));
        assert!(script.contains("GEOSITE,geolocation-!cn,${targetProxyName}"));
        assert!(script.contains("GEOIP,CN,DIRECT,no-resolve"));
        assert!(script.contains("geodata-mode"));
        assert!(script.contains("Loyalsoldier/v2ray-rules-dat@release/geosite.dat"));
        assert!(script.contains("format: \"yaml\""));
        assert!(!script.contains("reject.txt"));
        assert!(!script.contains("gfw.txt"));
        assert!(!script.contains("proxy.txt"));
        assert!(!script.contains("format: \"text\""));
        assert!(!script.contains("DOMAIN-KEYWORD,telemetry"));
        assert!(!script.contains("DOMAIN-KEYWORD,github"));
        assert!(!script.contains("MATCH,${targetProxyName}"));
        let cn = script.find("GEOSITE,cn,DIRECT").unwrap();
        let foreign = script.find("GEOSITE,geolocation-!cn").unwrap();
        let geoip = script.find("GEOIP,CN,DIRECT,no-resolve").unwrap();
        assert!(cn < foreign && foreign < geoip);
    }

    #[test]
    fn mobile_user_agent_skips_process_rules() {
        let script = compile_config_to_js(&UserConfig::default(), "Shadowrocket/2.2.0 (iOS 17.0)");
        assert!(!script.contains("PROCESS-NAME"));
        assert!(!script.contains("rule-providers"));
        assert!(script.contains("GEOSITE,category-ads-all,REJECT"));
    }

    #[test]
    fn script_embeds_independent_scenario_pools() {
        let mut config = UserConfig::default();
        config.scenario_media_pool.enabled = true;
        config.scenario_media_pool.include_keywords = Some("NF|解锁".into());
        config.scenario_media_pool.regions = vec!["HK".into(), "SG".into()];
        let script = compile_config_to_js(&config, "ClashVerge/1.5.0");
        assert!(script.contains("buildScenarioSelect"));
        assert!(script.contains("filterScenarioPool"));
        assert!(script.contains("\"enabled\": true"));
        assert!(script.contains("NF|解锁"));
        assert!(script.contains("⚡ 流媒体 · 自动优选"));
    }
}
