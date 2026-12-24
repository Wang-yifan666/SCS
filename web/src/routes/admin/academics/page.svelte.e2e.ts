import { expect, test, type Page } from '@playwright/test';
import type { Cohort, Course, Major, Room, Term } from '../../../lib/api/admin';
import { jsonReply, person, profile, session } from '../../../lib/test/e2e-fixtures';

const admin = profile({
	uid: 'A01',
	full_name: '系统管理员',
	kind: 'ADM',
	must_change_password: false
});

const advisors = [
	person('F01', { full_name: '薛凯', kind: 'ADV', state: 'ACTIVE', must_change_password: false }),
	person('F02', { full_name: '孟欣', kind: 'ADV', state: 'ACTIVE', must_change_password: false })
];

async function loginAsAdmin(page: Page): Promise<void> {
	await page.route('**/api/v1/auth/login', (route) => route.fulfill(jsonReply(session(admin))));
	await page.route('**/api/v1/users/me', (route) => route.fulfill(jsonReply(admin)));
	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill('A01');
	await page.getByLabel('密码', { exact: true }).fill('STGU@A01');
	await page.getByRole('button', { name: '登录', exact: true }).click();
}

test('admin can create, edit and delete majors and cohorts with dropdown options', async ({
	page
}) => {
	await page.setViewportSize({ width: 1440, height: 900 });
	const majors: Major[] = [{ mid: 'CS', mname: '计算机科学与技术' }];
	const cohorts: Cohort[] = [{ cid: 'C1', cname: '计算机一班', mid: 'CS', advisor: 'F01' }];
	const calls: Array<{ method: string; path: string; body?: unknown }> = [];

	await page.route('**/api/v1/admin/**', async (route) => {
		const request = route.request();
		const path = new URL(request.url()).pathname;
		const method = request.method();
		const body = request.postData()
			? (request.postDataJSON() as Record<string, unknown>)
			: undefined;

		if (method === 'GET' && path === '/api/v1/admin/majors') {
			await route.fulfill(jsonReply(majors));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/cohorts') {
			await route.fulfill(jsonReply(cohorts));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/terms') {
			await route.fulfill(
				jsonReply([
					{
						tid: 'S2',
						starts: '2026-11-23',
						ends: '2027-03-23',
						opens: '2026-11-13T00:00:00',
						closes: '2027-02-21T23:59:59'
					}
				])
			);
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/rooms') {
			await route.fulfill(jsonReply([{ rid: 'A101', seats: 40 }]));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/courses') {
			await route.fulfill(jsonReply([{ code: 'DB', title: '数据库原理', credits: 3 }]));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/people') {
			await route.fulfill(
				jsonReply({ items: advisors, total: advisors.length, page: 1, page_size: 100 })
			);
			return;
		}

		if (method === 'POST' && path === '/api/v1/admin/majors') {
			calls.push({ method, path, body });
			const created = { mid: String(body?.mid), mname: String(body?.mname) };
			majors.push(created);
			await route.fulfill(jsonReply(created, { status: 201 }));
			return;
		}
		const majorMatch = path.match(/^\/api\/v1\/admin\/majors\/([^/]+)$/);
		if (majorMatch) {
			const mid = decodeURIComponent(majorMatch[1]);
			if (method === 'PATCH') {
				calls.push({ method, path, body });
				const target = majors.find((item) => item.mid === mid);
				if (!target) {
					await route.fulfill(
						jsonReply(null, { status: 404, code: 'RECORD_NOT_FOUND', message: '记录不存在' })
					);
					return;
				}
				target.mname = String(body?.mname);
				await route.fulfill(jsonReply(target));
				return;
			}
			if (method === 'DELETE') {
				calls.push({ method, path });
				const index = majors.findIndex((item) => item.mid === mid);
				if (index < 0) {
					await route.fulfill(
						jsonReply(null, { status: 404, code: 'RECORD_NOT_FOUND', message: '记录不存在' })
					);
					return;
				}
				const [removed] = majors.splice(index, 1);
				await route.fulfill(jsonReply(removed));
				return;
			}
		}

		if (method === 'POST' && path === '/api/v1/admin/cohorts') {
			calls.push({ method, path, body });
			const created: Cohort = {
				cid: String(body?.cid),
				cname: String(body?.cname),
				mid: String(body?.mid),
				advisor: String(body?.advisor)
			};
			cohorts.push(created);
			await route.fulfill(jsonReply(created, { status: 201 }));
			return;
		}
		const cohortMatch = path.match(/^\/api\/v1\/admin\/cohorts\/([^/]+)$/);
		if (cohortMatch) {
			const cid = decodeURIComponent(cohortMatch[1]);
			if (method === 'PATCH') {
				calls.push({ method, path, body });
				const target = cohorts.find((item) => item.cid === cid);
				if (!target) {
					await route.fulfill(
						jsonReply(null, { status: 404, code: 'RECORD_NOT_FOUND', message: '记录不存在' })
					);
					return;
				}
				if (typeof body?.cname === 'string') target.cname = body.cname;
				if (typeof body?.mid === 'string') target.mid = body.mid;
				if (typeof body?.advisor === 'string') target.advisor = body.advisor;
				await route.fulfill(jsonReply(target));
				return;
			}
			if (method === 'DELETE') {
				calls.push({ method, path });
				const index = cohorts.findIndex((item) => item.cid === cid);
				if (index < 0) {
					await route.fulfill(
						jsonReply(null, { status: 404, code: 'RECORD_NOT_FOUND', message: '记录不存在' })
					);
					return;
				}
				const [removed] = cohorts.splice(index, 1);
				await route.fulfill(jsonReply(removed));
				return;
			}
		}

		await route.fulfill(
			jsonReply(null, { status: 404, code: 'NOT_FOUND', message: '未模拟该管理接口' })
		);
	});

	await loginAsAdmin(page);
	await expect(page).toHaveURL('/admin/people');
	await page.goto('/admin/academics');
	await expect(page.getByRole('heading', { name: '基础数据', level: 1 })).toBeVisible();
	await expect(
		page.getByRole('navigation', { name: '角色工作台导航' }).getByRole('link', { name: '基础数据' })
	).toHaveAttribute('aria-current', 'page');

	// 专业：新增。
	const majorForm = page.getByRole('form', { name: '专业表单' });
	await majorForm.getByLabel('专业编号').fill('SE');
	await majorForm.getByLabel('专业名称').fill('软件工程');
	await majorForm.getByRole('button', { name: '新增专业', exact: true }).click();
	await expect(page.getByText(/已新增专业 SE/)).toBeVisible();
	const majorRow = page.getByRole('row', { name: /SE/ });
	await expect(majorRow).toContainText('软件工程');
	expect(
		calls.find((call) => call.method === 'POST' && call.path.endsWith('/majors'))?.body
	).toEqual({ mid: 'SE', mname: '软件工程' });

	// 行政班：专业与辅导员选项来自现有专业和人员列表。
	await page.getByRole('tab', { name: '行政班', exact: true }).click();
	const cohortForm = page.getByRole('form', { name: '行政班表单' });
	await expect(cohortForm.getByLabel('所属专业')).toContainText('CS · 计算机科学与技术');
	await expect(cohortForm.getByLabel('辅导员')).toContainText('F01 · 薛凯');
	await cohortForm.getByLabel('行政班编号').fill('C2');
	await cohortForm.getByLabel('行政班名称').fill('软件二班');
	await cohortForm.getByLabel('所属专业').selectOption('SE');
	await cohortForm.getByLabel('辅导员').selectOption('F01');
	await cohortForm.getByRole('button', { name: '新增行政班', exact: true }).click();
	await expect(page.getByText(/已新增行政班 C2/)).toBeVisible();
	const cohortRow = page.getByRole('row', { name: /C2/ });
	await expect(cohortRow).toContainText('软件二班');
	await expect(cohortRow).toContainText('软件工程');
	await expect(cohortRow).toContainText('薛凯');
	expect(
		calls.find((call) => call.method === 'POST' && call.path.endsWith('/cohorts'))?.body
	).toEqual({ cid: 'C2', cname: '软件二班', mid: 'SE', advisor: 'F01' });

	// 行政班：编辑名称与辅导员。
	await cohortRow.getByRole('button', { name: '编辑', exact: true }).click();
	await expect(page.getByRole('heading', { name: '编辑行政班' })).toBeVisible();
	await expect(cohortForm.getByLabel('行政班编号')).toBeDisabled();
	await cohortForm.getByLabel('行政班名称').fill('软件二班改');
	await cohortForm.getByLabel('辅导员').selectOption('F02');
	await cohortForm.getByRole('button', { name: '保存修改', exact: true }).click();
	await expect(page.getByText(/已更新行政班 C2/)).toBeVisible();
	await expect(cohortRow).toContainText('软件二班改');
	await expect(cohortRow).toContainText('孟欣');
	expect(
		calls.find((call) => call.method === 'PATCH' && call.path.endsWith('/cohorts/C2'))?.body
	).toEqual({ cname: '软件二班改', mid: 'SE', advisor: 'F02' });

	// 行政班：删除。
	page.once('dialog', (dialog) => dialog.accept());
	await cohortRow.getByRole('button', { name: '删除', exact: true }).click();
	await expect(page.getByText(/已删除行政班 C2/)).toBeVisible();
	await expect(page.getByRole('row', { name: /C2/ })).toHaveCount(0);

	// 专业：编辑名称后删除。
	await page.getByRole('tab', { name: '专业', exact: true }).click();
	await majorRow.getByRole('button', { name: '编辑', exact: true }).click();
	await expect(page.getByRole('heading', { name: '编辑专业' })).toBeVisible();
	await expect(majorForm.getByLabel('专业编号')).toBeDisabled();
	await majorForm.getByLabel('专业名称').fill('软件工程专业');
	await majorForm.getByRole('button', { name: '保存修改', exact: true }).click();
	await expect(page.getByText(/已更新专业 SE/)).toBeVisible();
	await expect(majorRow).toContainText('软件工程专业');
	expect(
		calls.find((call) => call.method === 'PATCH' && call.path.endsWith('/majors/SE'))?.body
	).toEqual({ mname: '软件工程专业' });

	page.once('dialog', (dialog) => dialog.accept());
	await majorRow.getByRole('button', { name: '删除', exact: true }).click();
	await expect(page.getByText(/已删除专业 SE/)).toBeVisible();
	await expect(page.getByRole('row', { name: /SE/ })).toHaveCount(0);
});

test('admin can edit and delete terms, rooms and courses', async ({ page }) => {
	await page.setViewportSize({ width: 1440, height: 900 });
	const terms: Term[] = [
		{
			tid: 'S2',
			starts: '2026-11-23',
			ends: '2027-03-23',
			opens: '2026-11-13T00:00:00',
			closes: '2027-02-21T23:59:59'
		}
	];
	const rooms: Room[] = [{ rid: 'A101', seats: 40 }];
	const courses: Course[] = [{ code: 'DB', title: '数据库原理', credits: 3 }];
	const calls: Array<{ method: string; path: string; body?: Record<string, unknown> }> = [];

	await page.route('**/api/v1/admin/**', async (route) => {
		const request = route.request();
		const path = new URL(request.url()).pathname;
		const method = request.method();
		const body = request.postData()
			? (request.postDataJSON() as Record<string, unknown>)
			: undefined;

		if (method === 'GET' && path === '/api/v1/admin/majors') {
			await route.fulfill(jsonReply([{ mid: 'CS', mname: '计算机科学与技术' }]));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/cohorts') {
			await route.fulfill(
				jsonReply([{ cid: 'C1', cname: '计算机一班', mid: 'CS', advisor: 'F01' }])
			);
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/terms') {
			await route.fulfill(jsonReply(terms));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/rooms') {
			await route.fulfill(jsonReply(rooms));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/courses') {
			await route.fulfill(jsonReply(courses));
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/people') {
			await route.fulfill(
				jsonReply({ items: advisors, total: advisors.length, page: 1, page_size: 100 })
			);
			return;
		}

		if (method === 'POST' && path === '/api/v1/admin/terms') {
			calls.push({ method, path, body });
			const created: Term = {
				tid: String(body?.tid),
				starts: String(body?.starts),
				ends: String(body?.ends),
				opens: String(body?.opens),
				closes: String(body?.closes)
			};
			terms.push(created);
			await route.fulfill(jsonReply(created, { status: 201 }));
			return;
		}
		const termMatch = path.match(/^\/api\/v1\/admin\/terms\/([^/]+)$/);
		if (termMatch) {
			const tid = decodeURIComponent(termMatch[1]);
			if (method === 'PATCH') {
				calls.push({ method, path, body });
				const target = terms.find((item) => item.tid === tid);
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
				const index = terms.findIndex((item) => item.tid === tid);
				if (index < 0) {
					await route.fulfill(
						jsonReply(null, { status: 404, code: 'RECORD_NOT_FOUND', message: '记录不存在' })
					);
					return;
				}
				const [removed] = terms.splice(index, 1);
				await route.fulfill(jsonReply(removed));
				return;
			}
		}

		if (method === 'POST' && path === '/api/v1/admin/rooms') {
			calls.push({ method, path, body });
			const created: Room = { rid: String(body?.rid), seats: Number(body?.seats) };
			rooms.push(created);
			await route.fulfill(jsonReply(created, { status: 201 }));
			return;
		}
		const roomMatch = path.match(/^\/api\/v1\/admin\/rooms\/([^/]+)$/);
		if (roomMatch) {
			const rid = decodeURIComponent(roomMatch[1]);
			if (method === 'PATCH') {
				calls.push({ method, path, body });
				const target = rooms.find((item) => item.rid === rid);
				if (!target) {
					await route.fulfill(
						jsonReply(null, { status: 404, code: 'RECORD_NOT_FOUND', message: '记录不存在' })
					);
					return;
				}
				target.seats = Number(body?.seats);
				await route.fulfill(jsonReply(target));
				return;
			}
			if (method === 'DELETE') {
				calls.push({ method, path });
				const index = rooms.findIndex((item) => item.rid === rid);
				if (index < 0) {
					await route.fulfill(
						jsonReply(null, { status: 404, code: 'RECORD_NOT_FOUND', message: '记录不存在' })
					);
					return;
				}
				const [removed] = rooms.splice(index, 1);
				await route.fulfill(jsonReply(removed));
				return;
			}
		}

		if (method === 'POST' && path === '/api/v1/admin/courses') {
			calls.push({ method, path, body });
			const created: Course = {
				code: String(body?.code),
				title: String(body?.title),
				credits: Number(body?.credits)
			};
			courses.push(created);
			await route.fulfill(jsonReply(created, { status: 201 }));
			return;
		}
		const courseMatch = path.match(/^\/api\/v1\/admin\/courses\/([^/]+)$/);
		if (courseMatch) {
			const code = decodeURIComponent(courseMatch[1]);
			if (method === 'PATCH') {
				calls.push({ method, path, body });
				const target = courses.find((item) => item.code === code);
				if (!target) {
					await route.fulfill(
						jsonReply(null, { status: 404, code: 'COURSE_NOT_FOUND', message: '课程不存在' })
					);
					return;
				}
				if (typeof body?.title === 'string') target.title = body.title;
				if (typeof body?.credits === 'number') target.credits = body.credits;
				await route.fulfill(jsonReply(target));
				return;
			}
			if (method === 'DELETE') {
				calls.push({ method, path });
				const index = courses.findIndex((item) => item.code === code);
				if (index < 0) {
					await route.fulfill(
						jsonReply(null, { status: 404, code: 'COURSE_NOT_FOUND', message: '课程不存在' })
					);
					return;
				}
				const [removed] = courses.splice(index, 1);
				await route.fulfill(jsonReply(removed));
				return;
			}
		}

		await route.fulfill(
			jsonReply(null, { status: 404, code: 'NOT_FOUND', message: '未模拟该管理接口' })
		);
	});

	await loginAsAdmin(page);
	await expect(page).toHaveURL('/admin/people');
	await page.goto('/admin/academics');
	await expect(page.getByRole('heading', { name: '基础数据', level: 1 })).toBeVisible();

	// 学期：仅保留编辑与删除，不再提供新增入口。
	await page.getByRole('tab', { name: '学期', exact: true }).click();
	const termRow = page.getByRole('row', { name: /S2/ });
	await expect(termRow).toContainText('2026-11-23 至 2027-03-23');
	await expect(page.getByRole('form', { name: '学期表单' })).toHaveCount(0);
	await expect(page.getByRole('button', { name: '新增学期', exact: true })).toHaveCount(0);

	await termRow.getByRole('button', { name: '编辑', exact: true }).click();
	await expect(page.getByRole('heading', { name: '编辑学期' })).toBeVisible();
	const termForm = page.getByRole('form', { name: '学期表单' });
	await expect(termForm.getByLabel('学期编号')).toBeDisabled();
	await termForm.getByLabel('结束日期').fill('1111-03-30');
	await termForm.getByRole('button', { name: '保存修改', exact: true }).click();
	await expect(page.getByRole('alert')).toContainText('学期日期年份需在 2000–2100 之间。');
	await termForm.getByLabel('结束日期').fill('2027-03-30');
	await termForm.getByRole('button', { name: '保存修改', exact: true }).click();
	await expect(page.getByText(/已更新学期 S2/)).toBeVisible();
	await expect(termRow).toContainText('2027-03-30');
	await expect(page.getByRole('form', { name: '学期表单' })).toHaveCount(0);
	expect(
		calls.find((call) => call.method === 'PATCH' && call.path.endsWith('/terms/S2'))?.body
	).toMatchObject({ ends: '2027-03-30' });

	page.once('dialog', (dialog) => dialog.accept());
	await termRow.getByRole('button', { name: '删除', exact: true }).click();
	await expect(page.getByText(/已删除学期 S2/)).toBeVisible();
	await expect(page.getByRole('row', { name: /S2/ })).toHaveCount(0);

	// 教室：新增、编辑、删除。
	await page.getByRole('tab', { name: '教室', exact: true }).click();
	const roomForm = page.getByRole('form', { name: '教室表单' });
	await roomForm.getByLabel('教室编号').fill('C301');
	await roomForm.getByLabel('座位数').fill('60');
	await roomForm.getByRole('button', { name: '新增教室', exact: true }).click();
	await expect(page.getByText(/已新增教室 C301/)).toBeVisible();
	const roomRow = page.getByRole('row', { name: /C301/ });
	await expect(roomRow).toContainText('60');
	expect(
		calls.find((call) => call.method === 'POST' && call.path.endsWith('/rooms'))?.body
	).toEqual({ rid: 'C301', seats: 60 });

	await roomRow.getByRole('button', { name: '编辑', exact: true }).click();
	await expect(roomForm.getByLabel('教室编号')).toBeDisabled();
	await roomForm.getByLabel('座位数').fill('55');
	await roomForm.getByRole('button', { name: '保存修改', exact: true }).click();
	await expect(page.getByText(/已更新教室 C301/)).toBeVisible();
	await expect(roomRow).toContainText('55');
	expect(
		calls.find((call) => call.method === 'PATCH' && call.path.endsWith('/rooms/C301'))?.body
	).toEqual({ seats: 55 });

	page.once('dialog', (dialog) => dialog.accept());
	await roomRow.getByRole('button', { name: '删除', exact: true }).click();
	await expect(page.getByText(/已删除教室 C301/)).toBeVisible();
	await expect(page.getByRole('row', { name: /C301/ })).toHaveCount(0);

	// 课程：新增、编辑、删除。
	await page.getByRole('tab', { name: '课程', exact: true }).click();
	const courseForm = page.getByRole('form', { name: '课程表单' });
	await courseForm.getByLabel('课程号').fill('SE');
	await courseForm.getByLabel('课程名称').fill('软件工程');
	await courseForm.getByLabel('学分').fill('3.5');
	await courseForm.getByRole('button', { name: '新增课程', exact: true }).click();
	await expect(page.getByText(/已新增课程 SE/)).toBeVisible();
	const courseRow = page.getByRole('row', { name: /SE/ });
	await expect(courseRow).toContainText('软件工程');
	await expect(courseRow).toContainText('3.5');
	expect(
		calls.find((call) => call.method === 'POST' && call.path.endsWith('/courses'))?.body
	).toEqual({ code: 'SE', title: '软件工程', credits: 3.5 });

	await courseRow.getByRole('button', { name: '编辑', exact: true }).click();
	await expect(courseForm.getByLabel('课程号')).toBeDisabled();
	await courseForm.getByLabel('课程名称').fill('软件工程导论');
	await courseForm.getByLabel('学分').fill('4');
	await courseForm.getByRole('button', { name: '保存修改', exact: true }).click();
	await expect(page.getByText(/已更新课程 SE/)).toBeVisible();
	await expect(courseRow).toContainText('软件工程导论');
	await expect(courseRow).toContainText('4');
	expect(
		calls.find((call) => call.method === 'PATCH' && call.path.endsWith('/courses/SE'))?.body
	).toEqual({ title: '软件工程导论', credits: 4 });

	page.once('dialog', (dialog) => dialog.accept());
	await courseRow.getByRole('button', { name: '删除', exact: true }).click();
	await expect(page.getByText(/已删除课程 SE/)).toBeVisible();
	await expect(page.getByRole('row', { name: /SE/ })).toHaveCount(0);
});
