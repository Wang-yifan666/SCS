SET NAMES utf8mb4;
USE study_final;

-- 09_expand_demo.sql — 可选：课设 C 部分扩充样例数据与课程评价
-- 需先执行 08_demo_tests.sql（本脚本要求 test_result 中已有 13 条测试记录）。
-- 将基础样例扩充为 45 名学生、8 名教师、12 门课程、18 个教学班、161 条选课和 161 条评价。
-- 脚本可重复执行：已经完成扩充时会跳过批量插入，并补齐尚未评价的选课。
-- 执行后需在 backend 目录重新运行 init-accounts，为新增账号写入默认初始密码 STGU@uid。

-- [C]  扩充样例数据和课程评价
-- 已有基础样例时从这里开始。仅对本课程设计的原样例操作。
SET @batch_status = '尚未执行', @batch_info = NULL, @added_eval_count = 0;

DELIMITER $$

CREATE PROCEDURE study_final.sp_import_course_demo()
SQL SECURITY INVOKER
BEGIN
    DECLARE v_old, v_new, v_old_mon, v_new_mon DATE;
    DECLARE v_old_end, v_new_end DATETIME;
    DECLARE v_errno INT DEFAULT 0;
    DECLARE v_msg TEXT;
    DECLARE v_students, v_enrollments, v_ratings INT;

    DECLARE EXIT HANDLER FOR SQLEXCEPTION
    BEGIN
        GET DIAGNOSTICS CONDITION 1 v_errno = MYSQL_ERRNO, v_msg = MESSAGE_TEXT;
        ROLLBACK;
        SET @batch_status = '扩充失败，已回滚';
        SET @batch_info = CONCAT(v_errno, '  ', v_msg);
        SET @added_eval_count = 0;
    END;

    START TRANSACTION;
    SELECT COUNT(*) INTO v_students FROM student;
    SELECT COUNT(*) INTO v_enrollments FROM enrollment;
    SELECT COUNT(*) INTO v_ratings FROM evaluation;

    -- 1. 核对原学期、基础对象和本批次的编号，避免覆盖已有数据。
    IF (SELECT COUNT(*) FROM test_result WHERE seq BETWEEN 1 AND 13) <> 13
       OR (SELECT COUNT(*) FROM cohort WHERE cid IN ('C1', 'C2')) <> 2
       OR (SELECT COUNT(*) FROM term WHERE tid IN ('S1', 'S2')) <> 2
       OR (SELECT COUNT(*) FROM room WHERE rid IN ('A101', 'A102', 'B201')) <> 3
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '基础数据不符，请核对是否已完成原版建库及业务测试。';
    END IF;

    IF v_students = 9 AND v_enrollments = 17 AND v_ratings = 2 THEN
        IF EXISTS (SELECT 1 FROM account WHERE uid IN ('T03','T04','T05','T06','T07','T08')
                   OR (CHAR_LENGTH(uid) = 4 AND uid BETWEEN '2510' AND '2545'))
           OR EXISTS (SELECT 1 FROM cohort WHERE cid = 'C3')
           OR EXISTS (SELECT 1 FROM course WHERE code IN ('DM','PY','OS','NET','CO','SE','JAVA'))
           OR EXISTS (SELECT 1 FROM offering WHERE oid BETWEEN 106 AND 113 OR oid BETWEEN 202 AND 205)
        THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '扩充样例的编号已被占用，请核对数据。';
        END IF;

        -- 以原有学期日期为准。选课、上课和评价时间不依赖本次执行日期。
        SELECT starts, DATE_ADD(ends, INTERVAL 5 DAY)
        INTO v_old, v_old_end FROM term WHERE tid = 'S1';
        SELECT starts, DATE_ADD(ends, INTERVAL 10 DAY)
        INTO v_new, v_new_end FROM term WHERE tid = 'S2';
        SET v_old_mon = DATE_ADD(v_old, INTERVAL (21 - WEEKDAY(v_old)) DAY);
        SET v_new_mon = DATE_ADD(v_new, INTERVAL (14 - WEEKDAY(v_new)) DAY);

        -- 2. 人员账号
        INSERT INTO account (uid, full_name, kind, state)
        VALUES
            ('T03', '周启明', 'TEA', 'ACTIVE'),
            ('T04', '徐文洁', 'TEA', 'ACTIVE'),
            ('T05', '吴海峰', 'TEA', 'ACTIVE'),
            ('T06', '沈雅琴', 'TEA', 'ACTIVE'),
            ('T07', '韩立新', 'TEA', 'ACTIVE'),
            ('T08', '张思源', 'TEA', 'ACTIVE'),
            ('2510', '秦书宁', 'STU', 'ACTIVE'),
            ('2511', '郑远航', 'STU', 'ACTIVE'),
            ('2512', '夏雨桐', 'STU', 'ACTIVE'),
            ('2513', '罗子轩', 'STU', 'ACTIVE'),
            ('2514', '朱晨曦', 'STU', 'ACTIVE'),
            ('2515', '许言', 'STU', 'ACTIVE'),
            ('2516', '白静', 'STU', 'ACTIVE'),
            ('2517', '郭思远', 'STU', 'ACTIVE'),
            ('2518', '崔嘉禾', 'STU', 'ACTIVE'),
            ('2519', '韩星辰', 'STU', 'ACTIVE'),
            ('2520', '梁越', 'STU', 'ACTIVE'),
            ('2521', '高一鸣', 'STU', 'ACTIVE'),
            ('2522', '方悦', 'STU', 'ACTIVE'),
            ('2523', '蒋可欣', 'STU', 'ACTIVE'),
            ('2524', '宋承宇', 'STU', 'ACTIVE'),
            ('2525', '陶沐阳', 'STU', 'ACTIVE'),
            ('2526', '徐冉', 'STU', 'ACTIVE'),
            ('2527', '姚博文', 'STU', 'ACTIVE'),
            ('2528', '魏宁', 'STU', 'ACTIVE'),
            ('2529', '苏念', 'STU', 'ACTIVE'),
            ('2530', '段云帆', 'STU', 'ACTIVE'),
            ('2531', '彭文静', 'STU', 'ACTIVE'),
            ('2532', '叶知秋', 'STU', 'ACTIVE'),
            ('2533', '邹一凡', 'STU', 'ACTIVE'),
            ('2534', '蔡雨欣', 'STU', 'ACTIVE'),
            ('2535', '冯佳乐', 'STU', 'ACTIVE'),
            ('2536', '温子涵', 'STU', 'ACTIVE'),
            ('2537', '杨景行', 'STU', 'ACTIVE'),
            ('2538', '陈嘉树', 'STU', 'ACTIVE'),
            ('2539', '林心怡', 'STU', 'ACTIVE'),
            ('2540', '于思齐', 'STU', 'ACTIVE'),
            ('2541', '谢嘉宁', 'STU', 'ACTIVE'),
            ('2542', '杜清越', 'STU', 'ACTIVE'),
            ('2543', '何若彤', 'STU', 'ACTIVE'),
            ('2544', '齐明远', 'STU', 'ACTIVE'),
            ('2545', '邵子墨', 'STU', 'ACTIVE');
        IF ROW_COUNT() <> 42 THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'account 写入数量不符';
        END IF;

        -- 3. 行政班
        INSERT INTO cohort (cid, cname, mid, advisor)
        VALUES
            ('C3', '计算机三班', 'CS', 'F02');
        IF ROW_COUNT() <> 1 THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'cohort 写入数量不符';
        END IF;

        -- 4. 学籍
        INSERT INTO student (sid, cid)
        VALUES
            ('2510', 'C1'),
            ('2511', 'C1'),
            ('2512', 'C1'),
            ('2513', 'C1'),
            ('2514', 'C1'),
            ('2515', 'C1'),
            ('2516', 'C1'),
            ('2517', 'C1'),
            ('2518', 'C2'),
            ('2519', 'C2'),
            ('2520', 'C2'),
            ('2521', 'C2'),
            ('2522', 'C2'),
            ('2523', 'C2'),
            ('2524', 'C2'),
            ('2525', 'C2'),
            ('2526', 'C2'),
            ('2527', 'C2'),
            ('2528', 'C2'),
            ('2529', 'C2'),
            ('2530', 'C2'),
            ('2531', 'C3'),
            ('2532', 'C3'),
            ('2533', 'C3'),
            ('2534', 'C3'),
            ('2535', 'C3'),
            ('2536', 'C3'),
            ('2537', 'C3'),
            ('2538', 'C3'),
            ('2539', 'C3'),
            ('2540', 'C3'),
            ('2541', 'C3'),
            ('2542', 'C3'),
            ('2543', 'C3'),
            ('2544', 'C3'),
            ('2545', 'C3');
        IF ROW_COUNT() <> 36 THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'student 写入数量不符';
        END IF;

        -- 5. 课程
        INSERT INTO course (code, title, credits)
        VALUES
            ('DM', '离散数学', 3.5),
            ('PY', 'Python 程序设计', 3.0),
            ('OS', '操作系统', 3.5),
            ('NET', '计算机网络', 3.0),
            ('CO', '计算机组成原理', 4.0),
            ('SE', '软件工程', 3.0),
            ('JAVA', 'Java 程序设计', 3.5);
        IF ROW_COUNT() <> 7 THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'course 写入数量不符';
        END IF;

        -- 6. 教学班
        INSERT INTO offering (oid, code, tid, section_no, teacher, capacity, deadline)
        VALUES
            (202, 'DM', 'S1', 1, 'T03', 22, v_old_end),
            (203, 'DM', 'S1', 2, 'T04', 20, v_old_end),
            (204, 'PY', 'S1', 1, 'T05', 24, v_old_end),
            (205, 'PY', 'S1', 2, 'T06', 20, v_old_end),
            (106, 'OS', 'S2', 1, 'T03', 16, v_new_end),
            (107, 'OS', 'S2', 2, 'T04', 12, v_new_end),
            (108, 'NET', 'S2', 1, 'T05', 18, v_new_end),
            (109, 'NET', 'S2', 2, 'T06', 14, v_new_end),
            (110, 'CO', 'S2', 1, 'T07', 16, v_new_end),
            (111, 'CO', 'S2', 2, 'T08', 12, v_new_end),
            (112, 'SE', 'S2', 1, 'T04', 18, v_new_end),
            (113, 'JAVA', 'S2', 1, 'T08', 20, v_new_end);
        IF ROW_COUNT() <> 12 THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'offering 写入数量不符';
        END IF;

        -- 7. 排课
        INSERT INTO slot (oid, lesson_day, period_no, rid)
        VALUES
            (202, DATE_ADD(v_old_mon, INTERVAL 0 DAY), 1, 'A101'),
            (202, DATE_ADD(v_old_mon, INTERVAL 7 DAY), 1, 'A101'),
            (203, DATE_ADD(v_old_mon, INTERVAL 0 DAY), 3, 'A102'),
            (203, DATE_ADD(v_old_mon, INTERVAL 7 DAY), 3, 'A102'),
            (204, DATE_ADD(v_old_mon, INTERVAL 0 DAY), 5, 'B201'),
            (204, DATE_ADD(v_old_mon, INTERVAL 7 DAY), 5, 'B201'),
            (205, DATE_ADD(v_old_mon, INTERVAL 1 DAY), 1, 'A101'),
            (205, DATE_ADD(v_old_mon, INTERVAL 8 DAY), 1, 'A101'),
            (106, DATE_ADD(v_new_mon, INTERVAL 1 DAY), 3, 'A102'),
            (106, DATE_ADD(v_new_mon, INTERVAL 8 DAY), 3, 'A102'),
            (107, DATE_ADD(v_new_mon, INTERVAL 1 DAY), 5, 'B201'),
            (107, DATE_ADD(v_new_mon, INTERVAL 8 DAY), 5, 'B201'),
            (108, DATE_ADD(v_new_mon, INTERVAL 2 DAY), 1, 'A101'),
            (108, DATE_ADD(v_new_mon, INTERVAL 9 DAY), 1, 'A101'),
            (109, DATE_ADD(v_new_mon, INTERVAL 2 DAY), 3, 'A102'),
            (109, DATE_ADD(v_new_mon, INTERVAL 9 DAY), 3, 'A102'),
            (110, DATE_ADD(v_new_mon, INTERVAL 2 DAY), 5, 'B201'),
            (110, DATE_ADD(v_new_mon, INTERVAL 9 DAY), 5, 'B201'),
            (111, DATE_ADD(v_new_mon, INTERVAL 3 DAY), 1, 'A101'),
            (111, DATE_ADD(v_new_mon, INTERVAL 10 DAY), 1, 'A101'),
            (112, DATE_ADD(v_new_mon, INTERVAL 3 DAY), 3, 'A102'),
            (112, DATE_ADD(v_new_mon, INTERVAL 10 DAY), 3, 'A102'),
            (113, DATE_ADD(v_new_mon, INTERVAL 3 DAY), 5, 'B201'),
            (113, DATE_ADD(v_new_mon, INTERVAL 10 DAY), 5, 'B201');
        IF ROW_COUNT() <> 24 THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'slot 写入数量不符';
        END IF;

        -- 8. 选课和初始成绩
        INSERT INTO enrollment (sid, oid, chosen_at, score)
        VALUES
            ('2510', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '08:30:00'), 85),
            ('2510', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '08:32:00'), 96),
            ('2510', 106, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '08:34:00'), 94),
            ('2510', 108, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '08:36:00'), 90),
            ('2511', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -7 DAY), '08:42:00'), 56),
            ('2511', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -7 DAY), '08:44:00'), 65),
            ('2511', 107, TIMESTAMP(DATE_ADD(v_new, INTERVAL -7 DAY), '08:46:00'), 88),
            ('2511', 110, TIMESTAMP(DATE_ADD(v_new, INTERVAL -7 DAY), '08:48:00'), 92),
            ('2512', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -6 DAY), '08:54:00'), 55),
            ('2512', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -6 DAY), '08:56:00'), 67),
            ('2512', 109, TIMESTAMP(DATE_ADD(v_new, INTERVAL -6 DAY), '08:58:00'), 86),
            ('2512', 112, TIMESTAMP(DATE_ADD(v_new, INTERVAL -6 DAY), '09:00:00'), 78),
            ('2513', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -5 DAY), '09:06:00'), 70),
            ('2513', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -5 DAY), '09:08:00'), 89),
            ('2513', 111, TIMESTAMP(DATE_ADD(v_new, INTERVAL -5 DAY), '09:10:00'), 71),
            ('2513', 113, TIMESTAMP(DATE_ADD(v_new, INTERVAL -5 DAY), '09:12:00'), 84),
            ('2514', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -4 DAY), '09:18:00'), 59),
            ('2514', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -4 DAY), '09:20:00'), 70),
            ('2514', 106, TIMESTAMP(DATE_ADD(v_new, INTERVAL -4 DAY), '09:22:00'), 55),
            ('2514', 112, TIMESTAMP(DATE_ADD(v_new, INTERVAL -4 DAY), '09:24:00'), 58),
            ('2515', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -3 DAY), '09:30:00'), 82),
            ('2515', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -3 DAY), '09:32:00'), 94),
            ('2515', 108, TIMESTAMP(DATE_ADD(v_new, INTERVAL -3 DAY), '09:34:00'), 52),
            ('2515', 113, TIMESTAMP(DATE_ADD(v_new, INTERVAL -3 DAY), '09:36:00'), 79),
            ('2516', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -2 DAY), '09:42:00'), 69),
            ('2516', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -2 DAY), '09:44:00'), 75),
            ('2516', 110, TIMESTAMP(DATE_ADD(v_new, INTERVAL -2 DAY), '09:46:00'), 49),
            ('2516', 112, TIMESTAMP(DATE_ADD(v_new, INTERVAL -2 DAY), '09:48:00'), 74),
            ('2517', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '09:54:00'), 73),
            ('2517', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '09:56:00'), 82),
            ('2517', 107, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '09:58:00'), 77),
            ('2517', 109, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '10:00:00'), 65),
            ('2518', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -7 DAY), '10:06:00'), 60),
            ('2518', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -7 DAY), '10:08:00'), 56),
            ('2518', 106, TIMESTAMP(DATE_ADD(v_new, INTERVAL -7 DAY), '10:10:00'), 73),
            ('2518', 110, TIMESTAMP(DATE_ADD(v_new, INTERVAL -7 DAY), '10:12:00'), 61),
            ('2519', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -6 DAY), '10:18:00'), 63),
            ('2519', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -6 DAY), '10:20:00'), 57),
            ('2519', 108, TIMESTAMP(DATE_ADD(v_new, INTERVAL -6 DAY), '10:22:00'), 54),
            ('2519', 112, TIMESTAMP(DATE_ADD(v_new, INTERVAL -6 DAY), '10:24:00'), 58),
            ('2520', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -5 DAY), '10:30:00'), 73),
            ('2520', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -5 DAY), '10:32:00'), 69),
            ('2520', 107, TIMESTAMP(DATE_ADD(v_new, INTERVAL -5 DAY), '10:34:00'), 65),
            ('2520', 113, TIMESTAMP(DATE_ADD(v_new, INTERVAL -5 DAY), '10:36:00'), NULL),
            ('2521', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -4 DAY), '10:42:00'), 68),
            ('2521', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -4 DAY), '10:44:00'), 71),
            ('2521', 109, TIMESTAMP(DATE_ADD(v_new, INTERVAL -4 DAY), '10:46:00'), 74),
            ('2521', 111, TIMESTAMP(DATE_ADD(v_new, INTERVAL -4 DAY), '10:48:00'), 76),
            ('2522', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -3 DAY), '10:54:00'), 55),
            ('2522', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -3 DAY), '10:56:00'), 53),
            ('2522', 110, TIMESTAMP(DATE_ADD(v_new, INTERVAL -3 DAY), '10:58:00'), 48),
            ('2522', 113, TIMESTAMP(DATE_ADD(v_new, INTERVAL -3 DAY), '11:00:00'), 58),
            ('2523', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -2 DAY), '11:06:00'), 85),
            ('2523', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -2 DAY), '11:08:00'), 92),
            ('2523', 106, TIMESTAMP(DATE_ADD(v_new, INTERVAL -2 DAY), '11:10:00'), 69),
            ('2523', 112, TIMESTAMP(DATE_ADD(v_new, INTERVAL -2 DAY), '11:12:00'), 91),
            ('2524', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '11:18:00'), 90),
            ('2524', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '11:20:00'), 81),
            ('2524', 108, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '11:22:00'), 73),
            ('2524', 111, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '11:24:00'), 73),
            ('2525', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -7 DAY), '11:30:00'), 87),
            ('2525', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -7 DAY), '11:32:00'), 74),
            ('2525', 107, TIMESTAMP(DATE_ADD(v_new, INTERVAL -7 DAY), '11:34:00'), 88),
            ('2525', 109, TIMESTAMP(DATE_ADD(v_new, INTERVAL -7 DAY), '11:36:00'), 87),
            ('2526', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -6 DAY), '11:42:00'), 73),
            ('2526', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -6 DAY), '11:44:00'), 84),
            ('2526', 111, TIMESTAMP(DATE_ADD(v_new, INTERVAL -6 DAY), '11:46:00'), 95),
            ('2526', 112, TIMESTAMP(DATE_ADD(v_new, INTERVAL -6 DAY), '11:48:00'), NULL),
            ('2527', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -5 DAY), '11:54:00'), 73),
            ('2527', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -5 DAY), '11:56:00'), 74),
            ('2527', 109, TIMESTAMP(DATE_ADD(v_new, INTERVAL -5 DAY), '11:58:00'), 70),
            ('2527', 113, TIMESTAMP(DATE_ADD(v_new, INTERVAL -5 DAY), '12:00:00'), 67),
            ('2528', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -4 DAY), '12:06:00'), 74),
            ('2528', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -4 DAY), '12:08:00'), 96),
            ('2528', 106, TIMESTAMP(DATE_ADD(v_new, INTERVAL -4 DAY), '12:10:00'), 82),
            ('2528', 108, TIMESTAMP(DATE_ADD(v_new, INTERVAL -4 DAY), '12:12:00'), 92),
            ('2529', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -3 DAY), '12:18:00'), 84),
            ('2529', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -3 DAY), '12:20:00'), 88),
            ('2529', 107, TIMESTAMP(DATE_ADD(v_new, INTERVAL -3 DAY), '12:22:00'), 95),
            ('2529', 110, TIMESTAMP(DATE_ADD(v_new, INTERVAL -3 DAY), '12:24:00'), 81),
            ('2530', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -2 DAY), '12:30:00'), 90),
            ('2530', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -2 DAY), '12:32:00'), 77),
            ('2530', 112, TIMESTAMP(DATE_ADD(v_new, INTERVAL -2 DAY), '12:34:00'), 96),
            ('2530', 113, TIMESTAMP(DATE_ADD(v_new, INTERVAL -2 DAY), '12:36:00'), 99),
            ('2531', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '12:42:00'), 96),
            ('2531', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '12:44:00'), 90),
            ('2531', 108, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '12:46:00'), 75),
            ('2531', 110, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '12:48:00'), 92),
            ('2532', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -7 DAY), '12:54:00'), 91),
            ('2532', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -7 DAY), '12:56:00'), 99),
            ('2532', 106, TIMESTAMP(DATE_ADD(v_new, INTERVAL -7 DAY), '12:58:00'), 88),
            ('2532', 110, TIMESTAMP(DATE_ADD(v_new, INTERVAL -7 DAY), '13:00:00'), 92),
            ('2533', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -6 DAY), '13:06:00'), 88),
            ('2533', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -6 DAY), '13:08:00'), 98),
            ('2533', 108, TIMESTAMP(DATE_ADD(v_new, INTERVAL -6 DAY), '13:10:00'), 91),
            ('2533', 112, TIMESTAMP(DATE_ADD(v_new, INTERVAL -6 DAY), '13:12:00'), 97),
            ('2534', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -5 DAY), '13:18:00'), 99),
            ('2534', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -5 DAY), '13:20:00'), 88),
            ('2534', 107, TIMESTAMP(DATE_ADD(v_new, INTERVAL -5 DAY), '13:22:00'), 80),
            ('2534', 113, TIMESTAMP(DATE_ADD(v_new, INTERVAL -5 DAY), '13:24:00'), 81),
            ('2535', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -4 DAY), '13:30:00'), 87),
            ('2535', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -4 DAY), '13:32:00'), 83),
            ('2535', 109, TIMESTAMP(DATE_ADD(v_new, INTERVAL -4 DAY), '13:34:00'), 67),
            ('2535', 111, TIMESTAMP(DATE_ADD(v_new, INTERVAL -4 DAY), '13:36:00'), NULL),
            ('2536', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -3 DAY), '13:42:00'), 90),
            ('2536', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -3 DAY), '13:44:00'), 84),
            ('2536', 110, TIMESTAMP(DATE_ADD(v_new, INTERVAL -3 DAY), '13:46:00'), 84),
            ('2536', 113, TIMESTAMP(DATE_ADD(v_new, INTERVAL -3 DAY), '13:48:00'), 86),
            ('2537', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -2 DAY), '13:54:00'), 72),
            ('2537', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -2 DAY), '13:56:00'), 55),
            ('2537', 106, TIMESTAMP(DATE_ADD(v_new, INTERVAL -2 DAY), '13:58:00'), 61),
            ('2537', 112, TIMESTAMP(DATE_ADD(v_new, INTERVAL -2 DAY), '14:00:00'), 64),
            ('2538', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '14:06:00'), 85),
            ('2538', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '14:08:00'), 91),
            ('2538', 108, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '14:10:00'), 84),
            ('2538', 111, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '14:12:00'), 87),
            ('2539', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -7 DAY), '14:18:00'), 84),
            ('2539', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -7 DAY), '14:20:00'), 79),
            ('2539', 107, TIMESTAMP(DATE_ADD(v_new, INTERVAL -7 DAY), '14:22:00'), 84),
            ('2539', 109, TIMESTAMP(DATE_ADD(v_new, INTERVAL -7 DAY), '14:24:00'), 90),
            ('2540', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -6 DAY), '14:30:00'), 78),
            ('2540', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -6 DAY), '14:32:00'), 79),
            ('2540', 111, TIMESTAMP(DATE_ADD(v_new, INTERVAL -6 DAY), '14:34:00'), 66),
            ('2540', 112, TIMESTAMP(DATE_ADD(v_new, INTERVAL -6 DAY), '14:36:00'), 68),
            ('2541', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -5 DAY), '14:42:00'), 64),
            ('2541', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -5 DAY), '14:44:00'), 60),
            ('2541', 109, TIMESTAMP(DATE_ADD(v_new, INTERVAL -5 DAY), '14:46:00'), 55),
            ('2541', 113, TIMESTAMP(DATE_ADD(v_new, INTERVAL -5 DAY), '14:48:00'), 66),
            ('2542', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -4 DAY), '14:54:00'), 55),
            ('2542', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -4 DAY), '14:56:00'), 62),
            ('2542', 106, TIMESTAMP(DATE_ADD(v_new, INTERVAL -4 DAY), '14:58:00'), 48),
            ('2542', 108, TIMESTAMP(DATE_ADD(v_new, INTERVAL -4 DAY), '15:00:00'), 70),
            ('2543', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -3 DAY), '15:06:00'), 87),
            ('2543', 204, TIMESTAMP(DATE_ADD(v_old, INTERVAL -3 DAY), '15:08:00'), 92),
            ('2543', 107, TIMESTAMP(DATE_ADD(v_new, INTERVAL -3 DAY), '15:10:00'), 81),
            ('2543', 110, TIMESTAMP(DATE_ADD(v_new, INTERVAL -3 DAY), '15:12:00'), 96),
            ('2544', 202, TIMESTAMP(DATE_ADD(v_old, INTERVAL -2 DAY), '15:18:00'), 99),
            ('2544', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -2 DAY), '15:20:00'), 92),
            ('2544', 112, TIMESTAMP(DATE_ADD(v_new, INTERVAL -2 DAY), '15:22:00'), 89),
            ('2544', 113, TIMESTAMP(DATE_ADD(v_new, INTERVAL -2 DAY), '15:24:00'), NULL),
            ('2545', 203, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '15:30:00'), 99),
            ('2545', 205, TIMESTAMP(DATE_ADD(v_old, INTERVAL -8 DAY), '15:32:00'), 87),
            ('2545', 108, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '15:34:00'), 92),
            ('2545', 110, TIMESTAMP(DATE_ADD(v_new, INTERVAL -8 DAY), '15:36:00'), 91);
        IF ROW_COUNT() <> 144 THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'enrollment 写入数量不符';
        END IF;

        -- 9. 课程评价
        INSERT INTO evaluation (sid, oid, stars, remark, posted_at)
        VALUES
            ('2538', 202, 4, '集合运算讲解清楚', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:00:00')),
            ('2540', 202, 3, '希望多讲几道图论例题', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:06:00')),
            ('2514', 202, 5, '真值表练习很有帮助', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:12:00')),
            ('2530', 202, 4, '关系闭包的推导可以慢一些', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:18:00')),
            ('2525', 203, 5, '递推关系的例题有启发', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:17:00')),
            ('2527', 203, 4, '图论习题难度合适', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:23:00')),
            ('2519', 203, 5, '证明题讲解很细致', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:29:00')),
            ('2521', 203, 3, '建议增加课后答疑', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:35:00')),
            ('2538', 204, 5, '文件读写实验很实用', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:34:00')),
            ('2543', 204, 4, '列表和字典的对比例子很好', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:40:00')),
            ('2518', 204, 3, '希望增加异常处理练习', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:46:00')),
            ('2542', 204, 5, '上机时能及时得到反馈', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:52:00')),
            ('2536', 205, 5, '数据分析案例很有趣', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:51:00')),
            ('2517', 205, 4, '类与对象部分节奏稍快', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '14:57:00')),
            ('2524', 205, 4, '调试演示很有帮助', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '15:03:00')),
            ('2541', 205, 5, '代码示例便于复习', TIMESTAMP(DATE_ADD(v_old, INTERVAL 110 DAY), '15:09:00')),
            ('2537', 106, 5, '进程调度的图解很清楚', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:08:00')),
            ('2532', 106, 3, '建议多安排同步互斥练习', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:14:00')),
            ('2518', 106, 3, '希望增加内存管理的例题', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:20:00')),
            ('2510', 106, 5, '进程实验帮助理解理论', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:26:00')),
            ('2529', 107, 4, '死锁分析很有启发', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:25:00')),
            ('2539', 107, 5, '作业反馈及时', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:31:00')),
            ('2511', 107, 4, '建议补充缺页次数的计算过程', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:37:00')),
            ('2517', 107, 4, '文件系统一章讲得很生动', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:43:00')),
            ('2542', 108, 4, '分层模型讲得很清楚', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:42:00')),
            ('2545', 108, 3, '希望增加子网划分练习', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:48:00')),
            ('2538', 108, 5, '网络实验的步骤很详细', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:54:00')),
            ('2512', 109, 5, '协议分析实例很直观', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '15:59:00')),
            ('2527', 109, 3, '希望多讲路由选择', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '16:05:00')),
            ('2517', 109, 4, '课堂交流比较充分', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '16:11:00')),
            ('2545', 110, 5, '指令执行过程演示很直观', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '16:16:00')),
            ('2516', 110, 3, '希望补充补码运算练习', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '16:22:00')),
            ('2532', 110, 5, '缓存例题讲解得很细致', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '16:28:00')),
            ('2513', 111, 4, '时序图可以多讲一点', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '16:33:00')),
            ('2538', 111, 5, '存储器实验很有帮助', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '16:39:00')),
            ('2540', 111, 3, '希望增加电路图讲解', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '16:45:00')),
            ('2533', 112, 5, '小组开发练习很实用', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '16:50:00')),
            ('2530', 112, 5, '需求分析的案例有帮助', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '16:56:00')),
            ('2523', 112, 3, '希望增加软件测试案例', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '17:02:00')),
            ('2536', 113, 5, '接口和继承的例子容易理解', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '17:07:00')),
            ('2534', 113, 3, '希望多讲一些集合操作', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '17:13:00')),
            ('2513', 113, 5, '上机练习时间安排合理', TIMESTAMP(DATE_ADD(v_new, INTERVAL 26 DAY), '17:19:00'));
        IF ROW_COUNT() <> 42 THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'evaluation 写入数量不符';
        END IF;

        -- 10. 检查教学班容量、选课时间及新生跨学期记录。
        IF EXISTS (
            SELECT O.oid FROM offering O JOIN enrollment E ON E.oid = O.oid
            WHERE O.oid BETWEEN 106 AND 113 OR O.oid BETWEEN 202 AND 205
            GROUP BY O.oid, O.capacity HAVING COUNT(*) > O.capacity
        ) OR EXISTS (
            SELECT 1 FROM enrollment E JOIN offering O ON E.oid = O.oid
            JOIN term T ON O.tid = T.tid
            WHERE (O.oid BETWEEN 106 AND 113 OR O.oid BETWEEN 202 AND 205)
              AND E.chosen_at NOT BETWEEN T.opens AND T.closes
        ) OR EXISTS (
            SELECT E.sid FROM enrollment E JOIN offering O ON E.oid = O.oid
            WHERE O.oid BETWEEN 106 AND 113 OR O.oid BETWEEN 202 AND 205
            GROUP BY E.sid HAVING COUNT(*) <> 4 OR COUNT(DISTINCT O.tid) <> 2
        ) THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '容量、选课日期或学期记录检查未通过';
        END IF;

        SET @batch_info = '新增 36 名学生、6 名教师、7 门课、12 个教学班、144 条选课及 42 条原始评价。';
    ELSEIF v_students = 45 AND v_enrollments = 161 AND v_ratings IN (44, 161) THEN
        SET @batch_info = '已有扩充样例，跳过批量插入。';
    ELSE
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '数据量与原样例不符，未执行扩充。请先核对现有数据。';
    END IF;

    IF (SELECT COUNT(*) FROM student) <> 45
       OR (SELECT COUNT(*) FROM student WHERE CHAR_LENGTH(sid) = 4 AND sid BETWEEN '2510' AND '2545') <> 36
       OR (SELECT COUNT(*) FROM account WHERE kind = 'TEA') <> 8
       OR (SELECT COUNT(*) FROM course) <> 12
       OR (SELECT COUNT(*) FROM offering) <> 18
       OR (SELECT COUNT(*) FROM enrollment) <> 161
       OR (SELECT COUNT(*) FROM enrollment WHERE oid BETWEEN 106 AND 113 OR oid BETWEEN 202 AND 205) <> 144
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '课程或人员数量不符，请核对样例编号。';
    END IF;

    -- 11. 仅补齐样例中尚未评价的选课，保留原评价。尚未出分的选课也参与。
    -- 每条选课对应一条评价。按照选退课规则，已有评价的课程不能退课。
    INSERT INTO study_final.evaluation (sid, oid, stars, posted_at)
    SELECT E.sid, E.oid,
           CASE
               WHEN MOD(7 * CAST(E.sid AS UNSIGNED) + 3 * E.oid, 10) < 2 THEN 3
               WHEN MOD(7 * CAST(E.sid AS UNSIGNED) + 3 * E.oid, 10) < 6 THEN 4
               ELSE 5
           END,
           GREATEST(E.chosen_at, LEAST(CURRENT_TIMESTAMP, TIMESTAMP(T.ends, '16:00:00')))
    FROM study_final.enrollment E
    JOIN study_final.offering O ON O.oid = E.oid
    JOIN study_final.term T ON T.tid = O.tid
    LEFT JOIN study_final.evaluation V ON V.sid = E.sid AND V.oid = E.oid
    WHERE V.sid IS NULL
      AND (
              (E.oid = 101 AND E.sid IN ('2501', '2502', '2503', '2504', '2505', '2506', '2507'))
           OR (E.oid = 102 AND E.sid IN ('2501', '2502', '2503', '2504', '2505', '2506'))
           OR (E.oid = 105 AND E.sid IN ('2508'))
           OR (E.oid = 106 AND E.sid IN ('2510', '2514', '2518', '2523', '2528', '2532', '2537', '2542'))
           OR (E.oid = 107 AND E.sid IN ('2511', '2517', '2520', '2525', '2529', '2534', '2539', '2543'))
           OR (E.oid = 108 AND E.sid IN ('2510', '2515', '2519', '2524', '2528', '2531', '2533', '2538',
                                    '2542', '2545'))
           OR (E.oid = 109 AND E.sid IN ('2512', '2517', '2521', '2525', '2527', '2535', '2539', '2541'))
           OR (E.oid = 110 AND E.sid IN ('2511', '2516', '2518', '2522', '2529', '2531', '2532', '2536',
                                    '2543', '2545'))
           OR (E.oid = 111 AND E.sid IN ('2513', '2521', '2524', '2526', '2535', '2538', '2540'))
           OR (E.oid = 112 AND E.sid IN ('2512', '2514', '2516', '2519', '2523', '2526', '2530', '2533',
                                    '2537', '2540', '2544'))
           OR (E.oid = 113 AND E.sid IN ('2513', '2515', '2520', '2522', '2527', '2530', '2534', '2536',
                                    '2541', '2544'))
           OR (E.oid = 201 AND E.sid IN ('2501', '2502', '2503'))
           OR (E.oid = 202 AND E.sid IN ('2510', '2512', '2514', '2516', '2518', '2520', '2522', '2524',
                                    '2526', '2528', '2530', '2532', '2534', '2536', '2538', '2540',
                                    '2542', '2544'))
           OR (E.oid = 203 AND E.sid IN ('2511', '2513', '2515', '2517', '2519', '2521', '2523', '2525',
                                    '2527', '2529', '2531', '2533', '2535', '2537', '2539', '2541',
                                    '2543', '2545'))
           OR (E.oid = 204 AND E.sid IN ('2510', '2511', '2514', '2515', '2518', '2519', '2522', '2523',
                                    '2526', '2527', '2530', '2531', '2534', '2535', '2538', '2539',
                                    '2542', '2543'))
           OR (E.oid = 205 AND E.sid IN ('2512', '2513', '2516', '2517', '2520', '2521', '2524', '2525',
                                    '2528', '2529', '2532', '2533', '2536', '2537', '2540', '2541',
                                    '2544', '2545'))
          );

    SET @added_eval_count = ROW_COUNT();

    IF (SELECT COUNT(*) FROM evaluation) <> 161
       OR EXISTS (SELECT 1 FROM enrollment E
                  LEFT JOIN evaluation V ON E.sid = V.sid AND E.oid = V.oid
                  WHERE V.sid IS NULL)
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '仍有样例选课未评价，请核对学生与教学班。';
    END IF;

    COMMIT;
    SET @batch_status = '核对通过';
END$$

DELIMITER ;

CALL study_final.sp_import_course_demo();
DROP PROCEDURE study_final.sp_import_course_demo;

-- 若执行状态显示失败，请先看“说明”。A、B 中已建立的对象不会随 C 回滚。
SELECT @batch_status AS 执行状态, @batch_info AS 说明,
       @added_eval_count AS 本次补齐评价数;

-- [核对总数]  可单独执行。完整样例依次为 45、8、12、18、161、161、0。
SELECT (SELECT COUNT(*) FROM study_final.student) AS 学生人数,
       (SELECT COUNT(*) FROM study_final.account WHERE kind = 'TEA') AS 教师人数,
       (SELECT COUNT(*) FROM study_final.course) AS 课程门数,
       (SELECT COUNT(*) FROM study_final.offering) AS 教学班数,
       (SELECT COUNT(*) FROM study_final.enrollment) AS 选课记录数,
       (SELECT COUNT(*) FROM study_final.evaluation) AS 评价记录数,
       (SELECT COUNT(*) FROM study_final.enrollment E
        LEFT JOIN study_final.evaluation V ON E.sid = V.sid AND E.oid = V.oid
        WHERE V.sid IS NULL) AS 未评价数;
