# SCS — Student Course System

SCS（Student Course System，学生课程系统）是面向课程设计的学生课程管理平台，包含学生、教师、管理员、辅导员四类角色。后端采用 Rust（Axum + SQLx），Web 客户端采用 SvelteKit；Android 客户端在接口稳定后再启动。

当前处于 Phase 0（项目骨架）：后端提供健康检查接口，Web 提供最小联调页面。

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

`deploy/`、`scripts/`、`android/` 在出现实际内容时再创建，避免空目录。

## 环境要求

- Rust stable（Windows MSVC 工具链）与 Cargo
- Node.js LTS 与 pnpm
- Git
- MySQL 8.x（Phase 1 接入数据库时使用）

## 本地启动

后端：

```powershell
cd backend
cargo run
```

验证：

```powershell
curl.exe http://127.0.0.1:8080/api/v1/health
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
