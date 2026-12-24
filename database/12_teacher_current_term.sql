-- 12_teacher_current_term.sql — 已安装数据库的可部署补丁：教师教学班视图增加当前学期标记
--
-- 用途：为 v_teacher_courses 增加 is_current 列（1 表示当前学期，0 表示历史或未来学期），
--       供教师端默认只展示当前学期。全新安装的 02_views.sql 已包含该列，无需执行；
--       本补丁可重复执行，并保留 final_tea 在视图上的现有 SELECT 授权。
--
-- 执行身份：需要 CREATE VIEW / DROP 权限（覆盖已有视图）。应用账号 scs_app 只有
--           final_* 角色，没有建视图权限，不能执行；请由 DBA/root 执行。
-- 目标库：不硬编码库名，也不会写死 USE。请在连接时用 --database 指定目标库。
-- 前提：目标库已有 term 表、v_me、v_load 和 v_teacher_courses。
--
-- 执行示例（在仓库根目录）：
--   Windows PowerShell：
--     mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test --execute="source database/12_teacher_current_term.sql"
--   Bash / cmd：
--     mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test < database/12_teacher_current_term.sql
--
-- 执行后验证：
--   SHOW CREATE VIEW scs_phase2_test.v_teacher_courses;
--   SET ROLE final_tea; CALL sp_set_actor('T01'); SELECT tid,oid,is_current FROM v_teacher_courses;
--   CALL sp_set_actor(NULL); SET ROLE NONE;
--   预期 S2 教学班 is_current=1，S1 教学班 is_current=0。

SET NAMES utf8mb4;

-- 当前学期规则与 02_views.sql 中 v_my_overview 保持一致：NOW() 落在起止日期内，
-- 有多个时取 starts 最新的一条；没有进行中的学期时，所有教学班 is_current=0。
CREATE OR REPLACE VIEW v_teacher_courses AS
SELECT l.*, (ct.tid IS NOT NULL) AS is_current
FROM v_load l
JOIN v_me m ON m.uid = l.teacher
LEFT JOIN (
    SELECT tid
    FROM term
    WHERE NOW() BETWEEN starts AND ends
    ORDER BY starts DESC
    LIMIT 1
) ct ON ct.tid = l.tid
WHERE m.kind = 'TEA';

SELECT DATABASE() AS 目标库,
       'v_teacher_courses 已更新，包含 is_current 列' AS 执行结果;
