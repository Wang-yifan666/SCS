import { describe, expect, it } from 'vitest';
import type {
	ChoiceReportRow,
	GradeChange,
	RatingReportRow,
	RoomUsageReportRow,
	SaturationReportRow,
	WorkloadReportRow
} from '../../../lib/api/admin';
import { toCsv } from '../../../lib/export';
import {
	choicesCsv,
	clampFillPct,
	formatFillPct,
	formatNumber,
	formatStars,
	formatTimestamp,
	gradeChangesCsv,
	parseGradeFilters,
	ratingsCsv,
	roomUsageCsv,
	saturationCsv,
	workloadCsv
} from './report-utils';

const choice: ChoiceReportRow = {
	sid: '2501',
	full_name: '方晴',
	cid: 'C1',
	tid: 'S2',
	oid: 101,
	code: 'DB',
	title: '数据库原理',
	chosen_at: '2026-12-23T02:44:59'
};

const saturationRow: SaturationReportRow = {
	tid: 'S2',
	oid: 101,
	code: 'DB',
	title: '数据库原理',
	credits: 3,
	section_no: 1,
	teacher: 'T01',
	teacher_name: '周文',
	capacity: 10,
	taken: 7,
	free_seats: 3,
	fill_pct: 70,
	deadline: '2027-04-02T12:00:00'
};

const workloadRow: WorkloadReportRow = {
	tid: 'S2',
	teacher: 'T01',
	teacher_name: '周文',
	courses: 2,
	sections: 3,
	periods: 4
};

const roomUsageRow: RoomUsageReportRow = { tid: 'S2', rid: 'A101', periods: 3 };

const ratingRow: RatingReportRow = { tid: 'S2', oid: 101, code: 'DB', votes: 2, mean_stars: 4.5 };

const gradeChange: GradeChange = {
	log_id: 3,
	sid: '2507',
	oid: 101,
	tid: 'S2',
	editor: 'T01',
	changed_at: '2026-12-22T19:19:17',
	old_score: 84,
	new_score: 85,
	reason: '复核,加分'
};

describe('parseGradeFilters', () => {
	it('allows both filters to be empty', () => {
		expect(parseGradeFilters({ sid: '  ', oid: '' })).toEqual({
			ok: true,
			filters: { sid: '', oid: null }
		});
	});

	it('trims valid sid and oid values', () => {
		expect(parseGradeFilters({ sid: ' 2507 ', oid: ' 101 ' })).toEqual({
			ok: true,
			filters: { sid: '2507', oid: 101 }
		});
	});

	it('accepts a sid-only filter', () => {
		expect(parseGradeFilters({ sid: 'S_2507-a', oid: '' })).toEqual({
			ok: true,
			filters: { sid: 'S_2507-a', oid: null }
		});
	});

	it('accepts the largest valid oid', () => {
		expect(parseGradeFilters({ sid: '', oid: '2147483647' })).toEqual({
			ok: true,
			filters: { sid: '', oid: 2_147_483_647 }
		});
	});

	it.each(['学生2507', '2507 01', '2507,01', 'A'.repeat(21)])(
		'rejects an invalid sid %j',
		(sid) => {
			expect(parseGradeFilters({ sid, oid: '' })).toEqual({
				ok: false,
				error: '学号需为 1–20 位字母、数字、下划线或短横线。'
			});
		}
	);

	it.each(['abc', '0', '-1', '1.5', '2147483648', '99999999999999999999'])(
		'rejects an invalid oid %j',
		(oid) => {
			expect(parseGradeFilters({ sid: '', oid }).ok).toBe(false);
		}
	);
});

describe('format helpers', () => {
	it('formats timestamps with a space instead of T', () => {
		expect(formatTimestamp('2026-12-23T02:44:59')).toBe('2026-12-23 02:44:59');
		expect(formatTimestamp('')).toBe('—');
	});

	it('keeps integers compact and rounds decimals to at most two places', () => {
		expect(formatNumber(84)).toBe('84');
		expect(formatNumber(4.5)).toBe('4.5');
		expect(formatNumber(84.256)).toBe('84.26');
		expect(formatNumber(Number.NaN)).toBe('—');
	});

	it('formats fill percentage with one decimal and clamps progress widths', () => {
		expect(formatFillPct(70)).toBe('70.0%');
		expect(formatFillPct(66.666)).toBe('66.7%');
		expect(clampFillPct(120)).toBe(100);
		expect(clampFillPct(-5)).toBe(0);
		expect(clampFillPct(Number.NaN)).toBe(0);
	});

	it('renders a dash when a course has no rating yet', () => {
		expect(formatStars(null)).toBe('—');
		expect(formatStars(4.5)).toBe('4.5 / 5');
	});
});

describe('CSV builders', () => {
	it('maps the choices report columns and filename', () => {
		const table = choicesCsv([choice]);
		expect(table.filename).toBe('admin-report-choices.csv');
		expect(table.headers).toEqual([
			'学号',
			'姓名',
			'行政班',
			'学期',
			'教学班编号',
			'课程号',
			'课程名称',
			'选课时间'
		]);
		expect(table.rows).toEqual([
			['2501', '方晴', 'C1', 'S2', 101, 'DB', '数据库原理', '2026-12-23T02:44:59']
		]);
	});

	it('maps every saturation field including fill_pct and free seats', () => {
		const table = saturationCsv([saturationRow]);
		expect(table.filename).toBe('admin-report-saturation.csv');
		expect(table.headers).toHaveLength(13);
		expect(table.headers.at(-2)).toBe('饱和度(%)');
		expect(table.rows).toEqual([
			['S2', 101, 'DB', '数据库原理', 3, 1, 'T01', '周文', 10, 7, 3, 70, '2027-04-02T12:00:00']
		]);
	});

	it('maps workload and room usage columns', () => {
		expect(workloadCsv([workloadRow])).toMatchObject({
			filename: 'admin-report-teacher-workload.csv',
			rows: [['S2', 'T01', '周文', 2, 3, 4]]
		});
		expect(roomUsageCsv([roomUsageRow])).toMatchObject({
			filename: 'admin-report-room-usage.csv',
			headers: ['学期', '教室', '已排节次'],
			rows: [['S2', 'A101', 3]]
		});
	});

	it('exports an empty mean_stars cell when there are no votes', () => {
		const table = ratingsCsv([ratingRow, { ...ratingRow, oid: 102, votes: 0, mean_stars: null }]);
		expect(table.filename).toBe('admin-report-ratings.csv');
		expect(table.rows).toEqual([
			['S2', 101, 'DB', 2, 4.5],
			['S2', 102, 'DB', 0, '']
		]);
	});

	it('names grade-change exports after applied filters and escapes commas in reasons', () => {
		expect(gradeChangesCsv([gradeChange]).filename).toBe('admin-report-grade-changes.csv');
		expect(gradeChangesCsv([gradeChange], { sid: '2507', oid: null }).filename).toBe(
			'admin-report-grade-changes-sid-2507.csv'
		);
		expect(gradeChangesCsv([gradeChange], { sid: '2507', oid: 101 }).filename).toBe(
			'admin-report-grade-changes-sid-2507-oid-101.csv'
		);

		const table = gradeChangesCsv([gradeChange], { sid: '2507', oid: 101 });
		expect(toCsv(table.headers, table.rows)).toBe(
			'日志编号,学号,教学班编号,操作人,改分时间,原成绩,新成绩,改分原因\r\n' +
				'3,2507,101,T01,2026-12-22T19:19:17,84,85,"复核,加分"'
		);
	});
});
