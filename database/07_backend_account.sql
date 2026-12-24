SET NAMES utf8mb4;

-- 07_backend_account.sql — 后端应用数据库账号
-- 执行前请把 change_me 改成强密码，并让根目录 .env 的 DATABASE_URL 使用同一密码。
-- 这里创建的是业务上拥有全部四类 final_* 角色的应用账号；它没有 MySQL 级的
-- ALL PRIVILEGES，避免绕过角色授权。数据库安装和授权仍由 DBA/root 账号执行。

CREATE USER 'scs_app'@'127.0.0.1' IDENTIFIED BY 'change_me';

GRANT SELECT, UPDATE ON study_final.account TO 'scs_app'@'127.0.0.1';
GRANT SELECT ON study_final.v_me TO 'scs_app'@'127.0.0.1';
GRANT EXECUTE ON PROCEDURE study_final.sp_set_actor TO 'scs_app'@'127.0.0.1';
GRANT final_stu, final_tea, final_adv, final_adm TO 'scs_app'@'127.0.0.1';
SET DEFAULT ROLE NONE TO 'scs_app'@'127.0.0.1';
