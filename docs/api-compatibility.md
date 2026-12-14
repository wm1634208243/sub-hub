# API 路由兼容说明

SubHub 保留历史别名路由以便旧客户端与书签继续工作。推荐使用下列 canonical 路径；别名路径行为一致，但可能在未来大版本中逐步标记弃用。

## 认证

| Canonical | 别名 |
| --- | --- |
| `/api/login` | `/api/auth/login` |
| `/api/register` | `/api/auth/register` |
| `/api/me` | `/api/auth/me` |
| `/api/logout` | `/api/auth/logout` |
| `/api/change-password` | `/api/auth/change-password` |

## 订阅格式

| Canonical | 别名示例 |
| --- | --- |
| `/api/sub` | `/api/subscription`, `/api/clash.yaml`, `/api/sing-box.json`, `/api/surge.conf` 等 |

## 转换与规则脚本

| Canonical | 别名 |
| --- | --- |
| `/api/convert` | `/api/subconverter` |
| `/api/rules.js` | `/api/js`, `/api/rules` |

## 命中统计

管理员可调用 `GET /api/admin/alias-usage` 查看自进程启动以来的别名命中计数（内存统计，重启后清零），用于评估弃用时间线。

## 配置 revision

云端配置保存支持多设备乐观锁：仅当请求 JSON **显式包含** `revision` 字段，和/或带有 `X-Config-Revision` 请求头时，才会与服务器当前 revision 比对并可能返回 409。旧面板或 API 客户端若保存时**不带** `revision` 字段，行为与升级前一致（仍可保存；服务器仍会递增 revision）。历史配置文件无 revision 字段时按 `0` 加载。