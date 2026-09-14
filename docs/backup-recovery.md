# 异机备份与恢复演练

应用内自动归档位于数据卷的 `backups/`，适合误操作回滚，但磁盘、主机或 volume 损坏时会与原数据一起丢失。灾难恢复必须把经过加密的当前格式全站快照发送到另一台主机或独立对象存储。

## 导出与完整性校验

在仅管理员可读的环境变量中提供密码，不要把密码放入命令参数或 shell 历史：

```bash
umask 077
export SUBHUB_BACKUP_ADMIN_PASSWORD='replace-with-admin-password'
export SUBHUB_URL='http://127.0.0.1:3000'
./scripts/export-snapshot.sh /var/backups/subhub/subhub-$(date -u +%Y%m%dT%H%M%SZ).json
```

脚本通过登录 Cookie 调用当前 API，拒绝覆盖已有文件，校验 `schemaVersion=1`、用户数和配置对象，并在旁边生成 `.sha256`。快照包含密码哈希、完整订阅 Token、上游地址和节点凭据，离开本机前必须加密。

推荐保留策略：每 6 至 24 小时一份；保留 7 份日备、4 份周备和 6 份月备。实际频率应按可接受数据丢失时间调整。

## 加密异机保存

restic 仓库自带加密和完整性校验：

```bash
restic -r s3:s3.example.com/subhub backup /var/backups/subhub
restic -r s3:s3.example.com/subhub forget --keep-daily 7 --keep-weekly 4 --keep-monthly 6 --prune
restic -r s3:s3.example.com/subhub check
```

使用 rclone 时必须使用已配置密码的 `crypt` remote，不能直接上传到普通 remote：

```bash
rclone copy /var/backups/subhub encrypted-subhub:backups --checksum
rclone check /var/backups/subhub encrypted-subhub:backups --download
```

restic 密码或 rclone crypt 密钥必须保存在与备份仓库不同的受控密钥系统中。没有密钥的加密备份无法恢复。

## 空目录恢复演练

至少每月在隔离端口和全新空数据目录执行一次：

1. 从异机仓库恢复 `.json` 和 `.sha256`，先用 `sha256sum -c` 或 `shasum -a 256 -c` 校验。
2. 用临时强密码启动 SubHub，确认 `/readyz` 返回 200。
3. 设置 `SUBHUB_URL` 和临时管理员密码，运行 `./scripts/restore-snapshot.sh SNAPSHOT.json`。
4. 使用快照中的原管理员密码重新登录，读取配置并生成 Clash 与 Sing-Box 订阅。
5. 检查 `/api/admin/audit-log` 中存在成功的 `backup.restore_upload` 事件。
6. 销毁演练实例、Cookie 和解密后的临时快照。

恢复接口是全量替换且只接受当前完整 schema，不会迁移或补齐任何旧数据。
