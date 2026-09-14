# SubHub

SubHub 是一个自托管的订阅聚合与转换服务。它提供 Web 管理界面，把多个代理订阅或单节点配置合并后，按客户端类型输出 Clash/Mihomo、Sing-Box、Surge 或 Base64 节点订阅。

项目适合个人、家庭或小团队在一台服务器上运行。账号配置保存在服务器 JSON 文件中，同一账号可以从多台设备登录并读取同一份配置。

## 当前能力

- Rust 单二进制服务，前端静态资源内嵌在程序中
- 管理员和普通用户账号，公开注册默认关闭
- 每个账号独立配置、订阅 Token 和访问日志
- 每用户配置使用严格版本化的 AES-256-GCM JSON 封装落盘
- 多订阅并发拉取、节点解析、重命名、去重和聚合
- Clash/Mihomo、Sing-Box、Surge、Quantumult X 和 Base64 格式转换
- 基于 User-Agent 的订阅格式选择，也可通过 URL 明确指定格式
- 配置修订号冲突检测，避免多设备静默覆盖
- 全站 JSON 快照的导出、归档、恢复和定时备份
- 上游请求大小、超时、重定向和 SSRF 限制

支持解析的节点链接为 VLESS、VMess、Trojan、Shadowsocks、Hysteria 2 和 TUIC。上游也可以是 Base64 节点列表或包含 `proxies` 的 Clash YAML。

协议和客户端生态会持续变化，生成结果仍应在目标客户端中实际验证。项目不承诺所有协议扩展字段、第三方客户端版本或上游私有格式都能无损转换。

## 数据模式

未登录的访客使用浏览器本地模式，配置只保存在当前浏览器的 `localStorage`。编译、预览或测速时，相关输入会临时发送给当前 SubHub 服务处理，但不会作为访客账号配置落盘。清理浏览器站点数据会删除这份本地配置，多设备之间也不会自动同步。

登录账号使用服务器模式：

```text
浏览器 A ─┐
          ├─ HTTPS 反向代理 ─ SubHub ─ config/configs/<username>.json
浏览器 B ─┘
```

设备登录后读取服务器当前版本；保存时必须携带所读取的 `revision`。如果其他设备已经先保存，服务器返回 `409 Conflict`，客户端需要重新加载后再编辑。这是多设备共享和防覆盖，不是离线编辑自动合并。

服务器存储布局如下：

```text
config/
├── users.json                         # 账号、角色和 bcrypt 密码哈希
├── configs/
│   └── <username>.json                # 每个账号一份 AES-GCM 配置封装
├── access_logs/
│   └── <username>.json                # 每个账号一份访问日志
├── admin_audit.json                   # 独立的管理员高风险操作审计
├── backup_settings.json               # 自动备份设置
└── backups/
    └── subhub_backup_*.json           # 全站账号与配置快照
```

写入使用进程内锁、临时文件、文件同步和原子替换。创建/删除用户、密码轮换以及全站恢复带有崩溃恢复标记，服务启动时会按已提交状态恢复。

配置封装密钥由用户名和 `users.json` 中的密码哈希派生。它可以避免配置文件被单独误读时直接暴露订阅内容，但取得整个 `config/` 目录的人仍能派生密钥，因此这不是零知识存储，也不能替代磁盘加密或加密异机备份。

JSON 存储有明确边界：

- 同一个 `config/` 目录带有进程锁；第二个 SubHub 实例会拒绝启动
- 不支持多个副本共享该目录，不支持集群或水平扩容
- 浏览器会话通过 `HttpOnly`、`SameSite=Strict` Cookie 传递，会话记录只保存在服务内存，服务重启后需要重新登录
- 访问日志和配置不是数据库，不提供跨进程事务或离线冲突自动合并
- 快照包含账号密码哈希、订阅地址和节点凭据，应按敏感数据保护

如果将来需要多实例、高可用或大量租户，应把账号、配置、会话和日志迁移到数据库与集中式缓存，而不是继续扩展 JSON 文件方案。

## 数据格式策略

服务只接受当前代码定义的完整 `schemaVersion`，不会读取、迁移、补字段或兼容旧版数据。发现旧格式、缺失用户配置、孤立配置文件或不完整事务时会拒绝启动，避免把未知数据按新格式覆盖。

升级前请导出快照并确认目标版本使用相同存储格式。旧版本产生的数据需要在外部自行转换成当前完整格式后再导入。

## 本地运行

需要 Rust 1.88 或更高版本：

```bash
export SUBHUB_ADMIN_PASSWORD='replace-with-a-strong-password'
cargo run --locked -- --host 127.0.0.1 --port 3000 --config-dir ./config
```

打开 `http://127.0.0.1:3000`，初始账号为 `admin`。密码必须为 12 到 72 个 UTF-8 字节。未设置 `SUBHUB_ADMIN_PASSWORD` 时，首次启动会在终端日志中输出随机管理员密码。

可选环境变量：

| 变量 | 默认值 | 用途 |
| --- | --- | --- |
| `SUBHUB_ADMIN_PASSWORD` | 随机生成 | 仅首次创建数据目录时使用 |
| `SUBHUB_ALLOW_REGISTRATION` | `false` | 设为 `true`、`1` 或 `yes` 时开放注册 |

## Docker

先创建 `.env`：

```dotenv
SUBHUB_ADMIN_PASSWORD=replace-with-a-strong-password
SUBHUB_ALLOW_REGISTRATION=false
SUBHUB_PORT=3000
```

然后启动：

```bash
docker compose up -d --build
```

Compose 默认只把端口发布到宿主机 `127.0.0.1`，数据保存在 `subhub-config` volume。需要从其他主机直接访问时可自行修改端口映射，但公开网络应使用 HTTPS 反向代理。

## Linux 安装脚本

原生安装支持使用 systemd 的 Ubuntu、Debian、Raspbian、CentOS、RHEL、Rocky Linux、AlmaLinux 和 Fedora，CPU 架构为 x86_64/amd64 或 aarch64/arm64。Alpine 没有受维护的 OpenRC 安装流程，只支持上面的 Docker 部署。

在仓库目录运行：

```bash
sudo bash install.sh install
```

脚本优先下载带 SHA-256 校验的发布二进制，失败时从源码构建；服务使用独立的 `subhub` 低权限账号，并默认监听 `127.0.0.1`。安装完成后应配置 Caddy、Nginx 或其他反向代理提供 HTTPS。

常用命令：

```bash
sudo bash install.sh status
sudo bash install.sh logs
sudo bash install.sh restart
sudo bash install.sh update
```

`update` 只替换程序并重启，不执行数据迁移。应先确认版本的 `schemaVersion` 要求。

进程存活检查使用 `GET /healthz`，接流量前的就绪检查使用 `GET /readyz`。systemd 或其他进程管理器应在启动后探测 `/readyz`；SIGTERM/SIGINT 会触发最多 30 秒的优雅退出窗口。

## 反向代理

Caddy 示例：

```caddyfile
sub.example.com {
    reverse_proxy 127.0.0.1:3000
}
```

反向代理的主动健康检查应使用 `http://127.0.0.1:3000/readyz`；`/healthz` 只说明事件循环仍可响应，不代表数据目录可用。

手动启动且允许客户端直连 SubHub 时不要传 `--trust-proxy`，此时限流和日志使用直接连接地址。只有满足以下条件时才应启用：SubHub 只接受受信任反向代理的连接，并且代理会覆盖而不是追加客户端可控的 `X-Forwarded-For`、`X-Real-IP` 等头。错误启用会允许客户端伪造 IP，或使限流失效。仓库提供的 systemd 安装和 Compose 配置只在回环地址发布服务，因此已经启用该参数。

启用 `--trust-proxy` 后，反向代理必须把外部协议写入 `X-Forwarded-Proto`（Caddy 的 `reverse_proxy` 默认会处理），SubHub 才会据此给登录 Cookie 添加 `Secure`。因此公网 HTTPS 部署需要同时满足上一段的代理隔离条件并启用该参数；未启用时，客户端伪造的转发头不会影响 Cookie 属性。

SubHub 本身只提供 HTTP，不申请证书、不监听 443，也不修改主机防火墙或反向代理配置。

## 备份与恢复

管理员可以在界面中下载全站快照，或在服务器上保留定时归档。自动备份默认开启；新数据目录没有 `lastBackupTime`，调度器启动后的首轮检查会立即生成一份本地基线归档，之后按设置的间隔执行。恢复是全量替换：快照外的账号和配置会被删除，除执行恢复且仍具管理员权限的当前会话外，其他会话全部失效。快照上限为 64 MiB，只接受当前完整格式。

建议同时对整个 `config/` 目录做宿主机级备份。应用内归档与原数据位于同一个存储卷，不能替代异机备份。

可复现的加密异机备份、完整性校验和空目录恢复演练流程见 [异机备份与恢复演练](docs/backup-recovery.md)。

管理员高风险操作另行写入 `admin_audit.json`，查询、导出、保留和失败策略见 [管理员审计日志](docs/admin-audit.md)。

公开 API 的 canonical 路径、兼容 alias 和弃用规则见 [API 兼容与别名策略](docs/api-compatibility.md)。

Unix 下程序会把数据根目录及 `configs/`、`access_logs/`、`backups/` 自动收紧为 `0700`，敏感 JSON 文件为 `0600`。启动时若发现目录权限过宽，会记录原权限并自动执行 chmod；容器和安装脚本使用相同策略。

## 安全提示

- 公网部署必须使用 HTTPS，否则登录令牌和订阅 Token 会以明文传输
- 不要把 `config/`、快照或 `.env` 提交到 Git
- 关闭不需要的公开注册，给每个用户使用独立强密码
- 订阅 Token 等同于读取订阅的凭据；泄露后应立即重新生成
- 订阅直链的查询参数可能进入反向代理访问日志；生产环境应关闭该路径的查询字符串记录或对 `token` 参数脱敏
- 上游订阅内容来自外部，生成配置后仍需审查规则和节点

## 验证

```bash
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
npm ci
npm run check:web
npm run test:ui
bash -n install.sh scripts/*.sh tests/*.sh
shellcheck install.sh scripts/*.sh tests/*.sh
bash tests/backup-recovery.sh
```

## License

[MIT](LICENSE)
