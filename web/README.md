# SCS Web

SCS（Student Course System，学生课程系统）的 Web 客户端，使用 SvelteKit、TypeScript 与 Tailwind CSS。

开发与启动说明见仓库根目录 [README.md](../README.md)。

## 常用命令

```powershell
pnpm dev          # 启动开发服务器（http://127.0.0.1:5173）
pnpm check        # 类型检查
pnpm lint         # Prettier + ESLint
pnpm build        # 生产构建
pnpm test:unit    # Vitest 单元测试（--run 表示单次执行）
```

开发服务器通过 Vite proxy 将 `/api` 转发到 `http://127.0.0.1:8080`。
