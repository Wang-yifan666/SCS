# 管理员：人员、权限与课程

本文件记录已实现的管理员基础接口。前缀为 `/api/v1`，响应统一使用 `{ code, message, data }`，请求体为 JSON。所有接口只允许 ACTIVE ADM 访问；账号处于强制改密状态时，除 `/users/me` 和 `/auth/change-password` 外的请求返回 403 `PASSWORD_CHANGE_REQUIRED`。初始密码、强制改密、认证和审核流程见 [Phase2-auth.md](Phase2-auth.md)。

人员、管理权限和课程见本文件；专业、行政班、学期、教室、教学班、排课和先修关系见 [基础档案与排课](Phase4-scheduling.md)，管理员报表和改分日志见 [管理员报表](Phase8-admin-reports.md)。

## 人员

人员通过数据库存储过程 `sp_person` 维护，列表来自 `v_people`。管理员不能通过这里修改账号角色，也不能管理 ADM 账号。

### 人员列表

`GET /api/v1/admin/people?page=1&page_size=20&kind=TEA&state=PENDING&q=T00`

参数均可选。page 从 1 开始，page_size 为 1–100，默认 20；kind 为 STU/TEA/ADV/ADM；state 为 PENDING/ACTIVE/REJECTED/DISABLED；q 最长 100 字符，按 uid 或姓名做字面子串搜索。结果按 uid 升序。

```json
{"code":"OK","message":"Success","data":{"items":[{"uid":"T001","full_name":"陈老师","kind":"TEA","state":"ACTIVE","reviewer":"A01","reviewed_at":"2026-12-23T10:00:00","cid":null,"must_change_password":true}],"total":1,"page":1,"page_size":20}}
```

`reviewed_at` 为 `YYYY-MM-DDTHH:MM:SS` 字符串，未审核时为 null。`cid` 只有学生有值；`must_change_password` 表示下次登录是否必须改密。列表不返回电话和邮箱；学生联系方式后续通过 `sp_contact` 维护。

### 新建人员

`POST /api/v1/admin/people`

```json
{"uid":"T002","full_name":"李老师","kind":"TEA"}
```

学生需要同时指定行政班：

```json
{"uid":"2501","full_name":"方晴","kind":"STU","cid":"C1"}
```

- uid 为 1–20 位 ASCII 字母、数字、下划线或短横线。
- full_name 去除首尾空白后为 1–40 字符，不能包含控制字符。
- kind 只能是 STU、TEA 或 ADV；不能通过此接口创建 ADM。
- 学生必须提供已存在的 cid；TEA、ADV 不能提供 cid。
- 新增账号默认 `state='PENDING'`，后端自动写入初始密码 `STGU@uid` 的 Argon2id 哈希，并置 `must_change_password=1`。账号需要在待审池审核通过后才能登录；首次登录后必须先改密。
- 初始密码不通过请求传入，也不在响应中返回；需要告知用户默认规则 `STGU@<uid>`。
- 旧的 `/auth/register` 首次设密入口不用于这里创建的账号。

HTTP 201

```json
{"code":"OK","message":"Success","data":{"uid":"T002","full_name":"李老师","kind":"TEA","state":"PENDING","reviewer":null,"reviewed_at":null,"cid":null,"must_change_password":true}}
```

错误：`UID_EXISTS`（409，uid 已存在）、`COHORT_NOT_FOUND`（404，学生行政班不存在）、`INVALID_INPUT`（400）、`FORBIDDEN`（403，无该人员类型的 ADD 权限）。权限由 `sp_person` 的 `manage_right` 检查。

### 修改人员

`PATCH /api/v1/admin/people/{uid}`

```json
{"full_name":"李老师改"}
```

或为学生调整行政班：

```json
{"cid":"C2"}
```

- 只允许修改姓名或学生的行政班；不接受 kind、uid 等字段。
- 至少提供一个字段。
- 学生的 cid 可以省略，表示保持当前行政班；若提供则必须存在。
- TEA、ADV 不得提供 cid。
- 不能修改 ADM 账号；目标不存在返回 404 `ACCOUNT_NOT_FOUND`。

成功后返回修改后的资料，格式同“新建人员”的 data。`PATCH` 实际调用 `sp_person('EDIT', ...)`，权限由 `manage_right` 的目标类型 EDIT 检查。

### 停用人员

`POST /api/v1/admin/people/{uid}/disable`

无请求体。调用 `sp_person('DEL', ...)`，将账号置为 DISABLED，不删除账号，也没有单独的启用接口。停用后不能登录，但不能通过这里停用 ADM 账号。

成功返回资料，state 为 `DISABLED`。目标不存在返回 404 `ACCOUNT_NOT_FOUND`；无 DEL 权限返回 403 `FORBIDDEN`。

### 重置初始密码

`POST /api/v1/admin/people/{uid}/reset-password`

无请求体。把目标账号的密码恢复为默认初始密码 `STGU@uid`，并将 `must_change_password` 置为 1。目标账号已登录的旧会话在下一次请求时会被强制改密拦截；用户重新用初始密码登录后，改密页不再要求输入当前密码，只需设置并确认新密码。

- 成功返回更新后的资料，格式同“新建人员”的 data；其中 `must_change_password` 为 true。
- 只能重置非 ADM 账号；目标是 ADM 时返回 403 `FORBIDDEN`。
- 目标不存在返回 404 `ACCOUNT_NOT_FOUND`；无目标人员类型的 EDIT 权限返回 403 `FORBIDDEN`。
- 调用 `sp_person('PWD', ...)`，不会修改姓名或行政班。

## 管理权限

管理权限通过 `v_rights` 查询、通过 `sp_right` 分配。只有 ACTIVE ADM 是分配目标；管理员不能给自己授权，且只能分配自己拥有完整 ADD/EDIT/DEL 权限的资源。

### 权限列表

`GET /api/v1/admin/rights`

返回 manage_right 表的全部行，按 admin_id、resource_type 升序：

```json
{"code":"OK","message":"Success","data":[{"admin_id":"A01","resource_type":"STU","can_add":true,"can_edit":true,"can_del":true}]}
```

### 分配或修改权限

`PUT /api/v1/admin/rights/{admin_id}/{resource_type}`

resource_type 为 STU、TEA、ADV 或 COURSE。

```json
{"can_add":true,"can_edit":true,"can_del":false}
```

成功返回更新后的权限行。所有布尔值均必填。目标不是 ACTIVE ADM 时返回 400 `INVALID_INPUT`；给自己授权、或当前管理员在该资源上没有完整权限时返回 403 `FORBIDDEN`。没有删除权限行的接口，将三个权限位置为 false 即视为不授权。

样例数据包含 A01、A02、A03 三个 ACTIVE 管理员：A01 拥有全部资源权限，A02 拥有 STU、TEA、COURSE，A03 拥有 ADV、COURSE。三个管理员默认初始密码均为 `STGU@uid`（由 `init-accounts` 写入），首次登录后必须先改密，然后即可演示给其他管理员授权的流程。

## 课程

课程通过 `sp_course` 修改，列表读取 `course` 表。学分在接口中使用 JSON 数字，服务端保留数据库 `DECIMAL(4,1)` 的一位小数语义。

### 课程列表

`GET /api/v1/admin/courses`

```json
{"code":"OK","message":"Success","data":[{"code":"DB","title":"数据库原理","credits":3.0}]}
```

### 新建课程

`POST /api/v1/admin/courses`

```json
{"code":"SE","title":"软件工程","credits":3.0}
```

- code 去除首尾空白后为 1–16 字符。
- title 去除首尾空白后为 1–80 字符。
- credits 必须大于 0、至多 999.9，且最多一位小数。
- HTTP 201 返回新建课程；重复课程号返回 409 `COURSE_EXISTS`。
- 权限由 `sp_course('ADD')` 的 `manage_right` 检查。

### 修改课程

`PATCH /api/v1/admin/courses/{code}`

```json
{"title":"软件工程导论","credits":3.5}
```

title 和 credits 均可选，但至少提供一个；未提供的字段保持原值。课程不存在返回 404 `COURSE_NOT_FOUND`。成功后返回完整课程。

### 删除课程

`DELETE /api/v1/admin/courses/{code}`

成功后返回被删除的课程。课程被教学班或先修关系引用时返回 409 `COURSE_IN_USE`；不存在返回 404 `COURSE_NOT_FOUND`。删除没有级联。

## 错误汇总

除认证错误外，本批次新增：

| HTTP | code | 含义 |
| --- | --- | --- |
| 400 | INVALID_INPUT | 字段、权限目标或请求格式不合法 |
| 403 | PASSWORD_CHANGE_REQUIRED | 管理员自己还处于首次改密状态 |
| 403 | FORBIDDEN | 角色、资源权限、授权规则或重置目标不允许 |
| 404 | ACCOUNT_NOT_FOUND | 人员不存在 |
| 404 | COHORT_NOT_FOUND | 学生行政班不存在 |
| 404 | COURSE_NOT_FOUND | 课程不存在 |
| 409 | UID_EXISTS | 人员编号已存在 |
| 409 | COURSE_EXISTS | 课程号已存在 |
| 409 | COURSE_IN_USE | 课程仍被引用 |
| 503 | DATABASE_UNAVAILABLE | 数据库连接或未映射的数据库错误 |

## 验证

真实 MySQL 集成测试覆盖人员建档（自动初始密码）、审核、停用、课程新增/修改/删除、重复课程、非法行政班、自授权和无权限目标；重置密码与强制改密流程另见 `password_mysql`：

```powershell
$env:SCS_TEST_DATABASE_URL = 'mysql://user:password@127.0.0.1:3306/scs_phase2_test'
cargo test --test admin_mysql -- --ignored --exact
```

测试使用样例中的管理员 A01 和行政班 C1/C2，会修改测试库。默认测试不运行该用例。管理员档案的创建会生成带默认初始密码的 PENDING 账号，仍需走管理员审核，用户首次登录后强制改密。
