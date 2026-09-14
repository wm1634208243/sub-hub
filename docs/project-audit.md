# SubHub 项目工程审计报告

> 本文主体记录修复前的审计基线，不代表当前工作区状态。FIX-001 至 FIX-017 已于 2026-09-04 实施；逐项结果和当前验证边界见 [审计修复 Backlog](project-audit-backlog.md#实施状态2026-09-04)。

## 0. 修复后结论

审计列出的 17 项已全部落实：发布门禁恢复，前端改为静态可复现构建并拆成七个业务模板模块，API/浏览器/真实客户端/恢复演练进入自动测试，登录限流、健康退出、管理员审计、目录权限、旧数据拒绝、安装脚本、API 别名和首次备份策略均已闭环。

当前目标仍是“单服务器、单进程、多账号、多设备”的自托管服务，每个账号使用独立服务器 JSON 配置；不读取、迁移或兼容旧数据格式。需要多实例共享写入或高可用时，应另行设计数据库与集中式会话，不属于本轮修复范围。

## 1. 审计结论

SubHub 当前已经形成了可用的“单服务器、单进程、多账号、多设备”产品闭环：账号数据和每个账号的配置保存在服务器端，多个设备登录同一账号后读取同一份配置，写入通过 `revision` 做乐观并发控制；访客模式则明确只使用浏览器 `localStorage`。多租户隔离、订阅聚合、格式转换、规则生成、账号管理、备份恢复等核心路径在本次黑盒验证中均能工作。

它还不能算工程上完全收口的生产版本。当前最直接的阻断项是：仓库声明的 Rust 1.88 发布质量门禁会因 66 个 Clippy 错误失败。其余主要风险集中在前端构建与测试缺口、关闭注册时的登录页逻辑、一个没有 UI 入口的云端配置清理功能、账号级锁定可被用于拒绝服务，以及缺少健康检查、完整管理审计和异机备份集成。

本次共记录：

| 级别 | 数量 | 含义 |
| --- | ---: | --- |
| P0 | 0 | 未发现会立即造成全站数据破坏或认证绕过的问题 |
| P1 | 1 | 当前发布质量门禁被阻断，应先修复 |
| P2 | 7 | 影响功能闭环、安全性、可运维性或持续交付 |
| P3 | 9 | 维护性、文档一致性、体验和清理事项 |

结论不是“需要改成数据库才能使用”。在个人、家庭或小团队的单实例部署目标下，当前每用户 JSON 方案是成立的；只有需要多进程、多副本、高可用或大量租户时，数据库和集中式会话才成为必要条件。

## 2. 审计基线

| 项目 | 值 |
| --- | --- |
| 审计时间 | 2026-09-04（Asia/Shanghai） |
| 分支 | `main` |
| HEAD | `4f6f2c5b698affead98cf0fb4d56dfe90206b5b6`（`v2.5.7`） |
| 审计对象 | 当前工作区，包括所有未提交修改和未跟踪的 `public/vendor/`、`src/storage.rs` |
| 对比方式 | 不把审计结论建立在与 `v2.5.7` 的差异比较上 |
| `src/` + `public/` 指纹 | `b93ecec863afa91db8deb042d72cf08e5fe6c35802c28f5e44e54dc80c5dfda5` |
| 规模 | 22 个 Rust 文件约 15,641 行；`public/index.html` 8,574 行；服务端注册 59 个 API 路径 |

工作区在审计开始前已经存在大量业务修改。本报告没有还原、覆盖或清理这些修改。上述指纹用于在后续修复前确认审计对象是否发生变化。

## 3. 目标形态与边界

本报告按以下目标判断“完成、未完善、缺失”：

```text
多个浏览器 / 多台设备
          |
     HTTPS 反向代理
          |
   单个 SubHub 服务进程
          |
 users.json + 每用户 config/log JSON + 全站备份
```

目标是面向个人、家庭和小团队的自托管订阅中台，而不是分布式 SaaS。以下能力属于明确边界，不计为当前缺陷：

- 不支持多个 SubHub 实例共享同一数据目录，也不支持水平扩容。
- 登录会话只在进程内存中，服务重启后重新登录。
- 多设备共享服务器配置并检测覆盖冲突，但不做真正的离线编辑自动合并。
- 不兼容、不迁移、不补齐旧数据；只接受当前完整 `schemaVersion`。
- SubHub 自身只提供 HTTP，公网 TLS 由反向代理负责。

若产品目标改为高可用、多实例或大规模租户，才应把用户、配置、会话和日志迁移到数据库/集中式缓存。现在直接引入数据库会增加部署和恢复复杂度，却不能自动解决前端、CI、审计日志和备份位置等现有问题。

## 4. 功能完成度

状态定义：`已完成` 表示代码、界面和本次验证形成闭环；`未完善` 表示主路径可用但有明确缺口；`缺失` 表示目标形态需要但项目尚未提供。

| 模块 | 状态 | 当前能力 | 主要缺口 |
| --- | --- | --- | --- |
| 账号与权限 | 已完成 | 管理员/普通用户、可控注册、登录退出、改密、管理员重置密码、角色与禁用状态、禁用后会话失效 | 账号级失败锁定策略有拒绝服务风险，见 AUD-006 |
| 多租户存储 | 已完成 | `users.json` 保存账号；每用户独立配置和访问日志；用户名经过路径安全校验 | 手工运行时目录权限依赖系统 `umask`，见 AUD-010 |
| 多用户并发写 | 已完成 | 全局数据锁、每用户配置锁、原子写、目录同步、事务恢复；不同用户写不同文件 | 限定为单服务进程，符合当前目标 |
| 多设备访问 | 已完成 | 同一账号最多 20 个内存会话；设备读取服务器配置；保存使用 `revision`，旧版本返回 `409` | 无推送更新和离线自动合并，这是已声明边界 |
| 访客本地模式 | 已完成 | 配置保存到当前浏览器 `localStorage`；编译/预览临时发送服务端但不作为账号配置落盘 | 清站点数据会丢失且不跨设备，符合界面定义 |
| 上游订阅与协议 | 已完成 | HTTP(S)、直接节点、Base64、Clash YAML、Sing-Box 输入；VLESS、VMess、Trojan、SS、Hysteria2、TUIC | 协议生态持续变化，需要自动化客户端兼容验证 |
| 聚合与分发 | 已完成 | 并发拉取、缓存、流量信息、重命名、去重、筛选；Token、到期时间、UA 自动格式 | 公开别名缺少生命周期治理，见 AUD-015 |
| 格式转换 | 已完成 | Clash/Mihomo、Clash proxies、Sing-Box、Surge、Loon、Quantumult X、Raw、Base64 | 客户端内核验证没有进入 CI，见 AUD-002 |
| 规则与脚本 | 已完成 | 图形规则配置、JS 编辑/预览、规则直链、临时编译与下载 | 前端代码集中在单文件，见 AUD-003 |
| 节点工具 | 已完成 | 订阅测试、节点查看、重命名预览、健康/延迟检测、自动优选范围 | 没有端到端回归测试 |
| 管理员用户管理 | 已完成 | 列表、创建、删除、角色、禁用、密码重置、配置重置 | 管理操作没有完整审计轨迹，见 AUD-008 |
| 备份与恢复 | 未完善 | 全站快照导出/导入、服务器归档、定时备份、批量删除、事务恢复、64 MiB 限制 | 应用内备份与原数据同卷；首次启动立即备份未说明，见 AUD-009/AUD-016 |
| 访问日志 | 未完善 | 每用户独立日志、格式校验、最多 100 条、清空入口 | 管理操作覆盖不足，持久化失败只写服务日志，见 AUD-008 |
| Web UI | 未完善 | 7 个主导航页；320–1440px 无菜单裁切或横向溢出 | 关闭注册页面逻辑、表单可访问性和无入口功能，见 AUD-004/AUD-005/AUD-011 |
| 安全边界 | 未完善 | HttpOnly/SameSite Cookie、HTTPS 感知 Secure、请求限制、SSRF/重定向/DNS 校验、密码哈希、安全响应头 | CSP 仍允许 `unsafe-inline`/`unsafe-eval`；账号锁定策略需调整 |
| 部署 | 未完善 | Rust 单二进制、Dockerfile、Compose、systemd 安装/更新回滚 | Docker 未纳入 CI；安装脚本支持范围表述不一致 |
| 测试与发布 | 未完善 | 62 个 Rust 测试、格式检查、锁定依赖构建、发布矩阵 | Clippy 门禁失败；普通提交/PR、浏览器、API、容器、客户端验证未自动化 |
| 运行健康与监控 | 缺失 | 有 tracing 请求日志 | 无健康/就绪接口、优雅退出、指标或结构化管理事件 |

## 5. 主要问题

### AUD-001 · P1 · Rust 1.88 发布质量门禁必然失败

发布工作流明确使用 Rust 1.88.0 并执行 `cargo clippy --locked --all-targets -- -D warnings`（[release.yml](../.github/workflows/release.yml#L20)）。本次用同一工具链执行，测试为 62/62 通过，但 Clippy 最终报告测试目标 66 个错误、普通二进制目标 63 个错误。绝大多数是 Rust 1.88 下的 `uninlined_format_args`，另有 [SubscriptionFetcher::new](../src/engine/fetcher.rs#L40) 的 `new_without_default`。

影响：任何 tag 发布都会在 `quality` 作业失败，后续四个平台的构建和 Release 上传不会开始。源代码能编译不代表当前发布流水线可用。

### AUD-002 · P2 · 自动化质量覆盖与真实产品面不匹配

当前工作流只在 `v*` tag 和手工触发时运行（[release.yml](../.github/workflows/release.yml#L3)），普通分支推送和 Pull Request 没有质量门禁。仓库没有 API 集成测试目录、前端测试框架或浏览器测试；Docker 构建、安装脚本实装和客户端内核验证也未进入 CI。

[Mihomo 测试](../src/engine/aggregator.rs#L1609) 仅当机器上恰好存在 `/tmp/mihomo` 时才执行，否则静默跳过。它不会在当前 GitHub Actions 环境自动运行。这使得“Rust 单元测试通过”无法证明路由、Cookie、权限、并发保存、页面和真实客户端配置仍然可用。

### AUD-003 · P2 · 前端生产构建、安全策略和可维护性没有收口

整个界面、模板和业务状态集中在 8,574 行的 [public/index.html](../public/index.html)，没有包清单、锁文件、类型检查或组件测试。Vue、CodeMirror 和 Tailwind 已改为本地 vendor，不依赖 CDN 网络，这是优点；但 [Tailwind browser runtime](../public/index.html#L9) 仍在浏览器内动态编译样式，并在每次加载时输出“不应在生产使用”的警告。

当前 CSP 同时允许脚本 `unsafe-inline` 和 `unsafe-eval`（[security.rs](../src/security.rs#L283)）。这不是已发现的 XSS，但显著削弱了 CSP 原本应提供的防护。Vendor 资源也不在 Cargo 审计范围内，且没有 JavaScript 依赖清单供自动审计和更新。

### AUD-004 · P2 · 关闭公开注册时登录页仍引导注册

[登录标签](../public/index.html#L148) 使用 `v-if="systemSettings.allowRegistration"`，但紧随其后的“注册新账号”按钮没有条件。使用默认 `SUBHUB_ALLOW_REGISTRATION=false` 实测：接口返回 `allowRegistration: false`，页面只显示“注册新账号”，点击后能打开注册表单，提交时才由服务器拒绝。

影响：默认部署的首屏信息与服务端策略相反，属于明确的用户流程断点。

### AUD-005 · P2 · 云端配置清理功能已实现但没有可达入口

服务端提供 `DELETE /api/config/purge`（[main.rs](../src/main.rs#L355)），前端也实现了带修订号的 [purgeCloudData](../public/index.html#L7308)，但模板没有调用它；`purgingCloud` 只被这段不可达逻辑使用。[subscriptionUrl/copyUrl](../public/index.html#L6434) 还重复了已有的 `rulesJsUrl/copyRulesJsUrl`，同样没有调用点。

这部分既不是完整功能，也不能直接全部认定为废代码。应先决定“账号自行重置云端配置”是否属于产品能力：保留就补入口、状态和端到端测试；不保留就同时删除 API 与前端链路。

### AUD-006 · P2 · 账号级登录锁可被用于锁死已知账号

登录失败同时记录 IP 键和用户名键；同一用户名 15 分钟内失败 5 次后会锁定 15 分钟（[auth_handlers.rs](../src/api/auth_handlers.rs#L751)）。攻击者只要知道用户名，就能在自己的 IP 上触发用户名全局锁，导致合法用户从其他 IP 也无法登录。

当前 IP 级限流可以控制单源爆破，但用户名全局锁把安全控制变成了低成本可用性攻击面。调整时需要同时保留对分布式撞库的约束，不能简单删除所有账号维度限制。

### AUD-007 · P2 · 缺少容器和服务运维所需的健康闭环

59 个路由中没有 `/healthz` 或 `/readyz`；Compose 没有 `healthcheck`；服务直接等待 `axum::serve`，没有 SIGTERM/SIGINT 优雅退出流程（[main.rs](../src/main.rs#L483)）。目前只能用端口是否可连接或日志文本判断状态，也无法区分“进程活着”和“数据目录可读写、后台任务可工作”。

对单实例 JSON 存储而言，这不会自动造成数据损坏，因为写入已使用原子替换和恢复标记，但会让容器更新、反向代理摘流和故障诊断缺少可靠信号。

### AUD-008 · P2 · 访问日志不是完整的管理审计日志

当前每用户访问日志最多保留 100 条（[config_handlers.rs](../src/api/config_handlers.rs#L1458)），写入失败只记录服务端 error 后返回（[config_handlers.rs](../src/api/config_handlers.rs#L1558)）。调用点主要覆盖登录、配置/Token 修改和订阅访问；创建/删除用户、角色变更、禁用、密码重置、备份恢复/删除等管理员操作没有形成完整、独立的审计轨迹。

这对个人使用影响较小，但对于“小团队多账号”目标，发生误操作或账号事件后无法回答谁在何时修改了什么。

### AUD-009 · P3 · 应用内备份不能覆盖主存储故障

备份归档与 `users.json`、用户配置位于同一个 `config/` 卷。[README](../README.md#L142) 已正确说明这一边界，因此它不是实现错误；但目标系统若要具备可恢复性，还缺少可验证的异机/对象存储导出流程、保留策略和恢复演练。

### AUD-010 · P3 · 手工运行的数据目录权限依赖外部 umask

原子写生成的敏感 JSON 文件为 `0600`（[storage.rs](../src/storage.rs#L329)），实测也符合；但程序通过普通 `create_dir_all` 创建数据根目录和子目录，实测为 `0755`。原生安装脚本会额外收紧 `/opt/subhub/config`，Docker 也有独立用户隔离；直接 `cargo run --config-dir ...` 时，本机其他用户可能枚举目录、用户名文件名和备份文件名。

### AUD-011 · P3 · 表单视觉标签未与输入控件建立程序关系

登录和注册表单的 `<label>` 没有 `for`，输入也没有对应 `id`（[index.html](../public/index.html#L167)）。Playwright 使用“用户名”标签定位输入失败，只能退回 placeholder。类似模式在其他表单中也存在。

影响：屏幕阅读器、语音控制、自动化测试和点击标签聚焦的行为不可靠。

### AUD-012 · P3 · “拒绝所有旧格式”的文档表述比实现更严格

启动时确实会拒绝无版本 `users.json`、错误 `schemaVersion`、缺失用户配置、孤立 `configs/*.json` 和旧 `access_logs.json`。但已知旧路径 `user_<username>.json` 被明确忽略而不是拒绝，单元测试名称也是 `test_legacy_user_file_is_ignored`（[config_handlers.rs](../src/api/config_handlers.rs#L2261)）。实测在当前完整数据旁加入 `user_admin.json` 后服务仍能启动。

这不构成旧数据兼容，因为程序没有读取或迁移该文件；但与 README 中“发现旧格式会拒绝启动”的绝对表述不一致。按“不做任何旧数据兼容”的要求，应选择拒绝已知旧文件并提示外部处理，或把文档改为“旧文件不会被读取”，不能保持两种语义。

### AUD-013 · P3 · 已确认的无用或废弃代码/资源

| 对象 | 证据 | 判定 |
| --- | --- | --- |
| `sha2` 直接依赖 | `cargo-machete 0.9.2` 报告未使用；源码无引用 | 可删除 |
| `format_bytes_human` | [aggregator.rs](../src/engine/aggregator.rs#L1301) 只有定义并显式 `allow(dead_code)` | 可删除 |
| `subscriptionUrl` / `copyUrl` | 只定义和从 setup 返回，无模板调用；与规则 JS 链接重复 | 可删除 |
| `subhub_storage_mode` | 前端只写不读 | 可删除，保留 `subhub_is_guest` 即可 |
| `rule_hub_token` / `rule_hub_user` 清理 | [index.html](../public/index.html#L5857) 只负责删除旧键 | 与“不做旧数据兼容”要求不一致，可删除 |
| `MAGENTA` / `APP_NAME` | ShellCheck 报告未使用 | 可删除 |
| `get_public_ip` / `detect_deploy_mode` | `install.sh` 中只有定义，没有调用 | 可删除 |
| 5 张 `docs/images/preview-*.png` | 均被 Git 跟踪，但 README、页面和其他文档无引用 | 待确认后删除或重新接入文档 |
| `src/bin/` | 当前为空且 Git 不跟踪空目录 | 本地目录，可忽略 |

`purgeCloudData/purgingCloud` 没列为“可直接删除”，因为它对应真实 API 和可能需要补齐的产品能力。公开 API 别名也不能仅凭仓库内部无调用判定为废代码，外部客户端可能正在使用。

### AUD-014 · P3 · Linux 安装脚本支持范围和静态质量仍有小缺口

脚本头部称适用于 Alpine，但原生安装要求 `systemctl`，标准 Alpine/OpenRC 环境会在 [install.sh](../install.sh#L219) 被要求改用 Docker。应把描述改成“支持 systemd 发行版，Alpine 使用 Docker”，或实现 OpenRC。

`bash -n` 通过；ShellCheck 0.11.0 另报 2 个未使用变量、3 个 `read` 缺少 `-r` 和 1 个外部文件提示。它们不是当前安装阻断项，但说明安装脚本尚未纳入静态门禁。

### AUD-015 · P3 · API 别名没有弃用与观测策略

认证、订阅、规则、版本和转换均保留多个别名，例如 `/api/login` 与 `/api/auth/login`、`/api/sub` 与 `/api/subscription`、`/api/rules.js` 与 `/api/js`。这些路径有外部兼容价值，不能作为死代码删除；但仓库没有 API 版本策略、弃用响应头、别名命中统计或移除条件。

在“不做旧数据兼容”的前提下，仍可保留公开 URL 兼容；数据格式兼容和 API 路径兼容应在文档中明确分开。

### AUD-016 · P3 · 首次启动会立即创建自动备份但文档未说明

默认配置开启 24 小时自动备份且 `lastBackupTime=None`（[backup.rs](../src/backup.rs#L296)）。Tokio interval 首次 tick 立即发生，调度器把 `None` 判定为应执行（[backup.rs](../src/backup.rs#L891)），所以新数据目录启动后会立刻产生一份自动归档。本次两个全新实例都复现了该行为。

行为本身合理，但会占用备份保留槽，并可能让用户误以为已有独立灾备。应明确记录或把首次执行策略做成显式配置。

### AUD-017 · P3 · 未登录首屏产生可避免的控制台 401 噪声

页面挂载时调用受保护的 `/api/me` 探测会话（[index.html](../public/index.html#L8344)）。无会话时 401 是正确 HTTP 语义，但 Chromium 会把它记录为资源加载错误；六个新浏览器上下文均出现同一条控制台 error。它不影响功能，但会污染前端错误监控并掩盖真实失败。

## 6. 动态验证结果

所有写入型测试都在 `/tmp/subhub-audit.LKNCjN` 的隔离数据目录和 `127.0.0.1:31876/31878` 上执行，测试服务已停止；未修改仓库业务文件，也未操作原有 `31875` 演示服务。

| 验证项 | 结果 |
| --- | --- |
| Rust 1.88.0 `cargo fmt --all -- --check` | 通过 |
| Rust 1.88.0 `cargo test --locked --all-targets` | 通过，62 passed / 0 failed |
| Rust 1.88.0 `cargo build --release --locked` | 通过 |
| Rust 1.88.0 `cargo clippy --locked --all-targets -- -D warnings` | 失败，最终 66 errors，见 AUD-001 |
| `cargo-audit 0.22.2` | 扫描 Cargo.lock 247 个依赖和 1,239 条 advisory，未发现已知漏洞 |
| `cargo-machete 0.9.2` | 发现未使用直接依赖 `sha2` |
| `bash -n install.sh` | 通过 |
| ShellCheck 0.11.0 | 无 error；有 2 warning、4 info |
| `docker-compose.yml` | YAML 语法通过；本机无 Docker，未做 Compose 语义和容器运行验证 |
| 内联 JavaScript 语法 | 2 个内联脚本均可解析 |
| 未知 API | JSON 404 且 API 响应带 `no-store` |
| Cookie | HttpOnly、SameSite=Strict；模拟 HTTPS 代理头时带 Secure |
| 租户隔离 | admin 与 alice Token 不同；普通用户访问管理员接口为 403 |
| 多设备写冲突 | 两会话读取同一 revision；A 保存成功，B 用旧 revision 保存返回 409 和 currentRevision |
| 每用户文件 | `configs/admin.json`、`configs/alice.json` 与对应访问日志独立存在，敏感 JSON 为 `0600` |
| 单实例锁 | 第二进程使用同一数据目录立即退出并报告目录已占用 |
| 正常请求体上限 | `/api/preview` 发送 5 MiB 返回 413 |
| 恢复请求体上限 | `/api/admin/backup/restore` 接受 5 MiB 到 JSON 解析层并返回 400，证明 64 MiB 覆盖生效 |
| 快照恢复 | 完整快照导出/恢复成功；快照外 Bob 被删除；无版本/旧版本快照返回 400 |
| 旧用户文档 | 根 `users.json=[]` 的真实启动被拒绝 |
| 禁用用户 | 禁用后现有会话立即失效，重新启用后可再次登录 |
| 通用转换 | Clash、Clash proxies、Sing-Box、Surge、Loon、Quantumult X、Raw、Base64 共 8 个目标均返回 200 |
| 不兼容协议 | 仅含 VLESS 的 Surge 生成请求返回 422，而不是静默输出损坏配置 |
| Mihomo | 审计时最新 v1.19.30 对生成 YAML 执行 `-t` 成功（[官方 Releases](https://github.com/MetaCubeX/mihomo/releases)） |
| Sing-Box | 审计时最新 v1.14.0 对生成 JSON 执行 `check -c` 成功（[官方 Releases](https://github.com/SagerNet/sing-box/releases)） |
| 顶部菜单与响应式 | 320/380/640/768/1024/1440 六种宽度均无横向溢出、裁切和顶部重叠；7 个导航入口全部可见并可点击 |
| 关闭注册页面 | 实测只显示“注册新账号”标签且能进入注册表单，确认 AUD-004 |

## 7. 尚未验证的风险

- 本机没有 Docker，因此未执行 `docker compose config/build/up`，也未验证只读根文件系统下的完整容器行为。
- 审计环境不是 Linux/systemd，安装、更新失败回滚和卸载只做了语法/静态检查，没有在临时虚拟机实际执行。
- Mihomo 和 Sing-Box 验证了生成文件语法，没有逐个打开 Clash Verge、Surge、Loon、Quantumult X 等 GUI 客户端完成导入和联网。
- 未做高并发压力、长时间运行、磁盘满、突然断电和真实跨设备网络测试。
- 没有进行第三方渗透测试；安全结论仅覆盖源码检查和本次边界行为验证。

## 8. 优先建议

先恢复 Rust 1.88 的 CI 绿灯并让普通提交/PR 也运行质量门禁；随后修复关闭注册页面和云端清理入口的功能断点。第三步把前端改为可构建、可锁定、可测试的静态产物，并收紧 CSP。之后再补健康检查、管理审计、异机备份流程和低风险清理。

每个事项的修改范围和验收条件见 [project-audit-backlog.md](project-audit-backlog.md)。
