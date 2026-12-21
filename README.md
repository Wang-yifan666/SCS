# SCS — Student Course System

SCS（Student Course System，学生课程系统）是面向课程设计的学生课程管理平台，包含学生、教师、管理员、辅导员四类角色。后端采用 Rust（Axum + SQLx），Web 客户端采用 SvelteKit；Android 客户端在接口稳定后再启动。

当前处于 Phase 1.1（后端基础设施）：已完成环境变量配置、SQLx MySQL 连接池、共享 AppState、统一响应与错误处理、tracing 结构化日志、健康检查与就绪检查接口。Web 客户端仍是最小联调页面。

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
- MySQL 8.x（后端运行需要连接 MySQL；表结构和账号由数据库组员提供）

## 本地启动

### 1. 准备环境变量

在仓库根目录复制模板并填写真实值：

```powershell
Copy-Item .env.example .env
```

后端启动时会自动加载仓库根目录的 `.env`；操作系统环境变量优先于 `.env`。`.env` 已被 Git 忽略，不要提交真实数据库密码。

主要配置项：

- `DATABASE_URL`：必填，MySQL 连接串，例如 `mysql://scs_app:change_me@127.0.0.1:3306/scs`
- `BIND_ADDR`：可选，默认 `127.0.0.1:8080`
- `LOG_LEVEL`：可选，默认 `info`，支持 tracing 的 `EnvFilter` 语法

### 2. 启动后端

```powershell
cd backend
cargo run
```

启动行为：

- `DATABASE_URL` 缺失或格式错误、`BIND_ADDR` 无效、端口被占用时，后端启动失败并退出。
- 数据库连接池采用懒连接：只要 `DATABASE_URL` 格式正确，即使 MySQL 暂时不可用，后端也会正常启动，此时由 `/api/v1/ready` 反映数据库状态。
- 连接池默认最多 10 个连接，获取连接超时 2 秒；空闲连接 10 分钟回收，连接最长存活 30 分钟。

### 3. 检查接口

```powershell
curl.exe http://127.0.0.1:8080/api/v1/health
curl.exe -i http://127.0.0.1:8080/api/v1/ready
```

健康检查是存活检查，不访问数据库；成功时返回 HTTP 200：

```json
{
  "code": "OK",
  "message": "Success",
  "data": {
    "status": "ok",
    "service": "scs-backend",
    "version": "0.1.0"
  }
}
```

就绪检查执行 `SELECT 1`。数据库可用时返回 HTTP 200：

```json
{
  "code": "OK",
  "message": "Success",
  "data": {
    "status": "ready",
    "database": "ok"
  }
}
```

数据库不可用时返回 HTTP 503：

```json
{
  "code": "DATABASE_UNAVAILABLE",
  "message": "数据库暂时不可用",
  "data": null
}
```

### 4. 启动 Web

```powershell
cd web
pnpm install
pnpm dev
```

浏览器访问 `http://127.0.0.1:5173`。Web 首页通过 `/api/v1/health` 展示后端状态；开发服务器已将 `/api` 代理到 `http://127.0.0.1:8080`。

## 关键约定

- API 前缀：`/api/v1`
- 响应格式：`{ "code": "...", "message": "...", "data": ... }`
- 数据字段命名：`snake_case`
- 文档与接口契约见 [docs/README.md](docs/README.md)
- 数据库协作约定见 [database/README.md](database/README.md)
- 数据库实际结构以 `backend/migrations/` 为准（数据库组员提供脚本后接入）
