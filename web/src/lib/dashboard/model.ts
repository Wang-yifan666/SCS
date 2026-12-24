import type { CurrentTerm, StudentEnrollment, StudentScheduleEntry } from '../api/student';

export const PERIOD_BLOCKS = [
	{ id: 1, label: '第 1–2 节', time: '上午' },
	{ id: 2, label: '第 3–4 节', time: '上午' },
	{ id: 3, label: '第 5–6 节', time: '下午' },
	{ id: 4, label: '第 7–8 节', time: '下午' }
] as const;

const DAY_LABELS = ['周一', '周二', '周三', '周四', '周五', '周六', '周日'] as const;

export interface ScheduleDay {
	label: string;
	index: number;
	date: string;
}

export interface ScheduleCell {
	day: ScheduleDay;
	entries: StudentScheduleEntry[];
}

export interface SchedulePeriod {
	id: number;
	label: string;
	time: string;
	cells: ScheduleCell[];
}

export interface WeekSchedule {
	weekStart: string;
	weekEnd: string;
	weekDays: ScheduleDay[];
	periods: SchedulePeriod[];
	courseCount: number;
	entryCount: number;
}

export interface CourseSummary {
	total: number;
	graded: number;
	pending: number;
	totalCredits: number;
	gradedCredits: number;
	pendingCredits: number;
	averageScore: number | null;
	averageScoreLabel: string;
	creditProgress: number;
	creditProgressLabel: number;
}

export interface DashboardTodo {
	title: string;
	detail: string;
	tag: string;
}

const COURSE_TONES: Record<string, string> = {
	DB: 'border-accent/25 bg-primary/30',
	DS: 'border-accent/20 bg-accent/10',
	C: 'border-primary/50 bg-primary/20',
	LAB: 'border-accent/30 bg-accent/15'
};

const FALLBACK_TONES = [
	'border-accent/25 bg-primary/30',
	'border-accent/20 bg-accent/10',
	'border-primary/50 bg-primary/20',
	'border-accent/30 bg-accent/15'
];

function pad(value: number): string {
	return String(value).padStart(2, '0');
}

function dateKey(date: Date): string {
	return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

function parseDateKey(value: string): Date {
	const [year, month, day] = value.split('-').map(Number);
	return new Date(year, month - 1, day, 12);
}

function startOfWeek(now: Date): Date {
	const date = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 12);
	const offset = (date.getDay() + 6) % 7;
	date.setDate(date.getDate() - offset);
	return date;
}

function addDays(date: Date, days: number): Date {
	const copy = new Date(date);
	copy.setDate(copy.getDate() + days);
	return copy;
}

export function formatTermLabel(term: CurrentTerm | null): string {
	return term ? `${term.tid} · ${term.starts} 至 ${term.ends}` : '当前没有进行中的学期';
}

export function summarizeCourses(courses: StudentEnrollment[]): CourseSummary {
	const graded = courses.filter((course) => course.score !== null);
	const pending = courses.length - graded.length;
	const totalCredits = courses.reduce((sum, course) => sum + course.credits, 0);
	const gradedCredits = graded.reduce((sum, course) => sum + course.credits, 0);
	const pendingCredits = courses
		.filter((course) => course.score === null)
		.reduce((sum, course) => sum + course.credits, 0);
	const averageScore =
		graded.length === 0
			? null
			: graded.reduce((sum, course) => sum + (course.score ?? 0), 0) / graded.length;
	const creditProgress = totalCredits === 0 ? 0 : gradedCredits / totalCredits;

	return {
		total: courses.length,
		graded: graded.length,
		pending,
		totalCredits,
		gradedCredits,
		pendingCredits,
		averageScore,
		averageScoreLabel: averageScore === null ? '—' : averageScore.toFixed(1),
		creditProgress,
		creditProgressLabel: Math.round(creditProgress * 100)
	};
}

export function buildTodos(courses: StudentEnrollment[]): DashboardTodo[] {
	const todos: DashboardTodo[] = [];

	for (const course of courses) {
		if (course.score === null) {
			todos.push({
				title: `等待《${course.title}》成绩`,
				detail: '任课教师尚未录入成绩',
				tag: '成绩'
			});
		} else if (course.stars === null) {
			todos.push({
				title: `评价《${course.title}》`,
				detail: '课程已出分，尚未提交课程评价',
				tag: '评价'
			});
		}
	}

	return todos;
}

export function buildWeekSchedule(
	entries: StudentScheduleEntry[],
	now: Date = new Date()
): WeekSchedule {
	const weekStartDate = startOfWeek(now);
	const weekEndDate = addDays(weekStartDate, 6);
	const weekStart = dateKey(weekStartDate);
	const weekEnd = dateKey(weekEndDate);

	const inWeek = entries.filter(
		(entry) => entry.lesson_day >= weekStart && entry.lesson_day <= weekEnd
	);

	const weekendUsed = new Set<number>();
	const cellEntries = new Map<string, StudentScheduleEntry[]>();

	for (const entry of inWeek) {
		const date = parseDateKey(entry.lesson_day);
		const dayIndex = (date.getDay() + 6) % 7;
		if (dayIndex >= 5) weekendUsed.add(dayIndex);

		// 一个教学班在连续两节都排课时，合并成一个上课时段格子。
		const block = Math.min(PERIOD_BLOCKS.length, Math.max(1, Math.ceil(entry.period_no / 2)));
		const key = `${dayIndex}-${block}`;
		const list = cellEntries.get(key) ?? [];
		if (!list.some((item) => item.oid === entry.oid && item.rid === entry.rid)) list.push(entry);
		cellEntries.set(key, list);
	}

	const weekDays: ScheduleDay[] = DAY_LABELS.map((label, index) => ({
		label,
		index,
		date: dateKey(addDays(weekStartDate, index))
	})).filter((day) => day.index < 5 || weekendUsed.has(day.index));

	const periods: SchedulePeriod[] = PERIOD_BLOCKS.map((period) => ({
		...period,
		cells: weekDays.map((day) => ({
			day,
			entries: cellEntries.get(`${day.index}-${period.id}`) ?? []
		}))
	}));

	const courseCount = new Set(inWeek.map((entry) => entry.code)).size;

	return { weekStart, weekEnd, weekDays, periods, courseCount, entryCount: inWeek.length };
}

export function courseTone(code: string): string {
	const known = COURSE_TONES[code];
	if (known) return known;

	let hash = 0;
	for (const character of code) hash = (hash * 31 + character.charCodeAt(0)) >>> 0;
	return FALLBACK_TONES[hash % FALLBACK_TONES.length] ?? 'border-line/70 bg-midnight/30';
}
