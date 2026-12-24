# 辅导员：班级跟踪、预警、排名和奖学金候选

本文件记录辅导员端接口。前缀为 `/api/v1`，响应统一为 `{ code, message, data }`。所有接口只允许 ACTIVE ADV 访问；若账号尚未完成首次改密，请求会返回 403 `PASSWORD_CHANGE_REQUIRED`（见 [Phase2-auth.md](Phase2-auth.md)）。后端以 `final_adv` 角色读取完整名单、跟踪、统计、预警、排名和奖学金视图，所有数据都限制在 `advisor` 为当前账号的行政班内。

## 数据库前置条件

- 完整班级名单读取 `v_advisees`，成绩明细读取 `v_tracking`；两者的 `SELECT` 权限均已包含在 [database/05_roles.sql](../database/05_roles.sql) 对 `final_adv` 的授权中。
- 排名接口读取 `v_ranked`，该视图的 `SELECT` 权限也已包含在 `final_adv` 授权中。`v_scholar` 依赖 `v_ranked`，但作为视图通过定义者权限读取，不额外要求调用方直接拥有 `v_ranked` 授权。
- 在加入 `v_advisees` 之前已安装的库（包括本地当前使用的 `scs_phase2_test`）需要由 DBA/root 执行一次 [database/11_advisees_view.sql](../database/11_advisees_view.sql) 补丁，为当前库创建 `v_advisees` 并授予 `final_adv` SELECT。应用账号 `scs_app` 没有建视图和授权权限，不能执行该补丁；具体命令见 [database/README.md](../database/README.md) 的“已有数据库升级（v_advisees）”。
- 辅导员端默认只展示当前学期数据，当前学期通过 `v_current_term` 视图获取；在加入该视图之前安装的库需要执行 [database/13_current_term_view.sql](../database/13_current_term_view.sql) 补丁，为四个 `final_*` 角色授予该视图的 SELECT。具体命令见 [database/README.md](../database/README.md) 的“已有数据库升级（v_current_term 当前学期视图）”。

## 数据范围限制

`final_adv` 只有视图权限，没有 `student`、`account` 等基础表的直接权限。因此：

- 班级列表和学生名单读取 `v_advisees`，包含当前辅导员所带行政班的所有在籍学生（`student` 表中存在学籍记录），未选课学生也会列出；空班级会返回一行 `sid`、`full_name` 为 NULL 的占位记录，班级列表显示 0 人。
- 在籍以 `student` 学籍记录为准，不按 `account.state` 过滤，与 `v_tracking` 的学生范围保持一致。
- 成绩明细、班级统计、学期统计、预警、排名和奖学金仍来自 `v_tracking` 系视图，只覆盖有选课记录的学生（排名还要求所选课程全部已出分）；空班级或无数据时这些接口返回 200 空数组。
- 本班在籍但暂无选课记录的学生，`GET /counselor/students/{sid}/grades` 返回 200 空数组；非本班或无学籍的学生仍返回 403。
- 班级不存在或不归当前辅导员时返回 403 `FORBIDDEN`。

## 当前学期

`GET /api/v1/counselor/current-term`

```json
{"code":"OK","message":"Success","data":{"tid":"S2","starts":"2026-11-24","ends":"2027-03-24","opens":"2026-11-14T00:00:00","closes":"2027-02-22T00:00:00"}}
```

按 `NOW()` 落在 `term` 起止日期内、`starts` 最新的一条学期返回；当前没有进行中的学期时 `data` 为 `null`。前端据此默认只筛选当前学期的班级统计、预警、排名、奖学金、课程分析和学生成绩，可通过学期下拉列表切换查看其他学期；接口本身仍返回全部学期，便于切换。

## 我的班级

`GET /api/v1/counselor/classes`

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","cname":"计算机一班","students":7}]}
```

`students` 是 `v_advisees` 中的在籍学生数，包含未选课学生；空班级为 0。

## 班级学生名单

`GET /api/v1/counselor/classes/{cid}/students`

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","cname":"计算机一班","sid":"2501","full_name":"方晴"}]}
```

返回本班全部在籍学生（含未选课学生），按学号升序。空班级返回 200 `[]`；班级不存在或不归当前辅导员时返回 403 `FORBIDDEN`。

## 学生成绩

`GET /api/v1/counselor/students/{sid}/grades`

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","cname":"计算机一班","sid":"2501","full_name":"方晴","tid":"S2","oid":101,"code":"DB","title":"数据库原理","score":95.0,"result_flag":"及格"}]}
```

- score 为 null 表示待录入。
- result_flag 为 `待录入`、`不及格` 或 `及格`。
- 只返回当前辅导员所带班级内的记录；学生不属于当前辅导员（或无学籍）时返回 403 `FORBIDDEN`。
- 本班在籍但暂无选课/成绩记录的学生返回 200 空数组 `[]`，不返回 403。
- 返回该学生所有学期的记录，不做分页；前端默认只显示当前学期，可通过学期下拉列表切换查看其他学期。

## 班级成绩统计

`GET /api/v1/counselor/classes/{cid}/stats`

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","tid":"S2","graded":6,"mean_score":71.0,"pass_pct":66.67}]}
```

按学期返回班级的已出分人数、平均分和及格率。尚无成绩时 mean_score、pass_pct 为 null。

## 学生学期统计

`GET /api/v1/counselor/classes/{cid}/term-stats`

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","tid":"S2","sid":"2505","full_name":"沈雨","selected_n":2,"graded":2,"mean_score":53.0,"fail_n":2}]}
```

- selected_n 为选课门数，graded 为已出分门数，fail_n 为不及格门数。
- 只有存在选课记录的学生才会出现。

## 学业预警

`GET /api/v1/counselor/classes/{cid}/warnings`

返回 `fail_n > 0` 的学生，字段同“学生学期统计”。

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","tid":"S2","sid":"2505","full_name":"沈雨","selected_n":2,"graded":2,"mean_score":53.0,"fail_n":2}]}
```

## 重点关注

`GET /api/v1/counselor/classes/{cid}/focus`

返回 `fail_n >= 2` 的学生，字段同“学生学期统计”。它直接读取 `v_focus`，是学业预警的进一步筛选。

## 不及格人数前五的课程

`GET /api/v1/counselor/classes/{cid}/top-courses`

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","tid":"S2","code":"DB","title":"数据库原理","fail_students":2,"pos":1}]}
```

按行政班和学期分组，最多五门课；pos 从 1 开始，先按不及格人数降序，再按课程号升序。

## 班级排名

`GET /api/v1/counselor/classes/{cid}/ranking`

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","tid":"S2","sid":"2501","full_name":"方晴","mean_score":95.0,"fail_n":0,"pos":1}]}
```

按 `v_ranked` 返回：只统计所选课程全部已出分的学生，按平均分降序、学号升序排名；pos 从 1 开始。

## 奖学金候选人

`GET /api/v1/counselor/classes/{cid}/scholars`

返回 `v_scholar`，字段同“班级排名”，即排名记录中 `fail_n = 0` 的学生。当前不设名额上限，也不自动截取前 N 名；如需名额，由前端或后续规则截取。

## 错误汇总

| HTTP | code | 含义 |
| --- | --- | --- |
| 400 | INVALID_INPUT | 班级编号或学号格式不合法 |
| 401 | UNAUTHORIZED | 未登录或令牌失效 |
| 403 | FORBIDDEN | 非辅导员、班级不归本人或学生不在本人班级（或无学籍） |
| 503 | DATABASE_UNAVAILABLE | 数据库连接、未映射错误或缺少视图授权 |
| 200 | OK | 无匹配数据时返回空数组 |

## 验证

真实 MySQL 集成测试使用样例辅导员 F01/F02、管理员 A01 和班级 C1/C2，覆盖班级、完整名单（含未选课学生 2509 与临时新建的空班级）、学生成绩、统计、预警、重点、前五课程、排名、奖学金以及非本人班级和学生拒绝：

```powershell
$env:SCS_TEST_DATABASE_URL = 'mysql://user:password@127.0.0.1:3306/scs_phase2_test'
cargo test --test counselor_mysql -- --ignored
```

测试库需已创建 `v_advisees` 并授予 `final_adv` SELECT：全新安装自动具备，已有库先执行 `database/11_advisees_view.sql` 补丁；还需已创建 `v_current_term` 并授权，已有库执行 `database/13_current_term_view.sql`。测试会修改 F01、F02、A01 的测试密码，并临时创建后删除一个空行政班；要求测试库使用包含 `v_advisees`、`v_current_term` 和 `final_adv` 对 `v_ranked` 授权的数据库脚本。默认测试不运行。
