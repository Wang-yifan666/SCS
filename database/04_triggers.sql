SET NAMES utf8mb4;
USE study_final;

-- 04_triggers.sql — 9 个触发器

-- 四、触发器（9 个）
-- --------------------------------------------

DELIMITER $$

-- 01  检查学生身份  bi_student
CREATE TRIGGER bi_student BEFORE INSERT ON student
FOR EACH ROW
BEGIN
    IF NOT EXISTS(SELECT 1 FROM account WHERE uid = NEW.sid AND kind = 'STU')
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '学号须对应学生账号';
    END IF;
END$$

-- 02  新增班级时检查辅导员  bi_cohort
CREATE TRIGGER bi_cohort BEFORE INSERT ON cohort
FOR EACH ROW
        CALL check_kind(NEW.advisor,'ADV')$$

-- 03  修改班级时检查辅导员  bu_cohort
CREATE TRIGGER bu_cohort BEFORE UPDATE ON cohort
FOR EACH ROW
        CALL check_kind(NEW.advisor,'ADV')$$

-- 04  建班时检查教师  bi_offering
CREATE TRIGGER bi_offering BEFORE INSERT ON offering
FOR EACH ROW
        CALL check_kind(NEW.teacher,'TEA')$$

-- 05  修改教学班时检查教师和容量  bu_offering
CREATE TRIGGER bu_offering BEFORE UPDATE ON offering
FOR EACH ROW
BEGIN
    CALL check_kind(NEW.teacher,'TEA');
    IF NEW.capacity < (SELECT COUNT(*) FROM enrollment WHERE oid = OLD.oid)
        OR EXISTS(SELECT 1 FROM slot s JOIN room r ON s.rid = r.rid WHERE s.oid = OLD.oid AND r.seats < NEW.capacity)
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '容量与选课人数或教室不符';
    END IF;
    IF (NEW.tid <> OLD.tid OR NEW.code <> OLD.code) AND
          (EXISTS(SELECT 1 FROM enrollment WHERE oid = OLD.oid) OR EXISTS(SELECT 1 FROM slot WHERE oid = OLD.oid))
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '已排课或选课，不能更换学期或课程';
    END IF;
END$$

-- 06  新排课时检查日期和座位  bi_slot
CREATE TRIGGER bi_slot BEFORE INSERT ON slot
FOR EACH ROW
        CALL check_slot(NEW.oid, NEW.lesson_day, NEW.rid)$$

-- 07  修改排课时检查日期和座位  bu_slot
CREATE TRIGGER bu_slot BEFORE UPDATE ON slot
FOR EACH ROW
        CALL check_slot(NEW.oid, NEW.lesson_day, NEW.rid)$$

-- 08  改分前检查权限和原因  bu_score
CREATE TRIGGER bu_score BEFORE UPDATE ON enrollment
FOR EACH ROW
BEGIN
    IF NOT (OLD.score <=> NEW.score) THEN
        IF NEW.score IS NULL OR NOT EXISTS(
            SELECT 1 FROM offering f JOIN v_me m ON f.teacher = m.uid
            WHERE f.oid = OLD.oid AND m.kind = 'TEA' AND NOW() <= f.deadline)
        THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '非任课教师、已截止或试图清空成绩';
        END IF;
        IF OLD.score IS NOT NULL AND NULLIF(TRIM(@grade_reason),'') IS NULL
        THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '改分必须填写原因';
        END IF;
    END IF;
END$$

-- 09  改分后写日志  au_score
CREATE TRIGGER au_score AFTER UPDATE ON enrollment
FOR EACH ROW
BEGIN
    IF OLD.score IS NOT NULL AND OLD.score <> NEW.score THEN
        INSERT INTO grade_log(sid, oid, editor, old_score, new_score, reason)
        SELECT OLD.sid, OLD.oid, uid, OLD.score, NEW.score, TRIM(@grade_reason) FROM v_me;
    END IF;
END$$

DELIMITER ;
