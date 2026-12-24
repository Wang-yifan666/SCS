import { describe, expect, it } from 'vitest';
import type { StudentEnrollment, StudentScheduleEntry } from '../api/student';
import {
	buildTodos,
	buildWeekSchedule,
	courseTone,
	formatTermLabel,
	summarizeCourses
} from './model';

function course(overrides: Partial<StudentEnrollment> = {}): StudentEnrollment {
	return {
		tid: 'S2',
		oid: 101,
		code: 'DB',
		title: '数据库原理',
		credits: 3,
		teacher_name: '周文',
		chosen_at: '2026-12-24T03:00:00',
		score: 96,
		stars: null,
		...overrides
	};
}

function slot(overrides: Partial<StudentScheduleEntry> = {}): StudentScheduleEntry {
	return {
		tid: 'S2',
		oid: 101,
		code: 'DB',
		title: '数据库原理',
		teacher_name: '周文',
		lesson_day: '2026-12-24',
		period_no: 1,
		rid: 'A101',
		...overrides
	};
}

describe('summarizeCourses', () => {
	it('summarizes grades, credits, and pending courses for the current term', () => {
		const summary = summarizeCourses([
			course({ oid: 101, credits: 3, score: 96 }),
			course({ oid: 102, code: 'DS', title: '数据结构', credits: 4, score: 94 })
		]);

		expect(summary).toMatchObject({
			total: 2,
			graded: 2,
			pending: 0,
			totalCredits: 7,
			gradedCredits: 7,
			pendingCredits: 0,
			averageScoreLabel: '95.0',
			creditProgress: 1,
			creditProgressLabel: 100
		});
	});

	it('keeps ungraded courses out of the average and credit progress', () => {
		const summary = summarizeCourses([
			course({ oid: 101, credits: 3, score: 80 }),
			course({ oid: 102, credits: 2, score: null })
		]);

		expect(summary.total).toBe(2);
		expect(summary.graded).toBe(1);
		expect(summary.pending).toBe(1);
		expect(summary.averageScore).toBe(80);
		expect(summary.creditProgress).toBeCloseTo(0.6);
		expect(summary.creditProgressLabel).toBe(60);
	});

	it('handles an empty current term', () => {
		const summary = summarizeCourses([]);

		expect(summary.total).toBe(0);
		expect(summary.averageScore).toBeNull();
		expect(summary.averageScoreLabel).toBe('—');
		expect(summary.creditProgress).toBe(0);
		expect(summary.creditProgressLabel).toBe(0);
	});
});

describe('buildTodos', () => {
	it('adds grade and evaluation tasks from real enrollment state', () => {
		const todos = buildTodos([
			course({ oid: 101, title: '数据库原理', score: 96, stars: 5 }),
			course({ oid: 102, title: '数据结构', score: 94, stars: null }),
			course({ oid: 103, title: '程序设计', score: null, stars: null })
		]);

		expect(todos).toEqual([
			{
				title: '评价《数据结构》',
				detail: '课程已出分，尚未提交课程评价',
				tag: '评价'
			},
			{
				title: '等待《程序设计》成绩',
				detail: '任课教师尚未录入成绩',
				tag: '成绩'
			}
		]);
	});

	it('returns no tasks when every course is graded and evaluated', () => {
		expect(buildTodos([course({ stars: 4 })])).toEqual([]);
	});
});

describe('buildWeekSchedule', () => {
	const now = new Date(2026, 11, 24, 12);

	it('maps real lesson dates onto the current week and merges consecutive periods', () => {
		const week = buildWeekSchedule(
			[
				slot({ period_no: 1 }),
				slot({ period_no: 2 }),
				slot({ oid: 102, code: 'DS', title: '数据结构', period_no: 3, rid: 'A102' })
			],
			now
		);

		expect(week.weekStart).toBe('2026-12-21');
		expect(week.weekEnd).toBe('2026-12-27');
		expect(week.weekDays.map((day) => day.label)).toEqual(['周一', '周二', '周三', '周四', '周五']);
		expect(week.courseCount).toBe(2);
		expect(week.entryCount).toBe(3);
		expect(week.periods).toHaveLength(4);
		expect(week.periods[0].cells[3].entries).toHaveLength(1);
		expect(week.periods[0].cells[3].entries[0].title).toBe('数据库原理');
		expect(week.periods[1].cells[3].entries[0].title).toBe('数据结构');
		expect(week.periods[2].cells[3].entries).toHaveLength(0);
	});

	it('keeps periods 7–8 in the fourth timetable block', () => {
		const week = buildWeekSchedule(
			[
				slot({ period_no: 7, rid: 'B201' }),
				slot({ period_no: 8, rid: 'B201' })
			],
			now
		);

		expect(week.courseCount).toBe(1);
		expect(week.entryCount).toBe(2);
		expect(week.periods).toHaveLength(4);
		expect(week.periods[3].id).toBe(4);
		expect(week.periods[3].label).toBe('第 7–8 节');
		expect(week.periods[3].cells[3].entries).toHaveLength(1);
	});

	it('drops schedule entries outside the current week', () => {
		const week = buildWeekSchedule([slot({ lesson_day: '2026-12-01' })], now);

		expect(week.entryCount).toBe(0);
		expect(
			week.periods.every((period) => period.cells.every((cell) => cell.entries.length === 0))
		).toBe(true);
	});

	it('adds weekend columns only when the current week has weekend lessons', () => {
		const week = buildWeekSchedule(
			[slot({ lesson_day: '2026-12-26', period_no: 5, rid: 'B201' })],
			now
		);

		expect(week.weekDays.map((day) => day.label)).toEqual([
			'周一',
			'周二',
			'周三',
			'周四',
			'周五',
			'周六'
		]);
		expect(week.periods[2].cells[5].entries).toHaveLength(1);
		expect(week.periods[2].cells[5].entries[0].rid).toBe('B201');
	});
});

describe('formatTermLabel and courseTone', () => {
	it('formats the current term range and handles no current term', () => {
		expect(
			formatTermLabel({
				tid: 'S2',
				starts: '2026-11-24',
				ends: '2027-03-24',
				opens: '2026-11-14T00:00:00',
				closes: '2027-02-22T00:00:00'
			})
		).toBe('S2 · 2026-11-24 至 2027-03-24');
		expect(formatTermLabel(null)).toBe('当前没有进行中的学期');
	});

	it('uses known tones for sample course codes and a deterministic fallback otherwise', () => {
		expect(courseTone('DB')).toContain('bg-primary/30');
		expect(courseTone('NEW')).toBe(courseTone('NEW'));
	});
});
