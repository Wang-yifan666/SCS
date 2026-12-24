# 数据库

本目录保存数据库设计交付、安装、授权、样例数据和课设查询脚本。**数据库结构以本目录下的脚本为准**；后端 SQLx 使用的视图与存储过程约定见 [数据库接口契约](../docs/SCS-数据库接口.txt)。

## 文件与执行顺序

| 文件 | 内容 | 是否必需 |
| --- | --- | --- |
| `01_schema.sql` | 建库和 15 张基础表 | 首次安装 |
| `02_views.sql` | 27 个视图 | 首次安装 |
| `03_procedures.sql` | 13 个存储过程 | 首次安装 |
| `04_triggers.sql` | 9 个触发器 | 首次安装 |
| `05_roles.sql` | `final_*` 角色和授权（含 `v_ranked`、`v_advisees`） | 首次安装 |
| `06_seed.sql` | 样例数据；含 A01、A02、A03 三个管理员 | 首次安装 |
| `07_backend_account.sql` | 后端应用账号 `scs_app` 及其授权 | 首次安装 |
| `08_demo_tests.sql` | 课设 B 部分业务测试、对象数量核对，以及依赖 `test_result` 的 Q12、Q31 | 可选，只执行一次 |
| `09_expand_demo.sql` | 课设 C 部分扩充样例：45 名学生、8 名教师、12 门课程、18 个教学班、161 条选课和 161 条评价 | 可选，需先执行 08；可重复执行 |
| `10_report_queries.sql` | 课设 D 部分报告查询，含扩充数据核对 Q32–Q35 | 可选，可重复执行 |
| `11_advisees_view.sql` | 已安装库补丁：新增辅导员完整名单视图 `v_advisees` 并授予 `final_adv` SELECT | 仅升级已有库 |
| `12_teacher_current_term.sql` | 已安装库补丁：`v_teacher_courses` 增加当前学期标记 `is_current` | 仅升级已有库 |
| `13_current_term_view.sql` | 已安装库补丁：新增当前学期视图 `v_current_term` 并授权四个角色 | 仅升级已有库 |

`08_demo_tests.sql` 会写入 `test_result` 并修改样例成绩（T01 将 2504 的成绩从 66 改为 68），不能在生产库或已验收库上执行。`09_expand_demo.sql` 依赖 08 生成的 13 条 `test_result` 记录，执行后会补齐全部选课评价；重复执行时会识别已有扩充数据并跳过。

`11_advisees_view.sql` 只用于升级在 `02_views.sql` / `05_roles.sql` 尚未包含 `v_advisees` 时安装的已有库；全新安装已包含该视图和授权，无需再执行。补丁不硬编码库名，可在目标库上重复执行，具体命令见下文“已有数据库升级”。

`12_teacher_current_term.sql` 只用于升级 `v_teacher_courses` 尚未包含 `is_current` 列的已有库；全新安装的 `02_views.sql` 已包含该列。补丁同样不硬编码库名、可重复执行，且不会改变 `final_tea` 的视图授权。

`13_current_term_view.sql` 只用于升级尚未包含 `v_current_term` 视图和授权的已有库；全新安装的 `02_views.sql` / `05_roles.sql` 已包含。辅导员端通过该视图判断当前学期，补丁会为 `final_stu`、`final_tea`、`final_adv`、`final_adm` 授予 SELECT。

## 首次安装

要求 MySQL 8.0.16 及以上，使用有建库、建例程、建角色和授权权限的 DBA/root 账号。以下命令在仓库根目录执行：

```powershell
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/01_schema.sql"
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/02_views.sql"
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/03_procedures.sql"
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/04_triggers.sql"
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/05_roles.sql"
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/06_seed.sql"
```

执行 `07_backend_account.sql` 前，先把文件里的 `change_me` 改成强密码，并让根目录 `.env` 中的 `DATABASE_URL` 使用同一密码：

```powershell
# 修改 database/07_backend_account.sql 中的密码后再执行
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/07_backend_account.sql"
```

`scs_app` 在业务上拥有四个 `final_*` 角色，但没有 MySQL 级的 `ALL PRIVILEGES`；否则会绕过角色和权限授权。数据库安装仍由 DBA/root 账号执行。若后端和 MySQL 不在同一台机器，请把 `07_backend_account.sql` 中的主机 `127.0.0.1` 改成实际来源地址。

## 已有数据库升级（v_advisees）

辅导员完整班级名单使用 `v_advisees`（当前 ADV 所带班级的全部在籍学生，含未选课学生；空班级返回一行 `sid`、`full_name` 为 NULL 的记录）。该视图和 `final_adv` 授权已写入 `02_views.sql`、`05_roles.sql`，全新安装自动具备；如果库是在加入该视图之前安装的（包括本地当前使用的 `scs_phase2_test`），需由 DBA/root 执行一次补丁：

```powershell
# 在仓库根目录执行；按实际目标库选择一行
mysql -u root -p --default-character-set=utf8mb4 --database=study_final --execute="source database/11_advisees_view.sql"
mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test --execute="source database/11_advisees_view.sql"
```

Bash / cmd 也可以直接重定向输入：

```bash
mysql -u root -p --default-character-set=utf8mb4 --database=study_final < database/11_advisees_view.sql
mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test < database/11_advisees_view.sql
```

执行说明：

- 需要建视图和授权权限；应用账号 `scs_app` 只有 `final_*` 角色，没有 `CREATE VIEW` 和 GRANT 权限，不能执行。补丁由有权限的 DBA 账号（如 root）执行，不依赖应用账号。
- 补丁不写死 `USE study_final`；视图建在当前默认库，授权按 `DATABASE()` 动态限定，因此在 `study_final` 或 `scs_phase2_test` 执行都不会串库。
- 补丁依赖 `05_roles.sql` 已创建的 `final_adv` 角色。重复执行安全（`CREATE OR REPLACE VIEW` + `GRANT`）。
- 执行后可核对：`SHOW CREATE VIEW scs_phase2_test.v_advisees;`、`SHOW GRANTS FOR 'final_adv';`，并模拟辅导员身份查询 `SET ROLE final_adv; CALL sp_set_actor('F01'); SELECT * FROM v_advisees; CALL sp_set_actor(NULL); SET ROLE NONE;`。空班级应返回一行 `sid`、`full_name` 为 NULL 的记录。
- 视图部署后，还需部署包含本次后端改动的构建并重启后端（辅导员班级名单接口改为读取 `v_advisees`）；旧后端不会使用该视图。

## 已有数据库升级（v_teacher_courses 当前学期标记）

教师工作台默认只展示当前学期教学班。`v_teacher_courses` 新增的 `is_current` 列按与 `v_my_overview` 相同的规则标记当前学期；全新安装已包含，已有库执行一次补丁：

```powershell
mysql -u root -p --default-character-set=utf8mb4 --database=study_final --execute="source database/12_teacher_current_term.sql"
mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test --execute="source database/12_teacher_current_term.sql"
```

执行后可用 `SET ROLE final_tea; CALL sp_set_actor('T01'); SELECT tid,oid,is_current FROM v_teacher_courses;` 核对。后端会读取并返回 `is_current`，前端据此默认筛选当前学期；旧后端不读取该列。

## 已有数据库升级（v_current_term 当前学期视图）

辅导员工作台默认只展示当前学期数据，当前学期由 `v_current_term` 按 `NOW()` 落在学期起止日期内取 `starts` 最新的一条；没有进行中的学期时接口返回 `null`。全新安装已包含该视图，已有库执行一次补丁：

```powershell
mysql -u root -p --default-character-set=utf8mb4 --database=study_final --execute="source database/13_current_term_view.sql"
mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test --execute="source database/13_current_term_view.sql"
```

执行后可用 `SET ROLE final_adv; SELECT * FROM v_current_term;` 核对。后端新增 `GET /api/v1/counselor/current-term`，前端据此筛选当前学期数据，并可通过学期下拉列表切换查看其他学期。

## 默认初始密码与强制改密

所有账号的默认初始密码为：

```text
STGU@<uid>
```

例如 `STGU@2501`、`STGU@T01`、`STGU@A01`。管理员新建学生、教师、辅导员时，后端会自动写入 `Argon2(STGU@uid)` 并把 `must_change_password` 置为 1；账号仍为 PENDING，需先审核通过，首次登录后再强制改密。

首次安装完成 `01`–`07` 后，在 `backend` 目录执行一次部署初始化命令，把样例数据的空密码账号（含 A01–A03、教师、辅导员和全部学生）统一设为默认初始密码：

```powershell
$env:SCS_BOOTSTRAP_DATABASE_URL = 'mysql://scs_app:修改后的密码@127.0.0.1:3306/study_final'
cargo run --bin init-accounts
```

- 该命令只处理 `password_hash IS NULL` 的账号，不覆盖已经设置的密码；可重复执行。
- 初始化后所有样例账号都可用 `STGU@uid` 登录，首次登录必须改密；改密前业务接口返回 403 `PASSWORD_CHANGE_REQUIRED`。
- 执行 `09_expand_demo.sql` 后会新增一批样例账号，需要再次运行 `init-accounts`。
- 旧的 `init-admin` 命令保留为可选入口：需要给管理员设置自定义密码时使用；它同样会把 `must_change_password` 置为 1。
- 旧的 `POST /auth/register` 首次设密入口保留为兼容路径，只适用于没有初始密码的 PENDING 账号；默认流程不依赖它。

## 管理员与演示数据

样例管理员为：

- `A01`：拥有 STU、TEA、ADV、COURSE 全部管理权限；
- `A02`：拥有 STU、TEA、COURSE 权限；
- `A03`：拥有 ADV、COURSE 权限。

三个管理员与全部样例账号的初始密码都是 `STGU@uid`，由上面的 `init-accounts` 命令写入。首次登录后必须先改密，才能进入管理员或业务工作台。`init-admin` 只作为需要自定义管理员密码时的补充方式，不再要求逐个管理员执行。

## 演示测试与报告查询

```powershell
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/08_demo_tests.sql"
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/09_expand_demo.sql"
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/10_report_queries.sql"
```

基础样例为 9 名学生；执行 08 和 09 后扩充为 45 名学生、8 名教师、12 门课程、18 个教学班、161 条选课和 161 条评价。只做基础演示时可以跳过 09，直接执行 10 中不依赖扩充数据的查询。

真实 MySQL 后端集成测试需要独立的测试库和与 `scs_app` 相同权限的测试账号。测试库需已包含 `v_advisees` 视图及 `final_adv` 的 SELECT 授权：全新安装自动具备，已有库执行 `11_advisees_view.sql` 补丁（例如 `--database=scs_phase2_test`）。测试会修改数据，不能对正在使用的演示库执行。配置方法见 [Phase2-auth.md](../docs/Phase2-auth.md) 的“验证”部分。

## 设计说明

范式、ER 图、完整性约束、安全设计、并发控制以及备份恢复方案见 [数据库设计说明](../docs/数据库设计说明.md)。

## 说明

- 本目录的脚本由《学业过程管理系统最终版.sql》的 A、B、C 三部分，以及扩充数据版中的 C（扩充样例）和 D（报告查询）合并后按执行阶段拆分。
- 表结构、视图、存储过程、触发器、角色授权和样例数据均在事务性变更前经过评审；修改前先确认新的脚本可以从未经修改的 MySQL 空库执行。
- 当前没有使用 `backend/migrations/`，数据库初始化以本目录脚本为准。
