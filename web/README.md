# SCS Web

SCS（Student Course System，学生课程系统）的 Web 客户端，使用 SvelteKit、TypeScript 与 Tailwind CSS。

开发与启动说明见仓库根目录 [README.md](../README.md)。

## 页面

- `/`：紫色主题登录入口，当前使用 Mock 认证，演示账号显示在登录卡片中
- `/dashboard`：登录后的学生工作台，使用演示数据汇总课程、课表、成绩、学业进度与待办事项
- `/status`：后端健康检查与系统状态页

Mock 认证隔离在 `src/lib/auth/mock-auth.ts`，仅用于界面演示；Mock 会话保存在 `src/lib/auth/mock-session.ts` 中，仅用于让工作台演示在同一标签页内刷新后保持登录状态。未登录访问 `/dashboard` 会回到登录页。反色跟随光标由 `src/lib/components/BlendCursor.svelte` 提供，目前仅在登录页的品牌区域与标题介绍区域启用，且仅在桌面端显示。

## 常用命令

```powershell
pnpm dev          # 启动开发服务器（http://127.0.0.1:5173）
pnpm check        # 类型检查
pnpm lint         # Prettier + ESLint
pnpm build        # 生产构建
pnpm test:unit    # Vitest 单元测试（--run 表示单次执行）
```

开发服务器通过 Vite proxy 将 `/api` 转发到 `http://127.0.0.1:8080`。
