# SCS — Student Course System

SCS（Student Course System，学生课程系统）是数据库课程设计的作品。
包含学生、教师、管理员、辅导员四类角色。后端采用 Rust，Web 客户端采用 SvelteKit。

## 仓库结构

```text
.
├── backend/          # Rust + Axum 后端
├── web/              # SvelteKit + TypeScript Web 客户端
├── database/         # 数据库安装、授权、样例数据与课设查询脚本
├── deploy/           # 本机生产启动脚本、统一网关与部署说明
├── docs/             # 接口契约与项目文档
├── .env.example
├── .editorconfig
├── .gitattributes
├── .gitignore
└── README.md
```
## 本地启动

后端启动前，先按 [database/README.md](database/README.md) 在 MySQL 8 中执行数据库安装、授权和
`init-accounts` 初始密码初始化，再将根目录的 `.env.example` 复制为 `.env`，填写 `scs_app` 的
`DATABASE_URL` 和随机生成的 `JWT_SECRET`。所有账号默认初始密码为 `STGU@uid`，首次登录必须改密；
管理员审核调用 `sp_audit`。人员、权限和课程的管理接口见[管理员接口](docs/Phase3-admin.md)，
专业、行政班、学期、教室、教学班、排课和先修关系见[基础档案与排课](docs/Phase4-scheduling.md)，
学生选课、课表、评价和联系方式见[学生接口](docs/Phase5-student.md)，
教师教学班、名单、成绩和评价见[教师接口](docs/Phase6-teacher.md)，
辅导员班级跟踪和排名见[辅导员接口](docs/Phase7-counselor.md)，
管理员报表和改分日志见[管理员报表](docs/Phase8-admin-reports.md)。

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

生产部署（本机 + Cloudflare Tunnel）见 [deploy/README.md](deploy/README.md)。

前端已经接入真实登录、强制改密与四类角色工作台：样例账号初始密码均为 `STGU@uid`，例如管理员 `A01 / STGU@A01`、学生 `2501 / STGU@2501`。首次登录会进入强制改密页；学生端支持工作台、选课与退课、课程评价和联系方式；教师端支持教学班、学生名单、成绩录入与更正、成绩分布图表和评价统计；辅导员端支持完整班级名单、成绩跟踪、学业预警、排名和奖学金候选；管理员端支持人员与权限、基础数据、排课和报表。前端说明见 [web/README.md](web/README.md)。

## 关键约定

- API 前缀：`/api/v1`
- 响应格式：`{ "code": "...", "message": "...", "data": ... }`
- 数据字段命名：`snake_case`
- 文档与接口契约见 [docs/README.md](docs/README.md)
- 数据库安装、授权和样例数据见 [database/README.md](database/README.md)
- 数据库结构以 `database/` 下的脚本为准；当前未使用 `backend/migrations/`
