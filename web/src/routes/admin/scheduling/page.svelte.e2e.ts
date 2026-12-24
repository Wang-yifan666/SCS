import { expect, test, type Page } from '@playwright/test';
import type { Course, Offering, Prereq, Room, Slot, Term } from '../../../lib/api/admin';
import { jsonReply, person, profile, session } from '../../../lib/test/e2e-fixtures';

const admin = profile({
	uid: 'A01',
	full_name: '系统管理员',
	kind: 'ADM',
	must_change_password: false
});

const teachers = [
	person('T01', { full_name: '周文', kind: 'TEA', state: 'ACTIVE', must_change_password: false }),
	person('T02', { full_name: '林慧', kind: 'TEA', state: 'ACTIVE', must_change_password: false })
];

const terms: Term[] = [
	{
		tid: 'S1',
		starts: '2026-05-28',
		ends: '2026-09-25',
		opens: '2026-05-18T00:00:00',
		closes: '2026-06-07T00:00:00'
	},
	{
		tid: 'S2',
		starts: '2026-11-23',
		ends: '2027-03-23',
		opens: '2026-11-13T00:00:00',
		closes: '2027-02-21T23:59:59'
	}
];

const courses: Course[] = [
	{ code: 'DB', title: '数据库原理', credits: 3 },
	{ code: 'DS', title: '数据结构', credits: 4 },
	{ code: 'LAB', title: '数据库实验', credits: 1 }
];

const rooms: Room[] = [
	{ rid: 'A101', seats: 40 },
	{ rid: 'A102', seats: 50 }
];

async function loginAsAdmin(page: Page): Promise<void> {
	await page.route('**/api/v1/auth/login', (route) => route.fulfill(jsonReply(session(admin))));
	await page.route('**/api/v1/users/me', (route) => route.fulfill(jsonReply(admin)));
	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill('A01');
	await page.getByLabel('密码', { exact: true }).fill('STGU@A01');
	await page.getByRole('button', { name: '登录', exact: true }).click();
}

test('admin can create, edit and delete an offering and manage its slots', async ({ page }) => {
	await page.setViewportSize({ width: 1440, height: 900 });
	const offerings: Offering[] = [
		{
			oid: 101,
			code: 'DB',
			tid: 'S2',
			section_no: 1,
			teacher: 'T01',
			capacity: 30,
			deadline: '2027-01-10T12:00:00'
		},
		{
			oid: 201,
			code: 'DB',
			tid: 'S1',
			section_no: 1,
			teacher: 'T01',
			capacity: 30,
			deadline: '2026-09-30T12:00:00'
		}
	];
	const slots: Record<number, Slot[]> = {
		101: [{ oid: 101, lesson_day: '2026-12-01', period_no: 1, rid: 'A101' }]
	};
	const calls: Array<{ method: string; path: string; body?: Record<string, unknown> }> = [];

	await page.route('**/api/v1/admin/**', async (route) => {
		const request = route.request();
		const path = new URL(request.url()).pathname;
		const method = request.method();
		const body = request.postData()
			? (request.postDataJSON() as Record<string, unknown>)
			: undefined;

		if (method === 'GET' && path === '/api/v1/admin/offerings') {
			await route.fulfill(jsonReply(offerings));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/terms') {
			await route.fulfill(jsonReply(terms));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/courses') {
			await route.fulfill(jsonReply(courses));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/rooms') {
			await route.fulfill(jsonReply(rooms));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/prereqs') {
			await route.fulfill(jsonReply([]));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/people') {
			await route.fulfill(
				jsonReply({ items: teachers, total: teachers.length, page: 1, page_size: 100 })
			);
			return;
		}

		if (method === 'POST' && path === '/api/v1/admin/offerings') {
			calls.push({ method, path, body });
			const created: Offering = {
				oid: Number(body?.oid),
				code: String(body?.code),
				tid: String(body?.tid),
				section_no: Number(body?.section_no),
				teacher: String(body?.teacher),
				capacity: Number(body?.capacity),
				deadline: String(body?.deadline)
			};
			offerings.push(created);
			slots[created.oid] = [];
			await route.fulfill(jsonReply(created, { status: 201 }));
			return;
		}
		const offeringMatch = path.match(/^\/api\/v1\/admin\/offerings\/(\d+)$/);
		if (offeringMatch) {
			const oid = Number(offeringMatch[1]);
			if (method === 'PATCH') {
				calls.push({ method, path, body });
				const target = offerings.find((item) => item.oid === oid);
				if (!target) {
					await route.fulfill(
						jsonReply(null, { status: 404, code: 'RECORD_NOT_FOUND', message: '记录不存在' })
					);
					return;
				}
				Object.assign(target, body);
				await route.fulfill(jsonReply(target));
				return;
			}
			if (method === 'DELETE') {
				calls.push({ method, path });
				const index = offerings.findIndex((item) => item.oid === oid);
				if (index < 0) {
					await route.fulfill(
						jsonReply(null, { status: 404, code: 'RECORD_NOT_FOUND', message: '记录不存在' })
					);
					return;
				}
				const [removed] = offerings.splice(index, 1);
				delete slots[oid];
				await route.fulfill(jsonReply(removed));
				return;
			}
		}

		const slotsMatch = path.match(/^\/api\/v1\/admin\/offerings\/(\d+)\/slots$/);
		if (slotsMatch) {
			const oid = Number(slotsMatch[1]);
			if (method === 'GET') {
				await route.fulfill(jsonReply(slots[oid] ?? []));
				return;
			}
			if (method === 'POST') {
				calls.push({ method, path, body });
				const created: Slot = {
					oid,
					lesson_day: String(body?.lesson_day),
					period_no: Number(body?.period_no),
					rid: String(body?.rid)
				};
				(slots[oid] ??= []).push(created);
				await route.fulfill(jsonReply(created, { status: 201 }));
				return;
			}
		}

		const slotDeleteMatch = path.match(
			/^\/api\/v1\/admin\/offerings\/(\d+)\/slots\/([^/]+)\/(\d+)$/
		);
		if (slotDeleteMatch && method === 'DELETE') {
			const oid = Number(slotDeleteMatch[1]);
			const day = decodeURIComponent(slotDeleteMatch[2]);
			const period = Number(slotDeleteMatch[3]);
			calls.push({ method, path });
			const list = slots[oid] ?? [];
			const index = list.findIndex((item) => item.lesson_day === day && item.period_no === period);
			if (index < 0) {
				await route.fulfill(
					jsonReply(null, { status: 404, code: 'RECORD_NOT_FOUND', message: '记录不存在' })
				);
				return;
			}
			const [removed] = list.splice(index, 1);
			await route.fulfill(jsonReply(removed));
			return;
		}

		await route.fulfill(
			jsonReply(null, { status: 404, code: 'NOT_FOUND', message: '未模拟该管理接口' })
		);
	});

	await loginAsAdmin(page);
	await expect(page).toHaveURL('/admin/people');
	await page.goto('/admin/scheduling');
	await expect(page.getByRole('heading', { name: '排课管理', level: 1 })).toBeVisible();
	await expect(
		page.getByRole('navigation', { name: '角色工作台导航' }).getByRole('link', { name: '排课管理' })
	).toHaveAttribute('aria-current', 'page');
	await expect(page.getByRole('row', { name: /101/ })).toContainText('数据库原理');
	await expect(page.getByLabel('选择学期')).toHaveValue('S2');
	await expect(page.getByLabel('选择学期').locator('option')).toHaveCount(2);
	await expect(page.getByRole('row', { name: /201/ })).toHaveCount(0);

	// 新增教学班。
	const offeringForm = page.getByRole('form', { name: '教学班表单' });
	await offeringForm.getByLabel('教学班号').fill('301');
	await offeringForm.getByLabel('课程').selectOption('DB');
	await offeringForm.getByLabel('学期').selectOption('S2');
	await offeringForm.getByLabel('班次').fill('1');
	await offeringForm.getByLabel('任课教师').selectOption('T01');
	await offeringForm.getByLabel('容量').fill('30');
	await offeringForm.getByLabel('录分截止时间').fill('1111-02-22T23:23');
	await offeringForm.getByRole('button', { name: '新增教学班', exact: true }).click();
	await expect(page.getByRole('alertdialog')).toContainText(
		'录分截止时间年份需在 2000–2100 之间。'
	);
	await page.getByRole('alertdialog').getByRole('button', { name: '关闭' }).click();
	await offeringForm.getByLabel('录分截止时间').fill('2027-01-10T12:00');
	await offeringForm.getByRole('button', { name: '新增教学班', exact: true }).click();
	await expect(page.getByText(/已新增教学班 301/)).toBeVisible();
	const row301 = page.getByRole('row', { name: /301/ });
	await expect(row301).toContainText('数据库原理');
	await expect(row301).toContainText('周文');
	await expect(row301).toContainText('30');
	const offeringCreate = calls.find(
		(call) => call.method === 'POST' && call.path === '/api/v1/admin/offerings'
	)?.body;
	expect(offeringCreate).toMatchObject({
		oid: 301,
		code: 'DB',
		tid: 'S2',
		section_no: 1,
		teacher: 'T01',
		capacity: 30
	});
	expect(String(offeringCreate?.deadline)).toContain('2027-01-10T12:00');

	// 编辑教学班：更换教师并调整容量。
	await row301.getByRole('button', { name: '编辑', exact: true }).click();
	await expect(page.getByRole('heading', { name: '编辑教学班' })).toBeVisible();
	await expect(offeringForm.getByLabel('教学班号')).toBeDisabled();
	await offeringForm.getByLabel('任课教师').selectOption('T02');
	await offeringForm.getByLabel('容量').fill('35');
	await offeringForm.getByRole('button', { name: '保存修改', exact: true }).click();
	await expect(page.getByText(/已更新教学班 301/)).toBeVisible();
	await expect(row301).toContainText('林慧');
	await expect(row301).toContainText('35');
	expect(
		calls.find((call) => call.method === 'PATCH' && call.path.endsWith('/offerings/301'))?.body
	).toMatchObject({ code: 'DB', tid: 'S2', teacher: 'T02', capacity: 35 });

	// 管理节次：从教学班行进入排课节次标签页并添加节次。
	await row301.getByRole('button', { name: '管理节次', exact: true }).click();
	await expect(page.getByRole('tab', { name: '排课节次', exact: true })).toHaveAttribute(
		'aria-selected',
		'true'
	);
	await expect(page.getByLabel('选择教学班')).toHaveValue('301');

	// 切换教学班时加载对应教学班的节次列表。
	await page.getByLabel('选择教学班').selectOption('101');
	await expect(page.getByRole('row', { name: /2026-12-01/ })).toContainText('A101');
	await page.getByLabel('选择教学班').selectOption('301');
	await expect(page.getByText('该教学班还没有排课节次。')).toBeVisible();

	const slotForm = page.getByRole('form', { name: '排课节次表单' });
	await expect(slotForm.getByLabel('上课日期')).toHaveAttribute('min', '2026-11-23');
	await slotForm.getByLabel('上课日期').fill('2026-12-10');
	await slotForm.getByLabel('节次').fill('1');
	await slotForm.getByLabel('教室').selectOption('A101');
	await slotForm.getByRole('button', { name: '添加节次', exact: true }).click();
	await expect(page.getByText(/已添加 2026-12-10 第 1 节/)).toBeVisible();
	const slotRow = page.getByRole('row', { name: /2026-12-10/ });
	await expect(slotRow).toContainText('第 1 节');
	await expect(slotRow).toContainText('A101');
	expect(
		calls.find((call) => call.method === 'POST' && call.path.endsWith('/offerings/301/slots'))?.body
	).toEqual({ lesson_day: '2026-12-10', period_no: 1, rid: 'A101' });

	// 删除节次。
	page.once('dialog', (dialog) => dialog.accept());
	await slotRow.getByRole('button', { name: '删除', exact: true }).click();
	await expect(page.getByText(/已删除 2026-12-10 第 1 节/)).toBeVisible();
	await expect(page.getByRole('row', { name: /2026-12-10/ })).toHaveCount(0);

	// 返回教学班标签页删除教学班。
	await page.getByRole('tab', { name: '教学班', exact: true }).click();
	page.once('dialog', (dialog) => dialog.accept());
	await row301.getByRole('button', { name: '删除', exact: true }).click();
	await expect(page.getByText(/已删除教学班 301/)).toBeVisible();
	await expect(page.getByRole('row', { name: /301/ })).toHaveCount(0);
	expect(
		calls.some((call) => call.method === 'DELETE' && call.path.endsWith('/offerings/301'))
	).toBe(true);

	await page.getByLabel('选择学期').selectOption('S1');
	await expect(page.getByLabel('选择学期')).toHaveValue('S1');
	await expect(page.getByRole('row', { name: /201/ })).toBeVisible();
});

test('admin can manage prerequisites and sees backend errors', async ({ page }) => {
	await page.setViewportSize({ width: 1440, height: 900 });
	const prereqs: Prereq[] = [];
	const calls: Array<{ method: string; path: string; body?: Record<string, unknown> }> = [];

	await page.route('**/api/v1/admin/**', async (route) => {
		const request = route.request();
		const path = new URL(request.url()).pathname;
		const method = request.method();
		const body = request.postData()
			? (request.postDataJSON() as Record<string, unknown>)
			: undefined;

		if (method === 'GET' && path === '/api/v1/admin/offerings') {
			await route.fulfill(jsonReply([]));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/terms') {
			await route.fulfill(jsonReply(terms));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/courses') {
			await route.fulfill(jsonReply(courses));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/rooms') {
			await route.fulfill(jsonReply(rooms));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/prereqs') {
			await route.fulfill(jsonReply(prereqs));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/people') {
			await route.fulfill(
				jsonReply({ items: teachers, total: teachers.length, page: 1, page_size: 100 })
			);
			return;
		}

		if (method === 'POST' && path === '/api/v1/admin/prereqs') {
			calls.push({ method, path, body });
			const created: Prereq = {
				code: String(body?.code),
				required_code: String(body?.required_code)
			};
			if (
				prereqs.some(
					(item) => item.code === created.code && item.required_code === created.required_code
				)
			) {
				await route.fulfill(
					jsonReply(null, { status: 409, code: 'RESOURCE_CONFLICT', message: '数据与现有记录冲突' })
				);
				return;
			}
			prereqs.push(created);
			await route.fulfill(jsonReply(created, { status: 201 }));
			return;
		}

		const prereqMatch = path.match(/^\/api\/v1\/admin\/prereqs\/([^/]+)\/([^/]+)$/);
		if (prereqMatch && method === 'DELETE') {
			const code = decodeURIComponent(prereqMatch[1]);
			const required = decodeURIComponent(prereqMatch[2]);
			calls.push({ method, path });
			const index = prereqs.findIndex(
				(item) => item.code === code && item.required_code === required
			);
			if (index < 0) {
				await route.fulfill(
					jsonReply(null, { status: 404, code: 'RECORD_NOT_FOUND', message: '记录不存在' })
				);
				return;
			}
			const [removed] = prereqs.splice(index, 1);
			await route.fulfill(jsonReply(removed));
			return;
		}

		await route.fulfill(
			jsonReply(null, { status: 404, code: 'NOT_FOUND', message: '未模拟该管理接口' })
		);
	});

	await loginAsAdmin(page);
	await expect(page).toHaveURL('/admin/people');
	await page.goto('/admin/scheduling');
	await page.getByRole('tab', { name: '先修关系', exact: true }).click();
	const form = page.getByRole('form', { name: '先修关系表单' });

	// 课程与先修课程不能相同（前端拦截）。
	await form.getByLabel('课程', { exact: true }).selectOption('DB');
	await form.getByLabel('先修课程', { exact: true }).selectOption('DB');
	await form.getByRole('button', { name: '添加先修关系', exact: true }).click();
	await expect(page.getByRole('alert')).toContainText('课程与先修课程不能相同');
	expect(calls.filter((call) => call.method === 'POST')).toHaveLength(0);
	await page.getByRole('button', { name: '关闭', exact: true }).click();
	await expect(page.getByRole('alert')).toHaveCount(0);

	// 新增先修关系。
	await form.getByLabel('先修课程', { exact: true }).selectOption('DS');
	await form.getByRole('button', { name: '添加先修关系', exact: true }).click();
	await expect(page.getByText(/已添加先修关系：DB 需先修 DS/)).toBeVisible();
	const row = page.getByRole('row', { name: /DB/ });
	await expect(row).toContainText('数据库原理');
	await expect(row).toContainText('DS');
	await expect(row).toContainText('数据结构');
	expect(calls.find((call) => call.method === 'POST')?.body).toEqual({
		code: 'DB',
		required_code: 'DS'
	});

	// 重复关系由后端拒绝，错误信息显示在页面上。
	await form.getByLabel('先修课程', { exact: true }).selectOption('DS');
	await form.getByRole('button', { name: '添加先修关系', exact: true }).click();
	await expect(page.getByRole('alert')).toContainText('数据与现有记录冲突');
	await page.getByRole('button', { name: '关闭', exact: true }).click();

	// 删除先修关系。
	page.once('dialog', (dialog) => dialog.accept());
	await row.getByRole('button', { name: '删除', exact: true }).click();
	await expect(page.getByText(/已删除先修关系：DB 需先修 DS/)).toBeVisible();
	await expect(page.getByRole('row', { name: /DB/ })).toHaveCount(0);
	expect(
		calls.some((call) => call.method === 'DELETE' && call.path.endsWith('/prereqs/DB/DS'))
	).toBe(true);
});
