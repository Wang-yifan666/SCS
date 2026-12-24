-- 01_schema.sql — 建库与 15 张基础表
-- 执行顺序：01 → 02 → 03 → 04 → 05 → 06 → 07；08、09 为可选演示与报告查询。
-- 仅首次安装执行；数据库和同名对象已存在时会失败。

SET NAMES utf8mb4;
CREATE DATABASE study_final
    CHARACTER SET utf8mb4
    COLLATE utf8mb4_0900_as_cs;
USE study_final;

-- 一、基本表（15 个）
-- --------------------------------------------

-- 01  人员账号  account
CREATE TABLE account (
    uid VARCHAR(20) PRIMARY KEY,
    password_hash VARCHAR(255),
    must_change_password TINYINT NOT NULL DEFAULT 0,
    full_name VARCHAR(40) NOT NULL,
    kind ENUM('STU','TEA','ADV','ADM') NOT NULL,
    state ENUM('PENDING','ACTIVE','REJECTED','DISABLED') NOT NULL DEFAULT 'PENDING',
    phone VARCHAR(20),
    email VARCHAR(100),
    reviewer VARCHAR(20),
    reviewed_at DATETIME,
    FOREIGN KEY(reviewer) REFERENCES account(uid),
    CHECK (must_change_password IN (0, 1)),
    CHECK ((reviewer IS NULL) = (reviewed_at IS NULL))
) ENGINE = InnoDB;

-- 02  管理权限  manage_right
CREATE TABLE manage_right (
    admin_id VARCHAR(20) NOT NULL,
    resource_type ENUM('STU','TEA','ADV','COURSE') NOT NULL,
    can_add TINYINT NOT NULL,
    can_edit TINYINT NOT NULL,
    can_del TINYINT NOT NULL,
    PRIMARY KEY(admin_id, resource_type),
    FOREIGN KEY(admin_id) REFERENCES account(uid),
    CHECK (can_add IN (0, 1) AND can_edit IN (0, 1) AND can_del IN (0, 1))
) ENGINE = InnoDB;

-- 03  专业  major
CREATE TABLE major (
    mid VARCHAR(12) PRIMARY KEY,
    mname VARCHAR(60) NOT NULL UNIQUE
) ENGINE = InnoDB;

-- 04  行政班  cohort
CREATE TABLE cohort (
    cid VARCHAR(12) PRIMARY KEY,
    cname VARCHAR(40) NOT NULL,
    mid VARCHAR(12) NOT NULL,
    advisor VARCHAR(20) NOT NULL,
    UNIQUE(mid, cname),
    FOREIGN KEY(mid) REFERENCES major(mid),
    FOREIGN KEY(advisor) REFERENCES account(uid)
) ENGINE = InnoDB;

-- 05  学生  student
CREATE TABLE student (
    sid VARCHAR(20) PRIMARY KEY,
    cid VARCHAR(12) NOT NULL,
    FOREIGN KEY(sid) REFERENCES account(uid),
    FOREIGN KEY(cid) REFERENCES cohort(cid)
) ENGINE = InnoDB;

-- 06  学期  term
CREATE TABLE term (
    tid VARCHAR(12) PRIMARY KEY,
    starts DATE NOT NULL,
    ends DATE NOT NULL,
    opens DATETIME NOT NULL,
    closes DATETIME NOT NULL,
    CHECK (starts <= ends AND opens < closes AND DATE(closes) <= ends)
) ENGINE = InnoDB;

-- 07  课程  course
CREATE TABLE course (
    code VARCHAR(16) PRIMARY KEY,
    title VARCHAR(80) NOT NULL,
    credits DECIMAL(4, 1) NOT NULL CHECK (credits > 0)
) ENGINE = InnoDB;

-- 08  先修关系  prereq
CREATE TABLE prereq (
    code VARCHAR(16) NOT NULL,
    required_code VARCHAR(16) NOT NULL,
    PRIMARY KEY(code, required_code),
    FOREIGN KEY(code) REFERENCES course(code),
    FOREIGN KEY(required_code) REFERENCES course(code),
    CHECK (code <> required_code)
) ENGINE = InnoDB;

-- 09  教室  room
CREATE TABLE room (
    rid VARCHAR(20) PRIMARY KEY,
    seats INT NOT NULL CHECK (seats > 0)
) ENGINE = InnoDB;

-- 10  教学班  offering
CREATE TABLE offering (
    oid INT PRIMARY KEY,
    code VARCHAR(16) NOT NULL,
    tid VARCHAR(12) NOT NULL,
    section_no SMALLINT NOT NULL,
    teacher VARCHAR(20) NOT NULL,
    capacity INT NOT NULL,
    deadline DATETIME NOT NULL,
    UNIQUE(tid, code, section_no),
    FOREIGN KEY(code) REFERENCES course(code),
    FOREIGN KEY(tid) REFERENCES term(tid),
    FOREIGN KEY(teacher) REFERENCES account(uid),
    CHECK (capacity > 0 AND section_no > 0)
) ENGINE = InnoDB;

-- 11  排课节次  slot
CREATE TABLE slot (
    oid INT NOT NULL,
    lesson_day DATE NOT NULL,
    period_no TINYINT NOT NULL,
    rid VARCHAR(20) NOT NULL,
    PRIMARY KEY(oid, lesson_day, period_no), UNIQUE(rid, lesson_day, period_no),
    FOREIGN KEY(oid) REFERENCES offering(oid),
    FOREIGN KEY(rid) REFERENCES room(rid),
    CHECK (period_no > 0)
) ENGINE = InnoDB;

-- 12  选课  enrollment
CREATE TABLE enrollment (
    sid VARCHAR(20) NOT NULL,
    oid INT NOT NULL,
    chosen_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    score DECIMAL(5, 2) DEFAULT NULL,
    PRIMARY KEY(sid, oid),
    FOREIGN KEY(sid) REFERENCES student(sid),
    FOREIGN KEY(oid) REFERENCES offering(oid),
    CHECK (score BETWEEN 0 AND 100)
) ENGINE = InnoDB;

-- 13  课程评价  evaluation
CREATE TABLE evaluation (
    sid VARCHAR(20) NOT NULL,
    oid INT NOT NULL,
    stars TINYINT NOT NULL CHECK (stars BETWEEN 1 AND 5),
    remark VARCHAR(300),
    posted_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY(sid, oid),
    FOREIGN KEY(sid, oid) REFERENCES enrollment(sid, oid)
) ENGINE = InnoDB;

-- 14  成绩修改日志  grade_log
CREATE TABLE grade_log (
    log_id BIGINT AUTO_INCREMENT PRIMARY KEY,
    sid VARCHAR(20) NOT NULL,
    oid INT NOT NULL,
    editor VARCHAR(20) NOT NULL,
    changed_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    old_score DECIMAL(5, 2) NOT NULL,
    new_score DECIMAL(5, 2) NOT NULL,
    reason VARCHAR(200) NOT NULL,
    FOREIGN KEY(sid, oid) REFERENCES enrollment(sid, oid),
    FOREIGN KEY(editor) REFERENCES account(uid),
    CHECK (old_score <> new_score AND CHAR_LENGTH(TRIM(reason)) > 0),
    CHECK (old_score BETWEEN 0 AND 100 AND new_score BETWEEN 0 AND 100)
) ENGINE = InnoDB;

-- 15  连接与当前用户  app_session
CREATE TABLE app_session (
    conn_id BIGINT UNSIGNED PRIMARY KEY,
    uid VARCHAR(20) NOT NULL,
    expires_at DATETIME NOT NULL,
    INDEX ix_expires USING BTREE (expires_at)
) ENGINE = MEMORY;
