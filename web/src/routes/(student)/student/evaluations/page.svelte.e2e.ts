import { expect, test } from '@playwright/test';
import type { StudentEnrollment } from '../../../../lib/api/student';
import {
	currentTerm,
	jsonReply,
	mockStudentSession,
	profile,
	studentOverview
} from '../../../../lib/test/e2e-fixtures';

function enrollment(overrides: Partial<StudentEnrollment> = {}): StudentEnrollment {
	return {
		tid: 'S2',
		oid: 101,
		code: 'DB',
		title: '数据库原理',
		credits: 3,
		teacher_name: '周文',
		chosen_at: '2026-12-24T03:00:00',
		score: 96,
		stars: 5,
		...overrides
	};
}

test('submits one evaluation with stars and remark, and switches terms', async ({ page }) => {
	const student = profile({ must_change_password: false });
	const term = currentTerm();
	let enrolled: StudentEnrollment[] = [
		enrollment({ tid: term.tid, oid: 101, title: '数据库原理', score: 96, stars: 5 }),
		enrollment({
			tid: term.tid,
			oid: 102,
			code: 'DS',
			title: '数据结构',
			credits: 4,
			teacher_name: '林慧',
			score: 94,
			stars: null
		}),
		enrollment({
			tid: 'S1',
			oid: 201,
			code: 'C',
			title: '程序设计',
			credits: 3.5,
			teacher_name: '周文',
			score: 85,
			stars: null
		})
	];
	let evaluationBody: unknown = null;

	await mockStudentSession(page, student);
	await page.route('**/api/v1/student/overview', (route) =>
		route.fulfill(jsonReply(studentOverview({ current_term: term })))
	);
	await page.route('**/api/v1/student/enrollments', (route) => route.fulfill(jsonReply(enrolled)));
	await page.route('**/api/v1/student/evaluations', async (route) => {
		const body = route.request().postDataJSON() as {
			oid: number;
			stars: number;
			remark?: string;
		};
		evaluationBody = body;
		enrolled = enrolled.map((course) =>
			course.oid === body.oid ? { ...course, stars: body.stars } : course
		);
		await route.fulfill(
			jsonReply({ oid: body.oid, stars: body.stars, remark: body.remark ?? null }, { status: 201 })
		);
	});

	await page.goto('/student/evaluations');

	await expect(page.getByRole('heading', { name: '课程评价', level: 1 })).toBeVisible();
	const termSelect = page.getByLabel('选择学期');
	await expect(termSelect).toHaveValue('S2');
	await expect(termSelect.locator('option')).toHaveCount(2);
	await expect(page.getByRole('heading', { name: '本学期 · S2' })).toBeVisible();
	await expect(page.getByRole('heading', { name: '其他学期 · S1' })).toHaveCount(0);
	await expect(page.getByText('已评价 5 星')).toHaveCount(1);
	await expect(page.getByRole('button', { name: '评价：数据结构' })).toBeVisible();
	await expect(page.getByRole('button', { name: '评价：程序设计' })).toHaveCount(0);

	await page.getByRole('button', { name: '评价：数据结构' }).click();
	await expect(page.getByRole('button', { name: '5 星' })).toBeVisible();
	await page.getByRole('button', { name: '提交评价' }).click();

	await expect(page.getByRole('alert')).toContainText('请选择 1–5 星评分。');
	expect(evaluationBody).toBeNull();

	await page.getByRole('button', { name: '5 星' }).click();
	await page.getByLabel('评价内容（选填）').fill('讲解清晰，案例实用');
	await page.getByRole('button', { name: '提交评价' }).click();

	await expect(page.getByRole('status')).toContainText('已提交《数据结构》的评价。');
	expect(evaluationBody).toEqual({ oid: 102, stars: 5, remark: '讲解清晰，案例实用' });
	await expect(page.getByRole('button', { name: '评价：数据结构' })).toHaveCount(0);
	await expect(page.getByText('已评价 5 星')).toHaveCount(2);

	await termSelect.selectOption('S1');
	await expect(page.getByRole('heading', { name: '其他学期 · S1' })).toBeVisible();
	await expect(page.getByRole('button', { name: '评价：程序设计' })).toBeVisible();
	await expect(page.getByRole('button', { name: '评价：数据结构' })).toHaveCount(0);
});
