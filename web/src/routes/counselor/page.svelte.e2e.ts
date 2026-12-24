import { expect, test } from '@playwright/test';
import type {
	CounselorClass,
	CounselorClassStat,
	CounselorRankedStudent,
	CounselorStudent,
	CounselorStudentGrade,
	CounselorTermStat,
	CounselorTopCourse
} from '../../lib/api/counselor';
import { jsonReply, mockStudentSession, profile } from '../../lib/test/e2e-fixtures';

const classes: CounselorClass[] = [{ cid: 'C1', cname: '计算机一班', students: 3 }];
const students: CounselorStudent[] = [
	{ cid: 'C1', cname: '计算机一班', sid: '2501', full_name: '方晴' },
	{ cid: 'C1', cname: '计算机一班', sid: '2502', full_name: '吴桐' },
	{ cid: 'C1', cname: '计算机一班', sid: '2509', full_name: '许乐' }
];
const classStats: CounselorClassStat[] = [
	{ cid: 'C1', tid: 'S1', graded: 1, mean_score: 70, pass_pct: 100 },
	{ cid: 'C1', tid: 'S2', graded: 2, mean_score: 62, pass_pct: 50 }
];
const termStats: CounselorTermStat[] = [
	{
		cid: 'C1',
		tid: 'S2',
		sid: '2502',
		full_name: '吴桐',
		selected_n: 2,
		graded: 2,
		mean_score: 45,
		fail_n: 2
	}
];
const warnings: CounselorTermStat[] = [
	{
		cid: 'C1',
		tid: 'S2',
		sid: '2502',
		full_name: '吴桐',
		selected_n: 2,
		graded: 2,
		mean_score: 45,
		fail_n: 1
	}
];
const topCourses: CounselorTopCourse[] = [
	{ cid: 'C1', tid: 'S2', code: 'DB', title: '数据库原理', fail_students: 2, pos: 1 }
];
const ranking: CounselorRankedStudent[] = [
	{ cid: 'C1', tid: 'S2', sid: '2501', full_name: '方晴', mean_score: 95, fail_n: 0, pos: 1 }
];
const scholars: CounselorRankedStudent[] = ranking;
const grades: CounselorStudentGrade[] = [
	{
		cid: 'C1',
		cname: '计算机一班',
		sid: '2501',
		full_name: '方晴',
		tid: 'S1',
		oid: 201,
		code: 'C',
		title: '程序设计',
		score: 88,
		result_flag: '及格'
	},
	{
		cid: 'C1',
		cname: '计算机一班',
		sid: '2501',
		full_name: '方晴',
		tid: 'S2',
		oid: 101,
		code: 'DB',
		title: '数据库原理',
		score: 95,
		result_flag: '及格'
	}
];

test('counselor sees full class roster, student grades, warnings, rankings and top courses', async ({
	page
}) => {
	const counselor = profile({
		uid: 'F01',
		full_name: '薛凯',
		kind: 'ADV',
		must_change_password: false
	});

	await mockStudentSession(page, counselor);
	await page.route(/\/api\/v1\/counselor\/current-term$/, (route) =>
		route.fulfill(
			jsonReply({
				tid: 'S2',
				starts: '2026-11-24',
				ends: '2027-03-24',
				opens: '2026-11-14T00:00:00',
				closes: '2027-02-22T00:00:00'
			})
		)
	);
	await page.route(/\/api\/v1\/counselor\/classes$/, (route) => route.fulfill(jsonReply(classes)));
	await page.route(/\/api\/v1\/counselor\/classes\/C1\/students$/, (route) =>
		route.fulfill(jsonReply(students))
	);
	await page.route(/\/api\/v1\/counselor\/classes\/C1\/stats$/, (route) =>
		route.fulfill(jsonReply(classStats))
	);
	await page.route(/\/api\/v1\/counselor\/classes\/C1\/term-stats$/, (route) =>
		route.fulfill(jsonReply(termStats))
	);
	await page.route(/\/api\/v1\/counselor\/classes\/C1\/warnings$/, (route) =>
		route.fulfill(jsonReply(warnings))
	);
	await page.route(/\/api\/v1\/counselor\/classes\/C1\/focus$/, (route) =>
		route.fulfill(jsonReply(warnings))
	);
	await page.route(/\/api\/v1\/counselor\/classes\/C1\/top-courses$/, (route) =>
		route.fulfill(jsonReply(topCourses))
	);
	await page.route(/\/api\/v1\/counselor\/classes\/C1\/ranking$/, (route) =>
		route.fulfill(jsonReply(ranking))
	);
	await page.route(/\/api\/v1\/counselor\/classes\/C1\/scholars$/, (route) =>
		route.fulfill(jsonReply(scholars))
	);
	await page.route(/\/api\/v1\/counselor\/students\/2501\/grades$/, (route) =>
		route.fulfill(jsonReply(grades))
	);
	await page.route(/\/api\/v1\/counselor\/students\/2509\/grades$/, (route) =>
		route.fulfill(jsonReply([]))
	);

	await page.goto('/counselor');

	await expect(page.getByRole('heading', { name: '辅导员工作台', level: 1 })).toBeVisible();
	await expect(page.getByRole('tab', { name: '学生与成绩' })).toBeVisible();

	const termSelect = page.getByLabel('选择学期');
	await expect(termSelect).toHaveValue('S2');
	await expect(termSelect.locator('option')).toHaveCount(2);
	await expect(page.getByRole('cell', { name: 'S1', exact: true })).toHaveCount(0);
	await termSelect.selectOption('S1');
	await expect(page.getByRole('cell', { name: 'S1', exact: true })).toBeVisible();
	await termSelect.selectOption('S2');

	await page.getByRole('tab', { name: '学生与成绩' }).click();
	await expect(page.getByText('许乐')).toBeVisible();
	await page.getByRole('button', { name: '查看 方晴 的成绩' }).click();
	await expect(page.getByText('数据库原理')).toBeVisible();
	await expect(page.getByText('程序设计')).toHaveCount(0);
	await termSelect.selectOption('S1');
	await expect(page.getByText('程序设计')).toBeVisible();
	await termSelect.selectOption('S2');
	await expect(page.getByText('及格', { exact: true })).toBeVisible();

	await page.getByRole('button', { name: '查看 许乐 的成绩' }).click();
	await expect(page.getByText('该学生当前学期暂无选课和成绩记录。')).toBeVisible();

	await page.getByRole('tab', { name: '学业预警' }).click();
	await expect(page.getByRole('heading', { name: '学业预警名单' })).toBeVisible();
	await expect(page.getByText('吴桐').first()).toBeVisible();

	await page.getByRole('tab', { name: '排名与奖学金' }).click();
	await expect(page.getByRole('heading', { name: '班级排名' })).toBeVisible();
	await expect(page.getByRole('heading', { name: '奖学金候选名单' })).toBeVisible();

	await page.getByRole('tab', { name: '课程分析' }).click();
	await expect(page.getByText('不及格人数最多的课程')).toBeVisible();
	await expect(page.getByText('数据库原理')).toBeVisible();
});
