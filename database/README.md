# 数据库

本目录保存数据库设计交付、安装、授权、样例数据和课设查询脚本。**数据库结构以本目录下的脚本为准**；后端 SQLx 使用的视图与存储过程约定见 [数据库接口契约](../docs/SCS-数据库接口.txt)。

## 文件与执行顺序

| 文件 | 内容 | 是否必需 |
| --- | --- | --- |
| `01_schema.sql` | 建库和 15 张基础表 | 首次安装 |
| `02_views.sql` | 24 个视图 | 首次安装 |
| `03_procedures.sql` | 13 个存储过程 | 首次安装 |
| `04_triggers.sql` | 9 个触发器 | 首次安装 |
| `05_roles.sql` | `final_*` 角色和授权（含 `v_ranked`） | 首次安装 |
| `06_seed.sql` | 样例数据；含 A01、A02、A03 三个管理员 | 首次安装 |
| `07_backend_account.sql` | 后端应用账号 `scs_app` 及其授权 | 首次安装 |
| `08_demo_tests.sql` | 课设 B 部分业务测试、对象数量核对，以及依赖 `test_result` 的 Q12、Q31 | 可选，只执行一次 |
| `09_expand_demo.sql` | 课设 C 部分扩充样例：45 名学生、8 名教师、12 门课程、18 个教学班、161 条选课和 161 条评价 | 可选，需先执行 08；可重复执行 |
| `10_report_queries.sql` | 课设 D 部分报告查询，含扩充数据核对 Q32–Q35 | 可选，可重复执行 |

`08_demo_tests.sql` 会写入 `test_result` 并修改样例成绩（T01 将 2504 的成绩从 66 改为 68），不能在生产库或已验收库上执行。`09_expand_demo.sql` 依赖 08 生成的 13 条 `test_result` 记录，执行后会补齐全部选课评价；重复执行时会识别已有扩充数据并跳过。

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

`scs_app` 在业务上拥有四个 `final_*` 角色，但没有 MySQL 级的 `ALL PRIVILEGES`；否则会绕过角色和视图授权。数据库安装仍由 DBA/root 账号执行。若后端和 MySQL 不在同一台机器，请把 `07_backend_account.sql` 中的主机 `127.0.0.1` 改成实际来源地址。

## 管理员与演示数据

样例管理员为：

- `A01`：拥有 STU、TEA、ADV、COURSE 全部管理权限；
- `A02`：拥有 STU、TEA、COURSE 权限；
- `A03`：拥有 ADV、COURSE 权限。

三个管理员初始都没有应用密码。其密码只能通过后端部署命令初始化（命令会从终端隐藏输入），在 `backend` 目录分别为每个账号执行：

```powershell
$env:SCS_BOOTSTRAP_DATABASE_URL = 'mysql://scs_app:修改后的密码@127.0.0.1:3306/study_final'
cargo run --bin init-admin -- A01
cargo run --bin init-admin -- A02
cargo run --bin init-admin -- A03
```

该命令只更新 ACTIVE 管理员账号为空的密码哈希。使用完可清除这个临时环境变量。

学生、教师、辅导员样例账号（如 `2501`、`T01`、`F01`）同样没有应用密码。当前应用流程中，学生、教师、辅导员账号由管理员建档为 PENDING 后，由本人通过首次设密接口设置密码，再由管理员审核。目前没有为已激活的非管理员样例账号设置密码的应用接口；直接使用这些 ACTIVE 样例账号登录前，需要由部署人员补密码哈希（仅用于本地演示）。

## 演示测试与报告查询

```powershell
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/08_demo_tests.sql"
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/09_expand_demo.sql"
mysql -u root -p --default-character-set=utf8mb4 --execute="source database/10_report_queries.sql"
```

基础样例为 9 名学生；执行 08 和 09 后扩充为 45 名学生、8 名教师、12 门课程、18 个教学班、161 条选课和 161 条评价。只做基础演示时可以跳过 09，直接执行 10 中不依赖扩充数据的查询。

真实 MySQL 后端集成测试需要独立的测试库和与 `scs_app` 相同权限的测试账号。测试会修改数据，不能对正在使用的演示库执行。配置方法见 [Phase2-auth.md](../docs/Phase2-auth.md) 的“验证”部分。

## 设计说明

范式、ER 图、完整性约束、安全设计、并发控制以及备份恢复方案见 [数据库设计说明](../docs/数据库设计说明.md)。

## 说明

- 本目录的脚本由《学业过程管理系统最终版.sql》的 A、B、C 三部分，以及扩充数据版中的 C（扩充样例）和 D（报告查询）合并后按执行阶段拆分。
- 表结构、视图、存储过程、触发器、角色授权和样例数据均在事务性变更前经过评审；修改前先确认新的脚本可以从未经修改的 MySQL 空库执行。
- 当前没有使用 `backend/migrations/`，数据库初始化以本目录脚本为准。
