# 异机备份与恢复演练

应用内自动归档位于数据卷的 `backups/`，适合误操作回滚，但磁盘、主机或 volume 损坏时会与原数据一起丢失。灾难恢复必须把全站快照发送到另一台主机或独立对象存储。

## 导出与完整性校验

在仅管理员可读的环境变量中提供密码，不要把密码写入命令参数或 shell 历史：

```bash
umask 077
export SUBHUB_BACKUP_ADMIN_PASSWORD='replace-with-admin-password'
export SUBHUB_URL='http://127.0.0.1:3000'
./scripts/export-snapshot.sh /var/backups/subhub/subhub-$(date -u +%Y%m%dT%H%M%SZ).json
```

脚本通过 Bearer Token 调用 `GET /api/admin/backup/export`，拒绝覆盖已有文件，校验 `schemaVersion=1`、用户数和配置对象，并生成 `.sha256`。快照包含密码哈希、订阅 Token、上游地址和节点凭据，离开本机前必须加密。

## 恢复

```bash
export SUBHUB_RESTORE_ADMIN_PASSWORD='admin-password'
export SUBHUB_URL='http://127.0.0.1:3000'
./scripts/restore-snapshot.sh /var/backups/subhub/subhub-20260101T000000Z.json
```

恢复为全量替换；成功后在 `admin_audit.json` 中可看到 `backup.restore_upload` 事件。

## 加密异机保存

推荐使用 restic 或带 `crypt` 的 rclone remote，将导出目录同步到对象存储，并定期 `check` / `forget --prune`。

## 月度演练

1. 校验 `.sha256`。
2. 在隔离环境启动 SubHub，确认 `GET /readyz` 返回 200。
3. 运行 `restore-snapshot.sh`。
4. 用原管理员密码登录并抽查订阅输出。
5. 销毁演练实例与临时明文快照。