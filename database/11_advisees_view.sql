-- 11_advisees_view.sql — 已安装数据库的可部署补丁：v_advisees 视图与 final_adv 授权
--
-- 用途：为在 02_views.sql / 05_roles.sql 加入 v_advisees 之前已安装的库补齐辅导员
--       完整班级名单视图。全新安装（01–07）已包含该视图和授权，无需再执行本文件；
--       本补丁可重复执行（CREATE OR REPLACE + GRANT 均为幂等操作）。
--
-- 执行身份：需要 CREATE VIEW、DROP（覆盖已有视图时）权限，以及向 final_adv 授予
--           SELECT 的权限（GRANT OPTION / ROLE_ADMIN / root）。应用账号 scs_app
--           只有 final_* 角色，没有建视图和授权权限，不能执行本补丁。
-- 目标库：不硬编码库名，也不会写死 USE。请在连接时用 --database 指定目标库（或先
--         USE 目标库）；未选择默认库时 CREATE VIEW 会因 “No database selected” 失败。
-- 前提：目标库已按 05_roles.sql 创建 final_adv 角色，且已存在 v_me、cohort、student、
--       account 等对象。补丁不会创建角色，也不会改动其他视图或授权。
--
-- 执行示例（在仓库根目录，mysql 客户端需能读到脚本文件）：
--   Bash / cmd：
--     mysql -u root -p --default-character-set=utf8mb4 --database=study_final < database/11_advisees_view.sql
--     mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test < database/11_advisees_view.sql
--   Windows PowerShell（不支持 < 重定向，使用 --execute="source ..."）：
--     mysql -u root -p --default-character-set=utf8mb4 --database=study_final --execute="source database/11_advisees_view.sql"
--     mysql -u root -p --default-character-set=utf8mb4 --database=scs_phase2_test --execute="source database/11_advisees_view.sql"
--
-- 执行后验证（把库名换成实际目标库）：
--   SHOW CREATE VIEW scs_phase2_test.v_advisees;
--   SHOW GRANTS FOR 'final_adv';
--   SET ROLE final_adv; CALL sp_set_actor('F01'); SELECT * FROM v_advisees; CALL sp_set_actor(NULL); SET ROLE NONE;
--   预期 F01 的 C1 返回全部在籍学生；空班级返回一行 sid、full_name 为 NULL 的记录。

SET NAMES utf8mb4;

-- 在“当前默认库”中创建或替换视图。视图内的 v_me、cohort、student、account 均为
-- 未限定名，会绑定到创建时的默认库，因此换库执行不会误连 study_final。
CREATE OR REPLACE VIEW v_advisees AS
SELECT h.cid, h.cname, s.sid, a.full_name
FROM v_me m
JOIN cohort h ON h.advisor = m.uid
LEFT JOIN student s ON s.cid = h.cid
LEFT JOIN account a ON a.uid = s.sid
WHERE m.kind = 'ADV';

-- 视图名不带库限定，始终建在当前默认库；授权必须限定在当前库，避免在
-- scs_phase2_test 执行时把权限授到 study_final，因此用 DATABASE() 动态生成 GRANT。
SET @scs_advisees_grant = CONCAT(
    'GRANT SELECT ON `',
    REPLACE(DATABASE(), '`', '``'),
    '`.`v_advisees` TO ''final_adv'''
);
PREPARE scs_advisees_grant_stmt FROM @scs_advisees_grant;
EXECUTE scs_advisees_grant_stmt;
DEALLOCATE PREPARE scs_advisees_grant_stmt;
SET @scs_advisees_grant = NULL;

SELECT DATABASE() AS 目标库,
       'v_advisees 已创建，并已授予 final_adv SELECT' AS 执行结果;
