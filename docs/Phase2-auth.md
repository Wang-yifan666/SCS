# Phase 2 认证、初始密码、强制改密与审核

Web 和 Android 共用 `/api/v1`。发送 JSON 时使用 `Content-Type: application/json`，请求体上限 8 KiB。生产环境使用 HTTPS。受保护请求只通过 `Authorization: Bearer <access_token>` 传递令牌。

**当前实现**　人员账号由管理员通过 `sp_person` 建立；账号创建时即写入默认初始密码 `STGU@uid`，首次登录必须改密。管理员通过 `sp_audit` 审核；每次受保护请求都重新读取账号状态和 `must_change_password`，按账号 `kind` 切换 MySQL 的 `final_*` 角色并调用 `sp_set_actor(uid)`。数据库脚本与默认密码初始化见 [database/README.md](../database/README.md)。

## 初始密码与强制改密

所有账号的默认初始密码为：

```text
STGU@<uid>
```

例如 `STGU@2501`、`STGU@T01`、`STGU@A01`。

- 管理员新建学生、教师或辅导员时，后端计算 `Argon2id(STGU@uid)`，通过 `sp_person('ADD', ..., pwd_hash)` 在同一事务写入，并将 `must_change_password` 置为 1。账号仍为 PENDING，需要先审核通过。
- 管理员账号 A01–A03、教师、辅导员和样例学生的初始密码由部署命令 `init-accounts` 写入，见“部署和数据库联调”。
- 默认初始密码是预计可被推导的，因此只用于首次登录；用户改密前，除 `/users/me` 和 `/auth/change-password` 外的业务接口都会返回 403 `PASSWORD_CHANGE_REQUIRED`。
- 管理员重置密码也恢复为 `STGU@uid`，并再次置 `must_change_password=1`，见 [管理员接口](Phase3-admin.md)。
- 旧的 `POST /auth/register` 保留为兼容入口，只处理 `state='PENDING'` 且 `password_hash IS NULL` 的历史账号；它设置的首个密码不会被强制改密。默认部署流程不依赖该入口。

密码长度策略：

- 新密码（主动设置或改密）：8–128 个 Unicode 字符，不能全为空白。
- 登录输入和默认初始密码：6–128 个字符。`STGU@` 加 3 位 uid 正好 8 位；只有 uid 少于 3 位时才可能出现 6–7 位初始密码。
- 初始密码仍使用 Argon2id v19、16 字节随机盐；不保存明文。

## 接口一览

| 方法 | 路径（省略前缀） | 权限 | 成功 |
| --- | --- | --- | --- |
| POST | /auth/login | 公开 | 200，访问令牌和本人资料 |
| POST | /auth/register | 公开 | 200，遗留首次设密后的待审资料 |
| POST | /auth/change-password | ACTIVE，含待改密账号 | 200，改密后的本人资料 |
| GET | /users/me | ACTIVE，含待改密账号 | 200，本人资料 |
| GET | /admin/registrations | ACTIVE ADM | 200，分页结果 |
| POST | /admin/registrations/{uid}/approve | ACTIVE ADM 及数据库资源权限 | 200，审核后资料 |
| POST | /admin/registrations/{uid}/reject | 同上 | 200，审核后资料 |

管理员创建人员和重置密码接口见 [Phase3-admin.md](Phase3-admin.md)。

## 登录和当前用户

`POST /api/v1/auth/login` 接收 `uid` 和 `password`。登录先验证密码，再报告待审、驳回或停用状态。

```json
{"uid":"2501","password":"STGU@2501"}
```

HTTP 200 示例中的令牌为占位文本：

```json
{"code":"OK","message":"Success","data":{"access_token":"<JWT>","token_type":"Bearer","expires_in":900,"user":{"uid":"2501","full_name":"方晴","kind":"STU","state":"ACTIVE","phone":null,"email":null,"must_change_password":true}}}
```

登录成功后用户资料中包含 `must_change_password`。为 true 时，客户端应进入强制改密页面；服务端也会拦截除以下两个接口外的所有已认证请求：

- `GET /users/me`
- `POST /auth/change-password`

被拦截时返回 HTTP 403，错误码 `PASSWORD_CHANGE_REQUIRED`，data 为 null。`/auth/login` 不受拦截。

`GET /api/v1/users/me` 无请求体，返回当前账号资料（字段同上，不含访问令牌）。

令牌有效期 900 秒，无刷新接口。中间件校验 HS256 签名、sub、role、iat 和 exp，并重新查询账号、角色和 `must_change_password`；因此管理员重置密码后，旧令牌的下一次请求会立即被拦截。`must_change_password` 不写入 JWT。

登录失败统一按凭证错误处理：用户名或密码格式不合法、账号不存在、密码错误、哈希无法验证等情况都返回 HTTP 401 `INVALID_CREDENTIALS`，message 为“账号或密码错误”。服务端不会区分“用户不存在”和“密码错误”，也不单独提示登录输入格式问题，避免被用来探测账号是否存在；活动账号在密码正确后才继续返回待审、驳回或停用等状态。

## 修改密码

`POST /api/v1/auth/change-password`

首次登录（`must_change_password=1`，包括管理员重置密码后的下一次登录）只需要提交新密码，不再要求输入当前密码：

```json
{"new_password":"Example-only-2026"}
```

完成首次改密后，用户主动修改密码仍必须提供当前密码：

```json
{"old_password":"Student-pass-2026","new_password":"Example-only-2027"}
```

- 需要有效的 ACTIVE 令牌；待改密账号可以调用。
- 强制改密：初始密码登录已经证明持有当前密码，服务端不再要求或校验当前密码；如果请求仍携带 `old_password`，会被忽略（兼容旧客户端）。新密码依然不能与当前密码相同（服务端用当前哈希校验），否则返回 400 `PASSWORD_UNCHANGED`。
- 主动改密（`must_change_password=0`）：必须提供并验证当前密码；缺失或错误返回 400 `INVALID_CURRENT_PASSWORD`，新旧相同返回 400 `PASSWORD_UNCHANGED`。
- 新密码满足 8–128 字符策略，否则返回 400 `INVALID_INPUT`。
- 成功后写入新哈希、将 `must_change_password` 置为 0，并返回更新后的 `Profile`；原令牌继续有效，后续业务请求恢复正常。
- 账号已被停用或密码已被并发修改时，条件更新失败，不会覆盖新密码。

## 遗留首次设密入口

`POST /api/v1/auth/register` 继续保留，但不用于默认账号流程。它只适用于：

- 已存在、`kind` 为 STU/TEA/ADV；
- `state='PENDING'` 且 `password_hash IS NULL` 的账号。

请求只接收 `uid` 和 `password`，拒绝额外字段。用户提交密码后写入哈希、`must_change_password=0`，不签发令牌，账号仍需管理员审核。默认流程下管理员创建账号时已经写入初始密码，因此这些账号调用该接口会返回 409 `ACCOUNT_NOT_ACTIVATABLE`。如果部署时希望所有历史空密码账号都走默认初始密码，执行 `init-accounts` 后该入口自然不再需要。

首次设密相关错误：

- 账号不存在返回 404 `ACCOUNT_NOT_FOUND`。
- 账号不是 PENDING、是管理员或已有密码，返回 409 `ACCOUNT_NOT_ACTIVATABLE`。
- 并发首次设密只有一个请求成功，其余返回 409。

## 审核池

`GET /api/v1/admin/registrations?page=1&page_size=20&kind=TEA&q=T00`

参数均可选。page 从 1 开始，默认 1。page_size 默认 20，范围 1–100。kind 为 STU、TEA 或 ADV。q 最长 100 字符，按 uid 或姓名做字面子串搜索，中文需 URL 编码。审核池只查 `state='PENDING'` 且 `password_hash IS NOT NULL` 的非管理员账号，按 uid 升序；total 为筛选后的总数，超出末页返回空数组。管理员创建账号时已写入初始密码，因此新账号会直接出现在这里；尚未设置密码的历史账号不会出现。

```json
{"code":"OK","message":"Success","data":{"items":[{"uid":"T001","full_name":"陈老师","kind":"TEA","state":"PENDING","phone":null,"email":null,"must_change_password":true}],"total":1,"page":1,"page_size":20}}
```

`POST /api/v1/admin/registrations/T001/approve` 或 `/reject`。不发送请求体或发送 `{}`。

```json
{"code":"OK","message":"Success","data":{"uid":"T001","full_name":"陈老师","kind":"TEA","state":"ACTIVE","phone":null,"email":null,"must_change_password":true}}
```

审核的条件和副作用：

- 目标账号必须存在且处于 PENDING，重复操作返回 409 `ALREADY_REVIEWED`。
- 尚未设置密码（历史空哈希账号）返回 409 `PASSWORD_NOT_SET`。
- 学生必须已有 `student` 学籍记录，否则返回 409 `STUDENT_INCOMPLETE`。
- 管理员必须拥有目标人员类型的 EDIT 权限（`manage_right`）；无权限返回 403 `FORBIDDEN`。
- 审核调用数据库存储过程 `sp_audit(uid, approved)`，只允许 PENDING 一次性转为 ACTIVE 或 REJECTED，同时记录来自认证上下文的 reviewer 和审核时间。
- 审核通过后，账号第一次登录仍受 `must_change_password` 约束。
- 目标不存在返回 404 `REGISTRATION_NOT_FOUND`。没有重新申请、审核历史或驳回原因字段。

## 业务错误

错误响应均包含对应 code、可展示的 message 和 null 的 data。客户端以 HTTP 状态及 code 判断。

| HTTP | code | 含义 |
| --- | --- | --- |
| 400 | INVALID_INPUT | 请求格式、字段、分页或新密码策略错误 |
| 400 | INVALID_CURRENT_PASSWORD | 主动改密时当前密码缺失或错误 |
| 400 | PASSWORD_UNCHANGED | 新密码与当前密码相同 |
| 401 | INVALID_CREDENTIALS | 登录失败：格式不合法、账号不存在或密码错误，统一提示“账号或密码错误” |
| 401 | UNAUTHORIZED | 令牌缺失、无效、过期或身份已失效 |
| 403 | PASSWORD_CHANGE_REQUIRED | 初始密码尚未修改 |
| 403 | FORBIDDEN | 角色或资源权限不足 |
| 403 | ACCOUNT_PENDING / ACCOUNT_REJECTED / ACCOUNT_DISABLED | 密码正确但账号待审、驳回或停用 |
| 404 | ACCOUNT_NOT_FOUND | 遗留首次设密的账号不存在 |
| 404 | REGISTRATION_NOT_FOUND | 审核申请不存在 |
| 409 | ACCOUNT_NOT_ACTIVATABLE | 账号不能进行遗留首次设密 |
| 409 | ALREADY_REVIEWED | 账号不在待审核状态 |
| 409 | PASSWORD_NOT_SET | 审核对象尚未设置密码 |
| 409 | STUDENT_INCOMPLETE | 学生缺少学籍记录 |
| 429 | AUTH_BUSY | 并发密码计算已满，请稍后重试 |
| 500 | INTERNAL_ERROR | 内部错误 |
| 503 | DATABASE_UNAVAILABLE | 数据库操作失败 |

## 部署和数据库联调

1. 在根目录的本地 `.env` 填写 `DATABASE_URL` 和 `JWT_SECRET`。使用独立的随机密钥，例如 `openssl rand -hex 32` 生成，至少 32 字节。不要复用示例值。
2. MySQL 8.0.16+。先按 [database/README.md](../database/README.md) 的安装顺序执行 `database/01_schema.sql` 到 `database/07_backend_account.sql`。后端使用非 root 应用账号 `scs_app`（由 `07_backend_account.sql` 创建），它具备：
   - `account` 表的 `SELECT`、`UPDATE`：登录查询、改密和初始密码写入。
   - `v_me` 的 `SELECT`：查询当前绑定身份和清理后的校验。
   - `sp_set_actor` 的 `EXECUTE`：绑定和清除连接身份。
   - 被授予 `final_stu`、`final_tea`、`final_adv`、`final_adm` 四个角色。
   - `SET DEFAULT ROLE NONE`；每次请求显式切换角色。
3. 初始化默认初始密码。安装 01–07 后，在 `backend` 目录执行：

   ```powershell
   $env:SCS_BOOTSTRAP_DATABASE_URL = 'mysql://scs_app:修改后的密码@127.0.0.1:3306/study_final'
   cargo run --bin init-accounts
   ```

   命令只处理 `password_hash IS NULL` 的账号，为它们写入 `Argon2(STGU@uid)` 并置 `must_change_password=1`。样例管理员 A01–A03、教师、辅导员和学生都会获得 `STGU@uid` 初始密码；首次登录必须先改密。执行 `09_expand_demo.sql` 后需要再次执行。使用后清除临时环境变量。

   如需给管理员设置自定义密码而不是默认值，可在执行 `init-accounts` 前使用 `init-admin <uid>`；它同样会把 `must_change_password` 置为 1，`init-accounts` 之后不会覆盖已有哈希。管理员账号不由公开接口创建。

4. 密码采用 Argon2id v19、16 字节随机盐。生成时使用 19 MiB、2 轮、并行度 1。每进程最多同时执行 4 个阻塞计算。验证拒绝超过 64 MiB、6 轮或并行度 4 的外部哈希。
5. 每次 SQLx 业务操作独占一条物理连接。执行前后回滚残余事务、恢复 autocommit、`SET ROLE NONE`、清除 `@grade_reason`、调用 `sp_set_actor(NULL)`，检查角色、会话变量及 `v_me`。受保护操作先确认账号 ACTIVE，切换数据库角色并绑定可信 uid，再核对 `v_me`。绑定有效期为 15 分钟。连接取消、超时或清理失败时 SQLx 关闭连接。`app_session` 使用 MEMORY，连接再次使用前必须清理。业务事务应在回调内完成提交或回滚。
6. 人员档案通过 `sp_person` 写入，审核通过 `sp_audit`，课程维护通过 `sp_course`，管理权限通过 `sp_right`。`final_adv` 对 `v_ranked` 的 `SELECT` 已包含在 `database/05_roles.sql` 中。

## 验证

在 backend 执行 `cargo check --workspace`、`cargo clippy --workspace --all-targets -- -D warnings` 和 `cargo test --workspace`。仓库的 rustfmt.toml 使用 nightly 选项，格式检查使用 `cargo +nightly fmt --all -- --check`。

默认测试使用内存账号 Repository、真实 Argon2id 和 JWT、Axum 请求以及单连接模拟。真实连接测试默认忽略。准备独立 MySQL 测试库（可用 `01_schema.sql` 到 `06_seed.sql` 在一个隔离库中建立），创建与应用账号 `scs_app` 相同权限的测试账号，并准备两个不同的 ACTIVE 学生账号作为 actor 测试用户，然后执行：

```powershell
$env:SCS_TEST_DATABASE_URL = 'mysql://user:password@127.0.0.1:3306/scs_phase2_test'
$env:SCS_TEST_ACTOR_A = '2501'
$env:SCS_TEST_ACTOR_B = '2502'
cargo test --lib actor::tests::mysql_actor_isolation -- --ignored --exact
cargo test --lib auth::tests::mysql_registration_activation_and_audit_flow -- --ignored --exact
cargo test --test admin_mysql -- --ignored --exact
cargo test --test password_mysql -- --ignored --exact
```

`mysql_actor_isolation` 检查同一条连接上的角色切换、身份绑定、会话变量清理、失败后清理和任务取消后更换连接。`mysql_registration_activation_and_audit_flow` 使用 A01 管理员，覆盖遗留空哈希账号的首次设密、待审池、`sp_audit` 审核、学生学籍校验和审核后登录。`password_mysql` 覆盖默认初始密码、`init-accounts`、首次登录强制改密（不提交当前密码）、改密后的主动改密（仍要求当前密码）、中间件拦截、改密前后的密码校验、管理员重置密码和管理员账号拒绝重置；同时要求 A01 能通过 `STGU@A01` 首次登录并改密。`admin_mysql` 覆盖管理员建档、修改、停用、审核、权限规则和课程维护。这些测试都会改动测试库数据，只应对隔离测试库执行。
