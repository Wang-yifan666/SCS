# Phase 2 认证、首次设密与注册审核

Web 和 Android 共用 `/api/v1`。发送 JSON 时使用 `Content-Type: application/json`，请求体上限 8 KiB。生产环境使用 HTTPS。受保护请求只通过 `Authorization: Bearer <access_token>` 传递令牌。

**当前实现**　已按《数据库课设(2).doc》和《学业过程管理系统最终版.sql》接入真实 MySQL。人员账号由管理员通过 `sp_person` 建立，HTTP 接口见 [管理员接口](Phase3-admin.md)；注册接口只负责给已有的待审账号首次设置密码；管理员通过 `sp_audit` 审核；每次业务请求按账号 `kind` 切换 MySQL 的 `final_*` 角色并调用 `sp_set_actor(uid)`。真实 MySQL 集成测试见文末“验证”。

**与上一版相比**　`POST /auth/register` 不再新建账号，也不再接收 `full_name`、`kind`、`phone`、`email` 等档案字段。请求只接收 `uid` 和 `password`；档案和学籍由管理员预先建立。

| 方法 | 路径（省略前缀） | 权限 | 成功 |
| --- | --- | --- | --- |
| POST | /auth/register | 公开 | 200，首次设密后的待审资料 |
| POST | /auth/login | 公开 | 200，访问令牌和本人资料 |
| GET | /users/me | ACTIVE | 200，本人资料 |
| GET | /admin/registrations | ACTIVE ADM | 200，分页结果 |
| POST | /admin/registrations/{uid}/approve | ACTIVE ADM 及数据库资源权限 | 200，审核后资料 |
| POST | /admin/registrations/{uid}/reject | 同上 | 200，审核后资料 |

## 账号来源与首次设密

账号由管理员通过 `sp_person` 建立：学生带行政班，教师和辅导员只建账号。管理员可以建立的人员类型是 STU、TEA、ADV；管理员账号另行预置，并只用 `init-admin` 设置密码。

新建立的人员账号默认 `state='PENDING'`、`password_hash=NULL`。用户随后调用：

`POST /api/v1/auth/register`

```json
{"uid":"T001","password":"Example-only-2026"}
```

`uid`、`password` 必填，拒绝额外字段。注册不接收 `full_name`、`kind`、`phone`、`email`、`state`、`reviewer`、`reviewed_at` 或密码哈希。

- uid 为 1–20 位 ASCII 字母、数字、下划线或短横线。
- password 为 8–128 个 Unicode 字符，不能全为空白。前后空格参与验证，客户端不要裁剪。
- 只有已存在、`kind` 为 STU/TEA/ADV、`state='PENDING'` 且 `password_hash IS NULL` 的账号可以首次设密。
- 账号不存在返回 HTTP 404 `ACCOUNT_NOT_FOUND`。
- 账号不是待审状态、管理员类型或已经设置过密码，返回 HTTP 409 `ACCOUNT_NOT_ACTIVATABLE`。
- 并发首次设密由带条件的 `UPDATE` 裁决，只有一个请求成功，其余返回 HTTP 409。服务在写库前才计算 Argon2id，资格判断失败不会消耗哈希计算。

HTTP 200

```json
{"code":"OK","message":"Success","data":{"uid":"T001","full_name":"陈老师","kind":"TEA","state":"PENDING","phone":"+8613800000000","email":"teacher@example.org"}}
```

首次设密只写 `password_hash`，不改变账号状态，也不签发令牌。审核人和审核时间仍为 NULL。账号通过后，管理员才能看到 `ACTIVE`；在此之前用户登录返回 `ACCOUNT_PENDING`。如果档案中的电话、邮箱为空，响应中的对应字段为 null；学生可以在登录后通过 `sp_contact` 修改联系方式。

## 登录和当前用户

`POST /api/v1/auth/login` 使用与首次设密相同的 uid 和密码输入限制。

```json
{"uid":"T001","password":"Example-only-2026"}
```

HTTP 200 示例中的令牌为占位文本。

```json
{"code":"OK","message":"Success","data":{"access_token":"<JWT>","token_type":"Bearer","expires_in":900,"user":{"uid":"T001","full_name":"陈老师","kind":"TEA","state":"ACTIVE","phone":"+8613800000000","email":"teacher@example.org"}}}
```

`GET /api/v1/users/me` 无请求体。HTTP 200

```json
{"code":"OK","message":"Success","data":{"uid":"T001","full_name":"陈老师","kind":"TEA","state":"ACTIVE","phone":"+8613800000000","email":"teacher@example.org"}}
```

登录先验证密码，再报告待审、驳回或停用状态。缺失账号、空哈希和无效哈希使用虚拟验证，和错误密码统一返回 401。中间件校验 HS256 签名、sub、role、iat 和 exp，并重新查询账号和角色。令牌有效期 900 秒，无刷新接口。使用独立签名密钥，当前仅有一个签发服务和验证服务，未引入 issuer 或 audience。

登录和受保护请求都会重新验证账号。每次数据库业务操作使用独立连接：先清理残留身份和角色，再按账号 `kind` 执行 `SET ROLE final_stu|final_tea|final_adv|final_adm`，然后调用 `sp_set_actor(uid)`；结束后清除绑定并恢复 `SET ROLE NONE`。数据库角色来自服务端认证结果，不来自请求参数。

Web 开发服务器已将 `/api` 代理到后端。登录表单接入真实接口时可参考：

```js
async function signIn(uid, password) {
  const response = await fetch('/api/v1/auth/login', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ uid, password })
  })
  const result = await response.json()
  if (!response.ok) throw new Error(result.code)
  const headers = { Authorization: 'Bearer ' + result.data.access_token }
  const me = await fetch('/api/v1/users/me', { headers })
  const profile = await me.json()
  if (!me.ok) throw new Error(profile.code)
  return profile.data
}
```

Android 使用部署服务的 HTTPS 基址和相同的路径、头部、JSON 字段。Web 优先在内存中持有令牌，Android 如需持久化请使用平台安全存储。受保护请求收到 401 时清除本地令牌并提示重新登录。403 按业务码展示原因。

## 审核池

`GET /api/v1/admin/registrations?page=1&page_size=20&kind=TEA&q=T00`

参数均可选。page 从 1 开始，默认 1。page_size 默认 20，范围 1–100。kind 为 STU、TEA 或 ADV。q 最长 100 字符，按 uid 或姓名做字面子串搜索，中文需 URL 编码。固定只查已经设置密码的 PENDING 申请，按 uid 升序，total 为筛选后的总数，超出末页返回空数组。管理员预建但尚未首次设密的账号不出现在审核池。

```json
{"code":"OK","message":"Success","data":{"items":[{"uid":"T001","full_name":"陈老师","kind":"TEA","state":"PENDING","phone":"+8613800000000","email":"teacher@example.org"}],"total":1,"page":1,"page_size":20}}
```

`POST /api/v1/admin/registrations/T001/approve` 或 `POST /api/v1/admin/registrations/T001/reject`。不发送请求体或发送 `{}`。不得传审核人或原因。以下是两种互斥结果的示例。

```json
{"code":"OK","message":"Success","data":{"uid":"T001","full_name":"陈老师","kind":"TEA","state":"ACTIVE","phone":"+8613800000000","email":"teacher@example.org"}}
```

```json
{"code":"OK","message":"Success","data":{"uid":"T001","full_name":"陈老师","kind":"TEA","state":"REJECTED","phone":"+8613800000000","email":"teacher@example.org"}}
```

审核的条件和副作用：

- 目标账号必须存在且处于 PENDING，重复操作返回 HTTP 409 `ALREADY_REVIEWED`。
- 尚未首次设密的账号返回 HTTP 409 `PASSWORD_NOT_SET`。
- 学生必须已有 `student` 学籍记录，否则返回 HTTP 409 `STUDENT_INCOMPLETE`；行政班由管理员建立学生档案时确定。
- 管理员必须拥有目标人员类型的 EDIT 权限（`manage_right`）；无权限返回 HTTP 403 `FORBIDDEN`。
- 审核调用数据库存储过程 `sp_audit(uid, approved)`，只允许 PENDING 一次性转为 ACTIVE 或 REJECTED，同时记录来自认证上下文的 reviewer 和审核时间。不会用直接 UPDATE 绕过审核。
- 目标不存在返回 HTTP 404 `REGISTRATION_NOT_FOUND`。DISABLED 不能登录。没有重新申请、审核历史或驳回原因字段。

## 业务错误

错误响应均包含对应 code、可展示的 message 和 null 的 data。客户端以 HTTP 状态及 code 判断。

| HTTP | code | 含义 |
| --- | --- | --- |
| 400 | INVALID_INPUT | 请求格式、字段、分页错误 |
| 401 | INVALID_CREDENTIALS | 账号或密码错误 |
| 401 | UNAUTHORIZED | 令牌缺失、无效、过期或身份已失效 |
| 403 | FORBIDDEN | 角色或资源权限不足 |
| 403 | ACCOUNT_PENDING / ACCOUNT_REJECTED / ACCOUNT_DISABLED | 密码正确但账号待审、驳回或停用 |
| 404 | ACCOUNT_NOT_FOUND | 首次设密的账号不存在 |
| 404 | REGISTRATION_NOT_FOUND | 审核申请不存在 |
| 409 | ACCOUNT_NOT_ACTIVATABLE | 账号不能进行首次设密 |
| 409 | ALREADY_REVIEWED | 账号不在待审核状态 |
| 409 | PASSWORD_NOT_SET | 审核对象尚未首次设密 |
| 409 | STUDENT_INCOMPLETE | 学生缺少学籍记录 |
| 429 | AUTH_BUSY | 并发密码计算已满，请稍后重试 |
| 500 | INTERNAL_ERROR | 内部错误 |
| 503 | DATABASE_UNAVAILABLE | 数据库操作失败 |

## 部署和数据库联调

1. 在根目录的本地 `.env` 填写 `DATABASE_URL` 和 `JWT_SECRET`。使用独立的随机密钥，例如用 `openssl rand -hex 32` 生成，至少 32 字节。不要复用示例值。进入 backend 执行 `cargo run`。健康探针为 `/api/v1/health`，`/api/v1/ready` 只检查 `SELECT 1`，不能证明契约或授权已就绪。
2. MySQL 8.0.16+，库名 study_final。先按 [database/README.md](../database/README.md) 的安装顺序执行 `database/01_schema.sql` 到 `database/07_backend_account.sql`。后端使用非 root 应用账号 `scs_app`；它由 `07_backend_account.sql` 创建，具备以下直接权限和角色授权：
   - `account` 表的 `SELECT`、`UPDATE`：登录查询和密码哈希写入。
   - `v_me` 的 `SELECT`：查询当前绑定身份和清理后的校验。
   - `sp_set_actor` 的 `EXECUTE`：绑定和清除连接身份。
   - 被授予 `final_stu`、`final_tea`、`final_adv`、`final_adm` 四个角色；业务视图、存储过程和 `final_adm` 的基础表权限由这四个角色提供。
   - `SET DEFAULT ROLE NONE`；每次请求显式切换角色。不要向普通角色授予 `sp_set_actor`。
3. 样例数据包含 A01、A02、A03 三个 ACTIVE ADM 且 `password_hash` 为 NULL。部署人员可向当前进程提供 `SCS_BOOTSTRAP_DATABASE_URL`，在 backend 分别运行 `cargo run --bin init-admin -- A01`、`A02`、`A03`。命令从终端隐藏输入并确认密码，只条件更新一个管理员账号的空哈希。使用后清除变量。管理员账号不由公开接口创建。
4. 密码采用 Argon2id v19、16 字节随机盐。生成时使用 19 MiB、2 轮、并行度 1。每进程最多同时执行 4 个阻塞计算。验证拒绝超过 64 MiB、6 轮或并行度 4 的外部哈希。
5. 每次 SQLx 业务操作独占一条物理连接。执行前后回滚残余事务、恢复 autocommit、`SET ROLE NONE`、清除 `@grade_reason`、调用 `sp_set_actor(NULL)`，检查角色、会话变量及 `v_me`。受保护操作先确认账号 ACTIVE，切换数据库角色并绑定可信 uid，再核对 `v_me`。绑定有效期为 15 分钟。连接取消、超时或清理失败时 SQLx 关闭连接。`app_session` 使用 MEMORY，连接再次使用前必须清理。业务事务应在回调内完成提交或回滚。
6. 人员档案通过 `sp_person` 写入，审核通过 `sp_audit`，课程维护通过 `sp_course`，管理权限通过 `sp_right`。`final_adv` 对 `v_ranked` 的 `SELECT` 已包含在 `database/05_roles.sql` 中，排名接口可以直接使用。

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
```

`mysql_actor_isolation` 检查同一条连接上的角色切换、身份绑定、会话变量清理、失败后清理和任务取消后更换连接。`mysql_registration_activation_and_audit_flow` 使用 A01 管理员和本目录脚本的样例数据，覆盖首次设密、待审池、`sp_audit` 审核、学生学籍校验和审核后登录。`admin_mysql` 覆盖管理员建档、人员修改与停用、首次设密、审核、权限规则和课程维护。这些测试都会改动测试库数据，只应对隔离测试库执行。实际绑定过期、清理故障和批量业务接口仍需在完整隔离库继续验收。
