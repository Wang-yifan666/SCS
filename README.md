# SCS — Student Course System

SCS（Student Course System，学生课程系统）是数据库课程设计的作品。
包含学生、教师、管理员、辅导员四类角色。后端采用 Rust，Web 客户端采用 SvelteKit。

## 仓库结构

```text
.
├── backend/          # Rust + Axum 后端
├── web/              # SvelteKit + TypeScript Web 客户端
├── database/         # 数据库设计交付与协作约定
├── docs/             # 接口契约与项目文档
├── .env.example
├── .editorconfig
├── .gitattributes
├── .gitignore
└── README.md
```
## 本地启动

后端启动前，将根目录的 `.env.example` 复制为 `.env`，填写非 root 的
`DATABASE_URL` 和随机生成的 `JWT_SECRET`。详见 [认证与审核接口](docs/Phase2-auth.md)。
正式 SQL 交付前，MySQL 审核写入会返回 503，测试使用内存 Repository。

```powershell
cd backend
cargo run
```

验证：

```powershell
curl http://127.0.0.1:8080/api/v1/health
```

Web：

```powershell
cd web
pnpm install
pnpm dev
```

浏览器访问 `http://127.0.0.1:5173`。开发服务器已将 `/api` 代理到 `http://127.0.0.1:8080`。

## 关键约定

- API 前缀：`/api/v1`
- 响应格式：`{ "code": "...", "message": "...", "data": ... }`
- 数据字段命名：`snake_case`
- 文档与接口契约见 [docs/README.md](docs/README.md)
- 数据库协作约定见 [database/README.md](database/README.md)
- 数据库实际结构以 `backend/migrations/` 为准（数据库组员提供脚本后接入）
