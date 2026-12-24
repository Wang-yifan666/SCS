SET NAMES utf8mb4;
USE study_final;

-- 10_report_queries.sql — 可选：课设 D 部分按实验报告排列的查询，可重复执行

-- 2.4  物理结构设计
-- --------------------------------------------

-- [Q01]  2.4  选课表索引
SHOW INDEX FROM enrollment;

-- [Q02]  2.4  按学号查询的执行计划
EXPLAIN SELECT oid, score
FROM enrollment
WHERE sid = '2502';

-- [Q03]  2.4  按教学班号统计的执行计划
EXPLAIN SELECT COUNT(*)
FROM enrollment
WHERE oid = 101;

-- 6.1  建立数据库和基本表
-- --------------------------------------------

-- [Q04]  6.1.1  选课表结构
DESC enrollment;

-- [Q05]  6.1.2  账号表结构
DESC account;

-- [Q06]  6.1.2  学生 2502 的密码设置状态
SELECT uid, kind, state,
       CASE WHEN NULLIF(TRIM(password_hash), '') IS NULL THEN '未设置'
            ELSE '已设置' END AS 密码状态
FROM account
WHERE uid = '2502';

-- [Q07]  6.1.3  基本表清单
SHOW FULL TABLES WHERE Table_type = 'BASE TABLE';

-- [Q07a]  6.1.3  视图清单
SHOW FULL TABLES WHERE Table_type = 'VIEW';

-- [Q07b]  6.1.3  存储过程清单
SHOW PROCEDURE STATUS WHERE Db = 'study_final';

-- [Q07c]  6.1.3  触发器清单
SHOW TRIGGERS;

-- 6.2  用户权限的设置
-- --------------------------------------------

-- [Q08]  6.2.3  学生角色权限
SHOW GRANTS FOR 'final_stu';

-- [Q09]  6.2.3  教师角色权限
SHOW GRANTS FOR 'final_tea';

-- 6.3  选课、退课和课程评价
-- --------------------------------------------

-- [Q10]  6.3.1  查询教学班容量和选课人数
SELECT capacity AS 容量,
       (SELECT COUNT(*) FROM enrollment WHERE oid = 104) AS 已选人数
FROM offering
WHERE oid = 104;

-- [Q11]  6.3.2  查询学生尚未通过的先修课程
SELECT code, title
FROM course
WHERE code IN
      (SELECT required_code
       FROM prereq
       WHERE code = 'LAB')
  AND code NOT IN
      (SELECT O.code
       FROM enrollment E, offering O, term T
       WHERE E.oid = O.oid AND O.tid = T.tid
         AND E.sid = '2503' AND E.score >= 60
         AND T.ends < (SELECT starts FROM term WHERE tid = 'S2'));

-- [Q12]  已移至 08_demo_tests.sql（依赖 test_result）

-- [Q13]  6.3.4  查询学生2502的选课记录
SELECT E.sid AS 学号, O.tid AS 学期, O.oid AS 教学班号,
       C.title AS 课程名, E.score AS 成绩
FROM enrollment E, offering O, course C
WHERE E.oid = O.oid AND O.code = C.code
  AND E.sid = '2502'
ORDER BY O.tid, O.oid;

-- [Q14]  6.3.5  查询课程评价人数和平均星级
SELECT oid AS 教学班号, COUNT(*) AS 评价人数,
       ROUND(AVG(stars), 2) AS 平均星级
FROM evaluation
GROUP BY oid
ORDER BY oid;

-- 6.4  成绩录入与修改
-- --------------------------------------------

-- [Q15]  6.4.1  查询任课教师的学生名单
SELECT E.sid AS 学号, A.full_name AS 姓名, E.score AS 成绩
FROM account A, enrollment E, offering O
WHERE A.uid = E.sid AND E.oid = O.oid
  AND O.teacher = 'T01' AND O.oid = 101
ORDER BY E.sid;

-- [Q16]  6.4.2  修改后核对学生 2504 的成绩
SELECT sid AS 学号, oid AS 教学班号, score AS 复核成绩
FROM enrollment
WHERE sid = '2504' AND oid = 101;

-- [Q17]  6.4.3  查询学生2504的成绩修改记录
SELECT sid AS 学号, oid AS 教学班号, editor AS 修改人,
       changed_at AS 修改时间, old_score AS 原成绩,
       new_score AS 新成绩, reason AS 修改原因
FROM grade_log
WHERE sid = '2504' AND oid = 101
ORDER BY changed_at;

-- 6.5  课程成绩统计
-- --------------------------------------------

-- [Q18]  6.5.1  统计101班课程成绩
SELECT COUNT(score) AS 已出成绩人数,
       ROUND(AVG(score), 2) AS 平均分,
       MAX(score) AS 最高分, MIN(score) AS 最低分,
       ROUND(100.0 * SUM(CASE WHEN score >= 60 THEN 1 ELSE 0 END)
             / NULLIF(COUNT(score), 0), 2) AS 及格率
FROM enrollment
WHERE oid = 101;

-- [Q19]  6.5.2  按分数段统计人数
SELECT CASE
           WHEN score >= 90 THEN '90分及以上'
           WHEN score >= 80 THEN '80分至不足90分'
           WHEN score >= 70 THEN '70分至不足80分'
           WHEN score >= 60 THEN '60分至不足70分'
           ELSE '60分以下'
       END AS 分数段, COUNT(*) AS 人数
FROM enrollment
WHERE oid = 101 AND score IS NOT NULL
GROUP BY 分数段
ORDER BY MIN(score) DESC;

-- 6.6  管理员报表
-- --------------------------------------------

-- [Q20]  6.6.1  查询S2学期学生选课情况
SELECT E.sid AS 学号, A.full_name AS 姓名, C.title AS 课程名,
       O.oid AS 教学班号, E.chosen_at AS 选课时间
FROM account A, enrollment E, offering O, course C
WHERE A.uid = E.sid AND E.oid = O.oid AND O.code = C.code
  AND O.tid = 'S2'
ORDER BY E.sid, O.oid;

-- [Q21]  6.6.2  计算各教学班的课程饱和度
SELECT O.oid AS 教学班号, C.title AS 课程名,
       COUNT(E.sid) AS 已选人数, O.capacity AS 容量,
       ROUND(COUNT(E.sid) * 100.0 / O.capacity, 2) AS 饱和度
FROM offering O JOIN course C ON O.code = C.code
     LEFT JOIN enrollment E ON O.oid = E.oid
WHERE O.tid = 'S2'
GROUP BY O.oid, C.title, O.capacity
ORDER BY O.oid;

-- [Q22]  6.6.3  查询教师课程表
SELECT O.teacher AS 工号, C.title AS 课程名, O.oid AS 教学班号,
       S.lesson_day AS 上课日期, S.period_no AS 节次, S.rid AS 教室
FROM offering O, course C, slot S
WHERE O.code = C.code AND O.oid = S.oid AND O.tid = 'S2'
ORDER BY O.teacher, S.lesson_day, S.period_no;

-- [Q23]  6.6.4  查询每位教师的授课门数和节次
SELECT O.teacher AS 工号, A.full_name AS 姓名,
       COUNT(DISTINCT O.code) AS 课程门数,
       COUNT(DISTINCT O.oid) AS 教学班数,
       COUNT(S.oid) AS 授课节次
FROM offering O JOIN account A ON O.teacher = A.uid
     LEFT JOIN slot S ON O.oid = S.oid
WHERE O.tid = 'S2'
GROUP BY O.teacher, A.full_name
ORDER BY O.teacher;

-- [Q24]  6.6.5  查询教室占用节次
SELECT R.rid AS 教室编号, COUNT(X.oid) AS 占用节次
FROM room R LEFT JOIN
     (SELECT S.rid, S.oid
      FROM slot S, offering O
      WHERE S.oid = O.oid AND O.tid = 'S2') X
     ON R.rid = X.rid
GROUP BY R.rid
ORDER BY R.rid;

-- 6.7  辅导员成绩查询与学业预警
-- --------------------------------------------

-- [Q25]  6.7.1  统计班级平均分及及格率
SELECT S.cid AS 班号, COUNT(E.score) AS 成绩条数,
       ROUND(AVG(E.score), 2) AS 平均分,
       ROUND(100.0 * SUM(CASE WHEN E.score >= 60 THEN 1 ELSE 0 END)
             / NULLIF(COUNT(E.score), 0), 2) AS 及格率
FROM student S, enrollment E, offering O
WHERE S.sid = E.sid AND E.oid = O.oid
  AND S.cid = 'C1' AND O.tid = 'S2'
GROUP BY S.cid;

-- [Q26]  6.7.2  查询学生2501各学期的平均分
SELECT O.tid AS 学期, ROUND(AVG(E.score), 2) AS 平均分
FROM enrollment E, offering O
WHERE E.oid = O.oid AND E.sid = '2501'
GROUP BY O.tid
ORDER BY O.tid;

-- [Q27]  6.7.3  查询班级学业预警名单
SELECT S.sid AS 学号, A.full_name AS 姓名,
       COUNT(DISTINCT O.code) AS 不及格门数
FROM student S, account A, enrollment E, offering O
WHERE S.sid = A.uid AND S.sid = E.sid AND E.oid = O.oid
  AND S.cid = 'C1' AND O.tid = 'S2' AND E.score < 60
GROUP BY S.sid, A.full_name
ORDER BY 不及格门数 DESC, S.sid;

-- [Q28]  6.7.4  查询不及格课程数不少于两门的学生
SELECT S.sid AS 学号, A.full_name AS 姓名,
       COUNT(DISTINCT O.code) AS 不及格门数
FROM student S, account A, enrollment E, offering O
WHERE S.sid = A.uid AND S.sid = E.sid AND E.oid = O.oid
  AND S.cid = 'C1' AND O.tid = 'S2' AND E.score < 60
GROUP BY S.sid, A.full_name
HAVING COUNT(DISTINCT O.code) >= 2
ORDER BY 不及格门数 DESC, S.sid;

-- [Q29]  6.7.5  查询不及格人数最多的五门课程
SELECT C.code AS 课程号, C.title AS 课程名,
       COUNT(DISTINCT E.sid) AS 不及格人数
FROM student S, enrollment E, offering O, course C
WHERE S.sid = E.sid AND E.oid = O.oid AND O.code = C.code
  AND S.cid = 'C1' AND O.tid = 'S2' AND E.score < 60
GROUP BY C.code, C.title
ORDER BY 不及格人数 DESC, C.code
LIMIT 5;

-- [Q30]  6.7.6  查询平均分排名前三且无不及格的学生
SELECT X.sid AS 学号, X.full_name AS 姓名,
       ROUND(X.avg_score, 2) AS 平均分
FROM (SELECT S.sid, A.full_name, AVG(E.score) AS avg_score,
             MIN(E.score) AS min_score
      FROM student S, account A, enrollment E, offering O
      WHERE S.sid = A.uid AND S.sid = E.sid AND E.oid = O.oid
        AND S.cid = 'C1' AND O.tid = 'S2'
      GROUP BY S.sid, A.full_name
      HAVING COUNT(E.score) = COUNT(*)
      ORDER BY avg_score DESC, S.sid
      LIMIT 3) X
WHERE X.min_score >= 60
ORDER BY X.avg_score DESC, X.sid;

-- 6.8  异常操作检查
-- --------------------------------------------

-- [Q31]  已移至 08_demo_tests.sql（依赖 test_result）

-- 补充查询（执行 09_expand_demo.sql 后可用于核对扩充样例）

-- [Q32]  扩充后的新增对象核对：依次应为 36、6、7、12、24、144、144。
SELECT (SELECT COUNT(*) FROM student
        WHERE CHAR_LENGTH(sid) = 4 AND sid BETWEEN '2510' AND '2545') AS 新学生,
       (SELECT COUNT(*) FROM account WHERE kind = 'TEA'
        AND uid IN ('T03','T04','T05','T06','T07','T08')) AS 新教师,
       (SELECT COUNT(*) FROM course
        WHERE code IN ('DM','PY','OS','NET','CO','SE','JAVA')) AS 新课程,
       (SELECT COUNT(*) FROM offering
        WHERE oid BETWEEN 106 AND 113 OR oid BETWEEN 202 AND 205) AS 新教学班,
       (SELECT COUNT(*) FROM slot
        WHERE oid BETWEEN 106 AND 113 OR oid BETWEEN 202 AND 205) AS 新排课,
       (SELECT COUNT(*) FROM enrollment
        WHERE oid BETWEEN 106 AND 113 OR oid BETWEEN 202 AND 205) AS 新选课,
       (SELECT COUNT(*) FROM evaluation
        WHERE oid BETWEEN 106 AND 113 OR oid BETWEEN 202 AND 205) AS 扩充教学班评价数;

-- [Q33]  各行政班学生和选课统计；扩充完成后三个班各有 15 名学生。
SELECT S.cid AS 行政班, COUNT(DISTINCT S.sid) AS 学生人数,
       COUNT(E.oid) AS 选课总数, COUNT(E.score) AS 已出成绩,
       COUNT(E.oid) - COUNT(E.score) AS 待录入
FROM student S LEFT JOIN enrollment E ON S.sid = E.sid
GROUP BY S.cid
ORDER BY S.cid;

-- [Q34]  选课和评价总数；按学号去重后，人数小于选课记录数。
SELECT COUNT(*) AS 选课记录数, COUNT(V.sid) AS 已评价数,
       COUNT(*) - COUNT(V.sid) AS 未评价数,
       COUNT(DISTINCT E.sid) AS 选课学生人数,
       COUNT(DISTINCT V.sid) AS 评价学生人数
FROM enrollment E
LEFT JOIN evaluation V ON V.sid = E.sid AND V.oid = E.oid;

-- [Q35]  按教学班核对评价；扩充完成后共 18 行，103 班和 104 班无人选课。
SELECT O.oid AS 教学班号, C.title AS 课程名称,
       COUNT(E.sid) AS 选课人数, COUNT(V.sid) AS 评价人数,
       COUNT(E.sid) - COUNT(V.sid) AS 未评价人数,
       ROUND(AVG(V.stars), 2) AS 平均星级
FROM offering O JOIN course C ON O.code = C.code
     LEFT JOIN enrollment E ON O.oid = E.oid
     LEFT JOIN evaluation V ON E.sid = V.sid AND E.oid = V.oid
GROUP BY O.oid, C.title
ORDER BY O.oid;
