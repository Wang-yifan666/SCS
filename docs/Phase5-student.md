# 学生：选课、课表、评价和联系方式

本文件记录学生端接口。前缀为 `/api/v1`，请求体为 JSON，响应统一为 `{ code, message, data }`。所有接口只允许 ACTIVE STU 访问；若账号尚未完成首次改密，请求会返回 403 `PASSWORD_CHANGE_REQUIRED`（见 [Phase2-auth.md](Phase2-auth.md)）。后端以 `final_stu` 角色读取 `v_available`、`v_my_courses`、`v_schedule`、`v_my_overview`、`v_me`，并调用 `sp_choose`、`sp_rate`、`sp_contact`。

学生身份只来自登录令牌对应的账号，不接受请求中的 sid。

## 工作台概览

`GET /api/v1/student/overview`

返回当前学生的学籍概览和当前学期，供工作台展示专业、行政班、辅导员和学期范围。`current_term` 取 `NOW()` 落在起止日期内的最新学期；当前没有进行中的学期时为 `null`。

```json
{"code":"OK","message":"Success","data":{"uid":"2501","full_name":"方晴","major":"计算机科学与技术","cohort":"C1","cohort_name":"计算机一班","advisor":"F01","advisor_name":"薛凯","current_term":{"tid":"S2","starts":"2026-11-24","ends":"2027-03-24","opens":"2026-11-14T00:00:00","closes":"2027-02-22T00:00:00"}}}
```

- `major` 是专业名称；`cohort` 是行政班编号，`cohort_name` 是行政班名称；`advisor` 是辅导员账号，`advisor_name` 是姓名。
- `starts` / `ends` 是 `YYYY-MM-DD`，`opens` / `closes` 是 `YYYY-MM-DDTHH:MM:SS`。
- 工作台再通过 `/student/enrollments` 和 `/student/schedule` 读取课程、成绩与排课，并按当前 `tid` 过滤出本学期数据。

## 可选教学班

`GET /api/v1/student/offerings/available`

返回当前学生可选的教学班数组。数据来自 `v_available`：只包含当前开放选退课时间窗内、仍有剩余名额、同学期未选过、且所有先修课程已通过的记录。

```json
{"code":"OK","message":"Success","data":[{"tid":"S2","oid":103,"code":"DB","title":"数据库原理","credits":3.0,"section_no":2,"teacher":"T01","teacher_name":"周文","capacity":10,"taken":0,"free_seats":10,"fill_pct":0.0,"deadline":"2027-04-02T12:00:00"}]}
```

`fill_pct` 是 0–100 的百分比，`taken` 和 `free_seats` 是整数。当前视图不检查上课时间冲突；如需避免冲突，应结合 `/student/schedule` 和教学班节次自行判断。

## 我的课程与成绩

`GET /api/v1/student/enrollments`

```json
{"code":"OK","message":"Success","data":[{"tid":"S2","oid":103,"code":"DB","title":"数据库原理","credits":3.0,"teacher_name":"周文","chosen_at":"2026-12-23T03:00:00","score":null,"stars":null}]}
```

score 为 null 表示尚未出分；stars 为 null 表示尚未评价。当前没有成绩修改接口。

## 选课

`POST /api/v1/student/enrollments`

```json
{"oid":103}
```

调用 `sp_choose(oid, 1)`。该过程自己开始并提交事务，后端不包外层事务。成功返回 HTTP 201 和该选课记录，格式同“我的课程”。

错误：

- 409 `OFFERING_FULL`：教学班已满。
- 409 `ENROLLMENT_DUPLICATE`：同学期已经有该课程（包括不同教学班）。
- 409 `PREREQUISITE_NOT_MET`：先修课程未全部通过。
- 409 `ENROLLMENT_UNAVAILABLE`：教学班或学籍无效，或不在选退课时间窗内。
- 401/403：未登录、非学生或账号失效。

## 退课

`DELETE /api/v1/student/enrollments/{oid}`

调用 `sp_choose(oid, 0)`，成功后返回被退掉的选课记录（格式同“我的课程”）。

- 只有 `score IS NULL` 且没有课程评价的选课可以退。
- 409 `DROP_NOT_ALLOWED`：未选课，或已有成绩、评价。
- 409 `ENROLLMENT_UNAVAILABLE`：不在选退课时间窗内或选课/学籍无效。
- 409 `ENROLLMENT_DUPLICATE` 不会出现在退课成功路径；重复退课会返回 `DROP_NOT_ALLOWED`。

## 我的课表

`GET /api/v1/student/schedule`

返回当前学生已选课程对应的排课节次：

```json
{"code":"OK","message":"Success","data":[{"tid":"S2","oid":103,"code":"DB","title":"数据库原理","teacher_name":"周文","lesson_day":"2026-12-23","period_no":1,"rid":"A101"}]}
```

只包含已有排课节次的已选课程；没有选课或课程尚未排课时返回空数组。

## 课程评价

`POST /api/v1/student/evaluations`

```json
{"oid":103,"stars":5,"remark":"课程有帮助"}
```

- oid 必须对应本学生已选的课程，否则返回 404 `NOT_ENROLLED`。
- stars 为 1–5 的整数。
- remark 可为空或省略；去除首尾空白后为空时按 NULL 保存；最长 300 字符，不接受控制字符。
- 每条选课记录只能评价一次；重复返回 409 `ALREADY_EVALUATED`。
- 调用 `sp_rate`，成功返回 HTTP 201：

```json
{"code":"OK","message":"Success","data":{"oid":103,"stars":5,"remark":"课程有帮助"}}
```

当前没有修改或删除评价的接口，也不检查评价时间窗。

前端课程评价页默认展示当前学期的已选课程，可通过学期下拉列表切换查看历史学期；页面只展示所选学期的课程。

## 联系方式

`PATCH /api/v1/student/contact`

```json
{"phone":"+8613800000000","email":"student@example.org"}
```

- 至少提供一个字段。
- 省略某个字段表示保留原值；传空字符串表示清空该字段（保存为 NULL）。
- phone 去除首尾空白后为 7–15 位数字，可带一个前导 `+`。
- email 最长 100 字符，须符合常用 ASCII 邮箱格式。
- 只允许修改电话和邮箱，不能修改姓名、学号或角色；调用 `sp_contact`。
- 返回更新后的联系方式：

```json
{"code":"OK","message":"Success","data":{"phone":"+8613800000000","email":"student@example.org"}}
```

## 错误汇总

| HTTP | code | 含义 |
| --- | --- | --- |
| 400 | INVALID_INPUT | 字段或日期格式不合法 |
| 401 | UNAUTHORIZED | 未登录或令牌失效 |
| 403 | FORBIDDEN | 角色不符 |
| 404 | NOT_ENROLLED | 未选择该教学班，不能评价 |
| 409 | OFFERING_FULL | 教学班已满 |
| 409 | ENROLLMENT_DUPLICATE | 同学期已选本课程 |
| 409 | PREREQUISITE_NOT_MET | 先修课程未全部通过 |
| 409 | ENROLLMENT_UNAVAILABLE | 教学班、学籍或选退课时间不可用 |
| 409 | DROP_NOT_ALLOWED | 已有成绩或评价，不能退课 |
| 409 | ALREADY_EVALUATED | 该课程已评价 |
| 503 | DATABASE_UNAVAILABLE | 数据库连接或未映射的数据库错误 |

## 前端入口

学生登录后的侧边栏提供以下服务页：

- `/student/enroll`：调用 `/student/offerings/available` 展示可选教学班，`POST /student/enrollments` 选课，`DELETE /student/enrollments/{oid}` 退课。只有未出分且未评价的课程显示退课按钮；退课前二次确认；操作后重新拉取可选教学班和已选课程。
- `/student/evaluations`：按学期列出自 `/student/enrollments` 的已选课程，为未评价课程提交 1–5 星评分和最多 300 字符的选填评价；已有评价只读展示，不能再次评价或修改。
- `/student/contact`：读取当前会话中的手机号和邮箱，`PATCH /student/contact` 保存；前端按后端相同规则校验手机号（7–15 位数字，可带一个前导 `+`）和邮箱（最长 100 字符），留空保存表示清空对应字段。保存成功后同步更新本机会话。

学生端的四个页面位于 `(student)` 路由组，由 `(student)/+layout.svelte` 共享布局挂载侧边栏、顶部栏和移动端导航。进入学生端时布局调用一次 `/users/me` 校验会话与角色，并把 `user`、`token` 提供给子页面；之后在 `/dashboard` 与三个服务页之间切换只替换内容区，不会重建侧边栏，也不会重复调用 `/users/me`。未登录回登录页，未完成首次改密跳转改密页，非学生角色跳转到各自首页；子页面请求遇到 401/403 时仍会清理会话或跳转改密页。

## 验证

真实 MySQL 集成测试会创建临时学期、教室、教学班、学生，并覆盖工作台概览、可选课程、选课、重复选课、我的课程、课表、退课、评价、重复评价、未选课评价、退课限制和联系方式：

```powershell
$env:SCS_TEST_DATABASE_URL = 'mysql://user:password@127.0.0.1:3306/scs_phase2_test'
cargo test --test student_mysql -- --ignored --exact
```

测试会修改测试库。默认测试不运行。
