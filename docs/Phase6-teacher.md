# 教师：教学班、名单、成绩和评价

本文件记录教师端接口。前缀为 `/api/v1`，请求体为 JSON，响应统一为 `{ code, message, data }`。所有接口只允许 ACTIVE TEA 访问；若账号尚未完成首次改密，请求会返回 403 `PASSWORD_CHANGE_REQUIRED`（见 [Phase2-auth.md](Phase2-auth.md)）。后端以 `final_tea` 角色读取 `v_teacher_courses`、`v_roster`、`v_grade_stats`、`v_ratings`，并通过 `sp_grade` 修改成绩。所有数据都限制在本人承担的教学班内。

## 我的教学班

`GET /api/v1/teacher/offerings`

```json
{"code":"OK","message":"Success","data":[{"tid":"S2","oid":101,"code":"DB","title":"数据库原理","credits":3.0,"section_no":1,"teacher":"T01","teacher_name":"周文","capacity":10,"taken":7,"free_seats":3,"fill_pct":70.0,"deadline":"2027-04-02T12:00:00","is_current":true}]}
```

owner 关系由 `v_teacher_courses` 决定；教师只能看到自己承担的教学班。`is_current` 由视图按当前学期计算（与 `v_my_overview` 的当前学期规则一致），教师工作台默认展示当前学期教学班，可通过学期下拉列表切换查看其他学期。

## 教学班名单

`GET /api/v1/teacher/offerings/{oid}/roster`

```json
{"code":"OK","message":"Success","data":[{"tid":"S2","oid":101,"title":"数据库原理","sid":"2501","full_name":"方晴","cid":"C1","score":96.0}]}
```

score 为 null 表示尚未录入。教学班不存在或不属于当前教师时返回 403 `FORBIDDEN`。

前端只读名单默认按成绩从高到低排列，未出分学生排在最后；支持按成绩、学号或姓名排序，并可切换降序/升序以及只查看不及格（低于 60 分，不含未出分）。“修改成绩”弹窗支持按姓名、学号或行政班搜索。

## 成绩分布

`GET /api/v1/teacher/offerings/{oid}/stats`

```json
{"code":"OK","message":"Success","data":{"tid":"S2","oid":101,"title":"数据库原理","graded":6,"mean_score":71.0,"highest":96.0,"lowest":46.0,"pass_pct":66.67,"b90":1,"b80":1,"b70":1,"b60":1,"fail_n":2}}
```

graded 为已出分人数，mean_score、highest、lowest、pass_pct 在尚无成绩时为 null。分数段按下限包含、上限不包含划分，最高段包含 100 分。教学班不存在或不属于当前教师时返回 403 `FORBIDDEN`。

## 评价统计

`GET /api/v1/teacher/offerings/{oid}/ratings`

```json
{"code":"OK","message":"Success","data":{"tid":"S2","oid":101,"code":"DB","votes":2,"mean_stars":4.5}}
```

votes 为评价人数，尚无评价时为 0；mean_stars 此时为 null。只提供聚合统计，不提供逐条评语。

## 录入或更正成绩

`PATCH /api/v1/teacher/offerings/{oid}/grades/{sid}`

首次录入：

```json
{"score":75}
```

更正已有成绩：

```json
{"score":80,"reason":"卷面合分复核"}
```

- score 为 0–100 的数字，最多两位小数；0 是有效成绩。
- reason 可为空或省略；修改已有成绩时必须提供去除首尾空白后非空的原因。
- 只允许本人教学班且名单内的学生；不对应教学班返回 403 `FORBIDDEN`，不在名单返回 404 `NOT_ENROLLED`。
- 录分已截止返回 409 `GRADE_WINDOW_CLOSED`。
- 新成绩与当前成绩不同且没有原因时返回 400 `GRADE_REASON_REQUIRED`。
- 数据库触发器仍会复核任课教师、截止时间、改分原因和成绩范围；最终拒绝返回 409 `GRADE_UPDATE_REJECTED`。
- 调用 `sp_grade`，由触发器维护 `grade_log`；教师端不直接写 `enrollment.score`。
- 成功返回该学生在名单中的最新资料（格式同“教学班名单”）。

教师不提供改分历史查询；历史记录由管理员端查询。

## 错误汇总

| HTTP | code | 含义 |
| --- | --- | --- |
| 400 | INVALID_INPUT | 成绩、原因或路径参数不合法 |
| 400 | GRADE_REASON_REQUIRED | 修改已有成绩未填写原因 |
| 401 | UNAUTHORIZED | 未登录或令牌失效 |
| 403 | FORBIDDEN | 非教师、非本人教学班或名单外访问 |
| 404 | NOT_ENROLLED | 学生不在该教学班名单中 |
| 409 | GRADE_WINDOW_CLOSED | 录分截止 |
| 409 | GRADE_UPDATE_REJECTED | 任课教师、截止时间或成绩校验未通过 |
| 503 | DATABASE_UNAVAILABLE | 数据库连接或未映射的数据库错误 |

## 验证

真实 MySQL 集成测试使用样例教师 T01 和教学班 101，覆盖教学班列表、名单、统计、评价、首次录入、修改需原因、修改成功及非本人教学班拒绝：

```powershell
$env:SCS_TEST_DATABASE_URL = 'mysql://user:password@127.0.0.1:3306/scs_phase2_test'
cargo test --test teacher_mysql -- --ignored --exact
```

测试会修改测试库中 101 教学班的成绩并写入改分日志。默认测试不运行。
