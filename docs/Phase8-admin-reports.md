# 管理员：报表与改分日志

本文件记录管理员报表接口。前缀为 `/api/v1`，响应统一为 `{ code, message, data }`。所有接口只允许 ACTIVE ADM 访问；若管理员尚未完成首次改密，请求会返回 403 `PASSWORD_CHANGE_REQUIRED`（见 [Phase2-auth.md](Phase2-auth.md)）。后端以 `final_adm` 角色读取 `v_choices`、`v_saturation`、`v_work`、`v_room_use`、`v_ratings`、`v_changes`。

这些报表接口只要求管理员身份，不再按 `manage_right` 细分；`manage_right` 仍只用于人员、课程等业务维护过程。

## 选课明细

`GET /api/v1/admin/reports/choices`

```json
{"code":"OK","message":"Success","data":[{"sid":"2501","full_name":"方晴","cid":"C1","tid":"S2","oid":101,"code":"DB","title":"数据库原理","chosen_at":"2026-12-23T02:44:59"}]}
```

所有选课记录，按 `tid, oid, sid` 排序；chosen_at 输出到秒。

## 课程饱和度

`GET /api/v1/admin/reports/saturation`

```json
{"code":"OK","message":"Success","data":[{"tid":"S2","oid":101,"code":"DB","title":"数据库原理","credits":3.0,"section_no":1,"teacher":"T01","teacher_name":"周文","capacity":10,"taken":7,"free_seats":3,"fill_pct":70.0,"deadline":"2027-04-02T12:00:00"}]}
```

所有教学班的容量、已选人数、剩余名额和填充率。fill_pct 为 0–100；包含已满和无人选的教学班。

## 教师工作量

`GET /api/v1/admin/reports/teacher-workload`

```json
{"code":"OK","message":"Success","data":[{"tid":"S2","teacher":"T01","teacher_name":"周文","courses":2,"sections":3,"periods":4}]}
```

按学期和教师分组：courses 为不同课程门数，sections 为教学班数，periods 为排课节次数。没有排课的教师 periods 为 0。

## 教室占用

`GET /api/v1/admin/reports/room-usage`

```json
{"code":"OK","message":"Success","data":[{"tid":"S2","rid":"A101","periods":3}]}
```

按学期和教室给出已排节次数。写入时是每个学期 × 每个教室的完整组合，因此包含 periods 为 0 的记录。

## 评价统计

`GET /api/v1/admin/reports/ratings`

```json
{"code":"OK","message":"Success","data":[{"tid":"S2","oid":101,"code":"DB","votes":2,"mean_stars":4.5}]}
```

所有教学班的评价人数和平均星级。尚无评价时 votes 为 0、mean_stars 为 null。只提供聚合统计，不提供逐条评语。

## 改分日志

`GET /api/v1/admin/grade-changes`

可选查询参数：

- `sid`：按学生学号筛选；
- `oid`：按教学班编号筛选；
- 两者可同时使用；不传时返回全部记录。

```json
{"code":"OK","message":"Success","data":[{"log_id":3,"sid":"2507","oid":101,"tid":"S2","editor":"T01","changed_at":"2026-12-22T19:19:17","old_score":84.0,"new_score":85.0,"reason":"测试复核"}]}
```

- 数据来自 `v_changes`（`grade_log`），按变更时间倒序、log_id 倒序；同一秒内用 log_id 区分顺序。
- changed_at 在库中是微秒精度，接口统一输出到秒；需要精确顺序时以 log_id 为准。
- 只有通过 `sp_grade` 修改已有成绩才会生成日志；首次录入不产生改分日志。
- 无效的 sid 或 oid 返回 400 `INVALID_INPUT`；未知查询参数也返回 400。

## 查询约定

- 除改分日志的 `sid`/`oid` 外，报表接口当前不读取筛选参数，也不分页。
- 所有报表行都带 tid；改分日志通过 `oid` 关联 `offering` 补充 tid。前端报表中心默认展示当前学期，并可通过学期下拉列表切换，所有标签页与 CSV 导出都按所选学期筛选。
- 接口只读，不修改任何业务数据。

## 错误汇总

| HTTP | code | 含义 |
| --- | --- | --- |
| 400 | INVALID_INPUT | 查询参数格式或取值不合法 |
| 401 | UNAUTHORIZED | 未登录或令牌失效 |
| 403 | FORBIDDEN | 非管理员 |
| 503 | DATABASE_UNAVAILABLE | 数据库连接或未映射的数据库错误 |

## 验证

真实 MySQL 集成测试覆盖五个报表接口、改分日志列表、sid/oid 组合筛选、无效 oid 和查询解析失败：

```powershell
$env:SCS_TEST_DATABASE_URL = 'mysql://user:password@127.0.0.1:3306/scs_phase2_test'
cargo test --test reports_mysql -- --ignored --exact
```

测试会重置 A01 的测试密码；默认测试不运行。
