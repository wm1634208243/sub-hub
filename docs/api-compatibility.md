# API 兼容与别名策略

SubHub 将格式专用订阅 URL 视为稳定客户端接口。下表中的 canonical 路径是文档和新集成应使用的地址；alias 为兼容已部署客户端继续保留。

| canonical 路径 | alias |
| --- | --- |
| `/api/login` | `/api/auth/login` |
| `/api/register` | `/api/auth/register` |
| `/api/me` | `/api/auth/me` |
| `/api/logout` | `/api/auth/logout` |
| `/api/change-password` | `/api/auth/change-password` |
| `/api/sub` | `/api/subscription` |
| `/api/sing-box.json` | `/api/singbox`、`/api/sb.json` |
| `/api/surge.list` | `/api/surge` |
| `/api/base64` | `/api/sub.txt`、`/api/nodes.txt` |
| `/api/convert` | `/api/subconverter` |
| `/api/rules.js` | `/api/js`、`/api/rules` |
| `/api/system/version` | `/api/system/versions` |

`/api/clash.yaml`、`/api/sing-box.json`、`/api/surge.list`、`/api/base64` 和 `/api/rules.js` 属于稳定的格式专用客户端 URL；`/api/sub` 是通过 `target` 参数或 User-Agent 协商格式的通用入口。

别名命中按进程生命周期在内存中累计，管理员可通过 `GET /api/admin/alias-usage` 查询。日志与计数只记录不含查询串的路径，绝不记录 `token` 值；服务重启后计数归零。

当前没有别名处于弃用状态。未来只有在有命中观测依据、发布说明和至少一个明确版本周期后，才会发送 `Deprecation`/`Sunset` 响应头并考虑移除；在此之前 alias 的响应契约必须与 canonical 路径一致。
