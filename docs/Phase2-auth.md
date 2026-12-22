# Phase 2 认证与注册审核

Web 和 Android 共用 `/api/v1`。发送 JSON 时使用 `Content-Type: application/json`，请求体上限 8 KiB。生产环境使用 HTTPS。受保护请求只通过 `Authorization: Bearer <access_token>` 传递令牌。

**联调状态**　当前仓库缺少《数据库课设(2).doc》和完整 SQL。账号读写和列表按已知字段及[现有契约](SCS-数据库接口.txt)编写，尚未通过真实 MySQL 验证。审核成功示例描述 Mock 测试中的约定。生产 Repository 在通过认证和参数校验后对审核写入返回 503 `AUDIT_UNAVAILABLE`，不会直接修改账号。Mock 仅编入测试。

| 方法 | 路径（省略前缀） | 权限 | 成功 |
| --- | --- | --- | --- |
| POST | /auth/register | 公开 | 201，待审账号 |
| POST | /auth/login | 公开 | 200，访问令牌和本人资料 |
| GET | /users/me | ACTIVE | 200，本人资料 |
| GET | /admin/registrations | ACTIVE ADM | 200，分页结果 |
| POST | /admin/registrations/{uid}/approve | ACTIVE ADM 及数据库资源权限 | 200，审核后资料 |
| POST | /admin/registrations/{uid}/reject | 同上 | 200，审核后资料 |

## 注册

`POST /api/v1/auth/register`

```json
{"uid":"T001","password":"Example-only-2026","full_name":"陈老师","kind":"TEA","phone":"+8613800000000","email":"teacher@example.org"}
```

`uid`、`password`、`full_name`、`kind` 必填。以下是当前 API 校验策略，字段可空性与长度仍需核对 DDL。

- uid 为 1–20 位 ASCII 字母、数字、下划线或短横线。姓名去掉前后空白后为 1–100 字符，无控制字符。
- password 为 8–128 个 Unicode 字符，不能全为空白。前后空格参与验证，客户端不要裁剪。
- kind 只能是 STU、TEA、ADV。phone、email 可省略或为 null。电话为可带前置 + 的 7–15 位数字。邮箱限常用 ASCII 地址，最长 254 字节，域名含点。
- 拒绝额外字段。注册不接收 state、reviewer、reviewed_at 或密码哈希。

HTTP 201

```json
{"code":"OK","message":"Success","data":{"uid":"T001","full_name":"陈老师","kind":"TEA","state":"PENDING","phone":"+8613800000000","email":"teacher@example.org"}}
```

账号插入后审核人和时间均为 NULL，不签发令牌。并发重复注册由 uid 主键裁决，重复时返回 HTTP 409。

```json
{"code":"UID_EXISTS","message":"人员编号已注册","data":null}
```

## 登录和当前用户

`POST /api/v1/auth/login` 使用与注册相同的 uid 和密码输入限制。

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

Web 开发服务器已代理 /api。以下代码在登录表单提交时调用，使用完令牌后不要打印或写入 URL。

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

参数均可选。page 从 1 开始，默认 1。page_size 默认 20，范围 1–100。kind 为 STU、TEA 或 ADV。q 最长 100 字符，按 uid 或姓名做字面子串搜索，中文需 URL 编码。固定只查 PENDING 申请，按 uid 升序，total 为筛选后的总数，超出末页返回空数组。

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

只允许 PENDING 一次性转为 ACTIVE 或 REJECTED，同时记录来自认证上下文的 reviewer 和审核时间。重复操作返回 409。DISABLED 不能登录。没有重新申请、审核历史或驳回原因字段。学生归班流程未确认时 Mock 阻止学生通过，保留原状态，可驳回。

## 业务错误

错误响应均包含对应 code、可展示的 message 和 null 的 data。客户端以 HTTP 状态及 code 判断。

| HTTP | code | 含义 |
| --- | --- | --- |
| 400 | INVALID_INPUT | 请求格式、字段、申请角色或分页错误 |
| 401 | INVALID_CREDENTIALS | 账号或密码错误 |
| 401 | UNAUTHORIZED | 令牌缺失、无效、过期或身份已失效 |
| 403 | FORBIDDEN | 角色或资源权限不足 |
| 403 | ACCOUNT_PENDING / ACCOUNT_REJECTED / ACCOUNT_DISABLED | 正确密码对应的账号待审、驳回或停用 |
| 404 | REGISTRATION_NOT_FOUND | 申请不存在 |
| 409 | UID_EXISTS / ALREADY_REVIEWED / STUDENT_INCOMPLETE | 重复编号、已处理、学籍未确认 |
| 429 | AUTH_BUSY | 并发密码计算已满，请稍后重试 |
| 500 | INTERNAL_ERROR | 内部错误 |
| 503 | DATABASE_UNAVAILABLE / AUDIT_UNAVAILABLE | 数据库操作失败或审核尚未接入 |

## 部署和数据库联调

1. 在根目录的本地 `.env` 填写 `DATABASE_URL` 和 `JWT_SECRET`。使用独立的随机密钥，例如用 `openssl rand -hex 32` 生成，至少 32 字节。不要复用示例值。进入 backend 执行 `cargo run`。健康探针为 `/api/v1/health`，`/api/v1/ready` 只检查 SELECT 1，不能证明契约或授权已就绪。
2. MySQL 8.0.16+，库名 study_final。使用非 root 的单应用账号。按现有文档暂定直接授予所需 account 列的 SELECT、注册 INSERT、v_me 的 SELECT 及 sp_set_actor 的 EXECUTE。注册和登录使用无绑定的访问路径，清理需能以 NULL 调用过程。对普通角色禁止授予 sp_set_actor。部署前核对实际 GRANT、SQL SECURITY 和列级授权。
3. 仅在 DBA 已预置 ACTIVE ADM 且 password_hash 为 NULL 时，部署人员可单独向当前进程提供 `SCS_BOOTSTRAP_DATABASE_URL`，在 backend 运行 `cargo run --bin init-admin -- A001`。命令从终端隐藏输入并确认密码，只条件更新一个账号的空哈希。部署凭据仅需相关列的 SELECT 和 password_hash 的 UPDATE。使用后撤销临时权限并清除变量。没有预置管理员时先由数据库组按正式初始化脚本建立账号与管理权限。HTTP 和启动逻辑不会创建管理员。
4. 密码采用 Argon2id v19、16 字节随机盐。生成时使用 19 MiB、2 轮、并行度 1。每进程最多同时执行 4 个阻塞计算。验证拒绝超过 64 MiB、6 轮或并行度 4 的外部哈希。
5. 每次 SQLx 业务操作独占一条物理连接。执行前后回滚残余事务、恢复 autocommit、SET ROLE NONE、清除 @grade_reason、调用 sp_set_actor(NULL)，检查角色、会话变量及 v_me。受保护操作先确认 ACTIVE，绑定可信 uid 后核对 v_me，业务查询再次通过 v_me 校验。绑定有效期为 15 分钟。连接取消、超时或清理失败时 SQLx 关闭连接。MEMORY 中可能保留断开连接的记录直至过期，不能依赖事务回滚，连接再次使用前必须清理。业务事务应在回调内完成提交或回滚。
6. 数据库组需提供新版 DDL、v_me 列定义、GRANT、sp_set_actor、sp_audit 和 check_right 的过程体。确认角色、状态、联系方式类型与可空性，审核通过值、事务归属、锁和受影响行数、错误信号、manage_right 权限映射，以及 student(sid,cid) 和 cohort 的归班时机。接入前需证明并发审核仅成功一次、失败回滚、学生激活与学籍创建一致。不要直接 UPDATE 绕过审核。

## 验证

在 backend 执行 `cargo check --workspace`、`cargo clippy --workspace --all-targets -- -D warnings` 和 `cargo test --workspace`。仓库的 rustfmt.toml 使用 nightly 选项，格式检查使用 `cargo +nightly fmt --all -- --check`。

默认测试使用内存账号 Repository、真实 Argon2id 和 JWT、Axum 请求以及单连接模拟。真实连接测试默认忽略。仅在独立 MySQL 实例的 `scs_phase2_test` 库中部署指向测试库的过程与视图，配置 `SCS_TEST_DATABASE_URL` 和两个不同的 ACTIVE 账号编号 `SCS_TEST_ACTOR_A`、`SCS_TEST_ACTOR_B` 后执行以下命令。

```powershell
cargo test --lib actor::tests::mysql_actor_isolation -- --ignored --exact
```

测试限制池大小为 1，检查身份和变量清理、SQL 失败和任务取消后更换连接。它不会使用 DATABASE_URL。实际绑定过期、清理故障、账号写入、审核并发和学籍一致性仍需在完整隔离库联调。
