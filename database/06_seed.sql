SET NAMES utf8mb4;
USE study_final;

-- 06_seed.sql — 样例数据（含用于演示权限管理的额外管理员）

-- 六、样例数据
-- --------------------------------------------

-- 数据均为虚构。初始账号尚未设置应用密码。
-- 安装 01-07 后执行 backend 的 init-accounts 命令，为全部空哈希账号写入
-- 默认初始密码 STGU@uid 并置 must_change_password=1（见 database/README.md）。
-- A02、A03 用于演示非超级管理员的权限管理。
START TRANSACTION;

INSERT INTO account(uid, full_name, kind, state) VALUES
('A01', '赵宁', 'ADM', 'ACTIVE'),
('A02', '钱江', 'ADM', 'ACTIVE'),
('A03', '孙琳', 'ADM', 'ACTIVE'),
('F01', '白露', 'ADV', 'ACTIVE'),
('F02', '孟欣', 'ADV', 'ACTIVE'),
('T01', '周文', 'TEA', 'ACTIVE'),
('T02', '林慧', 'TEA', 'ACTIVE'),
('2501', '方晴', 'STU', 'ACTIVE'),
('2502', '吴桐', 'STU', 'ACTIVE'),
('2503', '陈安', 'STU', 'ACTIVE'),
('2504', '江帆', 'STU', 'ACTIVE'),
('2505', '李明', 'STU', 'ACTIVE'),
('2506', '徐川', 'STU', 'ACTIVE'),
('2507', '何嘉', 'STU', 'ACTIVE'),
('2508', '孙笑', 'STU', 'ACTIVE'),
('2509', '许乐', 'STU', 'PENDING');

INSERT INTO manage_right VALUES
('A01', 'STU', 1, 1, 1),
('A01', 'TEA', 1, 1, 1),
('A01', 'ADV', 1, 1, 1),
('A01', 'COURSE', 1, 1, 1),
-- A02 可以管理学生、教师与课程；A03 可以管理辅导员与课程。
('A02', 'STU', 1, 1, 1),
('A02', 'TEA', 1, 1, 1),
('A02', 'COURSE', 1, 1, 1),
('A03', 'ADV', 1, 1, 1),
('A03', 'COURSE', 1, 1, 1);

INSERT INTO major VALUES
('CS', '计算机科学与技术');

INSERT INTO cohort VALUES
('C1', '计算机一班', 'CS', 'F01'),
('C2', '计算机二班', 'CS', 'F02');

INSERT INTO student VALUES
('2501', 'C1'),
('2502', 'C1'),
('2503', 'C1'),
('2504', 'C1'),
('2505', 'C1'),
('2506', 'C1'),
('2507', 'C1'),
('2508', 'C2'),
('2509', 'C2');

SET @d = CURDATE();

INSERT INTO term VALUES
('S1', @d - INTERVAL 210 DAY, @d - INTERVAL 90 DAY, @d - INTERVAL 220 DAY, @d - INTERVAL 200 DAY),
('S2', @d - INTERVAL 30 DAY, @d + INTERVAL 90 DAY, @d - INTERVAL 40 DAY, @d + INTERVAL 60 DAY);

INSERT INTO course VALUES
('DB', '数据库原理', 3.0),
('DS', '数据结构', 4.0),
('C', '程序设计', 3.5),
('LAB', '数据库实践', 1.0),
('AI', '智能导论', 2.0);

INSERT INTO prereq VALUES
('LAB', 'C');

INSERT INTO room VALUES
('A101', 40),
('A102', 32),
('B201', 50);

SET @endtime = @d + INTERVAL 100 DAY;

INSERT INTO offering VALUES
(101, 'DB', 'S2', 1, 'T01', 10, @endtime),
(102, 'DS', 'S2', 1, 'T02', 8, @endtime),
(103, 'DB', 'S2', 2, 'T01', 10, @endtime),
(104, 'LAB', 'S2', 1, 'T01', 1, @endtime),
(105, 'AI', 'S2', 1, 'T02', 8, @d - INTERVAL 1 DAY),
(201, 'C', 'S1', 1, 'T01', 20, @d - INTERVAL 85 DAY);

INSERT INTO slot VALUES
(101, @d, 1, 'A101'),
(101, @d, 2, 'A101'),
(102, @d, 3, 'A102'),
(103, @d, 4, 'A101'),
(104, @d, 5, 'A102'),
(105, @d, 6, 'B201'),
(201, @d - INTERVAL 120 DAY, 1, 'B201');

INSERT INTO enrollment(sid, oid, score) VALUES
('2501', 101, 96),
('2502', 101, 86),
('2503', 101, 76),
('2504', 101, 66),
('2505', 101, 56),
('2506', 101, 46),
('2507', 101, NULL),
('2501', 102, 94),
('2502', 102, 90),
('2503', 102, 80),
('2504', 102, 70),
('2505', 102, 50),
('2506', 102, 84),
('2508', 105, NULL);

INSERT INTO enrollment(sid, oid, chosen_at, score) VALUES
('2501', 201, @d - INTERVAL 210 DAY, 85),
('2502', 201, @d - INTERVAL 210 DAY, 60),
('2503', 201, @d - INTERVAL 210 DAY, 59);

INSERT INTO evaluation(sid, oid, stars, remark) VALUES
('2501', 101, 5, '实验有帮助'),
('2502', 101, 4, '希望增加练习');
COMMIT;
