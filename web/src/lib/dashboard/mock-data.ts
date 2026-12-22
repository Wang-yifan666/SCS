/**
 * Demo data for the student workbench.
 *
 * These values are intentionally local and static until the dashboard endpoints
 * are wired to the backend.
 */

export interface DashboardCourse {
	code: string;
	title: string;
	teacher: string;
	credits: number;
	score: number | null;
}

export interface DashboardScheduleSlot {
	day: string;
	period: number;
	code: string;
	room: string;
}

export interface DashboardTodo {
	title: string;
	detail: string;
	tag: string;
}

export const MOCK_TERM = '2026–2027 学年 · 第一学期';

export const MOCK_STUDENT = {
	major: '计算机科学与技术',
	cohort: '计算机一班',
	advisor: '薛凯'
} as const;

export const MOCK_COURSES: DashboardCourse[] = [
	{ code: 'DB', title: '数据库原理', teacher: '周文', credits: 3, score: 96 },
	{ code: 'DS', title: '数据结构', teacher: '林慧', credits: 4, score: 94 },
	{ code: 'C', title: '程序设计', teacher: '周文', credits: 3.5, score: 86 },
	{ code: 'LAB', title: '数据库实践', teacher: '周文', credits: 1, score: null }
];

export const MOCK_WEEK_DAYS = ['周一', '周二', '周三', '周四', '周五'];

export const MOCK_PERIODS = [
	{ id: 1, label: '第 1–2 节', time: '上午' },
	{ id: 2, label: '第 3–4 节', time: '上午' },
	{ id: 3, label: '第 5–6 节', time: '下午' }
] as const;

export const MOCK_SCHEDULE: DashboardScheduleSlot[] = [
	{ day: '周一', period: 1, code: 'DB', room: 'A101' },
	{ day: '周一', period: 2, code: 'C', room: 'B201' },
	{ day: '周二', period: 3, code: 'DS', room: 'A102' },
	{ day: '周三', period: 1, code: 'LAB', room: 'A102' },
	{ day: '周四', period: 2, code: 'DB', room: 'A101' },
	{ day: '周五', period: 1, code: 'DS', room: 'A102' }
];

export const MOCK_TODOS: DashboardTodo[] = [
	{
		title: '完成《数据库原理》课程评价',
		detail: '课程评价 · 12 月 27 日截止',
		tag: '本周'
	},
	{
		title: '确认下学期选课意向',
		detail: '选课中心 · 1 月 5 日截止',
		tag: '待处理'
	}
];
