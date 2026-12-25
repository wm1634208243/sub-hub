<div align="center">

# 🦀 SubHub (Clash Sub Hub) v2.7.13

### 基于 Rust 原生单二进制架构的高性能通用订阅聚合、智能分流覆写与多源流量中台
**Next-Generation High-Performance Universal Subscription Aggregator, Rule Override Hub & Traffic Dashboard in Pure Rust**

[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![Version](https://img.shields.io/badge/Release-v2.7.13-blue.svg)](https://github.com/wm1634208243/sub-hub/releases)
[![Memory](https://img.shields.io/badge/Memory-~5MB-success.svg)]()
[![Single Binary](https://img.shields.io/badge/Single_Binary-Zero_Dependencies-brightgreen.svg)]()
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![GitHub Stars](https://img.shields.io/github/stars/wm1634208243/sub-hub?style=social)](https://github.com/wm1634208243/sub-hub)

<br>

<img src="./docs/images/preview-dashboard.png" alt="SubHub Dashboard Preview" width="92%" style="border-radius: 12px; box-shadow: 0 8px 30px rgba(0,0,0,0.5);">

<br><br>

[⚡ 极速部署](#-10-秒极速一键部署-quick-start) • [🦀 v2.0 重大飞跃](#-subhub-v200-rust-原生重构重大飞跃) • [✨ 核心特性](#-核心功能特性) • [⚖️ 双轨制架构](#️-双轨制架构纯本地-vs-云端托管) • [📊 对比 Sub-Store](#-subhub-vs-sub-store-深度对比) • [📱 客户端接入](#-全平台客户端接入指南)

</div>

---

## ⚡ 10 秒极速一键部署 (Quick Start)

### 🌟 推荐方式：Linux VPS 一键单文件极速部署与全能管理脚本
**零外部环境依赖**，无需安装 Node.js、npm 或 Python，秒级下载单文件独立二进制并配置 Systemd 守护进程：

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/wm1634208243/sub-hub/main/install.sh)
```

> **💡 常用快捷指令**：
> - `bash install.sh`：呼出全功能交互式管理菜单
> - `bash install.sh update`：全自动平滑无损热升级（1 秒完成）
> - `bash install.sh start / stop / restart`：启停与重启服务
> - `bash install.sh logs`：实时追踪运行日志

> 🌐 **默认面板地址**：`http://你的服务器IP:3000`  
> 👤 **管理员用户名**：`admin`（只在首次启动、且还没有任何用户时创建）  
> 🔑 **初始密码**：首次启动日志里的随机密码，或启动前设置的环境变量 `SUBHUB_ADMIN_PASSWORD`。登录后请立即修改。程序不会使用固定的默认口令。  
> 🛡️ **反向代理**：登录和 Token 限流默认使用 TCP 连接地址，并忽略 `X-Forwarded-For`、`CF-Connecting-IP`。面板前面有 Nginx、Caddy 或 Cloudflare 时，设置 `SUBHUB_TRUST_PROXY=1`，再用 `SUBHUB_TRUSTED_PROXIES` 写明代理网段（例如 `127.0.0.0/8`）。跨域来源默认只接受与当前 Host 相同的面板；拆分部署的前端用 `SUBHUB_CORS_ORIGINS` 追加。

---

## 🦀 SubHub v2.0+ (Rust 原生重构重大飞跃)

| 核心指标 | 旧版 Node.js 架构 | 🌟 全新 Rust 原生架构 (v2.4+) | 提升幅度 |
| :--- | :--- | :--- | :--- |
| **常驻内存 (RSS)** | 约 35MB ~ 50MB | **约 3MB ~ 5MB** | 💾 **内存占用骤降 85%+** |
| **接口响应延迟** | 15ms ~ 35ms | **< 1ms (微秒级响应)** | ⚡ **速度提升 15~30 倍** |
| **部署环境要求** | 必须安装 Node.js 20+ 及 node_modules | **0 依赖！单文件静态编译二进制** | 📦 **开箱即跑，极其纯净** |
| **升级耗时** | 30s ~ 1min (git pull + npm i) | **1~2 秒 (秒级下载单文件热替换)** | 🚀 **升级提速 90%+** |

---

## 💡 为什么选择 SubHub？

在日常网络代理与订阅管理中，我们常常面临以下痛点：
- **订阅源碎片化**：手头有自建 VPS（3X-UI/X-UI）、多个商业机场订阅，每个客户端都要重复导入、维护多个订阅链接；
- **流量/到期难以统揽**：无法直观知道哪个订阅快用完了、哪个 VPS 节点下个月要续费；
- **国内 App 误走代理/卡顿**：抖音、B站、微信、网易云音乐等经常误走海外节点导致触发风控或黑屏缓冲；
- **测速卡顿与重复测速**：传统配置在客户端批量测速时，同一个节点在不同策略组并发重复测速 5 次，导致带宽拥堵卡死；
- **节点命名杂乱/死节点多**：上游机场常带有冗长的广告、倍率说明（如 `[1.5x]`、`剩余流量`），且经常有失效死节点导致网络卡顿；
- **多客户端格式割裂**：Clash (YAML)、Sing-Box (JSON)、Surge (List)、Shadowrocket (Base64) 格式各异，管理成本极高；
- **多用户共享缺乏隐私**：搭建给家人或朋友使用时，管理员能轻易窥探到普通用户的私密节点。

**SubHub** 专为解决上述痛点而生，率先采用 **「纯本地离线隐私模式」** 与 **「AES-256 多租户云端模式」** 的**双轨制架构**，并全面由 **Rust 原生高性能单文件架构** 驱动，提供一个**开箱即用、极速轻量、安全隔离**的现代化中台服务。

---

## 🆕 v2.6.6 节点选择列表去重

- 顶层「节点选择」不再同时平铺自动优选组和其包含的单个节点，减少客户端中组与线路重复出现的观感。
- 新增「🎯 手动选择」子组；需要固定线路时进入该组选择具体节点。场景分流组同样保留自动优选与手动选择入口。

## 🆕 v2.6.5 订阅去重与状态可观测性

- 配置保存前展示重复节点审计；完全重复节点去重并保留在各自订阅策略组中，同名不同线路使用更具辨识度的名称。
- 订阅卡片展示最近刷新结果和预计下次自动刷新时间；状态与用户配置分离，服务重启后状态会重新建立。
- 健康检测明确标注为 TCP 端口连通性，避免将端口可连接误解为代理协议和转发链路已验证。

## 🆕 v2.6.4 订阅自动刷新与稳定测速

- 服务端按订阅设置自动刷新上游并预热共享缓存；支持关闭自动刷新，禁用账号不会触发后台订阅任务。
- 节点延迟采用平滑分值降低瞬时波动引起的换位；首次测速保持原有顺序，离线节点不会沿用过期的低延迟排名。
- 健康检测按订阅源汇总抓取状态、节点存活/离线/未测速数量和平均延迟；同 URL 不同前缀的订阅正确复用缓存。

## 🆕 v2.6.3 安全与持久化加固

- 订阅抓取校验 DNS 解析结果和每一跳重定向，并固定连接目标，降低 SSRF 与 DNS 重绑定风险，同时兼容自签名面板。
- 用户配置强制加密并原子保存；密码变更采用事务日志，服务启动时自动恢复未完成更新。
- bcrypt 运算移入阻塞线程池；配置历史与访问日志写入改进原子性和并发处理。
- Release 工作流增加 Clippy、测试和 Release 构建门禁。

## 🆕 v2.6.2 稳定性与运维优化

- 配置保存前预览订阅、节点、策略组与规则数量，并校验 YAML 与规则目标引用；云端账号支持最近 10 个加密配置版本回滚。
- 订阅刷新支持单源刷新；上游失败或返回空节点时保留上次成功节点并明确显示错误状态。
- 可选节点去重、服务端 TCP 建连耗时排序与死节点过滤；测速采用有界并发并说明结果不等于代理完整 RTT。
- 新增 `/api/health` 服务健康检查；上游 HTTPS 证书策略保持兼容自签名面板订阅。

节点排序、测速过滤和去重均为可选功能，默认保持关闭以兼容既有配置。启用健康过滤会增加订阅生成时间，并可能受临时网络故障影响。

## ✨ 核心功能特性

### 1. 🌐 通用智能客户端自适应（Smart Adaptive URL）
对外提供唯一的终身固定订阅直链：
```
https://你的域名/api/sub?token=你的专属Token
```
- **智能嗅探**：服务端根据请求头的 `User-Agent` 自动识别客户端（Clash Verge、Mihomo Party、Sing-Box、Surge、Shadowrocket、Stash、Quantumult X 等），毫秒级下发完美匹配的配置格式；
- **全格式支持**：
  - 🐱 **Clash / Mihomo**：自动输出规范 YAML 配置（包含 Proxy-Groups、Rules、DNS 配置、`Content-Disposition` 协议头）；
  - 📦 **Sing-Box**：自动生成 `sing-box.json` Outbounds 结构；
  - ⚡ **Surge**：自动下发 `surge.list` 代理列表；
  - 🚀 **Shadowrocket / v2rayN**：自动下发 Base64 统一节点直链。

---

### 2. 🛡️ 工业级分流与万级 GeoSite / GeoIP 权威引擎
- **万级 `GEOSITE:cn` 权威库原生集成**：收录中国大陆 **111,197+** 条全量域名，微信、抖音、B站、淘宝、拼多多、美团、原神等国内生态 **100% 自动走本地光纤直连**；
- **五层金字塔式精准分流**：
  1. 🟢 **强行直连白名单**：微信、WPS、百度网盘、ToDesk、局域网 IP、内网域名；
  2. 🎯 **场景垂直专线**：`🤖 AI 专线` (ChatGPT/Claude/Gemini)、`🎬 国际流媒体` (YouTube/Netflix/Disney+/Spotify)、`📲 Telegram` (全网段锁定)、`🎮 游戏平台` (Steam/Epic/PS/Xbox)、`🍎 Apple / 微软`；
  3. 🚀 **自定义代理站点**：GitHub、Twitter/X、Linux.do 等；
  4. 🟢 **国内公共域名与大陆 IP**：40+ 国内大厂 CDN、`GEOSITE:cn`、`GEOIP:CN`；
  5. 🐟 **漏网之鱼**：未知的海外小众网站走兜底出海。

---

### 3. ⚡ 彻底根治 TUN 环路死锁与 QUIC 智能降级
- **`direct-nameserver` 独立直连解析池**：国内直连流量直连阿里（`223.5.5.5`）与腾讯（`119.29.29.29`）DoH，彻底杜绝 Fake-IP 递归死锁；
- **TUN 自动路由侦测**：`auto-route` 与 `auto-detect-interface` 绕过虚拟网卡，直连流量 0 环路；
- **智能 QUIC 降级防御**：微信、QQ、国内域名和大陆 IP 继续走 QUIC 直连；其余 UDP 443 再拒绝，让代理流量立刻回落到 TCP，避免先卡在失败的 QUIC 上。

---

### 4. 🔘 订阅源高质感独立启用/停用与全维优选
- **独立胶囊开关**：卡片配备「`🟢 启用中` / `⏸️ 已停用`」互动开关，停用源智能半透明置灰，彻底从聚合池剔除；
- **节点尾部无感流量透视**：每个节点后方自动标注该订阅的实时配额、已用比例及到期日（如 `🇺🇸 LAX [10.5GB/250GB (4%) · 永久]`），0 虚假占位节点；
- **专属单订阅优选组**：每个订阅源自动生成专属的 `⚡ 优选 · 订阅名` 策略组，在二级菜单清爽调用；
- **逐节点打勾排除与地区圈定**：在抽屉面板中为每个节点自由设置是否参与自动优选，支持一键圈定港/日/新/美四国。

---

## ⚖️ 双轨制架构：纯本地 vs 云端托管

SubHub 首创**双轨制设计**，用户可根据自身对「隐私安全」与「多端漫游」的侧重自由选择：

| 功能维度 | 🛡️ 纯本地离线模式 (Local-First) | ☁️ 账号云端托管模式 (Cloud Mode) |
| :--- | :--- | :--- |
| **账号与登录门槛** | ⭐️ **免注册 / 免登录**，点击即刻进入工作台 | 需输入账号密码登录 / 自主注册 |
| **数据存储位置** | **100% 存储于用户当前浏览器 LocalStorage** | 服务端 **AES-256-GCM 独立密钥密文加密** |
| **云端留存风险** | 🟢 **服务端 0 留存、0 数据库记录** | 私有化部署保障，数据库严密加密隔离 |
| **客户端配置获取方式** | **一键生成并本地下载 5 大客户端配置文件** | 复制终身固定自适应直链 (`/api/sub?token=...`) |
| **跨设备自动同步** | 离线手动导出 JSON 备份 / 导入 | 登录账号即可**全设备秒级自动漫游同步** |
| **模式平滑迁移** | 随时可点击「☁️ 注册并同步至云端」一秒升级 | 随时可切换回本地并「🗑️ 一键物理抹除云端记录」 |

---

## 📊 SubHub vs Sub-Store 深度对比

| 功能维度 | 🚀 **SubHub (本项目)** | 📦 **Sub-Store** | 优势说明 |
| :--- | :--- | :--- | :--- |
| **运行架构与性能** | 🦀 **纯 Rust 原生单二进制**<br>常驻内存仅 ~5MB，微秒级延迟 | 依赖 Node.js 运行环境<br>内存占用 ~60MB+ | SubHub 在小内存 VPS 上运行更加极致轻巧 |
| **上手门槛与定位** | ⭐️⭐️⭐️⭐️⭐️ **零门槛开箱即用**<br>现代化暗黑 Web GUI，全图形化配置 | ⭐️⭐️⭐️ 偏极客<br>需学习专有算子语法与脚本编程 | SubHub 无论是小白还是资深玩家均可 1 分钟上手 |
| **全局多源流量看板** | ✅ **原生聚合大屏**<br>实时汇聚所有上游 `Subscription-Userinfo`，汇总总配额、已用量、最早到期日 | ❌ **无全局多源看板**<br>仅能单独展示单订阅信息 | SubHub 实时掌握所有资产的流量与续费状态 |
| **分流与 GeoSite 体系** | ✅ **11 万+ 原生内置 GeoSite:cn**<br>五层金字塔专线 + TUN 防环路死锁 | ⚠️ 需手动编写复杂分流规则文件 | 国内外生态彻底分流，永不卡顿 |
| **优选候选池深度定制** | ✅ **全维度定制工作台**<br>逐节点打勾排除 + 港日新美圈定 + 关键词过滤 | ⚠️ 需手动编写复杂正则算子 | 自由控制参与测速与故障转移的节点池 |
| **惰性测速 (Lazy Test)** | ✅ **全面启用 `lazy: true`**<br>彻底消除跨组重复测速拥塞 | ⚠️ 视客户端与配置而定 | 客户端一键测速响应提升数倍 |
| **通用智能客户端自适应** | ✅ **单一直链 (`/api/sub`)**<br>自动嗅探 User-Agent 智能下发对应格式 | ❌ 需在 URL 显式指定参数<br>`?target=clash` / `?target=sing-box` | 无论什么客户端，只需复制一个通用直链即可 |
| **多用户权限与隐私隔离** | ✅ **企业级 RBAC 多租户**<br>管理员**零知识隐私**（不可窥视普通用户节点） | ❌ 默认单用户模式<br>无细粒度多租户隔离与账号管理 | 适合多人/团队/家庭私有化共用部署 |

---

## 📱 全平台客户端接入指南

| 客户端类型 | 支持平台 | 推荐获取直链方式 | 特性说明 |
| :--- | :--- | :--- | :--- |
| **Clash Verge Rev / Mihomo Party** | macOS / Windows / Linux | 复制自适应直链 (`/api/sub?token=...`) | 完美支持场景分流、自动优选、DoH 解析、TUN 防环路 |
| **Clash Mi / Clash Nyanpasu** | iOS / Android / macOS / Windows | 复制自适应直链 (`/api/sub?token=...`) | 原生 YAML 配置解析，11 万+ 国内生态极速直连 |
| **Sing-Box** | 全平台 (iOS / Android / PC) | `/api/sing-box.json` 或自适应直链 | 自动生成 Outbounds 节点池与分流模板 |
| **Surge** | iOS / macOS | `/api/surge.list` 或自适应直链 | 自动导出标准 Surge Proxy List |
| **Shadowrocket / Quantumult X** | iOS | `/api/base64` 或自适应直链 | 智能识别并下发 Base64 统一协议流 |

---

## 💾 备份与灾难恢复

- **本机自动归档**：开启自动备份后，调度器会在数据目录 `backups/` 写入归档；**首次启用或 `lastBackupTime` 为空时，会在下一次调度周期立即生成第一份基线备份**（用于误删回滚，不替代异机灾备）。
- **异机快照**：管理员可在面板导出全站快照，或使用 [`scripts/export-snapshot.sh`](scripts/export-snapshot.sh) / [`docs/backup-recovery.md`](docs/backup-recovery.md) 中的流程将 JSON 校验后同步到加密对象存储。
- **API 兼容与别名**：历史路由说明见 [`docs/api-compatibility.md`](docs/api-compatibility.md)。

---

## 📄 开源许可证

本项目基于 [MIT License](LICENSE) 协议开源。欢迎 Star ⭐️ 与提交 PR 贡献代码！

