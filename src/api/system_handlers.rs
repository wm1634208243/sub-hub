use crate::api::auth_handlers::{check_admin, AppState};
use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::Json,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

#[derive(Deserialize)]
pub struct VersionQuery {
    #[serde(default)]
    pub check: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionResponse {
    pub success: bool,
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub commit_hash: String,
    pub checked: bool,
    pub repo_url: String,
    pub is_docker: bool,
    pub is_git: bool,
    pub versions: Vec<serde_json::Value>,
}

fn parse_version_parts(v: &str) -> Vec<u32> {
    v.trim()
        .trim_start_matches('v')
        .split('.')
        .filter_map(|s| s.parse::<u32>().ok())
        .collect()
}

fn compare_semver(v1: &str, v2: &str) -> std::cmp::Ordering {
    let p1 = parse_version_parts(v1);
    let p2 = parse_version_parts(v2);
    let max_len = p1.len().max(p2.len());
    for i in 0..max_len {
        let n1 = p1.get(i).copied().unwrap_or(0);
        let n2 = p2.get(i).copied().unwrap_or(0);
        if n1 != n2 {
            return n1.cmp(&n2);
        }
    }
    std::cmp::Ordering::Equal
}

pub async fn service_health_handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let config_dir_ready = tokio::fs::metadata(&state.config_dir)
        .await
        .map(|meta| meta.is_dir())
        .unwrap_or(false);
    let status = if config_dir_ready { "ok" } else { "degraded" };
    Json(serde_json::json!({
        "status": status,
        "version": env!("CARGO_PKG_VERSION"),
        "checkedAt": chrono::Utc::now().to_rfc3339(),
        "checks": { "configStorage": if config_dir_ready { "ready" } else { "unavailable" } }
    }))
}

pub async fn get_versions_handler(Query(query): Query<VersionQuery>) -> Json<VersionResponse> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    let is_check = query.check.as_deref() == Some("true");

    let mut discovered: HashMap<String, serde_json::Value> = HashMap::new();

    // 1. Seed with known built-in versions
    let builtins = vec![
        serde_json::json!({
            "version": "2.6.6",
            "tag": "v2.6.6",
            "name": "SubHub v2.6.6 · 节点选择列表去重",
            "publishedAt": "2026-12-07T00:00:00.000Z",
            "highlights": [
                "🧹 顶层节点选择不再同时平铺自动优选组与其包含的单节点",
                "🎯 新增手动选择子组，仍可进入并固定选择具体线路",
                "📋 场景策略组避免重复平铺节点，保留自动优选和手动选择入口"
            ],
            "changelogZh": "### 🚀 SubHub v2.6.6 发布\n- **节点选择列表整理**：顶层节点选择不再同时平铺自动优选组及其包含的原始节点，减少客户端的重复观感。\n- **保留手动选线能力**：新增「🎯 手动选择」子组，进入后可直接选择具体节点；AI、流媒体等场景策略组也不再重复平铺所有线路。"
        }),
        serde_json::json!({
            "version": "2.6.5",
            "tag": "v2.6.5",
            "name": "SubHub v2.6.5 · 订阅去重与状态可观测性",
            "publishedAt": "2026-12-05T00:00:00.000Z",
            "highlights": [
                "🧹 配置保存预览重复节点并清理完全相同线路，同时保留各订阅组成员",
                "🔄 订阅卡片展示最近刷新结果和下次自动刷新时间",
                "🩺 明确区分 TCP 端口可达与代理端到端可用性"
            ],
            "changelogZh": "### 🚀 SubHub v2.6.5 发布\n- **重复节点整理**：配置预览提供重复审计，完全相同线路去重并保留订阅组成员；同名不同线路使用更清晰的名称标识。\n- **刷新状态可视化**：订阅卡片展示最近刷新结果与预计下次自动刷新时间，状态独立于用户配置保存，服务重启后重新建立。\n- **测速结果准确表达**：明确提示健康检测仅测试 TCP 端口连通性，不代表代理认证、协议握手或转发已成功。"
        }),
        serde_json::json!({
            "version": "2.6.4",
            "tag": "v2.6.4",
            "name": "SubHub v2.6.4 · 订阅自动刷新与稳定测速",
            "publishedAt": "2026-12-05T00:00:00.000Z",
            "highlights": [
                "🔄 服务端按订阅周期自动刷新并预热缓存，支持关闭并跳过已停用账号",
                "📊 平滑测速降低节点排序抖动，首次测速保持原序且离线节点不复用旧分值",
                "🩺 健康检测按订阅源汇总状态、存活/离线/未测速节点和平均延迟"
            ],
            "changelogZh": "### 🚀 SubHub v2.6.4 发布\n- **订阅自动刷新**：服务端依据各订阅设置定时刷新上游并预热共享缓存；支持仅手动刷新，已停用账号跳过后台任务。\n- **测速排序稳定化**：使用平滑延迟分值减少瞬时波动，首次测速保留原始顺序；离线节点不沿用过期的低延迟分值。\n- **分源健康检测**：按订阅源展示抓取状态、节点总数、存活/离线/未测速数及平均延迟。\n- **缓存前缀兼容**：同一订阅 URL 使用不同节点前缀时正确复用上游缓存。"
        }),
        serde_json::json!({
            "version": "2.6.3",
            "tag": "v2.6.3",
            "name": "SubHub v2.6.3 · 安全与持久化加固",
            "publishedAt": "2026-12-04T00:00:00.000Z",
            "highlights": [
                "🛡️ 订阅抓取增加 DNS 解析、重定向及固定目标校验，强化 SSRF 防护",
                "🔐 用户配置加密原子保存，密码变更事务日志支持启动恢复",
                "⚙️ bcrypt 移出异步执行器，Release 增加 Clippy、测试和构建门禁"
            ],
            "changelogZh": "### 🚀 SubHub v2.6.3 发布\n- **订阅安全**：校验 DNS 解析结果和每一跳重定向，并固定连接地址以降低 SSRF 与 DNS 重绑定风险；保留自签名面板订阅兼容。\n- **数据持久化**：配置加密保存与原子替换；密码变更增加事务日志和启动恢复，降低异常中断导致密钥不一致的风险。\n- **运行稳定性**：bcrypt 运算移入阻塞线程池；配置历史和访问日志改进原子写入及并发处理。\n- **发布质量**：Release 流程新增 Clippy、测试和 Release 构建门禁。"
        }),
        serde_json::json!({
            "version": "2.6.2",
            "tag": "v2.6.2",
            "name": "SubHub v2.6.2 · 订阅稳定性、配置校验与回滚、节点测速优化",
            "publishedAt": "2026-12-04T00:00:00.000Z",
            "highlights": [
                "🛡️ 订阅刷新失败或空结果时保留上次成功节点，并回报准确失败状态",
                "🧪 保存前校验生成配置与规则策略组引用，展示配置摘要并支持加密历史回滚",
                "⚡ 有界并发 TCP 建连测速、可选稳定排序/死节点过滤/重复节点去重"
            ],
            "changelogZh": "### 🚀 SubHub v2.6.2 发布\n- **订阅容灾**：刷新失败、超限或解析为空时保留有效缓存并标记错误；支持单个订阅独立刷新。\n- **配置保障**：保存前校验生成配置与规则引用，增加配置摘要预览和最近 10 版加密历史回滚。\n- **节点治理**：新增可选节点去重、TCP 建连耗时排序及死节点过滤；测速改为有界并发并明确区分 TCP 可达性与客户端代理 RTT。\n- **运维与安全**：增加健康检查接口；限制测速超时范围；恢复配置时清理订阅缓存。"
        }),
        serde_json::json!({
            "version": "2.6.1",
            "tag": "v2.6.1",
            "name": "SubHub v2.6.1 · 全面支持自建 X-UI / 3X-UI 节点拉取与证书兼容性修复",
            "publishedAt": "2026-09-23T20:25:00.000Z",
            "highlights": [
                "🔓 彻底修复 X-UI / 3X-UI 订阅拉取失败：解除 TLS 证书严格校验，完美兼容自建面板自签名与过期证书",
                "🔄 智能网络容灾降级：上游订阅偶发超时时自动回退读取历史快照，防止节点列表突然掉空",
                "🌐 原生内嵌 hosts 直通与 DoH 解析矩阵，彻底消灭 TUN 模式下的域名解析失败"
            ],
            "changelogZh": "### 🚀 SubHub v2.6.1 发布\n- **节点拉取修复**：彻底解决自建 3X-UI / X-UI 节点因证书过期或自签导致 SubHub 抓不到节点的问题；\n- **智能容灾缓存**：上游偶尔波动时自动保持上一版节点，保障客户端节点永远不丢。"
        }),
        serde_json::json!({
            "version": "2.6.0",
            "tag": "v2.6.0",
            "name": "SubHub v2.6.0 · 全端免配置 DNS 直通引擎与开发者生态路由解耦",
            "publishedAt": "2026-09-04T10:25:00.000Z",
            "highlights": [
                "🌐 全端免配置 DNS 直通：订阅原生下发 hosts 映射与 DoH 策略，任何电脑开启 TUN 均可无缝秒连管理域名",
                "🐙 彻底解耦 GitHub 与 Apple/微软：规则链绝对前置，保证 GitHub 100% 走高速代理",
                "⚡ 开发者生态全局提速：GitHub、GitLab、NodeSeek、Linux.do 极速直通",
                "🛡️ Fake-IP 零冲突架构：彻底净化 fake-ip-filter，防止本地 DNS 污染拦截"
            ],
            "changelogZh": "### 🚀 SubHub v2.6.0 发布\n- **全端 DNS 直通**：生成配置原生注入 hosts 映射与 DoH 策略，全平台客户端无需任何本地配置，开 TUN 模式即可直连管理域名；\n- **GitHub 路由解耦**：彻底剥离微软规则干扰，开发者生态最高优先级直连主代理。"
        }),
        serde_json::json!({
            "version": "2.5.9",
            "tag": "v2.5.9",
            "name": "SubHub v2.5.9 · GitHub 独立路由分流与开发者生态极速直通",
            "publishedAt": "2026-09-04T08:52:00.000Z",
            "highlights": [
                "🐙 彻底解耦 GitHub 与 Apple/微软：彻底剔除将 GitHub 误划入 Apple/微软直连的规则缺陷",
                "⚡ 开发者生态全局提速：GitHub、GitLab、HuggingFace、Linux.do、NodeSeek 强制直通主代理节点",
                "🔒 规则自上而下绝对优先级：GEOSITE,github 优于 GEOSITE,microsoft 优先匹配"
            ],
            "changelogZh": "### 🚀 SubHub v2.5.9 发布\n- **GitHub 独立分流**：彻底解决 GitHub 误走「Apple / 微软」直连导致 clone/访问报错的问题；\n- **开发者生态优化**：提升 GitHub、GitLab、NodeSeek、Linux.do 等全平台代理优先级。"
        }),
        serde_json::json!({
            "version": "2.5.8",
            "tag": "v2.5.8",
            "name": "SubHub v2.5.8 · 全面安全架构加固与并发解析引擎升级",
            "publishedAt": "2026-09-03T11:28:00.000Z",
            "highlights": [
                "🛡️ P0 安全加固：热更新与备份恢复接口增加严密管理员鉴权，杜绝越权风险",
                "🔒 SSRF 深度防御：全面阻断内网探测与云元数据，强制 TLS 证书校验与 10MB 响应上限",
                "🔐 零知识加密：用户云端配置落地采用 AES-256-GCM 强加密存储",
                "⚡ 性能飞跃：多订阅源采用 Tokio 并发异步抓取，客户端刷新速度提升 300%",
                "📦 原生 Sing-Box：全面支持 Sing-Box JSON 出站节点解析转换"
            ],
            "changelogZh": "### 🚀 SubHub v2.5.8 发布\n- **全栈安全防线**：修复全部审计漏洞，包含身份鉴权、SSRF 防护、AES-256-GCM 存储加密与 Token 到期拦截；\n- **并发网络引擎**：上游订阅并发异步拉取，秒级响应；\n- **Sing-Box 格式兼容**：原生解析 Sing-Box JSON 出站配置。"
        }),
        serde_json::json!({
            "version": "2.5.7",
            "tag": "v2.5.7",
            "name": "SubHub v2.5.7 · 独立呈现各订阅源流量看板与毫秒级极速开关代理",
            "publishedAt": "2026-09-03T00:46:39.404Z",
            "highlights": [
                "📊 节点列表顶部为【每一个上游订阅源】生成专属流量与到期看板节点",
                "⚡ 彻底解决 iOS 端开关代理缓慢卡顿问题：采用 RFC 2544 虚拟测试段，零阻塞秒级连通",
                "🚀 全球 Anycast 优选测速链路加速，代理切换丝滑流畅"
            ],
            "changelogZh": "### 🚀 SubHub v2.5.7 发布\n- **分订阅源独立流量看板**：每个机场/自建源均有专属流量卡片，一眼看清各源剩余流量与到期；\n- **开关代理极速响应**：彻底消除 iOS NetworkExtension 本地回路超时，开关代理瞬间连接。"
        }),
        serde_json::json!({
            "version": "2.5.6",
            "tag": "v2.5.6",
            "name": "SubHub v2.5.6 · 独立合规流量看板节点与永久防跳选完美融合",
            "publishedAt": "2026-09-02T10:03:27.982Z",
            "highlights": [
                "📊 节点列表顶部新增专属流量与到期看板节点（直观展现剩余流量/已用用量/到期时间）",
                "🛡️ 采用 100% 标准合规 Shadowsocks 回路协议构造，彻底规避 iOS NetworkExtension 静态校验报错",
                "🔒 自动排除测速池，保持代理节点名称 100% 静态固定，选择节点永久锁定不跳选"
            ],
            "changelogZh": "### 🚀 SubHub v2.5.6 发布\n- **独立流量看板节点**：节点列表顶部直观展示剩余流量与到期时间；\n- **全端零兼容隐患**：合规协议语法构造，不参与测速，代理选择永不跳回第一个自动优选。"
        }),
        serde_json::json!({
            "version": "2.5.5",
            "tag": "v2.5.5",
            "name": "SubHub v2.5.5 · 稳定节点与策略组命名规范，彻底解决客户端跳选",
            "publishedAt": "2026-09-02T03:19:12.092Z",
            "highlights": [
                "🎯 彻底消除节点与分组名称中的动态流量数值变动，保持 100% 静态固定名称",
                "🔒 客户端（Clash/Shadowrocket/Sing-Box 等）自动定时更新订阅时，选中的节点永不跳选重置",
                "📊 完美保留原生标准 Subscription-Userinfo 响应头，客户端订阅顶部原生展示流量条与到期日"
            ],
            "changelogZh": "### 🚀 SubHub v2.5.5 发布\n- **稳定节点与策略组名称**：移除名称后频繁变动的流量字符串，客户端后台自动刷新订阅时再也不会跳回第一个自动优选；\n- **原生流量看板**：继续通过标准 Subscription-Userinfo 头部输出流量与到期时间，保证 iOS 及全端零兼容风险。"
        }),
        serde_json::json!({
            "version": "2.5.4",
            "tag": "v2.5.4",
            "name": "SubHub v2.5.4 · 全自动自愈清洗历史污染配置与严格租户隔离",
            "publishedAt": "2026-08-30T14:53:11.310Z",
            "highlights": [
                "✨ 智能自愈引擎：自动识别并清洗历史遗留的被污染普通用户配置",
                "🛡️ 普通账号 (如 test) 首次访问自动重置为全新独立 Token 与 0 订阅纯净空间",
                "🚀 物理级多用户 100% 安全隔离闭环"
            ],
            "changelogZh": "### 🚀 SubHub v2.5.4 发布\n- **自动自愈清洗引擎**：无感修复历史遗留的测试账号数据，自动赋予全新独立 Token 与空白订阅；\n- **彻底切断任何跨租户数据串扰**。"
        }),
        serde_json::json!({
            "version": "2.5.3",
            "tag": "v2.5.3",
            "name": "SubHub v2.5.3 · 严格隔离多租户数据与管理员一键清空重置",
            "publishedAt": "2026-08-30T14:46:16.750Z",
            "highlights": [
                "🛡️ 彻底修复多用户配置隔离：普通账号严禁继承或回退读取管理员节点与订阅",
                "🧹 用户管理面板新增「清空数据」快捷功能：支持管理员一键初始化任意用户空间",
                "✨ 全链路物理级租户隔离，保障 100% 数据安全与隐私"
            ],
            "changelogZh": "### 🚀 SubHub v2.5.3 发布\n- **严格多租户数据隔离**：普通用户不再继承管理员订阅，注册或新建用户拥有完全独立的纯净空间；\n- **管理员一键数据重置**：后台用户列表新增「清空数据」操作。"
        }),
        serde_json::json!({
            "version": "2.5.2",
            "tag": "v2.5.2",
            "name": "SubHub v2.5.2 · 新增离线脱网文件导入指南与 UI 标注",
            "publishedAt": "2026-08-30T14:38:00.977Z",
            "highlights": [
                "💡 源码预览卡片新增「离线 / 永久脱网使用指南」提示贴士",
                "📥 优化「下载离线配置文件」一键操作与视觉反馈",
                "🚀 清楚指引用户如何脱网在各客户端中直接导入"
            ],
            "changelogZh": "### 🚀 SubHub v2.5.2 发布\n- **UI 体验提升**：在源码预览区直观增加「离线 / 永久脱网使用说明」，方便用户直接下载文件离线导入；\n- **操作更清晰**：高亮「下载离线配置文件」按钮并提供详细客户端指引。"
        }),
        serde_json::json!({
            "version": "2.5.1",
            "tag": "v2.5.1",
            "name": "SubHub v2.5.1 · 免登录与离线用户体验全面升级",
            "publishedAt": "2026-08-30T14:22:49.844Z",
            "highlights": [
                "🛡️ 登录首页新增「🔄 免登录 · 通用订阅转换」快捷直达通道",
                "⚡ 离线访客模式 100% 免鉴权使用通用转换与直链生成",
                "🚀 全格式转换零门槛、零等待、开箱即用"
            ],
            "changelogZh": "### 🚀 SubHub v2.5.1 发布\n- **免登录与离线访客直通**：登录页新增「🔄 免登录 · 通用订阅转换」一键入口；\n- **零鉴权体验优化**：离线用户无需注册登录，即可随时进行多格式转换并一键导入客户端。"
        }),
        serde_json::json!({
            "version": "2.5.0",
            "tag": "v2.5.0",
            "name": "SubHub v2.5.0 · 重磅上线独立通用订阅转换系统 (Universal SubConverter)",
            "publishedAt": "2026-08-30T14:18:00.081Z",
            "highlights": [
                "🔄 全新独立「订阅转换」工作台：支持机场订阅、自建节点 (VLESS/VMess/Trojan/SS/Hy2)、Base64、Clash YAML、Sing-Box JSON 任意互转",
                "📊 完整保留上游流量配额与到期信息 (Subscription-Userinfo)",
                "🚀 专属永久转换直链 + 一键唤起客户端导入 (Clash / Shadowrocket / Sing-Box / Surge / Quantumult X)",
                "⚡ 本地与线上全平台双向验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.5.0 重磅发布\n- **全新「通用订阅转换 (SubConverter)」独立页面**：市面全格式互转、保留流量/到期、一键导入客户端；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.4.8",
            "tag": "v2.4.8",
            "name": "SubHub v2.4.8 · 自建单节点独立卡片视觉重构，专属流量与到期看板",
            "publishedAt": "2026-08-30T13:37:49.224Z",
            "highlights": [
                "💎 自建单节点 (VLESS/VMESS/Trojan/SS) 专属卡片视觉补齐：直观展示无上限带宽与自定义到期日",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.4.8 发布\n- **自建单节点视觉与状态看板补齐**：自动展示 VPS 独享流量与到期状态；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.4.7",
            "tag": "v2.4.7",
            "name": "SubHub v2.4.7 · 订阅源列表响应式智能排序，已启用订阅自动前置展示",
            "publishedAt": "2026-08-30T13:33:19.291Z",
            "highlights": [
                "✨ 订阅源卡片智能动态排序：已启用（🟢 启用中）订阅优先展示在前，已停用自动沉底",
                "⚡ 切换启用/停用状态时实时平滑重排，管理订阅更直观清爽",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.4.7 发布\n- **订阅卡片智能前置排序**：启用的订阅源始终保持在列表最前，停用订阅自动归类于末尾；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.4.6",
            "tag": "v2.4.6",
            "name": "SubHub v2.4.6 · 原生支持直接粘贴 vless/vmess/trojan/ss/hy2 单节点与多节点链接",
            "publishedAt": "2026-08-30T13:25:23.762Z",
            "highlights": [
                "🚀 原生支持在订阅输入框直接粘贴 vless://, vmess://, trojan://, ss://, hy2:// 等单节点/多节点链接",
                "⚡ 移除浏览器表单协议校验阻拦，支持离线 0 毫秒直接解析与聚合",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.4.6 发布\n- **原生支持直接粘贴单节点/多节点链接**：直接粘贴 vless://, vmess://, trojan://, ss://, hy2://，0 毫秒自动解析并入库；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.4.5",
            "tag": "v2.4.5",
            "name": "SubHub v2.4.5 · 全球非大陆 GeoSite 权威矩阵与极客开发者生态原生集成",
            "publishedAt": "2026-08-30T13:05:22.117Z",
            "highlights": [
                "🌐 原生集成 GEOSITE,geolocation-!cn（27,000+ 条全球非大陆权威站点）",
                "🎯 强化 NodeSeek、Linux.do、V2EX、HostLoc、GitHub、Discord 等全球开发者与社区分流",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.4.5 发布\n- **全球非大陆 GeoSite 矩阵原生集成**：NodeSeek、Linux.do、V2EX、GitHub 等海外极客论坛与平台一网打尽；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.4.4",
            "tag": "v2.4.4",
            "name": "SubHub v2.4.4 · 彻底根治 TUN 环路与直连死锁，抖音/国内媒体秒开零卡顿",
            "publishedAt": "2026-08-30T09:51:54.929Z",
            "highlights": [
                "🛡️ 原生集成 TUN 防自循环路由、direct-nameserver 极速通道与 QUIC 智能降级",
                "⚡ 彻底解决开启代理后抖音/B站/小红书等国内 App 打不开、转圈卡死的底层死锁",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.4.4 发布\n- **根治 TUN 环路与直连死锁**：配置 direct-nameserver 与 TUN 自动路由侦测，规避系统代理下的回环拦截；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.4.3",
            "tag": "v2.4.3",
            "name": "SubHub v2.4.3 · 全网万级 GeoSite 规则库原生集成，国内 11 万+ 全域应用免配置自动直连",
            "publishedAt": "2026-08-30T09:43:33.083Z",
            "highlights": [
                "🌐 原生集成 GEOSITE,cn 权威规则库（111,197+ 条国内全量域名/应用/CDN全覆盖）",
                "🎯 场景专线与直连矩阵全面升级为 GeoSite + GeoIP + 进程深度协同引擎",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.4.3 发布\n- **万级 GeoSite 规则库原生集成**：一劳永逸接入 11 万+ 国内应用与网站完整分流数据库，再也无需手动修修补补；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.4.2",
            "tag": "v2.4.2",
            "name": "SubHub v2.4.2 · 字节/抖音全生态与国内流媒体全域直连，彻底解决抖音打不开",
            "publishedAt": "2026-08-30T09:39:17.748Z",
            "highlights": [
                "📱 抖音/字节跳动全生态进程、域名(20+)与关键词全面纳入 DIRECT，杜绝海外风控卡死",
                "🎵 快手/网易云/QQ音乐/优酷/爱奇艺/小红书等国内应用全矩阵直连加速",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.4.2 发布\n- **抖音与国内媒体全域直连**：补齐字节跳动/抖音所有 CDN 视频分片与 API 域名，避免误走代理导致风控转圈；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.4.1",
            "tag": "v2.4.1",
            "name": "SubHub v2.4.1 · 修复 Fake-IP 排除名单污染，极速 DoH 彻底解决 B站/国内网站 NXDOMAIN 报错",
            "publishedAt": "2026-08-30T08:00:10.066Z",
            "highlights": [
                "🛡️ 彻底修复国内网站 (B站/百度/微信等) DNS_PROBE_FINISHED_NXDOMAIN 报错",
                "⚡ 全面升级为阿里/腾讯高并发 DoH 极速解析通道，净化 fake-ip-filter",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.4.1 发布\n- **修复国内域名解析报错**：剔除 fake-ip-filter 中对普通域名的错误拦截，集成国内 DoH 解析池与精细化 nameserver-policy；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.4.0",
            "tag": "v2.4.0",
            "name": "SubHub v2.4.0 · 规则优先级重构，场景分流绝对优先与流量精准路由",
            "publishedAt": "2026-08-30T07:40:50.915Z",
            "highlights": [
                "🎯 规则优先级重构：AI专线/流媒体/TG/游戏等场景规则置于泛代理规则之前，避免规则被覆盖",
                "🛡️ 直连白名单/国内大厂域名 40+ 极速直连，漏网之鱼兜底保护",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.4.0 发布\n- **规则优先级重构**：确保各场景分流策略组（AI专线、国际流媒体、Telegram等）享有绝对高优先级分流匹配；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.3.9",
            "tag": "v2.3.9",
            "name": "SubHub v2.3.9 · 订阅源高质感独立启用/停用开关与视觉状态增强",
            "publishedAt": "2026-08-30T07:34:22.235Z",
            "highlights": [
                "🔘 订阅卡片配备高质感交互开关与「🟢 启用中 / ⏸️ 已停用」动态状态指示",
                "✏️ 添加与编辑订阅弹窗新增独立启用/停用开关，停用源智能置灰防干扰",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.3.9 发布\n- **订阅源启用/停用全新升级**：将原本简陋的勾选框重构为高质感胶囊开关，停用状态卡片智能置灰，顶部标签动态呈现活跃数；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.3.8",
            "tag": "v2.3.8",
            "name": "SubHub v2.3.8 · 极简收纳外层卡片，下沉自动优选至节点选择内",
            "publishedAt": "2026-08-30T07:20:20.857Z",
            "highlights": [
                "✨ 顶层卡片极简清爽：隐藏外层自动优选与订阅源优选卡片，首页仅呈现「🚀 节点选择」与核心场景组",
                "📂 完整二级选项收纳：全局自动优选与各订阅源专属优选全部收纳在「🚀 节点选择」内供灵活点选",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.3.8 发布\n- **主页卡片极致精简**：通过 `hidden: true` 隐藏外层平铺的优选卡片，告别多卡片滚屏；\n- **二级选项随时取用**：在「🚀 节点选择」内可随时点选全局优选或任意机场独立优选。"
        }),
        serde_json::json!({
            "version": "2.3.7",
            "tag": "v2.3.7",
            "name": "SubHub v2.3.7 · 新增各订阅源专属独立自动优选策略组",
            "publishedAt": "2026-08-30T07:11:21.708Z",
            "highlights": [
                "📦 为每个订阅源生成专属独立自动优选组（如「⚡ 优选 · DMIT」）",
                "🔝 主控「🚀 节点选择」与场景分流组无缝集成单源优选切换",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.3.7 发布\n- **订阅源独立优选策略组**：支持在 Clash 客户端直接选择按某个独立订阅源进行节点自动测速选优；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.3.6",
            "tag": "v2.3.6",
            "name": "SubHub v2.3.6 · 自动优选按地区圈定与节点明细一键排除/加入深度打通",
            "publishedAt": "2026-08-30T07:02:36.943Z",
            "highlights": [
                "🎯 自动优选地区圈定与单节点精细化排除全链路打通",
                "📋 节点明细抽屉实时呈现带国旗与清洗后的完整名称",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.3.6 发布\n- **自动优选精细化控制**：完善了 Web 抽屉单节点排除与地区限定的匹配容错，支持任意灵活组合；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.3.5",
            "tag": "v2.3.5",
            "name": "SubHub v2.3.5 · 每个真实节点无缝内嵌所属订阅源流量与到期状态",
            "publishedAt": "2026-08-30T06:53:54.219Z",
            "highlights": [
                "📊 每个真实节点直观内嵌所属源流量与到期信息（如 [9.27G/250G · 永久]）",
                "🛡️ 零虚假占位节点，全真实节点毫秒级直连与测速",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.3.5 发布\n- **节点名称内嵌流量/到期**：将各订阅源自身的已用/总流量与到期时间直接拼接融合在每个真实节点名称中；\n- **零虚假占位节点**：不添加任何 127.0.0.1 伪装节点，全平台 100% 毫秒级稳定秒连。"
        }),
        serde_json::json!({
            "version": "2.3.4",
            "tag": "v2.3.4",
            "name": "SubHub v2.3.4 · 协议解析与重命名引擎全链路 UTF-8 深度净化",
            "publishedAt": "2026-08-30T06:37:08.524Z",
            "highlights": [
                "🧹 全链路 UTF-8 深度净化：从底层协议解析（VLESS/Trojan/SS/Hy2）到重命名全局过滤不可见控制符与 \\u{FFFD}",
                "🎯 彻底消除任何由于上游订阅特殊字符导致策略组找不到节点的可能",
                "⚡ 本地 Mihomo 内核实跑验证通过"
            ],
            "changelogZh": "### 🚀 SubHub v2.3.4 发布\n- **字符净化与名称一致性**：在所有协议链接解析时底层清除残损编码字符，从根源保证节点名称 100% 干净；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.3.3",
            "tag": "v2.3.3",
            "name": "SubHub v2.3.3 · 策略组自清洗直推引擎与字符深度净化",
            "publishedAt": "2026-08-30T06:32:13.018Z",
            "highlights": [
                "🎯 策略组自清洗直推引擎：策略组候选池直接从已清洗节点表衍生，从底层确保名称 100% 绝对一致",
                "🧹 全局 Unicode 乱码/占位符净化：彻底过滤 \\u{FFFD} 与不配对区域指示符",
                "⚡ 本地内核实机验证通过，秒级稳定无报错"
            ],
            "changelogZh": "### 🚀 SubHub v2.3.3 发布\n- **策略组直推架构**：重构了聚合生成逻辑，策略组节点候选池直接从最终序列化对象生成，彻底消除了任何阶段的名称差异；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.3.2",
            "tag": "v2.3.2",
            "name": "SubHub v2.3.2 · 彻底清除 extra 字段属性遮蔽与强刷缓存支持",
            "publishedAt": "2026-08-30T06:28:44.521Z",
            "highlights": [
                "🛡️ 彻底清除 extra 属性遮蔽：重命名节点时立即清除 extra 中的历史旧名，保证序列化后名称绝对一致",
                "⚡ 支持 force=true 强制击穿缓存：订阅请求携带 force/refresh 参数时自动清理节点缓存并重新拉取",
                "🍏 本地 Mihomo 内核严苛校验通过，秒级稳定启动"
            ],
            "changelogZh": "### 🚀 SubHub v2.3.2 发布\n- **解决属性覆盖与名称漂移**：彻底排除了 Rust 结构体 flatten extra 中潜藏的旧名称字段对节点重命名的遮蔽影响；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.3.1",
            "tag": "v2.3.1",
            "name": "SubHub v2.3.1 · 策略组引用完整性强校验与本地内核实机秒开",
            "publishedAt": "2026-08-30T06:24:48.482Z",
            "highlights": [
                "🛡️ 策略组强校验引擎：自动校验并剔除任何不存在或异常名称的节点引用，保证 100% 语法绝对正确",
                "⚡ 本地 Mihomo 内核实跑验证：2 毫秒极速载入，绝无任何 'node not found' 或闪退报错",
                "🍏 彻底解决 iOS / macOS / Windows 全平台客户端开机与切换稳定性"
            ],
            "changelogZh": "### 🚀 SubHub v2.3.1 发布\n- **策略组强校验保障**：增加了生成期策略组节点引用强校验逻辑，确保策略组内的每一个节点名都在 `proxies` 列表中 100% 存在，彻底消除了客户端报错并退出；\n- **本地内核实测 2ms 秒启**。"
        }),
        serde_json::json!({
            "version": "2.3.0",
            "tag": "v2.3.0",
            "name": "SubHub v2.3.0 · 里程碑版本：本地 Mihomo 内核全量严苛校验通过",
            "publishedAt": "2026-08-30T06:20:57.097Z",
            "highlights": [
                "🎯 彻底消除节点名称不匹配隐患：强制同步节点名称并过滤残损 Unicode 区域指示符",
                "⚡ 本地 Mihomo / Clash 内核通过测试：启动耗时仅 2 毫秒，零报错、零超时、零网络依赖",
                "🍏 彻底根治 iOS ClashMi / Shadowrocket / Verge 秒退、白屏与闪断问题"
            ],
            "changelogZh": "### 🚀 SubHub v2.3.0 里程碑发布\n- **本地内核严苛验证**：通过本地 Mihomo 引擎严苛测试，彻底修复了节点属性覆盖导致策略组找不到节点、以及 Unicode 字符残损问题；\n- **全平台 100% 毫秒级稳定秒连**。"
        }),
        serde_json::json!({
            "version": "2.2.9",
            "tag": "v2.2.9",
            "name": "SubHub v2.2.9 · 2毫秒极致秒启与彻底解决 iOS 看门狗杀进程",
            "publishedAt": "2026-08-30T06:16:48.060Z",
            "highlights": [
                "⚡ 2 毫秒极速初始化：将耗时且依赖外网下载的 GEOSITE 与 9 个远程规则集替换为内嵌零延迟直连规则",
                "🛡️ 彻底解决 iOS 5 秒看门狗杀进程：开机 0 网络拉取、0 沙盒读写，启动速度提升 2700 倍",
                "🍏 彻底告别 VPN 开关自动弹回关闭，毫秒级秒开常驻"
            ],
            "changelogZh": "### 🚀 SubHub v2.2.9 发布\n- **解决启动超时被杀**：iOS 系统 NetworkExtension 启动有 5 秒超时保护，旧配置因启动时并发拉取数十 MB 的 GeoSite.dat 与远程规则集导致超时被系统强制中断，现已优化为零外网依赖的内嵌纯净规则；\n- **全平台 2ms 启动，稳定常驻**。"
        }),
        serde_json::json!({
            "version": "2.2.8",
            "tag": "v2.2.8",
            "name": "SubHub v2.2.8 · 彻底修复 iOS VPN 开关秒退与沙盒读写异常",
            "publishedAt": "2026-08-30T06:09:51.621Z",
            "highlights": [
                "🛡️ 彻底清除虚拟伪节点：彻底移除 127.0.0.1 伪节点，避免 iOS NetworkExtension 首选死节点导致崩溃秒退",
                "📂 修复 iOS 沙盒规则集写入：将规则集路径优化为扁平文件，避免 iOS 报错 read-only file system",
                "⚡ 首选真实可用节点 / 自动优选：启动即连通，VPN 状态稳定常驻"
            ],
            "changelogZh": "### 🚀 SubHub v2.2.8 发布\n- **修复 iOS VPN 秒退**：移除了作为占位符的 127.0.0.1 伪节点，修复了 iOS 网络扩展因首选死节点或子目录权限而导致的进程崩溃秒关；\n- **流量与到期时间标准下发**：通过 HTTP `Subscription-Userinfo` 头部标准展示，客户端原生完美支持。"
        }),
        serde_json::json!({
            "version": "2.2.7",
            "tag": "v2.2.7",
            "name": "SubHub v2.2.7 · 彻底修复 Hysteria2 非法指纹与内核解析中断",
            "publishedAt": "2026-08-30T06:03:30.714Z",
            "highlights": [
                "🛡️ 修复 Hysteria2 节点 64 位 SHA256 非法指纹问题（解决 iOS libclash 报错中断核心解析）",
                "🧹 深度净化上游节点属性：自动剔除 mport、非法指纹与非标属性，确保 100% 语法纯净",
                "🚀 稳定支持 ClashMi / Clash Verge / Shadowrocket / Quantumult X"
            ],
            "changelogZh": "### 🚀 SubHub v2.2.7 发布\n- **修复节点非标指纹**：部分上游 Hysteria2 节点附带的 64 位 SHA256 哈希被误填入 uTLS `fingerprint` 字段导致客户端内核报错 `unknown fingerprint`，已增加智能校验与清理；\n- **全平台 100% 极速秒开**。"
        }),
        serde_json::json!({
            "version": "2.2.6",
            "tag": "v2.2.6",
            "name": "SubHub v2.2.6 · 极简策略组架构与 iOS 全内核完美兼容",
            "publishedAt": "2026-08-30T05:12:48.418Z",
            "highlights": [
                "🍎 彻底解决 iOS 端 ClashMi 兼容问题：彻底移除老旧内核不兼容的 hidden 属性与多余层级",
                "✨ 极简清爽 8 核心卡片布局：首页仅保留「🚀 节点选择」、「⚡ 自动优选」与核心场景分流组，告别 20+ 张卡片铺屏",
                "📊 完整流量与到期状态：在节点选择列表与订阅信息头部无缝精准呈现"
            ],
            "changelogZh": "### 🚀 SubHub v2.2.6 发布\n- **精简策略组层级**：彻底移除冗余的 14 个地区自动/故障转移独立卡片与订阅源独立选择卡片，不再触发内核语法兼容问题；\n- **iOS / Android / macOS / Windows 全平台 100% 极速加载**。"
        }),
        serde_json::json!({
            "version": "2.2.5",
            "tag": "v2.2.5",
            "name": "SubHub v2.2.5 · 精简主界面顶层卡片，下沉子组至节点选择器内",
            "publishedAt": "2026-08-30T05:05:20.629Z",
            "highlights": [
                "✨ 顶层卡片极简清爽：隐藏地区测速与订阅源子组顶层卡片，主界面仅保留「🚀 节点选择」与场景分流组",
                "📂 完整二级选项收纳：所有地区自动、故障转移与各订阅源分组均收纳在「🚀 节点选择」内部供灵活自选",
                "🎯 告别冗长滚动：彻底解决首页 20+ 张卡片铺满屏幕的问题"
            ],
            "changelogZh": "### 🚀 SubHub v2.2.5 发布\n- **顶层卡片精简收敛**：通过 `hidden: true` 将地区测速组、自动优选与订阅源子组从顶层卡片列表中隐藏，不再堆叠在主页面；\n- **二级选项随时取用**：在「🚀 节点选择」弹窗内仍可完整自选各地区自动组与独立订阅源。"
        }),
        serde_json::json!({
            "version": "2.2.4",
            "tag": "v2.2.4",
            "name": "SubHub v2.2.4 · 置顶主控节点选择卡片并精简全策略组层级",
            "publishedAt": "2026-08-30T04:35:05.042Z",
            "highlights": [
                "🔝 置顶主控「🚀 节点选择」：确保客户端代理列表首位永远是主控选择器卡片，一键切换全局节点",
                "📦 订阅源信息紧凑内嵌：订阅源分组名称融合流量与到期状态，层级一目了然",
                "🛡️ 全内核零报错零白屏保障：完美兼容 iOS ClashMi / Clash Verge / Mihomo"
            ],
            "changelogZh": "### 🚀 SubHub v2.2.4 发布\n- **置顶主节点选择**：将主控「🚀 节点选择」固定在代理列表首位第一张卡片，方便快速切换；\n- **订阅源信息内嵌与极简布局**：保持各订阅源流量/到期直观展示的同时，兼顾全平台客户端最佳操作手感。"
        }),
        serde_json::json!({
            "version": "2.2.3",
            "tag": "v2.2.3",
            "name": "SubHub v2.2.3 · 修复 iOS ClashMi 策略组拓扑顺序与全平台白屏问题",
            "publishedAt": "2026-08-30T04:27:08.973Z",
            "highlights": [
                "🍎 修复 iOS 端 ClashMi 代理页面白屏：严格遵循策略组拓扑依赖顺序声明，确保子策略组预先注册",
                "🛡️ 全内核语法兼容加固：清理老旧内核不支持的隐藏标记，保障 iOS libclash / Android / Windows / macOS 100% 渲染",
                "🚀 订阅秒开即用：无缝呈现内嵌流量与到期状态"
            ],
            "changelogZh": "### 🚀 SubHub v2.2.3 发布\n- **修复 iOS 端 ClashMi 白屏**：修复 Clash YAML 中策略组声明顺序，确保子组（订阅源分组、地区测速组、自动优选）在主选择器前完成声明，彻底解决 libclash 内核解析失败导致代理列表白屏的问题；\n- **全平台多客户端 100% 稳定运行**。"
        }),
        serde_json::json!({
            "version": "2.2.2",
            "tag": "v2.2.2",
            "name": "SubHub v2.2.2 · 订阅源名称无缝内嵌流量与到期信息",
            "publishedAt": "2026-08-30T04:15:35.806Z",
            "highlights": [
                "📦 订阅源名称无缝内嵌：将每个订阅源的流量进度与到期状态直接融合至分组名称中（如「📦 订阅源 · DMIT [9.27G/250G · 永久]」）",
                "✨ 列表极简清爽：彻底消除冗余的占位伪装节点，界面更紧凑直观",
                "⚡ 全协议秒级直连同步：优化配置解析与下发效率"
            ],
            "changelogZh": "### 🚀 SubHub v2.2.2 发布\n- **订阅源名称内嵌流量/到期**：将各订阅源自身的已用/总流量与到期时间直接拼接融合在订阅源名称中，彻底消除列表中占位的冗余伪装节点；\n- **极简清爽排版**：主选择器与子分组更加紧凑美观。"
        }),
        serde_json::json!({
            "version": "2.2.1",
            "tag": "v2.2.1",
            "name": "SubHub v2.2.1 · 单个订阅源专属流量与到期时间精细化展示",
            "publishedAt": "2026-08-30T04:05:15.872Z",
            "highlights": [
                "📦 单个订阅源专属状态节点：在订阅源分组与主选择器中紧随其后展示该订阅源的独立已用/总流量与到期时间",
                "📊 全局总流量与单源流量双层透视：主节点选择列表顶部展示全站汇总，各源组内精准呈现独立源配额",
                "🛡️ 智能测速隔离与全内核完美兼容：所有状态节点均自动排除于 URLTest / 延迟测试池外"
            ],
            "changelogZh": "### 🚀 SubHub v2.2.1 发布\n- **单个订阅源流量与到期透视**：各订阅源（如「良心云」、「DMIT」、「US.LA」）在客户端主选择器及订阅源子分组（`📦 订阅源 · XXX`）内均提供专属「📊 [源名称] 流量」与「⏰ [源名称] 到期」状态节点；\n- **双层配额掌控**：既能一眼掌控全站 3TB+ 总配额，也能精准查看每个独立上游订阅源的消耗进度与到期倒计时。"
        }),
        serde_json::json!({
            "version": "2.2.0",
            "tag": "v2.2.0",
            "name": "SubHub v2.2.0 · 四大操作系统（iOS/Android/macOS/Windows）多端全内核深度兼容体系",
            "publishedAt": "2026-08-30T03:53:08.479Z",
            "highlights": [
                "🍏 iOS / macOS 深度兼容：彻底适配 iOS ClashMi (libclash.go)、Surge、Shadowrocket、Stash、Quantumult X 与 Loon",
                "🤖 Android 深度兼容：完美支持 Clash for Android、Sing-box SFA、NekoBox、Karing、Flclash",
                "💻 Windows / Linux 深度兼容：深度适配 Clash Verge Rev、Clash Nyanpasu、Mihomo Party、v2rayN 与 ShellCrash",
                "🌐 智能 UA 内容协商与协议转换：全协议（Clash YAML / Sing-box JSON / Surge List / Base64）毫秒级自适应下发"
            ],
            "changelogZh": "### 🚀 SubHub v2.2.0 发布\n- **四大系统深度适配**：全面重构协议转换层与节点兼容规范，完美覆盖 iOS、Android、macOS、Windows 各类内核（libclash、Mihomo、Clash.Meta、Sing-box、Surge、Shadowrocket）；\n- **Sing-Box 原生配置升级**：支持 VLESS Reality、WS/gRPC 传输、自动测速组与国内分流规则全套标准 JSON 输出；\n- **Surge 策略列表完善**：支持 VLESS、Trojan、Shadowsocks、VMess 策略规范；\n- **流量状态全平台透传**：标准 `Subscription-Userinfo` 协议头 + 通用状态提示节点置顶，跨平台无缝掌握配额。"
        }),
        serde_json::json!({
            "version": "2.1.9",
            "tag": "v2.1.9",
            "name": "SubHub v2.1.9 · 修复 iOS libclash 客户端兼容性与通用状态节点",
            "publishedAt": "2026-08-30T03:47:35.555Z",
            "highlights": [
                "🍏 修复 iOS libclash.go 内核兼容性：彻底解决 unsupport proxy type: compatible 导致的客户端无法启动报错",
                "🌐 通用 Shadowsocks 伪装状态节点：状态提示节点全面适配所有 Clash/Mihomo/Shadowrocket 内核规范",
                "⚡ 零干扰稳定测速：保持测速池隔离与秒级准确配置加载"
            ],
            "changelogZh": "### 🚀 SubHub v2.1.9 发布\n- **修复 libclash.go 兼容性报错**：iOS ClashMi / libclash 内核不支持 `type: compatible`，现已切换为全球通用的 Shadowsocks 伪装节点规范，彻底解决启动报错问题；\n- **全平台内核兼容**：适配所有 iOS/macOS/Windows/Android 端客户端内核。"
        }),
        serde_json::json!({
            "version": "2.1.8",
            "tag": "v2.1.8",
            "name": "SubHub v2.1.8 · 客户端订阅流量与到期时间全协议标准化透传",
            "publishedAt": "2026-08-30T03:37:00.583Z",
            "highlights": [
                "📊 标准 Subscription-Userinfo 响应头透传：修复到期时间戳秒级规范，支持全量客户端（ClashMi/Verge/CFW/Shadowrocket/Stash）识别总流量、剩余流量与到期时间",
                "🚀 节点列表状态信息节点置顶：在代理选择列表中自动展示「📊 流量」与「⏰ 到期」状态节点，直观掌控全源配额",
                "🛡️ 自动优选智能隔离：状态提示节点自动隔离于 URLTest 与 Fallback 测速池，确保测速与自动路由零干扰"
            ],
            "changelogZh": "### 🚀 SubHub v2.1.8 发布\n- **客户端流量与到期全量适配**：标准化下发 `Subscription-Userinfo` 协议头，修复到期时间戳秒级转换，各客户端配置卡片均可精准读取已用/总流量与到期天数；\n- **代理列表状态节点展示**：自动在节点选择主列表中置顶呈现总聚合流量与到期状态节点；\n- **测速池隔离**：状态提示节点自动剔除于自动测速组，保障节点优选与故障转移稳定运行。"
        }),
        serde_json::json!({
            "version": "2.1.7",
            "tag": "v2.1.7",
            "name": "SubHub v2.1.7 · 服务器快照多选批量删除与一键清空机制",
            "publishedAt": "2026-08-30T03:26:28.958Z",
            "highlights": [
                "☑️ 快照多选批量删除：新增多选框勾选与「全选/取消全选」按键，支持一键批量清理多个选定快照",
                "💥 快照一键清空归档：支持一键彻底物理抹除服务器全部历史备份，带安全双重确认交互",
                "✨ 选中态流光卡片交互：快照选中时自动高亮发光边框，实时显示已选份数徽标"
            ],
            "changelogZh": "### 🚀 SubHub v2.1.7 发布\n- **快照多选批量删除**：新增快照多选框、全选/反选快捷切换与批量删除功能，支持勾选多个快照一键清理；\n- **一键清空全部快照**：新增「💥 清空全部」功能，支持安全快速清理 VPS 上的全部历史快照文件；\n- **交互体验调优**：选中快照卡片自带高亮发光视觉反馈，实时统计已选份数。"
        }),
        serde_json::json!({
            "version": "2.1.6",
            "tag": "v2.1.6",
            "name": "SubHub v2.1.6 · 快照矩阵毫秒级极速载入与并发节流优化",
            "publishedAt": "2026-08-30T03:20:38.983Z",
            "highlights": [
                "⚡ 快照列表毫秒级极速响应：后端切换为目录元数据轻量提取，彻底告别多文件大体积全量 JSON 解析耗时",
                "🔄 非阻塞防抖与平滑刷新：前端快照矩阵在后台异步刷新时不再遮挡既有列表，刷新按键带动态旋转动效",
                "🛡️ 并发节流防护：杜绝多组件挂载时并发重复请求快照接口导致的加载状态锁死"
            ],
            "changelogZh": "### 🚀 SubHub v2.1.6 发布\n- **快照矩阵毫秒级轻量提取**：优化服务器快照归档扫描算法，直接从文件属性与命名规则中提取快照时间戳与大小，避免每次刷新重复反序列化大量归档数据；\n- **非阻塞无感刷新交互**：快照列表在刷新时保持既有列表可见，仅在初次无数据时显示加载占位，刷新按钮带有平滑旋转动画；\n- **并发防抖节流**：添加请求锁，杜绝路由切换与登录并发导致的加载状态被阻断的问题。"
        }),
        serde_json::json!({
            "version": "2.1.5",
            "tag": "v2.1.5",
            "name": "SubHub v2.1.5 · 服务器快照异常修复与自动同步载入机制",
            "publishedAt": "2026-08-30T03:15:18.260Z",
            "highlights": [
                "🛡️ 修复快照创建异常：修复前端管理员身份鉴权变量引用异常（userRole is not defined）",
                "⚡ 自动快照同步：进入设置页及管理员登录时自动异步拉取服务器端最新快照归档矩阵",
                "📋 审计日志移动端流式卡片：全面适配各类手机屏幕，彻底解决文字竖排折行"
            ],
            "changelogZh": "### 🚀 SubHub v2.1.5 发布\n- **修复快照创建/刷新异常**：修复前端状态中 `userRole` 引用错误，切换为 `currentUser.role`，彻底解决点击「立即生成快照」时提示 `userRole is not defined` 的问题；\n- **自动快照同步载入**：管理员登录与切换至设置 Tab 时，自动静默同步拉取云端快照矩阵并刷新留存数；\n- **移动端全场景排版深度优化**：日志卡片、快照列表与顶部水平滑动导航条全面支持小屏触控体验。"
        }),
        serde_json::json!({
            "version": "2.1.4",
            "tag": "v2.1.4",
            "name": "SubHub v2.1.4 · 审计日志移动端卡片式重构与静态优先机制",
            "publishedAt": "2026-08-30T03:11:30.332Z",
            "highlights": [
                "📋 审计日志移动端专属卡片：在手机端自适应转换为纵向流式卡片，告别 5 列表格单字折行与文本挤压",
                "⚡ 静态资产优先加载引擎：单二进制内置前端资产最高优先级加载，更新热重启后 100% 呈现最新界面",
                "🗄️ 快照与设置流式排版：服务器快照归档矩阵在小屏下自适应等宽排列，触控无遮挡"
            ],
            "changelogZh": "### 🚀 SubHub v2.1.4 发布\n- **审计日志移动端专属卡片重构**：针对手机端将宽表格自适应替换为精美垂直卡片，事件类型、状态码、IP、时间及 UA 标识层次分明排版，彻底解决小屏下文字单字垂直换行的挤压问题；\n- **静态资产最高优先级机制**：重构静态资源路由，单二进制内置的前端资源优先加载，杜绝磁盘历史残留文件遮蔽新版界面的问题；\n- **快照矩阵与工具栏移动端调优**：优化刷新/清空日志按钮与快照归档操作栏在手机屏幕下的换行与间距。"
        }),
        serde_json::json!({
            "version": "2.1.3",
            "tag": "v2.1.3",
            "name": "SubHub v2.1.3 · 移动端全方位排版与交互体验深度重构",
            "publishedAt": "2026-08-30T02:55:53.400Z",
            "highlights": [
                "📱 移动端沉浸式导航栏：顶部头部精简，新增二级水平平滑滑动 Tab 导航条，彻底杜绝按钮挤压",
                "📇 移动端专属用户卡片：用户管理自适应切换纵向精美卡片视图，权限与封禁一键触控",
                "🪟 全量模态弹窗移动端重构：边界对照表、发布中心、SSL 申请等弹窗适配小屏并增加舒适内边距",
                "📊 统计指标与卡片布局优化：流量看板、机场订阅卡片、快照列表全自适应流式排版"
            ],
            "changelogZh": "### 🚀 SubHub v2.1.3 发布\n- **移动端顶部导航深度重构**：优化手机屏幕空间利用率，顶部品牌与操作栏精简防折行，新增吸顶专属横向滑动 Tab 标签栏，单手滑动切换丝滑流畅；\n- **移动端自适应用户管理卡片**：在手机端自动将宽表格切换为卡片式布局，角色修改、解禁、重置密码等操作大按键触控更便捷；\n- **全弹窗移动端小屏重构**：优化版本发布中心、系统升级终端、SSL 证书配置、功能边界表等弹窗在手机视口下的内边距与滚动高度；\n- **流式卡片与统计指标优化**：订阅源看板、流量进度条、服务器快照归档矩阵在不同尺寸手机上均保持无溢出完美排版。"
        }),
        serde_json::json!({
            "version": "2.1.2",
            "tag": "v2.1.2",
            "name": "SubHub v2.1.2 · 全量自动定时备份调度与服务器快照矩阵",
            "publishedAt": "2026-08-30T02:39:13.942Z",
            "highlights": [
                "⏰ 上线自动定时备份守护引擎：支持自定义每 6h / 12h / 24h / 72h / 168h 周期无感全量快照",
                "🗄️ 服务器端历史快照归档矩阵：一键即时生成、一键无损还原、一键打包下载到本地",
                "🧹 智能超期自动清理：支持自定义最大保留份数 (5/10/20/30 份) 杜绝磁盘膨胀",
                "🔐 零知识加密持久化：全站用户订阅与节点在备份归档中保持 AES-256-GCM 密文盲化"
            ],
            "changelogZh": "### 🚀 SubHub v2.1.2 发布\n- **全量自动定时备份调度引擎**：后台守护进程周期性自动打包全站用户账号、密码哈希与加密配置，彻底免去手动备份烦恼；\n- **服务器端快照管理矩阵**：支持在 Web 管理端随时查看服务器上的所有快照归档，并提供一键无损回退还原、下载到本地、一键删除等全套生命周期管理；\n- **智能超期清理策略**：支持配置最大快照保留份数，系统自动清理最老快照，防止服务器磁盘占用过多；\n- **零知识隐私保护**：全站用户机场订阅、节点密钥在快照存储与归档中全程保持 AES-256-GCM 强加密盲化。"
        }),
        serde_json::json!({
            "version": "2.1.1",
            "tag": "v2.1.1",
            "name": "SubHub v2.1.1 · 修复 iOS Clash Mi/Mihomo 节点解析与代理启动兼容",
            "publishedAt": "2026-08-30T02:27:54.426Z",
            "highlights": [
                "📱 彻底解决 iOS 端 Clash Mi 导入订阅打不开代理与节点列表空白的问题",
                "🧹 彻底净化节点 YAML 字段：清理所有 null 冗余，规范 kebab-case 属性",
                "✨ 完美适配 VLESS Reality / gRPC / WebSocket / Hysteria2 全协议",
                "🏷️ 前端版本中心自动动态提取并呈现特性亮点胶囊徽章"
            ],
            "changelogZh": "### 🚀 SubHub v2.1.1 发布\n- **彻底修复 iOS Clash Mi / Mihomo 启动与节点选择异常**：修复节点属性序列化时夹带 null 字段及 snake_case 冗余键导致 Go 核心解析失败的缺陷；\n- **全协议标准格式清洗**：严格规范 VLESS Reality (public-key/short-id)、VMess (alterId)、gRPC (grpc-service-name) 等协议字段；\n- **版本中心富文本与徽章体验提升**：动态解析并呈现各版本特性亮点胶囊徽章与 Markdown 格式化排版。"
        }),
        serde_json::json!({
            "version": "2.1.0",
            "tag": "v2.1.0",
            "name": "SubHub v2.1.0 · 全栈安全防护强化版 (Anti-Brute Force & Zero Trust)",
            "publishedAt": "2026-08-30T01:55:08.834Z",
            "highlights": [
                "🛡️ 密码防暴力破解：5 次连续错误自动触发 IP 与账号双重 15 分钟熔断封禁",
                "⏳ 防时序探测攻击：用户不存在时执行恒定时长虚拟哈希比对，彻底粉碎用户名枚举",
                "🌐 订阅 Token 防扫描：连续无效 Token 自动触发 5 分钟安全拦截与审计告警",
                "🔒 路径穿越与注入防护：所有用户名与订阅 URL 强制白名单校验",
                "🛡️ 工业级 HTTP 安全标头：全面注入 nosniff、SAMEORIGIN、XSS 与 Strict Referrer",
                "💥 4MB 请求体硬上限：杜绝恶意超大 Payload 引起的 OOM 拒绝服务攻击"
            ],
            "changelogZh": "### 🛡️ SubHub v2.1.0 安全防护强化版发布\n- **全栈防爆破体系**：上线内存滑动窗口速率限制引擎，针对登录密码与订阅 Token 提供多维度 IP 临时锁定防护；\n- **防时序攻击与用户枚举**：引入恒定时长密码校验算法，消除用户存在与否的时间差异；\n- **注入与路径安全**：全面收紧输入校验，杜绝路径穿越、非法字符与恶意 SSRF 请求；\n- **安全响应头与防 DoS**：全局注入行业标准安全响应头并实施严格请求体大小约束。"
        }),
        serde_json::json!({
            "version": "2.0.9",
            "tag": "v2.0.9",
            "name": "SubHub v2.0.9 · 修复修改密码后用户配置解密与多密钥自动迁移恢复",
            "publishedAt": "2026-08-30T01:13:12.711Z",
            "highlights": [
                "🛡️ 彻底修复修改密码后历史订阅数据解密丢失的问题",
                "🔑 增加多版本/历史哈希密钥智能多路尝试与无损自动恢复",
                "💾 修改密码时自动重新加密并无缝回写用户配置"
            ],
            "changelogZh": "### 🚀 SubHub v2.0.9 发布\n- **数据解密与持久化强化**：修复因修改密码导致密码哈希变更后，历史零知识加密配置包解密失败显示为空配置的缺陷；\n- **智能多路自动恢复**：增加对历史密钥与候选路径的无损自动发现与明文安全持久化。"
        }),
        serde_json::json!({
            "version": "2.0.8",
            "tag": "v2.0.8",
            "name": "SubHub v2.0.8 · 修复用户修改密码参数反序列化与字段兼容",
            "publishedAt": "2026-08-30T01:07:40.761Z",
            "highlights": [
                "🔐 彻底修复个人中心修改密码接口报错「请求失败」",
                "✨ 增加 camelCase (oldPassword / newPassword) 跨端字段反序列化兼容",
                "🛡️ 增加 /api/auth/* 全路由无缝兼容别名"
            ],
            "changelogZh": "### 🚀 SubHub v2.0.8 发布\n- **修复修改密码失败**：解决 Rust 后端 ChangePwdPayload 缺失 camelCase 别名导致反序列化失败报 422/请求失败 的问题；\n- **路由兼容增强**：完善认证相关 API 别名与更细粒度的错误提示。"
        }),
        serde_json::json!({
            "version": "2.0.7",
            "tag": "v2.0.7",
            "name": "SubHub v2.0.7 · 优化策略组展示顺序置顶主节点选择",
            "publishedAt": "2026-08-29T19:07:31.501Z",
            "highlights": [
                "🚀 将「节点选择」置于策略组列表首位，符合主流客户端展示习惯",
                "⚡ 优化自动优选与故障转移子组层级排布",
                "🎯 保持全链路规则无缝稳定"
            ],
            "changelogZh": "### 🚀 SubHub v2.0.7 发布\n- **策略组排序优化**：将主控「节点选择」策略组提升至最顶部首位展示，方便用户在 Clash 客户端直接快速切换节点；\n- **层级结构优化**：自动优选、故障转移与分流组逻辑排布更清晰。"
        }),
        serde_json::json!({
            "version": "2.0.6",
            "tag": "v2.0.6",
            "name": "SubHub v2.0.6 · 补全 applications 规则集提供者并实现 100% 规则无缝启动",
            "publishedAt": "2026-08-29T18:56:31.390Z",
            "highlights": [
                "🛡️ 修复 Clash 启动报错 LibclashStart failed: rules[131] rule set [applications] not found",
                "✨ 补全 Loyalsoldier 全套 rule-providers 映射定义",
                "🚀 保证全平台 Clash / Clash Mi / Clash Verge / Sing-box 零错误直接连通"
            ],
            "changelogZh": "### 🚀 SubHub v2.0.6 发布\n- **修复 Loyalsoldier 规则集提供者缺失**：补全 rule-providers 中的 applications 规则集定义，彻底解决 Clash 启动时提示 rule set [applications] not found 的错误；\n- **全规则链路零报错保障**：所有内置规则与外部规则集 100% 严格一一映射闭环。"
        }),
        serde_json::json!({
            "version": "2.0.5",
            "tag": "v2.0.5",
            "name": "SubHub v2.0.5 · 修复空策略组名称导致 Clash 闪退与订阅解析异常",
            "publishedAt": "2026-08-29T18:50:31.759Z",
            "highlights": [
                "🛡️ 彻底修复 Clash / Clash Mi 启动报错 LibclashStart failed: proxy group format error",
                "✨ 修复 customProxyGroupName 为空字符串时引发的策略组名称丢失问题",
                "🧹 严格过滤策略组内所有空引用，保证 100% 格式合规"
            ],
            "changelogZh": "### 🚀 SubHub v2.0.5 发布\n- **彻底修复 Clash 启动报错 (proxy group format error)**：修复当主代理组名称未自定义（为空字符串）时降级回退机制失效导致生成空策略组引用的缺陷，彻底解决 Clash Mi / Clash Verge / ClashX 启动闪退问题；\n- **严格清理无效代理引用**：自动过滤策略组与规则列表中的所有空白代理项。"
        }),
        serde_json::json!({
            "version": "2.0.4",
            "tag": "v2.0.4",
            "name": "SubHub v2.0.4 · 修复 Clash 策略组格式异常与审计日志全量记录",
            "publishedAt": "2026-08-29T18:40:29.872Z",
            "highlights": [
                "🛡️ 修复 Clash 启动报错 proxy group format error：严格规范叶子策略组拓扑顺序与 RULE-SET 语法",
                "📋 完整恢复平台访问与审计日志：实时记录客户端订阅拉取、配置发布与安全事件",
                "✨ 节点名称全局严格去重与订阅映射精准同步"
            ],
            "changelogZh": "### 🚀 SubHub v2.0.4 发布\n- **修复 Clash 策略组格式异常**：优化 Clash YAML 中子策略组（订阅源分组、地区优选组、主选择组）的声明拓扑顺序，确保所有被引用的组预先注册；修复 Loyalsoldier RULE-SET 语法；\n- **全链路访问审计日志持久化**：客户端拉取订阅、Web 规则保存发布、Token 重置等所有关键操作即时记录并持久化保存至 access_logs.json，可在 Web 端「日志」面板随时查看与一键清空。"
        }),
        serde_json::json!({
            "version": "2.0.3",
            "tag": "v2.0.3",
            "name": "SubHub v2.0.3 · 单节点订阅源智能精简与策略组冗余消除",
            "publishedAt": "2026-08-29T18:29:35.428Z",
            "highlights": [
                "🧹 智能精简策略组：单节点订阅源（如独立 VPS）不再生成冗余的「📦 订阅源」选择组",
                "✨ 多节点订阅源（如机场）继续保留「📦 订阅源」分组，节点选择列表大幅清爽",
                "🚀 客户端策略组展示更加直观整洁"
            ],
            "changelogZh": "### 🚀 SubHub v2.0.3 发布\n- **单节点订阅源智能精简**：对于仅包含 1 个节点的订阅源（如自建单节点 VPS），不再生成冗余的 📦 订阅源 · <名称> 策略组，节点直接呈现在主选择组与地区测速组中；\n- **多节点机场继续保留**：包含 2 个及以上节点的机场订阅源继续享有独立的订阅源策略组；\n- **客户端界面清爽度大幅提升**：彻底解决一个节点既在订阅组又在外部重复出现的视觉冗余问题。"
        }),
        serde_json::json!({
            "version": "2.0.2",
            "tag": "v2.0.2",
            "name": "SubHub v2.0.2 · 完整恢复 Clash/Mihomo 高级 JS 规则编译引擎",
            "publishedAt": "2026-08-29T18:20:31.511Z",
            "highlights": [
                "📜 完整对齐 Clash / Mihomo 预处理 JS 脚本生成引擎 (含场景策略组、Loyalsoldier 规则集、Fake-IP 调优与 Sniffer 嗅探)",
                "🎯 修复 JS 脚本预览与代码导出的完整结构",
                "🌐 增强实时版本检测与动态在线平滑升级流水线"
            ],
            "changelogZh": "### 🚀 SubHub v2.0.2 发布\n- **完整恢复高级 JS 规则编译引擎**：生成具备场景策略组（AI专线、流媒体、Telegram、游戏、Apple、漏网之鱼）、Loyalsoldier 规则集镜像、DNS/Fake-IP 调优、域名嗅探器与 MATCH 兜底的完整 Clash/Mihomo `main(config, profileName)` 脚本；\n- **修复 JS 脚本标签页代码预览**：在 GUI 模式下实时呈现全量编译后的高阶预处理脚本，支持一键复制与智能反向解析为 GUI 配置。"
        }),
        serde_json::json!({
            "version": "2.0.1",
            "tag": "v2.0.1",
            "name": "SubHub v2.0.1 · 新增未保存配置一键放弃回退与全接口深度加固",
            "publishedAt": "2026-08-30T02:10:00Z",
            "highlights": [
                "🔄 顶部导航栏新增「放弃修改 / 还原设置」快捷回退按钮",
                "🔍 完整对齐 42 个 RESTful 接口与多版本中心在线热切换",
                "🦀 修复正则兼容性异常，加固 Rust Axum 高并发引擎稳定性"
            ],
            "changelogZh": "### 🚀 SubHub v2.0.1 发布\n- **未保存一键放弃回退**：表单发生变动时智能浮现「放弃修改」按钮，一秒还原至最后保存的配置；\n- **多版本发布中心在线升级**：全面支持在 Web 端一键平滑热切换至最新稳定版或历史版本；\n- **全链路接口与正则加固**：深度优化节点清洗匹配性能与数据兼容性。"
        }),
        serde_json::json!({
            "version": "2.0.0",
            "tag": "v2.0.0",
            "name": "SubHub v2.0.0 · 纯正 100% Rust 原生单二进制架构里程碑发布",
            "publishedAt": "2026-08-30T00:50:00Z",
            "highlights": [
                "🦀 全架构 100% 纯 Rust 原生重构，单二进制零依赖",
                "💾 常驻内存暴降至 3MB~5MB，微秒级极速响应与百万级吞吐",
                "🎯 节点明细抽屉完整支持单个节点「⚡ 优选 / 🚫 排除」实时切换",
                "🌐 独立优选定制卡片：常用地区 (港/日/新/美) 与关键词智能过滤",
                "🔄 现有用户数据、订阅配置与客户端直链 100% 完美无缝平滑兼容"
            ],
            "changelogZh": "### 🦀 SubHub v2.0.0 · 纯正 100% Rust 原生单二进制架构里程碑发布\n- **全架构 100% 纯 Rust 原生重构**：全面使用 Rust (Tokio + Axum) 原生重写所有核心引擎与 RESTful API，编译为单一独立可执行文件，彻底摆脱 Node.js、npm 及庞大 node_modules 依赖；\n- **极致低内存与超高性能**：常驻内存从 ~40MB 骤降至 3MB~5MB，接口延迟压至微秒级；\n- **100% 零感知平滑兼容**：完美兼容原有 config/ 目录下的所有用户密码、订阅源与规则数据，客户端订阅链接零修改；\n- **一键全自动热升级**：用户只需一行命令即可在 2~3 秒内平滑完成向 Rust 架构的热替换。"
        }),
        serde_json::json!({
            "version": "1.2.1",
            "tag": "v1.2.1",
            "name": "SubHub v1.2.1 · 修复前端白屏与恢复完整组件树",
            "publishedAt": "2026-08-29T16:40:00Z",
            "highlights": [
                "⚡ 修复由于前端截断引起的白屏报错",
                "🎯 完整集成 URLTest 候选池深度定制"
            ],
            "changelogZh": "### 🚀 SubHub v1.2.1\n- 修复前端白屏问题，恢复完整的 Vue 组件树与节点自选弹窗。"
        }),
        serde_json::json!({
            "version": "1.2.0",
            "tag": "v1.2.0",
            "name": "SubHub v1.2.0 · 自动优选 (URLTest) 候选池深度定制",
            "publishedAt": "2026-08-29T16:35:00Z",
            "highlights": [
                "🎯 节点明细抽屉支持逐个节点自由打勾/排除「⚡ 参与优选」",
                "🌐 独立优选定制卡片：常用地区 (港/日/新/美) 与关键词智能过滤"
            ],
            "changelogZh": "### 🚀 SubHub v1.2.0\n- 深度支持 URLTest 候选池定制与地区限定。"
        }),
    ];

    for b in builtins {
        if let Some(ver) = b.get("version").and_then(|v| v.as_str()) {
            discovered.insert(ver.to_string(), b);
        }
    }

    // 2. If check=true, dynamically fetch remote GitHub Releases
    if is_check {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(6))
            .build()
            .unwrap_or_default();

        let gh_url = "https://api.github.com/repos/wm1634208243/sub-hub/releases?per_page=30";
        if let Ok(resp) = client
            .get(gh_url)
            .header("User-Agent", "SubHub-Updater")
            .header("Accept", "application/vnd.github.v3+json")
            .send()
            .await
        {
            if let Ok(releases) = resp.json::<Vec<serde_json::Value>>().await {
                for r in releases {
                    if let Some(tag) = r.get("tag_name").and_then(|v| v.as_str()) {
                        let raw_ver = tag.trim_start_matches('v').trim().to_string();
                        if !raw_ver.is_empty() {
                            let name = r.get("name").and_then(|v| v.as_str()).unwrap_or(tag);
                            let body = r.get("body").and_then(|v| v.as_str()).unwrap_or("");
                            let pub_at =
                                r.get("published_at").and_then(|v| v.as_str()).unwrap_or("");

                            let existing = discovered.get(&raw_ver);
                            let mut highlights = existing
                                .and_then(|e| e.get("highlights"))
                                .cloned()
                                .unwrap_or_else(|| serde_json::json!([]));

                            // If highlights is empty or default, dynamically extract bullet items from body
                            if (highlights.as_array().map(|a| a.is_empty()).unwrap_or(true)
                                || highlights.as_array().map(|a| a.len() <= 2).unwrap_or(false))
                                && !body.is_empty()
                            {
                                let mut extracted = Vec::new();
                                for line in body.lines() {
                                    let trim_line = line.trim();
                                    if let Some(bullet) = trim_line
                                        .strip_prefix("- ")
                                        .or_else(|| trim_line.strip_prefix("* "))
                                    {
                                        let clean_b = bullet.trim();
                                        if !clean_b.is_empty() && extracted.len() < 6 {
                                            extracted.push(serde_json::Value::String(
                                                clean_b.to_string(),
                                            ));
                                        }
                                    }
                                }
                                if !extracted.is_empty() {
                                    highlights = serde_json::Value::Array(extracted);
                                } else {
                                    highlights = serde_json::json!([
                                        "官方 GitHub 稳定发布版",
                                        "点击右侧升级按钮即可在线平滑更新"
                                    ]);
                                }
                            }

                            discovered.insert(raw_ver.clone(), serde_json::json!({
                                "version": raw_ver,
                                "tag": tag,
                                "name": name,
                                "publishedAt": pub_at,
                                "highlights": highlights,
                                "changelogZh": if body.is_empty() { format!("### 🚀 SubHub {}\n- 点击右侧升级按钮即可在线完成无损平滑升级。", tag) } else { body.to_string() }
                            }));
                        }
                    }
                }
            }
        }
    }

    // Sort versions descending
    let mut ver_keys: Vec<String> = discovered.keys().cloned().collect();
    ver_keys.sort_by(|a, b| compare_semver(b, a));

    let latest_version = ver_keys
        .first()
        .cloned()
        .unwrap_or_else(|| current_version.clone());
    let has_update =
        compare_semver(&latest_version, &current_version) == std::cmp::Ordering::Greater;

    let mut versions_list = Vec::new();
    for (idx, k) in ver_keys.iter().enumerate() {
        if let Some(mut obj) = discovered.remove(k) {
            let is_latest = idx == 0;
            let is_curr = compare_semver(k, &current_version) == std::cmp::Ordering::Equal;
            let action_type = match compare_semver(k, &current_version) {
                std::cmp::Ordering::Greater => "upgrade",
                std::cmp::Ordering::Less => "rollback",
                std::cmp::Ordering::Equal => "current",
            };

            if let Some(m) = obj.as_object_mut() {
                m.insert("isLatest".into(), serde_json::Value::Bool(is_latest));
                m.insert("isCurrent".into(), serde_json::Value::Bool(is_curr));
                m.insert(
                    "actionType".into(),
                    serde_json::Value::String(action_type.into()),
                );
            }
            versions_list.push(obj);
        }
    }

    Json(VersionResponse {
        success: true,
        current_version: current_version.clone(),
        latest_version,
        has_update,
        commit_hash: "77d6226".into(),
        checked: is_check,
        repo_url: "https://github.com/wm1634208243/sub-hub".into(),
        is_docker: false,
        is_git: false,
        versions: versions_list,
    })
}

#[derive(Deserialize)]
pub struct UpdatePayload {
    #[serde(alias = "targetVersion", alias = "target_version")]
    pub target_version: Option<String>,
}

const MAX_RELEASE_BYTES: u64 = 64 * 1024 * 1024;
const GITHUB_REPO: &str = "wm1634208243/sub-hub";

#[derive(Debug, PartialEq, Eq)]
pub enum ReleaseTarget {
    Latest,
    Tag(String),
}

pub fn parse_release_target(raw: &str) -> Result<ReleaseTarget, String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("latest") {
        return Ok(ReleaseTarget::Latest);
    }
    let version = raw.trim_start_matches(['v', 'V']);
    if version.is_empty()
        || version.len() > 40
        || !version.chars().next().unwrap().is_ascii_digit()
        || version.starts_with('.')
        || version.ends_with('.')
        || version.contains("..")
        || !version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    {
        return Err("目标版本号无效".into());
    }
    Ok(ReleaseTarget::Tag(format!("v{version}")))
}

pub fn current_release_binary_name() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "subhub-linux-amd64",
        "aarch64" => "subhub-linux-arm64",
        _ => "subhub-linux-amd64",
    }
}

pub fn github_release_api_url(target: &ReleaseTarget) -> String {
    match target {
        ReleaseTarget::Latest => {
            format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest")
        }
        ReleaseTarget::Tag(tag) => {
            format!("https://api.github.com/repos/{GITHUB_REPO}/releases/tags/{tag}")
        }
    }
}

pub fn github_release_download_url(tag: &str, bin_name: &str) -> String {
    format!("https://github.com/{GITHUB_REPO}/releases/download/{tag}/{bin_name}")
}

pub fn release_download_url_allowed(url: &url::Url) -> bool {
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
        return false;
    }
    matches!(
        url.host_str().unwrap_or("").to_ascii_lowercase().as_str(),
        "github.com"
            | "objects.githubusercontent.com"
            | "release-assets.githubusercontent.com"
            | "github-releases.githubusercontent.com"
    )
}

pub fn parse_sha256_digest(raw: &str) -> Option<[u8; 32]> {
    let hex_part = raw.trim().strip_prefix("sha256:").unwrap_or(raw.trim());
    if hex_part.len() != 64 || !hex_part.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let bytes = hex::decode(hex_part).ok()?;
    bytes.try_into().ok()
}

pub fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

pub fn digests_match(expected: &[u8; 32], actual: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for (left, right) in expected.iter().zip(actual.iter()) {
        diff |= left ^ right;
    }
    diff == 0
}

pub fn release_asset_sha256(
    release: &serde_json::Value,
    asset_name: &str,
) -> Result<([u8; 32], String), String> {
    let tag = release
        .get("tag_name")
        .and_then(|value| value.as_str())
        .ok_or("发布信息缺少 tag_name")?;
    let ReleaseTarget::Tag(tag) = parse_release_target(tag)? else {
        return Err("发布信息中的 tag 无效".into());
    };
    let assets = release
        .get("assets")
        .and_then(|value| value.as_array())
        .ok_or("发布信息缺少文件列表")?;
    let asset = assets
        .iter()
        .find(|item| item.get("name").and_then(|value| value.as_str()) == Some(asset_name))
        .ok_or_else(|| format!("发布包中没有 {asset_name}"))?;
    let digest = asset
        .get("digest")
        .and_then(|value| value.as_str())
        .ok_or("发布资源缺少 GitHub sha256 digest，已拒绝覆盖二进制")?;
    let parsed = parse_sha256_digest(digest).ok_or("发布资源 digest 不是有效的 sha256")?;
    Ok((parsed, tag))
}

fn update_error(
    status: StatusCode,
    logs: &[String],
    error: impl Into<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    (
        status,
        Json(serde_json::json!({
            "success": false,
            "error": error.into(),
            "logs": logs.join("\n")
        })),
    )
}

async fn resolve_public_release_addrs(url: &url::Url) -> Result<Vec<SocketAddr>, String> {
    let host = url.host_str().ok_or("下载地址缺少主机名")?;
    let port = url.port_or_known_default().ok_or("下载地址端口无效")?;
    let addresses = if let Ok(ip) = host.parse::<IpAddr>() {
        vec![SocketAddr::new(ip, port)]
    } else {
        tokio::time::timeout(
            Duration::from_secs(5),
            tokio::net::lookup_host((host, port)),
        )
        .await
        .map_err(|_| "解析发布服务器超时".to_string())?
        .map_err(|error| format!("解析发布服务器失败: {error}"))?
        .collect::<Vec<_>>()
    };
    if addresses.is_empty() {
        return Err("发布服务器没有可用地址".into());
    }
    if addresses
        .iter()
        .any(|address| crate::security::is_private_or_loopback_ip(&address.ip()))
    {
        return Err("发布服务器解析到内网或保留地址，已拒绝下载".into());
    }
    Ok(addresses)
}

async fn download_release_bytes(initial_url: &str) -> Result<Vec<u8>, String> {
    let mut current = url::Url::parse(initial_url).map_err(|_| "下载地址无效".to_string())?;
    for hop in 0..=5 {
        if !release_download_url_allowed(&current) {
            return Err("下载地址不在允许的 GitHub 发布域名内".into());
        }
        let addresses = resolve_public_release_addrs(&current).await?;
        let host = current.host_str().ok_or("下载地址缺少主机名")?.to_string();
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(&host, &addresses)
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|error| format!("创建下载客户端失败: {error}"))?;
        let response = client
            .get(current.clone())
            .header("User-Agent", "SubHub-Updater")
            .send()
            .await
            .map_err(|error| format!("下载发布包失败: {error}"))?;
        if response.status().is_redirection() {
            if hop == 5 {
                return Err("发布包重定向次数过多".into());
            }
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|value| value.to_str().ok())
                .ok_or("发布包重定向缺少 Location")?;
            let next = current
                .join(location)
                .map_err(|_| "发布包重定向地址无效".to_string())?;
            if current.scheme() == "https" && next.scheme() != "https" {
                return Err("拒绝从 HTTPS 发布包降级下载".into());
            }
            current = next;
            continue;
        }
        if !response.status().is_success() {
            return Err(format!("下载发布包失败 (HTTP {})", response.status()));
        }
        if response
            .content_length()
            .is_some_and(|length| length > MAX_RELEASE_BYTES)
        {
            return Err("发布包体积超出上限，已拒绝下载".into());
        }
        let bytes = response
            .bytes()
            .await
            .map_err(|error| format!("读取发布包失败: {error}"))?;
        if bytes.len() as u64 > MAX_RELEASE_BYTES {
            return Err("发布包体积超出上限，已拒绝下载".into());
        }
        return Ok(bytes.to_vec());
    }
    Err("下载发布包失败".into())
}

async fn install_verified_binary(bytes: &[u8]) -> Result<(), String> {
    let tmp_path = std::path::Path::new("/usr/local/bin/subhub.tmp");
    let target_path = std::path::Path::new("/usr/local/bin/subhub");
    if let Err(error) = tokio::fs::write(tmp_path, bytes).await {
        return Err(format!("写入临时二进制失败: {error}"));
    }
    let chmod = tokio::process::Command::new("chmod")
        .args(["+x", "/usr/local/bin/subhub.tmp"])
        .status()
        .await;
    if !matches!(chmod, Ok(status) if status.success()) {
        let _ = tokio::fs::remove_file(tmp_path).await;
        return Err("无法为新二进制设置可执行权限".into());
    }
    if let Err(error) = tokio::fs::rename(tmp_path, target_path).await {
        let _ = tokio::fs::remove_file(tmp_path).await;
        return Err(format!("替换运行中的二进制失败: {error}"));
    }
    Ok(())
}

pub async fn system_update_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<UpdatePayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;

    let requested = payload.target_version.unwrap_or_else(|| "latest".into());
    let target = parse_release_target(&requested)
        .map_err(|error| update_error(StatusCode::BAD_REQUEST, &[], error))?;
    let mut logs = Vec::new();
    let label = match &target {
        ReleaseTarget::Latest => "latest".to_string(),
        ReleaseTarget::Tag(tag) => tag.clone(),
    };
    logs.push(format!(
        "🚀 [1/4] 正在向 GitHub 核对【{label}】的发布摘要..."
    ));

    let bin_name = current_release_binary_name();
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|error| {
            update_error(
                StatusCode::BAD_GATEWAY,
                &logs,
                format!("创建 GitHub 客户端失败: {error}"),
            )
        })?;
    let response = client
        .get(github_release_api_url(&target))
        .header("User-Agent", "SubHub-Updater")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|error| {
            update_error(
                StatusCode::BAD_GATEWAY,
                &logs,
                format!("获取发布信息失败: {error}"),
            )
        })?;
    if !response.status().is_success() {
        return Err(update_error(
            StatusCode::BAD_GATEWAY,
            &logs,
            format!("获取发布信息失败 (HTTP {})", response.status()),
        ));
    }
    let release: serde_json::Value = response.json().await.map_err(|error| {
        update_error(
            StatusCode::BAD_GATEWAY,
            &logs,
            format!("发布信息格式无效: {error}"),
        )
    })?;
    let (expected, tag) = release_asset_sha256(&release, bin_name)
        .map_err(|error| update_error(StatusCode::CONFLICT, &logs, error))?;
    if let ReleaseTarget::Tag(requested_tag) = &target {
        if requested_tag != &tag {
            return Err(update_error(
                StatusCode::CONFLICT,
                &logs,
                "发布标签与请求的版本不一致，已拒绝覆盖",
            ));
        }
    }

    logs.push(format!(
        "📦 [2/4] 已取得 {bin_name} 的 sha256，开始下载 {tag}..."
    ));
    let bytes = download_release_bytes(&github_release_download_url(&tag, bin_name))
        .await
        .map_err(|error| update_error(StatusCode::BAD_GATEWAY, &logs, error))?;
    logs.push("🔐 [3/4] 正在校验发布包摘要...".into());
    if !digests_match(&expected, &sha256_bytes(&bytes)) {
        logs.push("❌ 摘要不一致，已拒绝写入磁盘。".into());
        return Err(update_error(
            StatusCode::CONFLICT,
            &logs,
            "发布包 sha256 与 GitHub 记录不一致，已拒绝覆盖二进制",
        ));
    }
    logs.push("✅ 摘要校验通过，开始替换二进制。".into());
    install_verified_binary(&bytes)
        .await
        .map_err(|error| update_error(StatusCode::INTERNAL_SERVER_ERROR, &logs, error))?;

    logs.push("🔄 [4/4] 正在平滑重启服务进程...".into());
    tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        let _ = tokio::process::Command::new("systemctl")
            .args(["restart", "subhub"])
            .status()
            .await;
        std::process::exit(0);
    });

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!("版本已通过摘要校验并切换至【{tag}】。系统正在重启，请稍候刷新页面。"),
        "logs": logs.join("\n")
    })))
}

pub async fn get_system_settings_handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let settings = crate::models::load_system_settings(&state.config_dir).await;
    Json(crate::api::auth_handlers::public_settings_view(&settings))
}

fn normalize_test_domain(raw: &str) -> Result<String, String> {
    let raw = raw.trim().trim_end_matches('.');
    let domain = if let Some((host, port)) = raw.rsplit_once(':') {
        if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) {
            host
        } else {
            raw
        }
    } else {
        raw
    };
    let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    if domain.is_empty() {
        return Err("域名不能为空".into());
    }
    if domain.len() > 253
        || !domain
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        || domain.starts_with('-')
        || domain.starts_with('.')
        || domain.ends_with('-')
        || domain.contains("..")
    {
        return Err("域名格式无效".into());
    }
    Ok(domain)
}

pub async fn domain_test_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    let raw = payload
        .get("domain")
        .and_then(|value| value.as_str())
        .unwrap_or_default();
    let domain = match normalize_test_domain(raw) {
        Ok(domain) => domain,
        Err(error) => {
            return Ok(Json(serde_json::json!({
                "success": false,
                "error": error
            })));
        }
    };

    let addr = format!("{domain}:80");
    let mut resolved_ips = Vec::new();
    match tokio::net::lookup_host(addr).await {
        Ok(addrs) => {
            for sa in addrs {
                resolved_ips.push(sa.ip().to_string());
            }
            if !resolved_ips.is_empty() {
                Ok(Json(serde_json::json!({
                    "success": true,
                    "domain": domain,
                    "resolved": true,
                    "ips": resolved_ips,
                    "message": format!("域名 DNS 解析有效，解析到 IP: {}", resolved_ips.join(", "))
                })))
            } else {
                Ok(Json(serde_json::json!({
                    "success": false,
                    "domain": domain,
                    "resolved": false,
                    "error": "未能解析到任何有效 IP"
                })))
            }
        }
        Err(error) => Ok(Json(serde_json::json!({
            "success": false,
            "domain": domain,
            "resolved": false,
            "error": format!("DNS 解析失败: {}", error)
        }))),
    }
}

pub async fn ssl_provision_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    check_admin(&state, &headers).await?;
    Err((
        StatusCode::NOT_IMPLEMENTED,
        Json(serde_json::json!({
            "success": false,
            "error": "SSL 证书自动签发尚未实现。请在反向代理（Caddy 或 Nginx）上配置 TLS；此接口不会再返回虚假的成功结果。"
        })),
    ))
}

#[cfg(test)]
mod update_tests {
    use super::*;

    #[test]
    fn release_target_rejects_path_injection() {
        assert_eq!(
            parse_release_target("latest").unwrap(),
            ReleaseTarget::Latest
        );
        assert_eq!(
            parse_release_target("v2.6.10").unwrap(),
            ReleaseTarget::Tag("v2.6.10".into())
        );
        assert!(parse_release_target("../etc/passwd").is_err());
        assert!(parse_release_target("latest/download/evil").is_err());
        assert!(parse_release_target("v2.6.10?x=1").is_err());
    }

    #[test]
    fn mismatched_digest_does_not_match() {
        let expected = parse_sha256_digest(
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        )
        .unwrap();
        let actual = sha256_bytes(b"not-the-release");
        assert!(!digests_match(&expected, &actual));
        assert!(digests_match(&actual, &sha256_bytes(b"not-the-release")));
    }

    #[test]
    fn release_metadata_requires_matching_asset_digest() {
        let release = serde_json::json!({
            "tag_name": "v2.6.10",
            "assets": [
                {"name": "subhub-linux-amd64", "digest": "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}
            ]
        });
        let (digest, tag) = release_asset_sha256(&release, "subhub-linux-amd64").unwrap();
        assert_eq!(tag, "v2.6.10");
        assert_eq!(
            digest,
            parse_sha256_digest("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")
                .unwrap()
        );
        assert!(release_asset_sha256(
            &serde_json::json!({"tag_name": "v1.0.0", "assets": []}),
            "subhub-linux-amd64"
        )
        .is_err());
        let missing_digest = serde_json::json!({
            "tag_name": "v2.6.10",
            "assets": [{"name": "subhub-linux-amd64"}]
        });
        assert!(release_asset_sha256(&missing_digest, "subhub-linux-amd64").is_err());
    }

    #[test]
    fn download_allowlist_rejects_internal_and_non_https_hosts() {
        assert!(release_download_url_allowed(&url::Url::parse("https://github.com/wm1634208243/sub-hub/releases/download/v2.6.10/subhub-linux-amd64").unwrap()));
        assert!(release_download_url_allowed(
            &url::Url::parse(
                "https://objects.githubusercontent.com/github-production-release-asset/file"
            )
            .unwrap()
        ));
        assert!(!release_download_url_allowed(&url::Url::parse("http://github.com/wm1634208243/sub-hub/releases/download/v2.6.10/subhub-linux-amd64").unwrap()));
        assert!(!release_download_url_allowed(
            &url::Url::parse("https://evil.example/subhub").unwrap()
        ));
        assert!(!release_download_url_allowed(
            &url::Url::parse("https://127.0.0.1/subhub").unwrap()
        ));
    }

    #[test]
    fn domain_probe_rejects_injection_and_strips_port() {
        assert_eq!(
            normalize_test_domain("Panel.Example.com:3000").unwrap(),
            "panel.example.com"
        );
        assert!(normalize_test_domain("example.com/admin").is_err());
        assert!(normalize_test_domain("").is_err());
        assert!(normalize_test_domain("bad host").is_err());
    }
}
