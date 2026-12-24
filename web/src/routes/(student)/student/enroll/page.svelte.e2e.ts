import { expect, test } from '@playwright/test';
import type { AvailableOffering, StudentEnrollment } from '../../../../lib/api/student';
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
		score: null,
		stars: null,
		...overrides
	};
}

function offering(overrides: Partial<AvailableOffering> = {}): AvailableOffering {
	return {
		tid: 'S2',
		oid: 103,
		code: 'LAB',
		title: '数据库实践',
		credits: 1,
		section_no: 2,
		teacher: 'T01',
		teacher_name: '周文',
		capacity: 10,
		taken: 1,
		free_seats: 9,
		fill_pct: 10,
		deadline: '2027-04-02T12:00:00',
		...overrides
	};
}

test('enrolls in an offering and drops an ungraded unevaluated course', async ({ page }) => {
	const student = profile({ must_change_password: false });
	const term = currentTerm();
	let available: AvailableOffering[] = [offering({ tid: term.tid })];
	let enrolled: StudentEnrollment[] = [
		enrollment({ tid: term.tid, oid: 101, title: '数据库原理', score: null, stars: null }),
		enrollment({
			tid: term.tid,
			oid: 102,
			code: 'DS',
			title: '数据结构',
			credits: 4,
			teacher_name: '林慧',
			score: 94,
			stars: null
		})
	];
	let enrollBody: unknown = null;
	let dropUrl = '';

	await mockStudentSession(page, student);
	await page.route('**/api/v1/student/overview', (route) =>
		route.fulfill(jsonReply(studentOverview({ current_term: term })))
	);
	await page.route('**/api/v1/student/offerings/available', (route) =>
		route.fulfill(jsonReply(available))
	);
	await page.route(/\/api\/v1\/student\/enrollments(?:\/\d+)?$/, async (route) => {
		const request = route.request();
		const url = new URL(request.url());

		if (request.method() === 'GET') {
			await route.fulfill(jsonReply(enrolled));
			return;
		}

		if (request.method() === 'POST') {
			const body = request.postDataJSON() as { oid: number };
			enrollBody = body;
			const selected = available.find((item) => item.oid === body.oid);
			if (!selected) {
				await route.fulfill(
					jsonReply(null, { status: 404, code: 'NOT_FOUND', message: '未找到教学班' })
				);
				return;
			}
			available = available.filter((item) => item.oid !== body.oid);
			const course = enrollment({
				tid: selected.tid,
				oid: selected.oid,
				code: selected.code,
				title: selected.title,
				credits: selected.credits,
				teacher_name: selected.teacher_name,
				chosen_at: '2026-12-24T03:10:00',
				score: null,
				stars: null
			});
			enrolled = [...enrolled, course];
			await route.fulfill(jsonReply(course, { status: 201 }));
			return;
		}

		if (request.method() === 'DELETE') {
			dropUrl = url.pathname;
			const oid = Number(url.pathname.split('/').pop());
			const dropped = enrolled.find((item) => item.oid === oid) ?? null;
			enrolled = enrolled.filter((item) => item.oid !== oid);
			await route.fulfill(jsonReply(dropped));
			return;
		}

		await route.fulfill(
			jsonReply(null, { status: 405, code: 'METHOD_NOT_ALLOWED', message: '不支持的请求' })
		);
	});

	await page.goto('/student/enroll');

	await expect(page.getByRole('heading', { name: '选课与退课', level: 1 })).toBeVisible();
	await expect(page.getByRole('heading', { name: '可选教学班' })).toBeVisible();
	await expect(page.getByRole('heading', { name: '本学期已选课程' })).toBeVisible();
	await expect(page.getByRole('button', { name: '选课：数据库实践（2 班）' })).toBeVisible();
	await expect(page.getByRole('button', { name: '退课：数据库原理' })).toBeVisible();
	await expect(page.getByRole('button', { name: '退课：数据结构' })).toHaveCount(0);
	await expect(page.getByText('已出分，不可退')).toBeVisible();

	await page.getByRole('button', { name: '选课：数据库实践（2 班）' }).click();

	await expect(page.getByRole('status')).toContainText('已选上《数据库实践》');
	expect(enrollBody).toEqual({ oid: 103 });
	await expect(page.getByText('当前没有可选教学班。')).toBeVisible();
	await expect(page.getByRole('button', { name: '退课：数据库实践' })).toBeVisible();

	page.once('dialog', async (dialog) => {
		expect(dialog.message()).toContain('确定退掉《数据库原理》吗');
		await dialog.accept();
	});
	await page.getByRole('button', { name: '退课：数据库原理' }).click();

	await expect(page.getByRole('status')).toContainText('已退掉《数据库原理》');
	expect(dropUrl).toBe('/api/v1/student/enrollments/101');
	await expect(page.getByRole('button', { name: '退课：数据库原理' })).toHaveCount(0);
	await expect(page.getByRole('button', { name: '退课：数据库实践' })).toBeVisible();
});

test('shows the backend enrollment conflict and keeps the offering visible', async ({ page }) => {
	const student = profile({ must_change_password: false });
	const term = currentTerm();

	await mockStudentSession(page, student);
	await page.route('**/api/v1/student/overview', (route) =>
		route.fulfill(jsonReply(studentOverview({ current_term: term })))
	);
	await page.route('**/api/v1/student/offerings/available', (route) =>
		route.fulfill(jsonReply([offering({ tid: term.tid })]))
	);
	await page.route(/\/api\/v1\/student\/enrollments(?:\/\d+)?$/, async (route) => {
		if (route.request().method() === 'GET') {
			await route.fulfill(jsonReply([]));
			return;
		}
		await route.fulfill(
			jsonReply(null, {
				status: 409,
				code: 'ENROLLMENT_DUPLICATE',
				message: '同学期已选本课程'
			})
		);
	});

	await page.goto('/student/enroll');
	await page.getByRole('button', { name: '选课：数据库实践（2 班）' }).click();

	await expect(page.getByRole('alert')).toContainText('同学期已选本课程');
	await expect(page.getByRole('button', { name: '选课：数据库实践（2 班）' })).toBeEnabled();
	await expect(page.getByRole('status')).toHaveCount(0);
});
