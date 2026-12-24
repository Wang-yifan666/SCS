import { expect, test } from '@playwright/test';
import type { Person } from '../../../lib/api/admin';
import { jsonReply, person, profile, session } from '../../../lib/test/e2e-fixtures';

test('admin can create, approve, and reset a person through the UI', async ({ page }) => {
	await page.setViewportSize({ width: 1618, height: 820 });
	const admin = profile({
		uid: 'A01',
		full_name: '系统管理员',
		kind: 'ADM',
		must_change_password: false
	});
	const people: Person[] = [];
	const createBodies: Array<{ uid: string; kind: string; cid?: string }> = [];

	await page.route('**/api/v1/auth/login', (route) => route.fulfill(jsonReply(session(admin))));
	await page.route('**/api/v1/users/me', (route) => route.fulfill(jsonReply(admin)));
	await page.route('**/api/v1/admin/**', async (route) => {
		const request = route.request();
		const url = new URL(request.url());
		const path = url.pathname;
		const method = request.method();

		if (method === 'GET' && path === '/api/v1/admin/cohorts') {
			await route.fulfill(
				jsonReply([
					{ cid: 'C1', cname: '计算机一班', mid: 'CS', advisor: 'F01' },
					{ cid: 'C2', cname: '计算机二班', mid: 'CS', advisor: 'F02' }
				])
			);
			return;
		}

		if (method === 'GET' && path === '/api/v1/admin/people') {
			const q = url.searchParams.get('q')?.toLowerCase() ?? '';
			const state = url.searchParams.get('state') ?? '';
			const kind = url.searchParams.get('kind') ?? '';
			const items = people.filter(
				(item) =>
					(!q || item.uid.toLowerCase().includes(q) || item.full_name.toLowerCase().includes(q)) &&
					(!state || item.state === state) &&
					(!kind || item.kind === kind)
			);
			await route.fulfill(jsonReply({ items, total: items.length, page: 1, page_size: 100 }));
			return;
		}

		if (method === 'POST' && path === '/api/v1/admin/people') {
			const body = request.postDataJSON() as {
				uid: string;
				full_name: string;
				kind: Person['kind'];
				cid?: string;
			};
			createBodies.push({ uid: body.uid, kind: body.kind, cid: body.cid });
			const created: Person = {
				...person(body.uid, {
					full_name: body.full_name,
					kind: body.kind,
					state: 'PENDING',
					must_change_password: true
				}),
				cid: body.kind === 'STU' ? (body.cid ?? null) : null
			};
			people.push(created);
			await route.fulfill(jsonReply(created, { status: 201 }));
			return;
		}

		const approveMatch = path.match(/^\/api\/v1\/admin\/registrations\/([^/]+)\/(approve|reject)$/);
		if (method === 'POST' && approveMatch) {
			const uid = decodeURIComponent(approveMatch[1]);
			const action = approveMatch[2];
			const target = people.find((item) => item.uid === uid);
			if (!target) {
				await route.fulfill(
					jsonReply(null, { status: 404, code: 'REGISTRATION_NOT_FOUND', message: '申请不存在' })
				);
				return;
			}
			target.state = action === 'approve' ? 'ACTIVE' : 'REJECTED';
			target.reviewer = admin.uid;
			target.reviewed_at = '2026-12-24T00:00:00';
			await route.fulfill(jsonReply(target));
			return;
		}

		const resetMatch = path.match(/^\/api\/v1\/admin\/people\/([^/]+)\/reset-password$/);
		if (method === 'POST' && resetMatch) {
			const uid = decodeURIComponent(resetMatch[1]);
			const target = people.find((item) => item.uid === uid);
			if (!target) {
				await route.fulfill(
					jsonReply(null, { status: 404, code: 'ACCOUNT_NOT_FOUND', message: '人员不存在' })
				);
				return;
			}
			target.must_change_password = true;
			await route.fulfill(jsonReply(target));
			return;
		}

		await route.fulfill(
			jsonReply(null, { status: 404, code: 'NOT_FOUND', message: '未模拟该管理接口' })
		);
	});

	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill('A01');
	await page.getByLabel('密码', { exact: true }).fill('STGU@A01');
	await page.getByRole('button', { name: '登录', exact: true }).click();

	await expect(page).toHaveURL('/admin/people');
	await expect(page.getByRole('heading', { name: '人员管理', level: 1 })).toBeVisible();
	await expect(
		page.getByRole('banner').getByRole('button', { name: '退出登录', exact: true })
	).toBeVisible();

	await page.getByLabel('账号', { exact: true }).fill('T9001');
	await page.getByLabel('姓名', { exact: true }).fill('测试教师');
	await page.getByRole('button', { name: '新建人员', exact: true }).click();

	await expect(page.getByText(/已创建 T9001/).first()).toBeVisible();
	await expect(page.getByText(/已创建 T9001/).first()).toContainText('STGU@T9001');
	const createMetrics = await page
		.locator('[aria-labelledby="create-person-heading"]')
		.evaluate((element) => ({
			scrollHeight: element.scrollHeight,
			clientHeight: element.clientHeight
		}));
	expect(createMetrics.scrollHeight).toBeLessThanOrEqual(createMetrics.clientHeight + 1);
	expect(await page.evaluate(() => document.documentElement.scrollHeight)).toBeLessThanOrEqual(821);
	const row = page.getByRole('row', { name: /T9001/ });
	await expect(row).toContainText('待审核');
	await expect(row).toContainText('需改密');

	await row.getByRole('button', { name: '通过', exact: true }).click();
	await expect(page.getByText(/已通过 T9001 的审核/).first()).toBeVisible();
	await expect(row).toContainText('正常');
	await expect(row.getByRole('button', { name: '重置密码', exact: true })).toBeVisible();

	page.once('dialog', (dialog) => dialog.accept());
	await row.getByRole('button', { name: '重置密码', exact: true }).click();
	await expect(page.getByText(/已将 T9001 的密码重置为 STGU@T9001/).first()).toBeVisible();
	await expect(row).toContainText('需改密');

	// 学生行政班必须从现有行政班下拉列表中选择。
	await page.getByLabel('人员类型', { exact: true }).selectOption('STU');
	await expect(page.getByLabel('行政班', { exact: true })).toBeVisible();
	await page.getByLabel('行政班', { exact: true }).selectOption('C1');
	await page.getByLabel('账号', { exact: true }).fill('S9001');
	await page.getByLabel('姓名', { exact: true }).fill('测试学生');
	await page.getByRole('button', { name: '新建人员', exact: true }).click();

	await expect(page.getByText(/已创建 S9001/).first()).toBeVisible();
	const studentRow = page.getByRole('row', { name: /S9001/ });
	await expect(studentRow).toContainText('待审核');
	expect(createBodies.find((body) => body.uid === 'S9001')).toMatchObject({
		kind: 'STU',
		cid: 'C1'
	});
});

test('admin can edit a person name and adjust a student cohort', async ({ page }) => {
	await page.setViewportSize({ width: 1440, height: 900 });
	const admin = profile({
		uid: 'A01',
		full_name: '系统管理员',
		kind: 'ADM',
		must_change_password: false
	});
	const cohorts = [
		{ cid: 'C1', cname: '计算机一班', mid: 'CS', advisor: 'F01' },
		{ cid: 'C2', cname: '计算机二班', mid: 'CS', advisor: 'F02' }
	];
	const people: Person[] = [
		person('T9001', {
			full_name: '测试教师',
			kind: 'TEA',
			state: 'ACTIVE',
			must_change_password: false
		}),
		{
			...person('S9001', {
				full_name: '测试学生',
				kind: 'STU',
				state: 'ACTIVE',
				must_change_password: false
			}),
			cid: 'C1'
		}
	];
	const patches: Array<{ uid: string; body: Record<string, unknown> }> = [];

	await page.route('**/api/v1/auth/login', (route) => route.fulfill(jsonReply(session(admin))));
	await page.route('**/api/v1/users/me', (route) => route.fulfill(jsonReply(admin)));
	await page.route('**/api/v1/admin/**', async (route) => {
		const request = route.request();
		const url = new URL(request.url());
		const path = url.pathname;
		const method = request.method();

		if (method === 'GET' && path === '/api/v1/admin/cohorts') {
			await route.fulfill(jsonReply(cohorts));
			return;
		}

		if (method === 'GET' && path === '/api/v1/admin/people') {
			const q = url.searchParams.get('q')?.toLowerCase() ?? '';
			const state = url.searchParams.get('state') ?? '';
			const kind = url.searchParams.get('kind') ?? '';
			const items = people.filter(
				(item) =>
					(!q || item.uid.toLowerCase().includes(q) || item.full_name.toLowerCase().includes(q)) &&
					(!state || item.state === state) &&
					(!kind || item.kind === kind)
			);
			await route.fulfill(jsonReply({ items, total: items.length, page: 1, page_size: 100 }));
			return;
		}

		const patchMatch = path.match(/^\/api\/v1\/admin\/people\/([^/]+)$/);
		if (method === 'PATCH' && patchMatch) {
			const uid = decodeURIComponent(patchMatch[1]);
			const body = request.postDataJSON() as { full_name?: string; cid?: string };
			patches.push({ uid, body });
			const target = people.find((item) => item.uid === uid);
			if (!target) {
				await route.fulfill(
					jsonReply(null, { status: 404, code: 'ACCOUNT_NOT_FOUND', message: '账号不存在' })
				);
				return;
			}
			if (body.full_name !== undefined) target.full_name = body.full_name;
			if (body.cid !== undefined) target.cid = body.cid;
			await route.fulfill(jsonReply(target));
			return;
		}

		await route.fulfill(
			jsonReply(null, { status: 404, code: 'NOT_FOUND', message: '未模拟该管理接口' })
		);
	});

	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill('A01');
	await page.getByLabel('密码', { exact: true }).fill('STGU@A01');
	await page.getByRole('button', { name: '登录', exact: true }).click();

	await expect(page).toHaveURL('/admin/people');
	await expect(page.getByRole('heading', { name: '人员管理', level: 1 })).toBeVisible();
	await expect(
		page.getByRole('navigation', { name: '角色工作台导航' }).getByRole('link', { name: '基础数据' })
	).toBeVisible();

	const teacherRow = page.getByRole('row', { name: /T9001/ });
	const studentRow = page.getByRole('row', { name: /S9001/ });
	await expect(teacherRow).toContainText('测试教师');
	await expect(studentRow).toContainText('计算机一班');
	await expect(page.getByText('共 2 人。')).toBeVisible();

	// 编辑教师姓名：不显示行政班字段。
	await teacherRow.getByRole('button', { name: '编辑资料', exact: true }).click();
	const dialog = page.getByRole('dialog', { name: '编辑人员资料' });
	await expect(dialog).toBeVisible();
	await expect(dialog.getByLabel('姓名', { exact: true })).toHaveValue('测试教师');
	await expect(dialog.getByLabel('行政班', { exact: true })).toHaveCount(0);
	await dialog.getByLabel('姓名', { exact: true }).fill('测试教师改');
	await dialog.getByRole('button', { name: '保存修改', exact: true }).click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(page.getByText(/已更新 T9001 的资料/)).toBeVisible();
	await expect(teacherRow).toContainText('测试教师改');
	expect(patches.find((item) => item.uid === 'T9001')?.body).toEqual({ full_name: '测试教师改' });

	// 编辑学生姓名与行政班：姓名必填校验，保存后列表同步新行政班。
	await studentRow.getByRole('button', { name: '编辑资料', exact: true }).click();
	await expect(dialog).toBeVisible();
	await dialog.getByLabel('姓名', { exact: true }).fill('');
	await dialog.getByRole('button', { name: '保存修改', exact: true }).click();
	await expect(dialog.getByRole('alert')).toHaveText('请输入姓名。');
	await dialog.getByLabel('姓名', { exact: true }).fill('测试学生改');
	await dialog.getByLabel('行政班', { exact: true }).selectOption('C2');
	await dialog.getByRole('button', { name: '保存修改', exact: true }).click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(page.getByText(/已更新 S9001 的资料/)).toBeVisible();
	await expect(studentRow).toContainText('测试学生改');
	await expect(studentRow).toContainText('C2');
	await expect(studentRow).toContainText('计算机二班');
	expect(patches.find((item) => item.uid === 'S9001')?.body).toEqual({
		full_name: '测试学生改',
		cid: 'C2'
	});
});

test('keeps the page fixed and scrolls only the people list', async ({ page }) => {
	await page.setViewportSize({ width: 1440, height: 820 });
	const admin = profile({
		uid: 'A01',
		full_name: '系统管理员',
		kind: 'ADM',
		must_change_password: false
	});
	const people = Array.from({ length: 30 }, (_, index) =>
		person(`T${String(index + 1).padStart(3, '0')}`, {
			full_name: `测试教师${index + 1}`,
			kind: 'TEA',
			state: 'ACTIVE',
			must_change_password: false
		})
	);

	await page.route('**/api/v1/auth/login', (route) => route.fulfill(jsonReply(session(admin))));
	await page.route('**/api/v1/users/me', (route) => route.fulfill(jsonReply(admin)));
	await page.route('**/api/v1/admin/cohorts', (route) =>
		route.fulfill(jsonReply([{ cid: 'C1', cname: '计算机一班', mid: 'CS', advisor: 'F01' }]))
	);
	await page.route('**/api/v1/admin/people*', (route) =>
		route.fulfill(jsonReply({ items: people, total: people.length, page: 1, page_size: 100 }))
	);

	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill('A01');
	await page.getByLabel('密码', { exact: true }).fill('STGU@A01');
	await page.getByRole('button', { name: '登录', exact: true }).click();

	await expect(page).toHaveURL('/admin/people');
	await page.getByRole('row', { name: /T001/ }).waitFor();

	const createCard = await page
		.locator('section[aria-labelledby="create-person-heading"]')
		.boundingBox();
	const listCard = await page
		.locator('section[aria-labelledby="people-list-heading"]')
		.boundingBox();
	if (!createCard || !listCard) throw new Error('people page cards should be visible');
	expect(Math.round(createCard.width)).toBe(360);
	expect(listCard.width).toBeGreaterThan(900);

	const pageMetrics = await page.evaluate(() => ({
		innerHeight: window.innerHeight,
		documentScrollHeight: document.documentElement.scrollHeight
	}));
	expect(pageMetrics.innerHeight).toBe(820);
	expect(pageMetrics.documentScrollHeight).toBeLessThanOrEqual(pageMetrics.innerHeight + 1);

	const scroller = page.locator('#people-list-scroll');
	await scroller.waitFor();
	const before = await scroller.evaluate((element) => ({
		scrollHeight: element.scrollHeight,
		clientHeight: element.clientHeight,
		scrollTop: element.scrollTop
	}));
	expect(before.scrollHeight).toBeGreaterThan(before.clientHeight);

	await scroller.hover();
	await page.mouse.wheel(0, 600);
	await expect.poll(() => scroller.evaluate((element) => element.scrollTop)).toBeGreaterThan(0);
	expect(await page.evaluate(() => window.scrollY)).toBe(0);
});
