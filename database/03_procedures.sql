SET NAMES utf8mb4;
USE study_final;

-- 03_procedures.sql — 13 个存储过程

-- 三、存储过程（13 个）
-- --------------------------------------------

DELIMITER $$

-- 01  绑定或清除连接身份  sp_set_actor
CREATE PROCEDURE sp_set_actor(IN p_uid VARCHAR(20))
SQL SECURITY DEFINER
BEGIN
    DELETE FROM app_session WHERE conn_id = CONNECTION_ID();
    IF p_uid IS NOT NULL THEN
        DELETE FROM app_session WHERE expires_at <= UTC_TIMESTAMP();
        INSERT INTO app_session(conn_id, uid, expires_at)
        SELECT CONNECTION_ID(), uid, UTC_TIMESTAMP() + INTERVAL 15 MINUTE
        FROM account
        WHERE uid = p_uid AND state = 'ACTIVE';
    END IF;
END$$

-- 02  检查当前角色  need_actor
CREATE PROCEDURE need_actor(IN k VARCHAR(8), OUT u VARCHAR(20))
BEGIN
    SET u = (SELECT uid FROM v_me WHERE kind = k);
    IF u IS NULL THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '未审核或角色不符';
    END IF;
END$$

-- 03  检查管理权限  check_right
CREATE PROCEDURE check_right(IN res VARCHAR(10), IN op VARCHAR(8))
BEGIN
    IF NOT EXISTS (SELECT 1 FROM manage_right r JOIN v_me m ON m.uid = r.admin_id
        WHERE m.kind = 'ADM' AND resource_type = res AND
        CASE op WHEN 'ADD' THEN can_add WHEN 'EDIT' THEN can_edit WHEN 'DEL' THEN can_del ELSE 0 END = 1)
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '未获该操作权限';
    END IF;
END$$

-- 04  修改联系方式  sp_contact
CREATE PROCEDURE sp_contact(IN ph VARCHAR(20), IN em VARCHAR(100))
BEGIN
    DECLARE u VARCHAR(20);
    CALL need_actor('STU', u);
    UPDATE account SET phone = ph, email = em WHERE uid = u;
END$$

-- 05  维护人员档案  sp_person
-- ADD 必须携带初始密码哈希；PWD 只重置密码并再次要求改密；EDIT/DEL 忽略密码哈希。
CREATE PROCEDURE sp_person(IN op VARCHAR(8), IN p VARCHAR(20), IN k VARCHAR(8),
    IN nm VARCHAR(40), IN cl VARCHAR(12), IN pwd_hash VARCHAR(255))
BEGIN
    DECLARE EXIT HANDLER FOR SQLEXCEPTION
    BEGIN
        ROLLBACK;
        RESIGNAL;
    END;
    START TRANSACTION;
    IF op = 'PWD' THEN
        CALL check_right(k, 'EDIT');
    ELSE
        CALL check_right(k, op);
    END IF;
    IF k NOT IN ('STU','TEA','ADV') THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '类型错误';
    END IF;
    IF op = 'ADD' THEN
        IF pwd_hash IS NULL OR pwd_hash = '' THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '初始密码不能为空';
        END IF;
        INSERT INTO account(uid, password_hash, must_change_password, full_name, kind)
        VALUES(p, pwd_hash, 1, nm, k);
        IF k = 'STU' THEN INSERT INTO student VALUES(p, cl); END IF;
    ELSEIF op = 'PWD' THEN
        IF NOT EXISTS(SELECT 1 FROM account WHERE uid = p AND kind = k) THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '人员不存在';
        END IF;
        IF pwd_hash IS NULL OR pwd_hash = '' THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '初始密码不能为空';
        END IF;
        UPDATE account SET password_hash = pwd_hash, must_change_password = 1
        WHERE uid = p AND kind = k;
    ELSE
        IF NOT EXISTS(SELECT 1 FROM account WHERE uid = p AND kind = k) THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '人员不存在'; END IF;
        IF op = 'DEL' THEN UPDATE account SET state = 'DISABLED' WHERE uid = p;
        ELSE
            UPDATE account SET full_name = nm WHERE uid = p;
            IF k = 'STU' THEN UPDATE student SET cid = cl WHERE sid = p; END IF;
        END IF;
    END IF;
    COMMIT;
END$$

-- 06  审核注册申请  sp_audit
CREATE PROCEDURE sp_audit(IN p VARCHAR(20), IN approved TINYINT)
BEGIN
    DECLARE u VARCHAR(20);
    CALL need_actor('ADM', u);
    IF approved IS NULL OR approved NOT IN (0, 1) THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '审核参数错误';
    END IF;
    CALL check_right((SELECT kind FROM account WHERE uid = p),'EDIT');
    UPDATE account SET state = IF(approved = 1,'ACTIVE','REJECTED'), reviewer = u, reviewed_at = NOW()
    WHERE uid = p AND state = 'PENDING' AND kind <> 'ADM';
    IF ROW_COUNT() = 0 THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '没有待审记录';
    END IF;
END$$

-- 07  维护课程  sp_course
CREATE PROCEDURE sp_course(IN op VARCHAR(8), IN c VARCHAR(16), IN nm VARCHAR(80), IN cr DECIMAL(4, 1))
BEGIN
    CALL check_right('COURSE', op);
    IF op = 'ADD' THEN
        INSERT INTO course VALUES(c, nm, cr);
    ELSEIF op = 'EDIT' THEN
        UPDATE course SET title = nm, credits = cr WHERE code = c;
    ELSEIF op = 'DEL' THEN
        DELETE FROM course WHERE code = c;
    ELSE
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '课程操作类型错误';
    END IF;
END$$

-- 08  核对人员类型  check_kind
CREATE PROCEDURE check_kind(IN p VARCHAR(20), IN k VARCHAR(8))
BEGIN
    IF NOT EXISTS(SELECT 1 FROM account WHERE uid = p AND kind = k AND state = 'ACTIVE')
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '人员角色或状态错误';
    END IF;
END$$

-- 09  检查排课条件  check_slot
CREATE PROCEDURE check_slot(IN o INT, IN d DATE, IN r VARCHAR(20))
BEGIN
    IF NOT EXISTS(SELECT 1 FROM offering f JOIN term t ON t.tid = f.tid JOIN room h ON h.rid = r
        WHERE f.oid = o AND d BETWEEN t.starts AND t.ends AND f.capacity <= h.seats)
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '排课日期或座位数不符';
    END IF;
END$$

-- 10  选课与退课  sp_choose
CREATE PROCEDURE sp_choose(IN o INT, IN add_flag TINYINT)
BEGIN
    DECLARE u, locked_id VARCHAR(20);
    DECLARE c VARCHAR(16);
    DECLARE t VARCHAR(12);
    DECLARE cap, n INT;
    DECLARE first_day DATE;
    DECLARE a, b DATETIME;
    DECLARE EXIT HANDLER FOR SQLEXCEPTION
    BEGIN
        ROLLBACK;
        RESIGNAL;
    END;
    SET TRANSACTION ISOLATION LEVEL READ COMMITTED;
    START TRANSACTION;
    CALL need_actor('STU', u);
    SELECT sid INTO locked_id FROM student WHERE sid = u FOR UPDATE;
    SELECT code, tid, capacity INTO c, t, cap FROM offering WHERE oid = o FOR UPDATE;
    SELECT starts, opens, closes INTO first_day, a, b FROM term WHERE tid = t;
    IF cap IS NULL OR locked_id IS NULL OR NOW() NOT BETWEEN a AND b
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '教学班或学籍无效，或不在选退课期';
    END IF;
    IF add_flag = 1 THEN
        IF EXISTS(SELECT 1 FROM enrollment e JOIN offering f ON f.oid = e.oid
            WHERE e.sid = u AND f.code = c AND f.tid = t)
        THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '同学期已选本课程';
        END IF;
        SELECT COUNT(*) INTO n FROM enrollment WHERE oid = o;
        IF n >= cap THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '教学班已满';
        END IF;
        IF EXISTS(SELECT 1 FROM prereq p WHERE p.code = c AND NOT EXISTS(
            SELECT 1 FROM enrollment e JOIN offering f ON f.oid = e.oid JOIN term h ON h.tid = f.tid
            WHERE e.sid = u AND f.code = p.required_code AND h.ends < first_day AND e.score >= 60))
        THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '先修课程未全部通过';
        END IF;
        INSERT INTO enrollment(sid, oid) VALUES(u, o);
    ELSEIF add_flag = 0 THEN
        DELETE FROM enrollment WHERE sid = u AND oid = o AND score IS NULL
            AND NOT EXISTS(SELECT 1 FROM evaluation v WHERE v.sid = u AND v.oid = o);
        IF ROW_COUNT() = 0 THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '未选课或已有成绩、评价';
        END IF;
    ELSE
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '选退标志须为1或0';
    END IF;
    COMMIT;
END$$

-- 11  课程评价  sp_rate
CREATE PROCEDURE sp_rate(IN o INT, IN points TINYINT, IN txt VARCHAR(300))
BEGIN
    DECLARE u VARCHAR(20);
    CALL need_actor('STU', u);
    INSERT INTO evaluation(sid, oid, stars, remark) VALUES(u, o, points, txt);
END$$

-- 12  录入与修改成绩  sp_grade
CREATE PROCEDURE sp_grade(IN o INT, IN s VARCHAR(20), IN val DECIMAL(5, 2), IN why VARCHAR(200))
BEGIN
    DECLARE u VARCHAR(20);
    DECLARE EXIT HANDLER FOR SQLEXCEPTION
    BEGIN
        SET @grade_reason = NULL;
        RESIGNAL;
    END;
    CALL need_actor('TEA', u);
    SET @grade_reason = why;
    UPDATE enrollment SET score = val WHERE oid = o AND sid = s
        AND NOT(score <=> val) AND val IS NOT NULL;
    SET @grade_reason = NULL;
    IF NOT EXISTS(SELECT 1 FROM enrollment e JOIN offering f ON f.oid = e.oid
        WHERE f.teacher = u AND e.oid = o AND e.sid = s AND e.score = val AND NOW() <= f.deadline)
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '请核对名单、成绩、任课教师及截止时间';
    END IF;
END$$

-- 13  分配管理权限  sp_right
CREATE PROCEDURE sp_right(IN target_id VARCHAR(20), IN res VARCHAR(10),
    IN a TINYINT, IN e TINYINT, IN d TINYINT)
BEGIN
    DECLARE u VARCHAR(20);
    CALL need_actor('ADM', u);
    CALL check_kind(target_id,'ADM');
    IF target_id = u OR NOT EXISTS(SELECT 1 FROM manage_right WHERE admin_id = u AND resource_type = res
        AND can_add = 1 AND can_edit = 1 AND can_del = 1)
    THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '只能分配自己拥有全部权限的资源且不能为自己授权';
    END IF;
    INSERT INTO manage_right VALUES(target_id, res, a, e, d)
    ON DUPLICATE KEY UPDATE can_add = a, can_edit = e, can_del = d;
END$$

DELIMITER ;
