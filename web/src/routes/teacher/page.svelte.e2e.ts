import { expect, test } from '@playwright/test';
import type {
	TeacherGradeStats,
	TeacherOffering,
	TeacherRatingSummary,
	TeacherRosterEntry
} from '../../lib/api/teacher';
import { jsonReply, mockStudentSession, profile } from '../../lib/test/e2e-fixtures';

const offering: TeacherOffering = {
	tid: 'S2',
	oid: 101,
	code: 'DB',
	title: '数据库原理',
	credits: 3,
	section_no: 1,
	teacher: 'T01',
	teacher_name: '周文',
	capacity: 20,
	taken: 2,
	free_seats: 18,
	fill_pct: 10,
	deadline: '2099-06-30T12:00:00',
	is_current: true
};

const historicalOffering: TeacherOffering = {
	tid: 'S1',
	oid: 201,
	code: 'C',
	title: '程序设计',
	credits: 3,
	section_no: 1,
	teacher: 'T01',
	teacher_name: '周文',
	capacity: 20,
	taken: 2,
	free_seats: 18,
	fill_pct: 10,
	deadline: '2025-06-30T12:00:00',
	is_current: false
};

let roster: TeacherRosterEntry[] = [
	{
		tid: 'S2',
		oid: 101,
		title: '数据库原理',
		sid: '2502',
		full_name: '吴桐',
		cid: 'C1',
		score: 55
	},
	{
		tid: 'S2',
		oid: 101,
		title: '数据库原理',
		sid: '2501',
		full_name: '方晴',
		cid: 'C1',
		score: 90
	}
];

let stats: TeacherGradeStats = {
	tid: 'S2',
	oid: 101,
	title: '数据库原理',
	graded: 2,
	mean_score: 72.5,
	highest: 90,
	lowest: 55,
	pass_pct: 50,
	b90: 1,
	b80: 0,
	b70: 0,
	b60: 0,
	fail_n: 1
};

const ratings: TeacherRatingSummary = {
	tid: 'S2',
	oid: 101,
	code: 'DB',
	votes: 2,
	mean_stars: 4.5
};

const historicalStats: TeacherGradeStats = {
	tid: 'S1',
	oid: 201,
	title: '程序设计',
	graded: 0,
	mean_score: null,
	highest: null,
	lowest: null,
	pass_pct: null,
	b90: 0,
	b80: 0,
	b70: 0,
	b60: 0,
	fail_n: 0
};

const historicalRatings: TeacherRatingSummary = {
	tid: 'S1',
	oid: 201,
	code: 'C',
	votes: 0,
	mean_stars: null
};

test('teacher can view the roster, edit a grade with a reason, and see charts', async ({
	page
}) => {
	const teacher = profile({
		uid: 'T01',
		full_name: '周文',
		kind: 'TEA',
		must_change_password: false
	});
	let gradeBody: unknown = null;

	roster = roster.map((entry) => ({ ...entry }));
	stats = { ...stats };

	await mockStudentSession(page, teacher);
	await page.route(/\/api\/v1\/teacher\/offerings$/, (route) =>
		route.fulfill(jsonReply([offering, historicalOffering]))
	);
	await page.route(/\/api\/v1\/teacher\/offerings\/101\/roster$/, (route) =>
		route.fulfill(jsonReply(roster))
	);
	await page.route(/\/api\/v1\/teacher\/offerings\/101\/stats$/, (route) =>
		route.fulfill(jsonReply(stats))
	);
	await page.route(/\/api\/v1\/teacher\/offerings\/101\/ratings$/, (route) =>
		route.fulfill(jsonReply(ratings))
	);
	await page.route(/\/api\/v1\/teacher\/offerings\/201\/roster$/, (route) =>
		route.fulfill(jsonReply([]))
	);
	await page.route(/\/api\/v1\/teacher\/offerings\/201\/stats$/, (route) =>
		route.fulfill(jsonReply(historicalStats))
	);
	await page.route(/\/api\/v1\/teacher\/offerings\/201\/ratings$/, (route) =>
		route.fulfill(jsonReply(historicalRatings))
	);
	await page.route(/\/api\/v1\/teacher\/offerings\/101\/grades\/2501$/, async (route) => {
		gradeBody = route.request().postDataJSON();
		const input = gradeBody as { score: number; reason?: string };
		roster = roster.map((entry) =>
			entry.sid === '2501' ? { ...entry, score: input.score } : entry
		);
		stats = {
			...stats,
			mean_score: (input.score + 55) / 2,
			highest: Math.max(input.score, 55),
			lowest: Math.min(input.score, 55),
			pass_pct: input.score >= 60 ? 50 : 0,
			b90: input.score >= 90 ? 1 : 0,
			b80: input.score >= 80 && input.score < 90 ? 1 : 0,
			b70: input.score >= 70 && input.score < 80 ? 1 : 0,
			b60: input.score >= 60 && input.score < 70 ? 1 : 0,
			fail_n: input.score < 60 ? 2 : 1
		};
		await route.fulfill(jsonReply(roster.find((entry) => entry.sid === '2501')));
	});

	await page.goto('/teacher');

	await expect(page.getByRole('heading', { name: '教师工作台', level: 1 })).toBeVisible();
	await expect(page.getByLabel('选择学期')).toHaveValue('S2');
	await expect(page.getByLabel('选择学期').locator('option')).toHaveCount(2);
	await expect(page.getByLabel('选择教学班')).toHaveValue('101');
	await expect(page.getByLabel('选择教学班').locator('option')).toHaveCount(1);
	await expect(page.getByRole('button', { name: '修改成绩' })).toBeVisible();
	await expect(page.getByLabel('方晴 成绩')).toHaveCount(0);
	await expect(page.getByText('已出成绩', { exact: true })).toBeVisible();
	await expect(page.getByText('成绩分布（90+ / 80–89 / 70–79 / 60–69 / 60 以下）')).toBeVisible();
	await expect(page.getByText('4.5 / 5')).toBeVisible();

	const sortSelect = page.getByLabel('排序方式');
	const rosterList = page.getByRole('list', { name: '学生名单' });
	await expect(sortSelect).toHaveValue('score');
	await expect(rosterList.getByRole('listitem').first()).toContainText('方晴');
	await expect(rosterList.getByRole('listitem').last()).toContainText('吴桐');

	await page.getByRole('button', { name: '切换为升序' }).click();
	await expect(rosterList.getByRole('listitem').first()).toContainText('吴桐');
	await expect(rosterList.getByRole('listitem').last()).toContainText('方晴');
	await page.getByRole('button', { name: '切换为降序' }).click();

	await sortSelect.selectOption('sid');
	await expect(rosterList.getByRole('listitem').first()).toContainText('吴桐');
	await expect(rosterList.getByRole('listitem').last()).toContainText('方晴');
	await page.getByLabel('只查看不及格').check();
	await expect(rosterList.getByRole('listitem')).toHaveCount(1);
	await expect(rosterList).toContainText('吴桐');
	await expect(rosterList).not.toContainText('方晴');
	await expect(page.getByText('显示 1 / 2 人')).toBeVisible();
	await page.getByLabel('只查看不及格').uncheck();
	await sortSelect.selectOption('score');
	await expect(rosterList.getByRole('listitem').first()).toContainText('方晴');

	await page.getByRole('button', { name: '修改成绩' }).click();
	const dialog = page.getByRole('dialog', { name: '修改成绩' });
	await expect(dialog).toBeVisible();
	await expect(dialog.getByLabel('方晴 成绩')).toHaveValue('90');

	const search = dialog.getByLabel('搜索学生');
	await expect(search).toBeVisible();
	await search.fill('吴桐');
	await expect(dialog.getByLabel('方晴 成绩')).toHaveCount(0);
	await expect(dialog.getByLabel('吴桐 成绩')).toBeVisible();
	await expect(dialog.getByText('显示 1 / 2 人')).toBeVisible();
	await search.fill('');
	await expect(dialog.getByLabel('方晴 成绩')).toHaveValue('90');

	await dialog.getByLabel('方晴 成绩').fill('85');
	await dialog.getByRole('button', { name: '保存 方晴 的成绩' }).click();
	await expect(dialog.getByRole('alert')).toContainText('修改已有成绩必须填写原因');
	expect(gradeBody).toBeNull();

	await dialog.getByLabel('方晴 改分原因').fill('卷面复核');
	await dialog.getByRole('button', { name: '保存 方晴 的成绩' }).click();

	await expect(dialog.getByRole('status')).toContainText('已保存 方晴 的成绩');
	expect(gradeBody).toEqual({ score: 85, reason: '卷面复核' });
	await expect(dialog.getByLabel('方晴 成绩')).toHaveValue('85');
	await dialog.getByRole('button', { name: '关闭' }).click();
	await expect(page.getByRole('dialog')).toHaveCount(0);

	await page.getByLabel('选择学期').selectOption('S1');
	await expect(page.getByLabel('选择教学班')).toHaveValue('201');
	await expect(page.getByLabel('选择教学班').locator('option')).toHaveCount(1);
	await expect(page.getByText('程序设计', { exact: true })).toBeVisible();
	await page.getByLabel('选择学期').selectOption('S2');
	await expect(page.getByLabel('选择教学班')).toHaveValue('101');
});
