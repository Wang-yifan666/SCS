SET NAMES utf8mb4;
USE study_final;

-- 08_demo_tests.sql — 可选：课设 B 部分业务测试与核对
-- 会写入 test_result 并修改样例成绩，只应对演示/测试库执行。

-- [B]  业务测试（只运行一次）
-- --------------------------------------------
-- test_result 是实验记录表，独立于系统的 15 张表。
-- 序号 1 至 10 保存异常信息，11 至 13 记录学生 2502 的选课记录数。

CREATE TABLE test_result (
    seq INT PRIMARY KEY,
    item VARCHAR(40) NOT NULL,
    msg VARCHAR(250) NOT NULL
) ENGINE = InnoDB;

-- 教师 T01 复核分数，修改前后的成绩由触发器保存。
CALL sp_set_actor('T01');
CALL sp_grade(101, '2504', 68, '卷面合分复核');
CALL sp_set_actor(NULL);

-- 将预期中的拒绝信息记入表中，便于逐项核对。
DELIMITER $$

CREATE PROCEDURE run_negative(IN n INT, IN label_txt VARCHAR(40))
BEGIN
    DECLARE msg_text VARCHAR(250);
    DECLARE EXIT HANDLER FOR SQLEXCEPTION
    BEGIN
        GET DIAGNOSTICS CONDITION 1 msg_text = MESSAGE_TEXT;
        INSERT INTO test_result VALUES(n, label_txt, msg_text);
    END;

    CASE n
        WHEN 1 THEN CALL sp_choose(104, 1);
        WHEN 2 THEN CALL sp_choose(103, 1);
        WHEN 3 THEN CALL sp_rate(101, 4, '重复评价');
        WHEN 4 THEN CALL sp_choose(101, 0);
        WHEN 5 THEN CALL sp_choose(104, 1);
        WHEN 6 THEN CALL sp_contact('123', NULL);
        WHEN 7 THEN CALL sp_grade(101, '2504', 69, '  ');
        WHEN 8 THEN CALL sp_grade(102, '2504', 81, '复核');
        WHEN 9 THEN CALL sp_grade(101, '2504', 101, '超界测试');
        WHEN 10 THEN CALL sp_grade(105, '2508', 79, NULL);
    END CASE;
    INSERT INTO test_result VALUES(n, label_txt, '未通过：操作未被拒绝');
END$$

DELIMITER ;

-- 学生 2503 的先修课成绩为 59 分。
CALL sp_set_actor('2503');
CALL run_negative(1, '先修课不及格');

-- 学生 2501 选入 104 班后，该班仅有的一个名额已用完。
CALL sp_set_actor('2501');
CALL run_negative(2, '同学期重复选课');
CALL run_negative(3, '重复评价');
CALL run_negative(4, '已出分后退课');
CALL sp_choose(104, 1);
CALL sp_set_actor('2502');
CALL run_negative(5, '教学班已满');
CALL sp_set_actor('2501');
CALL sp_choose(104, 0);

-- 学生 2502 选课后再退课，每一步都查询实际记录数。
CALL sp_set_actor('2502');
INSERT INTO test_result
SELECT 11, '选课前', COUNT(*) FROM v_my_courses WHERE oid = 104;

CALL sp_choose(104, 1);
INSERT INTO test_result
SELECT 12, '选课后', COUNT(*) FROM v_my_courses WHERE oid = 104;

CALL sp_choose(104, 0);
INSERT INTO test_result
SELECT 13, '退课后', COUNT(*) FROM v_my_courses WHERE oid = 104;

-- 未审核账号和成绩修改限制。
CALL sp_set_actor('2509');
CALL run_negative(6, '账号尚未审核');
CALL sp_set_actor('T01');
CALL run_negative(7, '改分原因留空');
CALL run_negative(8, '跨教师改分');
CALL run_negative(9, '成绩超过 100 分');
CALL sp_set_actor('T02');
CALL run_negative(10, '超过录分截止时间');
CALL sp_set_actor(NULL);

-- 仅移除本次测试使用的辅助过程，保留测试结果。
DROP PROCEDURE run_negative;

-- [Q12]  6.3.3  学生 2502 选退 104 班的全过程
-- 依赖 test_result，因此随本测试脚本一起保留，不放入可独立执行的 09 报告查询。
SELECT item AS 操作阶段, msg AS 选课记录数
FROM test_result
WHERE seq BETWEEN 11 AND 13
ORDER BY seq;

-- [Q31]  6.8  异常操作检查
SELECT seq AS 序号, item AS 测试项目, msg AS 返回信息
FROM test_result
WHERE seq BETWEEN 1 AND 10
ORDER BY seq;

-- [Q00]  6.1  核对数据库及对象数量
SELECT DATABASE() AS 当前数据库,
       SUM(table_type = 'BASE TABLE') AS 表数,
       SUM(table_type = 'VIEW') AS 视图数,
       (SELECT COUNT(*) FROM information_schema.routines
        WHERE routine_schema = DATABASE() AND routine_type = 'PROCEDURE') AS 过程数,
       (SELECT COUNT(*) FROM information_schema.triggers
        WHERE trigger_schema = DATABASE()) AS 触发器数,
       (SELECT COUNT(*) FROM test_result) AS 测试记录数
FROM information_schema.tables
WHERE table_schema = DATABASE();
