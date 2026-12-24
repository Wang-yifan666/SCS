SET NAMES utf8mb4;
USE study_final;

-- 05_roles.sql — 数据库角色与授权

-- 五、角色与授权
-- --------------------------------------------

CREATE ROLE 'final_stu', 'final_tea', 'final_adv', 'final_adm';
GRANT SELECT ON study_final.v_me TO 'final_stu', 'final_tea', 'final_adv', 'final_adm';
GRANT SELECT ON study_final.v_schedule TO 'final_stu', 'final_tea', 'final_adv', 'final_adm';
GRANT SELECT ON study_final.v_available TO 'final_stu';
GRANT SELECT ON study_final.v_my_courses TO 'final_stu';
GRANT SELECT ON study_final.v_my_overview TO 'final_stu';
GRANT SELECT ON study_final.v_current_term TO 'final_stu', 'final_tea', 'final_adv', 'final_adm';
GRANT EXECUTE ON PROCEDURE study_final.sp_contact TO 'final_stu';
GRANT EXECUTE ON PROCEDURE study_final.sp_choose TO 'final_stu';
GRANT EXECUTE ON PROCEDURE study_final.sp_rate TO 'final_stu';
GRANT SELECT ON study_final.v_teacher_courses TO 'final_tea';
GRANT SELECT ON study_final.v_roster TO 'final_tea';
GRANT SELECT ON study_final.v_grade_stats TO 'final_tea';
GRANT SELECT ON study_final.v_ratings TO 'final_tea';
GRANT EXECUTE ON PROCEDURE study_final.sp_grade TO 'final_tea';
-- 班级完整名单（含未选课学生）使用 v_advisees；成绩、统计和排名仍使用 v_tracking 系视图。
GRANT SELECT ON study_final.v_advisees TO 'final_adv';
GRANT SELECT ON study_final.v_tracking TO 'final_adv';
GRANT SELECT ON study_final.v_class_stats TO 'final_adv';
GRANT SELECT ON study_final.v_term_stats TO 'final_adv';
GRANT SELECT ON study_final.v_warning TO 'final_adv';
GRANT SELECT ON study_final.v_focus TO 'final_adv';
GRANT SELECT ON study_final.v_top5 TO 'final_adv';
GRANT SELECT ON study_final.v_scholar TO 'final_adv';
-- 排名接口直接读取 v_ranked；v_scholar 虽依赖 v_ranked，但不能代替该授权。
GRANT SELECT ON study_final.v_ranked TO 'final_adv';
GRANT SELECT ON study_final.v_people TO 'final_adm';
GRANT SELECT ON study_final.v_rights TO 'final_adm';
GRANT SELECT ON study_final.v_changes TO 'final_adm';
GRANT SELECT ON study_final.v_saturation TO 'final_adm';
GRANT SELECT ON study_final.v_choices TO 'final_adm';
GRANT SELECT ON study_final.v_work TO 'final_adm';
GRANT SELECT ON study_final.v_room_use TO 'final_adm';
GRANT SELECT ON study_final.v_ratings TO 'final_adm';
GRANT EXECUTE ON PROCEDURE study_final.sp_audit TO 'final_adm';
GRANT EXECUTE ON PROCEDURE study_final.sp_person TO 'final_adm';
GRANT EXECUTE ON PROCEDURE study_final.sp_course TO 'final_adm';
GRANT EXECUTE ON PROCEDURE study_final.sp_right TO 'final_adm';
GRANT SELECT, INSERT, UPDATE, DELETE ON study_final.major TO 'final_adm';
GRANT SELECT, INSERT, UPDATE, DELETE ON study_final.cohort TO 'final_adm';
GRANT SELECT, INSERT, UPDATE, DELETE ON study_final.term TO 'final_adm';
GRANT SELECT, INSERT, UPDATE, DELETE ON study_final.room TO 'final_adm';
GRANT SELECT, INSERT, UPDATE, DELETE ON study_final.offering TO 'final_adm';
GRANT SELECT, INSERT, UPDATE, DELETE ON study_final.slot TO 'final_adm';
GRANT SELECT, INSERT, UPDATE, DELETE ON study_final.prereq TO 'final_adm';
GRANT SELECT ON study_final.course TO 'final_adm';
