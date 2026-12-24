-- 13_current_term_view.sql — 已安装数据库的可部署补丁：当前学期视图与角色授权
--
-- 用途：新增 v_current_term 视图，供辅导员端默认筛选当前学期数据（教师端已通过
--       v_teacher_courses.is_current 获取当前学期标记）。全新安装的 02_views.sql /
--       05_roles.sql 已包含该视图和授权，无需执行；本补丁可重复执行。
--
-- 执行身份：需要 CREATE VIEW / DROP 权限及向 final_* 授予 SELECT 的权限
--           （ROLE_ADMIN 或 root）。应用账号 scs_app 不能执行本补丁。
-- 目标库：不硬编码库名，不会写死 USE。请在连接时用 --database 指定目标库。
-- 前提：目标库已有 term 表及 final_stu / final_tea / final_adv / final_adm 角色。
--
-- 执行示例（在仓库根目录）：
--   Windows PowerShell：
--     mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test --execute="source database/13_current_term_view.sql"
--   Bash / cmd：
--     mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test < database/13_current_term_view.sql
--
-- 执行后验证：
--   SET ROLE final_adv; SELECT * FROM v_current_term; SET ROLE NONE;
--   预期返回当前学期（NOW() 落在 starts 与 ends 之间、starts 最新的一条），没有则返回空。

SET NAMES utf8mb4;

CREATE OR REPLACE VIEW v_current_term AS
SELECT tid, starts, ends, opens, closes
FROM term
WHERE NOW() BETWEEN starts AND ends
ORDER BY starts DESC
LIMIT 1;

SET @scs_current_term_grant = CONCAT(
    'GRANT SELECT ON `',
    REPLACE(DATABASE(), '`', '``'),
    '`.`v_current_term` TO ''final_stu'', ''final_tea'', ''final_adv'', ''final_adm'''
);
PREPARE scs_current_term_grant_stmt FROM @scs_current_term_grant;
EXECUTE scs_current_term_grant_stmt;
DEALLOCATE PREPARE scs_current_term_grant_stmt;
SET @scs_current_term_grant = NULL;

SELECT DATABASE() AS 目标库,
       'v_current_term 已创建，并已授予四个 final_* 角色 SELECT' AS 执行结果;
