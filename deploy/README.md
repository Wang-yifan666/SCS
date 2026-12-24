# 本机生产部署

生产环境由四个本机进程组成，全部只监听 `127.0.0.1`：

| 进程 | 端口 | 说明 |
| --- | ---: | --- |
| `backend/target/release/scs-backend.exe` | 8081 | Rust API |
| `node build`（`web/`） | 3001 | SvelteKit 生产构建 |
| `deploy/gateway.mjs` | 3000 | 统一入口：`/api/*` 转发 API，其余转发 Web |
| `cloudflared tunnel run scs` | 出站连接 | 把 `https://guoxiang1124.bond` 转到本机 3000 |

## 构建

```powershell
cd backend
cargo build --release

cd ..\web
pnpm build
```

## 数据库升级

已有数据库需要先补齐视图补丁（需要 MySQL root 或 DBA 账号）：

```powershell
mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test --execute="source database/11_advisees_view.sql"
mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test --execute="source database/12_teacher_current_term.sql"
mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test --execute="source database/13_current_term_view.sql"
```

## 启动与停止

```powershell
pwsh -File deploy/start.ps1
pwsh -File deploy/stop.ps1
```

日志写入 `deploy/logs/`，不会提交到 Git。重启电脑后需要重新执行启动脚本。

## Cloudflare Tunnel

Cloudflare 侧已配置：

- 域名：`guoxiang1124.bond`
- Tunnel：`scs`
- 公网入口：`https://guoxiang1124.bond` → 本机 `http://127.0.0.1:3000`

Tunnel 的登录证书、凭据 JSON 和 `config.yml` 保存在当前用户的
`%USERPROFILE%\.cloudflared\` 下，不能提交到仓库。需要重建时：

```powershell
cloudflared tunnel login
cloudflared tunnel create scs
cloudflared tunnel route dns scs guoxiang1124.bond
```

然后把 `config.yml` 中的 tunnel UUID、凭据路径和 hostname 指向本机 3000 端口。
