SET NAMES utf8mb4;
USE study_final;

-- 02_views.sql — 27 个视图

-- 二、视图（27 个）
-- --------------------------------------------

-- 01  当前用户  v_me
CREATE VIEW v_me AS
SELECT a.uid, a.full_name, a.kind, a.phone, a.email
FROM account a, app_session s
WHERE a.uid = s.uid AND s.conn_id = CONNECTION_ID()
    AND a.state = 'ACTIVE' AND s.expires_at > UTC_TIMESTAMP();

-- 02  开课与容量  v_load
CREATE VIEW v_load AS
SELECT f.tid, f.oid, f.code, c.title, c.credits, f.section_no, f.teacher, a.full_name AS teacher_name,
       f.capacity, COUNT(e.sid) AS taken, f.capacity-COUNT(e.sid) AS free_seats,
       ROUND(100*COUNT(e.sid)/f.capacity, 2) AS fill_pct, f.deadline
FROM offering f
JOIN course c ON c.code = f.code
JOIN account a ON a.uid = f.teacher
LEFT JOIN enrollment e ON e.oid = f.oid
GROUP BY f.tid, f.oid, f.code, c.title, c.credits, f.section_no, f.teacher, a.full_name, f.capacity, f.deadline;

-- 03  可选课程  v_available
CREATE VIEW v_available AS
SELECT l.*
FROM v_load l
JOIN term t ON t.tid = l.tid
CROSS JOIN v_me m
WHERE m.kind = 'STU'
  AND NOW() BETWEEN t.opens AND t.closes
  AND l.free_seats > 0
  AND NOT EXISTS (
      SELECT 1
      FROM enrollment e
      JOIN offering f ON e.oid = f.oid
      WHERE e.sid = m.uid AND f.code = l.code AND f.tid = l.tid
  )
  AND NOT EXISTS (
      SELECT 1
      FROM prereq p
      WHERE p.code = l.code
        AND NOT EXISTS (
            SELECT 1
            FROM enrollment e
            JOIN offering f ON f.oid = e.oid
            JOIN term h ON h.tid = f.tid
            WHERE e.sid = m.uid AND f.code = p.required_code
              AND h.ends < t.starts AND e.score >= 60
        )
  );

-- 04  课程表  v_schedule
CREATE VIEW v_schedule AS
SELECT l.tid, l.oid, l.code, l.title, l.teacher_name, s.lesson_day, s.period_no, s.rid
FROM v_load l
JOIN slot s ON l.oid = s.oid
CROSS JOIN v_me;

-- 05  学生已选课程  v_my_courses
CREATE VIEW v_my_courses AS
SELECT l.tid, l.oid, l.code, l.title, l.credits, l.teacher_name, e.chosen_at, e.score, v.stars
FROM v_me m
JOIN enrollment e ON m.uid = e.sid
JOIN v_load l ON e.oid = l.oid
LEFT JOIN evaluation v ON v.sid = e.sid AND v.oid = e.oid
WHERE m.kind = 'STU';

-- 06  教师的教学班  v_teacher_courses
-- is_current 按与 v_my_overview 相同的规则标记当前学期，供教师工作台默认筛选。
CREATE VIEW v_teacher_courses AS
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

-- 07  选课名单  v_roster
CREATE VIEW v_roster AS
SELECT l.tid, l.oid, l.title, e.sid, a.full_name, s.cid, e.score
FROM v_teacher_courses l
JOIN enrollment e ON e.oid = l.oid
JOIN account a ON a.uid = e.sid
JOIN student s ON s.sid = e.sid;

-- 08  教学班成绩统计  v_grade_stats
CREATE VIEW v_grade_stats AS
SELECT l.tid, l.oid, l.title, COUNT(e.score) AS graded,
    ROUND(AVG(e.score), 2) AS mean_score, MAX(e.score) AS highest, MIN(e.score) AS lowest,
    ROUND(100*AVG(e.score >= 60), 2) AS pass_pct,
    COUNT(CASE WHEN e.score >= 90 THEN 1 END) AS b90,
    COUNT(CASE WHEN e.score >= 80 AND e.score < 90 THEN 1 END) AS b80,
    COUNT(CASE WHEN e.score >= 70 AND e.score < 80 THEN 1 END) AS b70,
    COUNT(CASE WHEN e.score >= 60 AND e.score < 70 THEN 1 END) AS b60,
    COUNT(CASE WHEN e.score < 60 THEN 1 END) AS fail_n
FROM v_teacher_courses l
LEFT JOIN enrollment e ON l.oid = e.oid
GROUP BY l.tid, l.oid, l.title;

-- 09  课程评价统计  v_ratings
CREATE VIEW v_ratings AS
SELECT f.tid, f.oid, f.code, COUNT(v.stars) AS votes, ROUND(AVG(v.stars), 2) AS mean_stars
FROM offering f
LEFT JOIN evaluation v ON v.oid = f.oid
CROSS JOIN v_me m
WHERE m.kind = 'ADM' OR (m.kind = 'TEA' AND f.teacher = m.uid)
GROUP BY f.tid, f.oid, f.code;

-- 10  人员档案  v_people
CREATE VIEW v_people AS
SELECT a.uid, a.full_name, a.kind, a.state, a.reviewer, a.reviewed_at, s.cid,
       a.must_change_password
FROM account a
LEFT JOIN student s ON a.uid = s.sid
CROSS JOIN v_me m
WHERE m.kind = 'ADM';

-- 11  管理权限  v_rights
CREATE VIEW v_rights AS
SELECT r.*
FROM manage_right r
CROSS JOIN v_me m
WHERE m.kind = 'ADM';

-- 12  成绩修改记录  v_changes
CREATE VIEW v_changes AS
SELECT g.*
FROM grade_log g
CROSS JOIN v_me m
WHERE m.kind = 'ADM';

-- 13  课程饱和度  v_saturation
CREATE VIEW v_saturation AS
SELECT l.*
FROM v_load l
CROSS JOIN v_me m
WHERE m.kind = 'ADM';

-- 14  选课明细  v_choices
CREATE VIEW v_choices AS
SELECT e.sid, a.full_name, s.cid, l.tid, l.oid, l.code, l.title, e.chosen_at
FROM enrollment e
JOIN student s ON e.sid = s.sid
JOIN account a ON a.uid = e.sid
JOIN v_saturation l ON l.oid = e.oid;

-- 15  教师工作量  v_work
CREATE VIEW v_work AS
SELECT l.tid, l.teacher, l.teacher_name, COUNT(DISTINCT l.code) AS courses,
  COUNT(DISTINCT l.oid) AS sections, COUNT(s.oid) AS periods
FROM v_saturation l
LEFT JOIN slot s ON l.oid = s.oid
GROUP BY l.tid, l.teacher, l.teacher_name;

-- 16  教室占用  v_room_use
CREATE VIEW v_room_use AS
SELECT t.tid, r.rid, COUNT(s.oid) AS periods
FROM room r
CROSS JOIN term t
CROSS JOIN v_me m
LEFT JOIN offering f ON f.tid = t.tid
LEFT JOIN slot s ON s.oid = f.oid AND s.rid = r.rid
WHERE m.kind = 'ADM'
GROUP BY t.tid, r.rid;

-- 17  辅导员所带班级的成绩  v_tracking
CREATE VIEW v_tracking AS
SELECT h.cid, h.cname, e.sid, a.full_name, f.tid, f.oid, f.code, c.title, e.score,
    CASE WHEN e.score IS NULL THEN '待录入' WHEN e.score < 60 THEN '不及格' ELSE '及格' END AS result_flag
FROM v_me m
JOIN cohort h ON h.advisor = m.uid
JOIN student s ON s.cid = h.cid
JOIN account a ON a.uid = s.sid
JOIN enrollment e ON e.sid = s.sid
JOIN offering f ON f.oid = e.oid
JOIN course c ON c.code = f.code
WHERE m.kind = 'ADV';

-- 18  辅导员所带班级的全部在籍学生  v_advisees
-- 在籍以 student 学籍记录为准（不按 account.state 过滤）；LEFT JOIN 使空班级也返回一行，
-- 此时 sid、full_name 为 NULL，供班级列表显示 0 人，并让空班级接口仍可访问。
CREATE VIEW v_advisees AS
SELECT h.cid, h.cname, s.sid, a.full_name
FROM v_me m
JOIN cohort h ON h.advisor = m.uid
LEFT JOIN student s ON s.cid = h.cid
LEFT JOIN account a ON a.uid = s.sid
WHERE m.kind = 'ADV';

-- 19  班级成绩统计  v_class_stats
CREATE VIEW v_class_stats AS
SELECT cid, tid, COUNT(score) AS graded, ROUND(AVG(score), 2) AS mean_score,
  ROUND(100*AVG(score >= 60), 2) AS pass_pct
FROM v_tracking
GROUP BY cid, tid;

-- 20  学生学期成绩  v_term_stats
CREATE VIEW v_term_stats AS
SELECT cid, tid, sid, full_name, COUNT(*) AS selected_n, COUNT(score) AS graded,
  ROUND(AVG(score), 2) AS mean_score, COUNT(DISTINCT CASE WHEN score < 60 THEN code END) AS fail_n
FROM v_tracking
GROUP BY cid, tid, sid, full_name;

-- 21  学业预警  v_warning
CREATE VIEW v_warning AS
SELECT *
FROM v_term_stats
WHERE fail_n > 0;

-- 22  两门及以上不及格  v_focus
CREATE VIEW v_focus AS
SELECT *
FROM v_warning
WHERE fail_n >= 2;

-- 23  不及格人数前五的课程  v_top5
CREATE VIEW v_top5 AS
SELECT *
FROM (
    SELECT cid, tid, code, title, COUNT(DISTINCT sid) AS fail_students,
           ROW_NUMBER() OVER (
               PARTITION BY cid, tid
               ORDER BY COUNT(DISTINCT sid) DESC, code
           ) AS pos
    FROM v_tracking
    WHERE score < 60
    GROUP BY cid, tid, code, title
) x
WHERE pos <= 5;

-- 24  班级排名  v_ranked
CREATE VIEW v_ranked AS
SELECT cid, tid, sid, full_name, ROUND(AVG(score), 2) AS mean_score,
  COUNT(CASE WHEN score < 60 THEN 1 END) AS fail_n,
  ROW_NUMBER() OVER(PARTITION BY cid, tid ORDER BY AVG(score) DESC, sid) AS pos
FROM v_tracking
GROUP BY cid, tid, sid, full_name
HAVING COUNT(*) = COUNT(score);

-- 25  奖学金候选人  v_scholar
CREATE VIEW v_scholar AS
SELECT *
FROM v_ranked
WHERE fail_n = 0;

-- 26  学生工作台概览  v_my_overview
-- 当前登录学生本人；当前学期按 NOW() 落在 term 的起止日期内取最新一条，没有则为 NULL。
CREATE VIEW v_my_overview AS
SELECT m.uid, m.full_name, ma.mname AS major, c.cid AS cohort, c.cname AS cohort_name,
       c.advisor, adv.full_name AS advisor_name,
       t.tid, t.starts, t.ends, t.opens, t.closes
FROM v_me m
JOIN student s ON s.sid = m.uid
JOIN cohort c ON c.cid = s.cid
JOIN major ma ON ma.mid = c.mid
LEFT JOIN account adv ON adv.uid = c.advisor
LEFT JOIN (
    SELECT tid, starts, ends, opens, closes
    FROM term
    WHERE NOW() BETWEEN starts AND ends
    ORDER BY starts DESC
    LIMIT 1
) t ON TRUE
WHERE m.kind = 'STU';

-- 27  当前学期  v_current_term
-- 与 v_my_overview 的当前学期规则一致：NOW() 落在起止日期内，有多个时取 starts 最新的一条。
CREATE VIEW v_current_term AS
SELECT tid, starts, ends, opens, closes
FROM term
WHERE NOW() BETWEEN starts AND ends
ORDER BY starts DESC
LIMIT 1;
