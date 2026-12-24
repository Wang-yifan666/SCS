# 管理员：基础档案与排课

本文件记录专业、行政班、学期、教室、教学班、排课节次和先修关系接口。前缀为 `/api/v1`，请求体为 JSON，响应统一为 `{ code, message, data }`。所有接口只允许 ACTIVE ADM 访问；若管理员尚未完成首次改密，请求会返回 403 `PASSWORD_CHANGE_REQUIRED`（见 [Phase2-auth.md](Phase2-auth.md)）。

这些接口直接使用 `final_adm` 角色的表权限读写；与人员、审核、课程不同，它们不经过 `manage_right` 检查。触发器、外键、唯一约束和 CHECK 约束仍由 MySQL 执行。

管理员前端的“教学班”和“排课节次”页默认按当前学期筛选，可通过学期下拉列表切换；先修关系不分学期，因此不显示学期筛选。

管理端日期（学期起止日期、选课窗口、录分截止时间和排课日期）的年份限定为 2000–2100；超出范围的请求返回 400 `INVALID_INPUT`，前端也会阻止提交并提示。

## 格式约定

- 日期字段：`YYYY-MM-DD`。
- 日期时间字段：输入接受 `YYYY-MM-DDTHH:MM`、`YYYY-MM-DDTHH:MM:SS`、`YYYY-MM-DD HH:MM`、`YYYY-MM-DD HH:MM:SS`；输出统一为 `YYYY-MM-DDTHH:MM:SS`。
- 创建成功为 HTTP 201，修改/删除成功为 HTTP 200。
- 删除成功返回被删除的行；记录不存在为 404 `RECORD_NOT_FOUND`。
- 列表均返回数组，不返回分页对象；当前课程设计数据量下未加分页。

## 专业

`GET /api/v1/admin/majors`

```json
{"code":"OK","message":"Success","data":[{"mid":"CS","mname":"计算机科学与技术"}]}
```

`POST /api/v1/admin/majors`，mid 最长 12 字符，mname 最长 60 字符且唯一。

```json
{"mid":"SE","mname":"软件工程"}
```

`PATCH /api/v1/admin/majors/{mid}`，只修改名称：

```json
{"mname":"软件工程专业"}
```

`DELETE /api/v1/admin/majors/{mid}`。专业下仍有行政班时返回 409 `RESOURCE_CONFLICT`。

## 行政班

`GET /api/v1/admin/cohorts`

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","cname":"计算机一班","mid":"CS","advisor":"F01"}]}
```

`POST /api/v1/admin/cohorts`：

```json
{"cid":"C3","cname":"计算机三班","mid":"CS","advisor":"F01"}
```

`PATCH /api/v1/admin/cohorts/{cid}`，cname、mid、advisor 至少提供一个，未提供的字段保持原值。

`DELETE /api/v1/admin/cohorts/{cid}`。班内仍有学生时返回 409 `RESOURCE_CONFLICT`。

约束：advisor 必须是 ACTIVE 的 ADV 账号，mid 必须存在。不满足时返回 400 `INVALID_INPUT`（advisor）或 404 `RECORD_NOT_FOUND`（mid 不存在）。

## 学期

`GET /api/v1/admin/terms`

```json
{"code":"OK","message":"Success","data":[{"tid":"S2","starts":"2026-11-23","ends":"2027-03-23","opens":"2026-11-13T00:00:00","closes":"2027-02-21T23:59:59"}]}
```

`POST /api/v1/admin/terms`：

```json
{"tid":"S3","starts":"2027-02-22","ends":"2027-07-15","opens":"2027-02-01T00:00:00","closes":"2027-03-01T23:59:59"}
```

`PATCH /api/v1/admin/terms/{tid}`，starts、ends、opens、closes 至少提供一个。

`DELETE /api/v1/admin/terms/{tid}`。学期下仍有教学班时返回 409 `RESOURCE_CONFLICT`。

约束：starts ≤ ends、opens < closes、closes 的日期部分 ≤ ends。违反时返回 400 `INVALID_INPUT`。

## 教室

`GET /api/v1/admin/rooms`

```json
{"code":"OK","message":"Success","data":[{"rid":"A101","seats":40}]}
```

`POST /api/v1/admin/rooms`：

```json
{"rid":"C301","seats":60}
```

`PATCH /api/v1/admin/rooms/{rid}`：

```json
{"seats":55}
```

`DELETE /api/v1/admin/rooms/{rid}`。教室仍被排课节次引用时返回 409 `RESOURCE_CONFLICT`。

rid 最长 20 字符，seats 必须大于 0。修改 seats 不会自动调整已有排课；请按业务需要维护。

## 教学班

`GET /api/v1/admin/offerings`

```json
{"code":"OK","message":"Success","data":[{"oid":101,"code":"DB","tid":"S2","section_no":1,"teacher":"T01","capacity":10,"deadline":"2027-04-02T12:00:00"}]}
```

`POST /api/v1/admin/offerings`：

```json
{"oid":301,"code":"DB","tid":"S3","section_no":1,"teacher":"T01","capacity":30,"deadline":"2027-06-01T12:00:00"}
```

- oid 由管理员指定，不是自增列，必须为正整数且唯一。
- code 必须存在，tid 必须存在；teacher 必须是 ACTIVE 的 TEA 账号。
- section_no 为 1–32767，capacity > 0。
- 创建教学班时不要求立即排课；教室容量在添加排课节次时检查。

`PATCH /api/v1/admin/offerings/{oid}`，可修改 code、tid、section_no、teacher、capacity、deadline，至少提供一个。

- 已有选课或排课时，不能修改 code 或 tid，返回 409 `OFFERING_LOCKED`。
- capacity 不能小于已选人数，也不能超过已排教室的座位数，否则返回 409 `OFFERING_CAPACITY_INVALID`。
- teacher 不是 ACTIVE TEA 时返回 400 `INVALID_INPUT`。

`DELETE /api/v1/admin/offerings/{oid}`。仍有选课或排课时返回 409 `RESOURCE_CONFLICT`。

## 排课节次

`GET /api/v1/admin/offerings/{oid}/slots`

```json
{"code":"OK","message":"Success","data":[{"oid":301,"lesson_day":"2027-02-22","period_no":1,"rid":"C301"}]}
```

`POST /api/v1/admin/offerings/{oid}/slots`：

```json
{"lesson_day":"2027-02-22","period_no":1,"rid":"C301"}
```

约束和错误：

- 教学班不存在时返回 404 `RECORD_NOT_FOUND`。
- lesson_day 必须落在该教学班所属学期的 starts–ends 内，教学班容量不能超过教室座位数；否则返回 400 `SLOT_INVALID`。
- 同一教室同一天的同一节次只能排一次；同一教学班同一天的同一节次也只能有一条。冲突返回 409 `RESOURCE_CONFLICT`。
- 当前不提供节次修改接口；需要调整时先删除再重新添加。

`DELETE /api/v1/admin/offerings/{oid}/slots/{lesson_day}/{period_no}`，返回被删除的节次。节次不存在返回 404 `RECORD_NOT_FOUND`。

## 先修关系

`GET /api/v1/admin/prereqs`

```json
{"code":"OK","message":"Success","data":[{"code":"LAB","required_code":"C"}]}
```

`POST /api/v1/admin/prereqs`：

```json
{"code":"LAB","required_code":"C"}
```

code 与 required_code 必须不同且都对应已存在课程；否则返回 400 `INVALID_INPUT` 或 404 `RECORD_NOT_FOUND`。重复关系返回 409 `RESOURCE_CONFLICT`。

`DELETE /api/v1/admin/prereqs/{code}/{required_code}`，返回被删除的关系。当前不提供修改接口。

## 错误汇总

| HTTP | code | 含义 |
| --- | --- | --- |
| 400 | INVALID_INPUT | 字段、日期时间、人员角色、容量或学期窗口不合法 |
| 400 | SLOT_INVALID | 排课日期不在学期内或教室座位数不足以容纳教学班 |
| 401 | UNAUTHORIZED | 未登录或令牌失效 |
| 403 | FORBIDDEN | 不是 ADMIN |
| 404 | RECORD_NOT_FOUND | 记录或引用的主记录不存在 |
| 409 | RESOURCE_CONFLICT | 唯一键冲突、引用冲突或删除被引用记录 |
| 409 | OFFERING_CAPACITY_INVALID | 教学班容量与选课人数或教室座位数冲突 |
| 409 | OFFERING_LOCKED | 已有选课或排课时试图更换课程/学期 |
| 503 | DATABASE_UNAVAILABLE | 数据库连接或未映射的数据库错误 |

## 验证

真实 MySQL 集成测试覆盖专业、行政班、学期、教室、教学班、节次的创建与删除，教学班修改，学期修改，先修关系，唯一冲突，删除引用冲突，以及排课窗口/容量和教学班锁定触发器：

```powershell
$env:SCS_TEST_DATABASE_URL = 'mysql://user:password@127.0.0.1:3306/scs_phase2_test'
cargo test --test base_mysql -- --ignored --exact
```

测试使用 `A01`、`T01`、`F01` 和课程 `DB`、`DS`，会改动测试库。默认测试不运行。
