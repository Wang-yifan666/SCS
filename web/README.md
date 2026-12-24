# SCS Web

SCS（Student Course System，学生课程系统）的 Web 客户端，使用 SvelteKit、TypeScript 与 Tailwind CSS。

开发与启动说明见仓库根目录 [README.md](../README.md)。

## 页面

- `/`：真实账号登录入口，初始密码规则为 `STGU@<uid>`，例如 `A01 / STGU@A01`、`2501 / STGU@2501`
- `/change-password`：首次登录强制改密页；已登录用户也可以主动修改密码
- `/dashboard`：学生工作台。学籍信息、当前学期、课程成绩、课表和待办均来自真实后端（当前学期无数据时显示空状态）；侧边栏提供选课与退课、课程评价、联系方式入口
- `/student/enroll`：选课与退课。展示当前可选教学班（容量、余量）和选退课时间窗，以及本学期已选课程；可退的课程需未出分且未评价，退课前二次确认
- `/student/evaluations`：课程评价。默认展示当前学期已选课程，可通过学期下拉列表切换历史学期；支持 1–5 星评分和可选评价内容；每门课只能评价一次，提交后不可修改
- `/student/contact`：联系方式。修改手机号和邮箱，留空保存会清空对应字段；保存后同步更新当前登录会话
- `/admin/people`：管理员人员管理页，支持列表/搜索、新建人员、编辑姓名和学生行政班、审核通过/驳回、重置初始密码、停用；新建学生时行政班从后端返回的现有行政班列表中选择。宽屏下页面整体固定，只有人员列表区域独立滚动（表头固定），新建表单保持可见
- `/admin/academics`：管理员基础数据页，维护专业、行政班、教室和课程；学期支持编辑和删除已有学期，页面不再提供新增入口
- `/admin/scheduling`：管理员排课页，维护教学班、排课节次和先修关系；教学班和排课节次默认只显示当前学期，可通过学期下拉列表切换
- `/admin/rights`：管理员权限页，查看权限矩阵并分配管理员对各资源的新增/编辑/删除权限
- `/admin/reports`：管理员报表中心，默认展示当前学期数据（可通过学期下拉列表切换），查看学生选课、课程饱和度、教师工作量、教室占用、评价统计和改分日志，支持按所选学期导出 CSV
- `/teacher`：教师工作台，默认展示当前学期教学班（可通过学期下拉切换），含学生名单（默认按成绩降序，可切换排序字段和升降序、只看不及格）、成绩修改弹窗（支持搜索）、成绩分布图表和评价统计
- `/counselor`：辅导员工作台，默认展示当前学期数据（可通过学期下拉切换），含完整班级名单、学生成绩、班级统计、学业预警、排名和奖学金候选
- `/workspace`：兼容入口，按当前角色跳转到对应工作台

学生端四个页面（`/dashboard`、`/student/enroll`、`/student/evaluations`、`/student/contact`）位于 `src/routes/(student)` 路由组，由 `(student)/+layout.svelte` 统一挂载 `StudentShell`：进入学生端时校验一次会话并读取当前用户，之后在侧边栏入口之间切换只替换内容区，侧边栏、顶部栏和移动端标签导航不会重建。侧边栏以“学生服务”为一级分组，工作台与选课与退课、课程评价、联系方式平级；本周课表、成绩记录、学业进度、待办事项缩进为工作台的子导航，且只在工作台页面展开，进入其他学生服务页时收起。

## 认证与联调

- 登录调用 `POST /api/v1/auth/login`，JWT 与用户信息保存在 `sessionStorage`（`src/lib/auth/session.ts`）。登录失败统一展示“账号或密码错误”，不区分用户不存在、密码错误或输入格式，避免账号枚举。
- 登录响应中的 `must_change_password` 为 true 时跳转到 `/change-password`；学生端由 `(student)` 布局在进入时调用一次 `/users/me` 校验，管理员、教师等页面仍各自校验；收到 401 清除会话并回到登录页，收到 403 `PASSWORD_CHANGE_REQUIRED` 则跳到改密页。学生端内部切换页面不会重复请求 `/users/me`，子页面数据请求需要鉴权时仍会处理 401/403。
- 修改密码调用 `POST /api/v1/auth/change-password`；首次登录/管理员重置后的强制改密页只需填写新密码和确认，不再要求当前密码；完成首次改密后的主动改密仍需当前密码。成功后原令牌继续有效，并按角色跳转：学生 → `/dashboard`，管理员 → `/admin/people`，教师 → `/teacher`，辅导员 → `/counselor`。
- 管理员人员管理调用 `/admin/people`、`/admin/registrations/{uid}/approve|reject` 和 `/admin/people/{uid}/reset-password`。新建账号的初始密码统一为 `STGU@uid`，由后端写入，前端不传密码。
- API 封装位于 `src/lib/api/`，角色/状态映射在 `src/lib/auth/roles.ts`。业务请求统一解包 `{ code, message, data }`，业务错误以 `ApiError` 抛出。
- `/dashboard` 调用 `/student/overview`、`/student/enrollments`、`/student/schedule`，以概览返回的当前学期 `tid` 过滤本学期的课程、成绩和排课；待办事项由“未出分课程”和“未评价课程”实时推导。页面已移除演示数据标记和 mock 数据文件。
- 学生服务页：`/student/enroll` 调用 `/student/offerings/available`、`/student/enrollments`（GET/POST）和 `DELETE /student/enrollments/{oid}`；`/student/evaluations` 调用 `/student/enrollments` 和 `POST /student/evaluations`；`/student/contact` 调用 `PATCH /student/contact`。联系方式在提交前按后端规则做前端校验，评价内容最多 300 个字符。
- 教师、辅导员和管理员页面均已接入真实接口；教师端支持教学班、名单、成绩管理、成绩分布图表和评价统计，辅导员端支持完整班级名单、预警、排名和奖学金候选，管理员端支持基础数据、排课、权限和报表。
- 教务与报表 API 封装在 `src/lib/api/admin.ts`、`src/lib/api/teacher.ts`、`src/lib/api/counselor.ts`；图表和 CSV 导出组件分别在 `ScoreBandsChart.svelte` 与 `lib/export.ts`。

联调前先启动后端（`backend` 目录 `cargo run`），并确保测试库已经执行 `init-accounts`。然后：

```powershell
cd web
pnpm dev
```

浏览器打开 `http://127.0.0.1:5173`。Vite 已将 `/api` 代理到 `http://127.0.0.1:8080`。推荐联调流程：

1. `A01 / STGU@A01` 登录 → 强制改密 → 进入人员管理；
2. 新建教师 → 审核通过 → 退出；
3. 用新教师账号和 `STGU@<uid>` 登录 → 强制改密 → 教师工作台；
4. 管理员搜索该账号 → 重置密码 → 用初始密码登录，确认再次要求改密；
5. `2501 / STGU@2501` 登录 → 强制改密 → 学生工作台 → 选课与退课 / 课程评价 / 联系方式。

## 测试

```powershell
pnpm check        # 类型检查
pnpm lint         # Prettier + ESLint
pnpm test:unit    # Vitest 单元测试（--run 表示单次执行）
pnpm test:e2e     # Playwright E2E（会安装浏览器并构建 preview）
pnpm build        # 生产构建
```

E2E 用例通过 `page.route` 拦截 `/api`，因此不需要后端或数据库即可运行；真实后端联调请按上面的手工流程或使用浏览器对 `pnpm dev` 操作。
