# 辅导员：班级跟踪、预警、排名和奖学金候选

本文件记录辅导员端接口。前缀为 `/api/v1`，响应统一为 `{ code, message, data }`。所有接口只允许 ACTIVE ADV 访问；后端以 `final_adv` 角色读取跟踪、统计、预警、排名和奖学金视图，所有数据都限制在 `advisor` 为当前账号的行政班内。

## 数据库前置条件

排名接口读取 `v_ranked`。最终 SQL 只给 `final_adv` 授予了 `v_ranked` 以外的辅导员视图，因此正式库需要数据库组补充：

```sql
GRANT SELECT ON study_final.v_ranked TO 'final_adv';
```

本地测试库已补该授权。缺少授权时排名接口会被数据库拒绝，后端返回 503 `DATABASE_UNAVAILABLE`；`v_scholar` 依赖 `v_ranked`，但作为视图通过定义者权限读取，不额外要求调用方直接拥有 `v_ranked` 授权。

## 数据范围限制

`final_adv` 只有视图权限，没有 `student`、`account` 等基础表的直接权限。因此：

- 班级列表和学生名单由 `v_tracking` 去重得到，只包含至少有一条选课记录的本班学生。
- 还没有选课记录的学生不会出现在名单里；没有选课记录的班级也不会出现在班级列表里，并且对其班级接口会返回 403。
- 排名来自 `v_ranked`，只包含所选课程全部已出分的学生；奖学金候选继续要求 `fail_n = 0`。
- 如果前端必须展示完整行政班名单，需要数据库组新增类似 `v_advisees(cid, cname, sid, full_name)` 的专用视图并授予 `final_adv` SELECT，或明确增加对应基础表授权。

## 我的班级

`GET /api/v1/counselor/classes`

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","cname":"计算机一班","students":7}]}
```

`students` 是有选课记录且被跟踪的本班学生数，不是学籍人数。

## 班级学生名单

`GET /api/v1/counselor/classes/{cid}/students`

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","cname":"计算机一班","sid":"2501","full_name":"方晴"}]}
```

只包含在 `v_tracking` 中出现过的学生。班级不存在或不归当前辅导员时返回 403 `FORBIDDEN`。

## 学生成绩

`GET /api/v1/counselor/students/{sid}/grades`

```json
{"code":"OK","message":"Success","data":[{"cid":"C1","cname":"计算机一班","sid":"2501","full_name":"方晴","tid":"S2","oid":101,"code":"DB","title":"数据库原理","score":95.0,"result_flag":"及格"}]}
```

- score 为 null 表示待录入。
- result_flag 为 `待录入`、`不及格` 或 `及格`。
- 只返回当前辅导员所带班级内的记录；学生不属于当前辅导员时返回 403 `FORBIDDEN`。
- 返回该学生所有学期的记录，不做分页。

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

按 `v_ranked` 返回：只统计所选课程全部已出分的学生，按平均分降序、学号升序排名；pos 从 1 开始。需要数据库先授予 `v_ranked` 的 SELECT 权限。

## 奖学金候选人

`GET /api/v1/counselor/classes/{cid}/scholars`

返回 `v_scholar`，字段同“班级排名”，即排名记录中 `fail_n = 0` 的学生。当前不设名额上限，也不自动截取前 N 名；如需名额，由前端或后续规则截取。

## 错误汇总

| HTTP | code | 含义 |
| --- | --- | --- |
| 400 | INVALID_INPUT | 班级编号或学号格式不合法 |
| 401 | UNAUTHORIZED | 未登录或令牌失效 |
| 403 | FORBIDDEN | 非辅导员、班级不归本人或学生不在本人班级 |
| 503 | DATABASE_UNAVAILABLE | 数据库连接、未映射错误或缺少视图授权 |
| 200 | OK | 无匹配数据时返回空数组 |

## 验证

真实 MySQL 集成测试使用样例辅导员 F01 和班级 C1，覆盖班级、名单、学生成绩、统计、预警、重点、前五课程、排名、奖学金以及非本人班级和学生拒绝：

```powershell
$env:SCS_TEST_DATABASE_URL = 'mysql://user:password@127.0.0.1:3306/scs_phase2_test'
cargo test --test counselor_mysql -- --ignored --exact
```

测试会修改 F01 的测试密码，并要求测试库已给 `final_adv` 授予 `v_ranked` 的 SELECT。默认测试不运行。
