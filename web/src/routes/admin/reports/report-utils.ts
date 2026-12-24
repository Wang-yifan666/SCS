import type {
	ChoiceReportRow,
	GradeChange,
	RatingReportRow,
	RoomUsageReportRow,
	SaturationReportRow,
	WorkloadReportRow
} from '../../../lib/api/admin';

export interface CsvTable {
	filename: string;
	headers: string[];
	rows: unknown[][];
}

export interface GradeChangeFilters {
	sid: string;
	oid: number | null;
}

export const EMPTY_GRADE_FILTERS: GradeChangeFilters = { sid: '', oid: null };

export type GradeFilterParseResult =
	{ ok: true; filters: GradeChangeFilters } | { ok: false; error: string };

const MAX_OID = 2_147_483_647;

/** 将饱和度限制在进度条可表示的 0–100 区间内。 */
export function clampFillPct(value: number): number {
	if (!Number.isFinite(value)) return 0;
	return Math.min(100, Math.max(0, value));
}

/** 后端时间统一输出到秒（ISO 精度的本地时间），页面展示时用空格分隔日期与时间。 */
export function formatTimestamp(value: string): string {
	return value ? value.replace('T', ' ') : '—';
}

/** 最多保留两位小数，整数不带多余的小数位。 */
export function formatNumber(value: number): string {
	if (!Number.isFinite(value)) return '—';
	if (Number.isInteger(value)) return String(value);
	return String(Number(value.toFixed(2)));
}

export function formatFillPct(value: number): string {
	if (!Number.isFinite(value)) return '—';
	return `${value.toFixed(1)}%`;
}

export function formatStars(value: number | null): string {
	if (value === null || !Number.isFinite(value)) return '—';
	return `${value.toFixed(1)} / 5`;
}

/**
 * 校验改分日志的筛选输入。学号规则与后端 validate_uid 一致，教学班编号为正整数；
 * 两项均可留空。返回的筛选值已去除首尾空白，可直接用于接口查询与 CSV 文件名。
 */
export function parseGradeFilters(input: { sid: string; oid: string }): GradeFilterParseResult {
	const sid = input.sid.trim();
	const oidText = input.oid.trim();

	if (sid && !/^[A-Za-z0-9_-]{1,20}$/.test(sid)) {
		return { ok: false, error: '学号需为 1–20 位字母、数字、下划线或短横线。' };
	}
	if (!oidText) {
		return { ok: true, filters: { sid, oid: null } };
	}
	if (!/^\d+$/.test(oidText)) {
		return { ok: false, error: '教学班编号必须为正整数。' };
	}
	const oid = Number(oidText);
	if (oid < 1) {
		return { ok: false, error: '教学班编号必须为正整数。' };
	}
	if (!Number.isSafeInteger(oid) || oid > MAX_OID) {
		return { ok: false, error: '教学班编号超出有效范围。' };
	}
	return { ok: true, filters: { sid, oid } };
}

export function choicesCsv(rows: ChoiceReportRow[]): CsvTable {
	return {
		filename: 'admin-report-choices.csv',
		headers: ['学号', '姓名', '行政班', '学期', '教学班编号', '课程号', '课程名称', '选课时间'],
		rows: rows.map((row) => [
			row.sid,
			row.full_name,
			row.cid,
			row.tid,
			row.oid,
			row.code,
			row.title,
			row.chosen_at
		])
	};
}

export function saturationCsv(rows: SaturationReportRow[]): CsvTable {
	return {
		filename: 'admin-report-saturation.csv',
		headers: [
			'学期',
			'教学班编号',
			'课程号',
			'课程名称',
			'学分',
			'教学班序号',
			'教师工号',
			'教师姓名',
			'容量',
			'已选人数',
			'剩余名额',
			'饱和度(%)',
			'选课截止时间'
		],
		rows: rows.map((row) => [
			row.tid,
			row.oid,
			row.code,
			row.title,
			row.credits,
			row.section_no,
			row.teacher,
			row.teacher_name,
			row.capacity,
			row.taken,
			row.free_seats,
			row.fill_pct,
			row.deadline
		])
	};
}

export function workloadCsv(rows: WorkloadReportRow[]): CsvTable {
	return {
		filename: 'admin-report-teacher-workload.csv',
		headers: ['学期', '教师工号', '教师姓名', '课程门数', '教学班数', '排课节次'],
		rows: rows.map((row) => [
			row.tid,
			row.teacher,
			row.teacher_name,
			row.courses,
			row.sections,
			row.periods
		])
	};
}

export function roomUsageCsv(rows: RoomUsageReportRow[]): CsvTable {
	return {
		filename: 'admin-report-room-usage.csv',
		headers: ['学期', '教室', '已排节次'],
		rows: rows.map((row) => [row.tid, row.rid, row.periods])
	};
}

export function ratingsCsv(rows: RatingReportRow[]): CsvTable {
	return {
		filename: 'admin-report-ratings.csv',
		headers: ['学期', '教学班编号', '课程号', '评价人数', '平均星级'],
		rows: rows.map((row) => [row.tid, row.oid, row.code, row.votes, row.mean_stars ?? ''])
	};
}

export function gradeChangesCsv(
	rows: GradeChange[],
	filters: GradeChangeFilters = EMPTY_GRADE_FILTERS
): CsvTable {
	const parts = ['admin-report-grade-changes'];
	if (filters.sid) parts.push(`sid-${filters.sid}`);
	if (filters.oid !== null) parts.push(`oid-${filters.oid}`);

	return {
		filename: `${parts.join('-')}.csv`,
		headers: [
			'日志编号',
			'学号',
			'教学班编号',
			'操作人',
			'改分时间',
			'原成绩',
			'新成绩',
			'改分原因'
		],
		rows: rows.map((row) => [
			row.log_id,
			row.sid,
			row.oid,
			row.editor,
			row.changed_at,
			row.old_score,
			row.new_score,
			row.reason
		])
	};
}
