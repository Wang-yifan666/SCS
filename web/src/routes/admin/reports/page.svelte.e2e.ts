import { readFile } from 'node:fs/promises';
import { expect, test, type Page } from '@playwright/test';
import type {
	ChoiceReportRow,
	GradeChange,
	RatingReportRow,
	RoomUsageReportRow,
	SaturationReportRow,
	Term,
	WorkloadReportRow
} from '../../../lib/api/admin';
import { SESSION_KEY } from '../../../lib/auth/session';
import { currentTerm, jsonReply, profile } from '../../../lib/test/e2e-fixtures';

const admin = profile({
	uid: 'A01',
	full_name: '系统管理员',
	kind: 'ADM',
	must_change_password: false
});

function dateOffset(days: number): string {
	const date = new Date();
	date.setDate(date.getDate() + days);
	const month = String(date.getMonth() + 1).padStart(2, '0');
	const day = String(date.getDate()).padStart(2, '0');
	return `${date.getFullYear()}-${month}-${day}`;
}

const reportTerms: Term[] = [
	{
		tid: 'S1',
		starts: dateOffset(-200),
		ends: dateOffset(-100),
		opens: `${dateOffset(-210)}T00:00:00`,
		closes: `${dateOffset(-190)}T23:59:59`
	},
	currentTerm()
];

const choiceRows: ChoiceReportRow[] = [
	{
		sid: '2501',
		full_name: '方晴',
		cid: 'C1',
		tid: 'S2',
		oid: 101,
		code: 'DB',
		title: '数据库原理',
		chosen_at: '2026-12-23T02:44:59'
	},
	{
		sid: '2507',
		full_name: '陈默',
		cid: 'C2',
		tid: 'S2',
		oid: 102,
		code: 'OS',
		title: '操作系统',
		chosen_at: '2026-12-23T03:10:00'
	}
];

const saturationRows: SaturationReportRow[] = [
	{
		tid: 'S2',
		oid: 101,
		code: 'DB',
		title: '数据库原理',
		credits: 3,
		section_no: 1,
		teacher: 'T01',
		teacher_name: '周文',
		capacity: 10,
		taken: 7,
		free_seats: 3,
		fill_pct: 70,
		deadline: '2027-04-02T12:00:00'
	},
	{
		tid: 'S2',
		oid: 102,
		code: 'OS',
		title: '操作系统',
		credits: 4,
		section_no: 2,
		teacher: 'T02',
		teacher_name: '林慧',
		capacity: 5,
		taken: 5,
		free_seats: 0,
		fill_pct: 100,
		deadline: '2027-04-03T12:00:00'
	}
];

const workloadRows: WorkloadReportRow[] = [
	{ tid: 'S2', teacher: 'T01', teacher_name: '周文', courses: 2, sections: 3, periods: 4 },
	{ tid: 'S2', teacher: 'T02', teacher_name: '林慧', courses: 1, sections: 1, periods: 0 }
];

const roomUsageRows: RoomUsageReportRow[] = [
	{ tid: 'S2', rid: 'A101', periods: 3 },
	{ tid: 'S2', rid: 'B202', periods: 0 }
];

const ratingRows: RatingReportRow[] = [
	{ tid: 'S2', oid: 101, code: 'DB', votes: 2, mean_stars: 4.5 },
	{ tid: 'S2', oid: 102, code: 'OS', votes: 0, mean_stars: null }
];

const gradeChangeRows: GradeChange[] = [
	{
		log_id: 3,
		sid: '2507',
		oid: 101,
		tid: 'S2',
		editor: 'T01',
		changed_at: '2026-12-22T19:19:17',
		old_score: 84,
		new_score: 85,
		reason: '测试复核'
	},
	{
		log_id: 2,
		sid: '2501',
		oid: 102,
		tid: 'S2',
		editor: 'T02',
		changed_at: '2026-12-21T10:00:00',
		old_score: 78,
		new_score: 80.5,
		reason: '复核,加分'
	}
];

interface MockReportData {
	terms?: Term[];
	choices?: ChoiceReportRow[];
	saturation?: SaturationReportRow[];
	workload?: WorkloadReportRow[];
	roomUsage?: RoomUsageReportRow[];
	ratings?: RatingReportRow[];
	gradeChanges?: GradeChange[];
}

async function seedAdminSession(page: Page, user = admin): Promise<void> {
	await page.addInitScript(
		({ key, value }) => {
			sessionStorage.setItem(
				key,
				JSON.stringify({ token: 'e2e-token', expiresAt: Date.now() + 900_000, user: value })
			);
		},
		{ key: SESSION_KEY, value: user }
	);
}

async function mockAdminSession(page: Page, user = admin): Promise<void> {
	await seedAdminSession(page, user);
	await page.route('**/api/v1/users/me', (route) => route.fulfill(jsonReply(user)));
}

async function mockReports(page: Page, data: MockReportData = {}): Promise<string[]> {
	const requested: string[] = [];

	await page.route('**/api/v1/admin/**', async (route) => {
		const url = new URL(route.request().url());
		const path = url.pathname;
		requested.push(`${path}${url.search}`);

		if (path === '/api/v1/admin/terms') {
			await route.fulfill(jsonReply(data.terms ?? reportTerms));
			return;
		}
		if (path === '/api/v1/admin/reports/choices') {
			await route.fulfill(jsonReply(data.choices ?? choiceRows));
			return;
		}
		if (path === '/api/v1/admin/reports/saturation') {
			await route.fulfill(jsonReply(data.saturation ?? saturationRows));
			return;
		}
		if (path === '/api/v1/admin/reports/teacher-workload') {
			await route.fulfill(jsonReply(data.workload ?? workloadRows));
			return;
		}
		if (path === '/api/v1/admin/reports/room-usage') {
			await route.fulfill(jsonReply(data.roomUsage ?? roomUsageRows));
			return;
		}
		if (path === '/api/v1/admin/reports/ratings') {
			await route.fulfill(jsonReply(data.ratings ?? ratingRows));
			return;
		}
		if (path === '/api/v1/admin/grade-changes') {
			const sid = url.searchParams.get('sid');
			const oid = url.searchParams.get('oid');
			const rows = (data.gradeChanges ?? gradeChangeRows).filter(
				(row) => (!sid || row.sid === sid) && (!oid || String(row.oid) === oid)
			);
			await route.fulfill(jsonReply(rows));
			return;
		}

		await route.fulfill(
			jsonReply(null, { status: 404, code: 'NOT_FOUND', message: `未模拟接口：${path}` })
		);
	});

	return requested;
}

test('renders all six report tabs with data, progress bars and lazy loading', async ({ page }) => {
	const requested = await mockReports(page);
	await mockAdminSession(page);

	await page.goto('/admin/reports');

	await expect(page).toHaveURL('/admin/reports');
	await expect(page.getByRole('heading', { name: '报表中心', level: 1 })).toBeVisible();
	const nav = page.getByRole('navigation', { name: '角色工作台导航' });
	await expect(nav.getByRole('link', { name: '报表中心' })).toHaveAttribute('aria-current', 'page');
	await expect(page.getByRole('banner')).toContainText('系统管理员');

	await expect(page.getByRole('tab')).toHaveCount(6);
	const termSelect = page.getByLabel('选择学期');
	await expect(termSelect).toHaveValue('S2');
	await expect(termSelect.locator('option')).toHaveCount(2);
	await expect(page.getByRole('tab', { name: '学生选课明细' })).toHaveAttribute(
		'aria-selected',
		'true'
	);
	await expect(page.getByRole('heading', { name: '学生选课明细', level: 2 })).toBeVisible();

	const choiceRow = page.getByRole('row', { name: /方晴/ });
	await expect(choiceRow.getByRole('cell').nth(0)).toHaveText('2501');
	await expect(choiceRow.getByRole('cell').nth(1)).toHaveText('方晴');
	await expect(choiceRow.getByRole('cell').nth(2)).toHaveText('C1');
	await expect(choiceRow.getByRole('cell').nth(4)).toHaveText('101');
	await expect(choiceRow.getByRole('cell').nth(6)).toHaveText('数据库原理');
	await expect(choiceRow.getByRole('cell').nth(7)).toHaveText('2026-12-23 02:44:59');
	await expect(page.getByText(/共 2 条/)).toBeVisible();

	// 按标签页懒加载：进入页面时只请求当前标签的数据。
	expect(requested).toEqual(['/api/v1/admin/terms', '/api/v1/admin/reports/choices']);

	await page.getByRole('tab', { name: '课程饱和度' }).click();
	await expect(page.getByRole('heading', { name: '课程饱和度', level: 2 })).toBeVisible();
	await expect(page.getByRole('progressbar')).toHaveCount(2);
	await expect(page.getByRole('progressbar', { name: '数据库原理 饱和度' })).toHaveAttribute(
		'aria-valuenow',
		'70'
	);
	await expect(page.getByRole('progressbar', { name: '操作系统 饱和度' })).toHaveAttribute(
		'aria-valuenow',
		'100'
	);

	const saturationRow = page.getByRole('row', { name: /数据库原理/ });
	await expect(saturationRow).toContainText('周文');
	await expect(saturationRow).toContainText('第 1 班');
	await expect(saturationRow.getByRole('cell').nth(5)).toHaveText('10');
	await expect(saturationRow.getByRole('cell').nth(6)).toHaveText('7');
	await expect(saturationRow.getByRole('cell').nth(7)).toHaveText('3');
	await expect(saturationRow.getByRole('cell').nth(8)).toHaveText('70.0%');
	await expect(saturationRow.getByRole('cell').nth(9)).toHaveText('2027-04-02 12:00:00');

	const fullRow = page.getByRole('row', { name: /操作系统/ });
	await expect(fullRow).toContainText('林慧');
	await expect(fullRow).toContainText('已满');
	await expect(fullRow.getByRole('cell').nth(8)).toHaveText('100.0%');

	await page.getByRole('tab', { name: '教师工作量' }).click();
	await expect(page.getByRole('heading', { name: '教师工作量', level: 2 })).toBeVisible();
	const workloadRow = page.getByRole('row', { name: /周文/ });
	await expect(workloadRow.getByRole('cell').nth(1)).toHaveText('T01');
	await expect(workloadRow.getByRole('cell').nth(3)).toHaveText('2');
	await expect(workloadRow.getByRole('cell').nth(4)).toHaveText('3');
	await expect(workloadRow.getByRole('cell').nth(5)).toHaveText('4');

	await page.getByRole('tab', { name: '教室占用' }).click();
	await expect(page.getByRole('heading', { name: '教室占用', level: 2 })).toBeVisible();
	const roomRow = page.getByRole('row', { name: /A101/ });
	await expect(roomRow.getByRole('cell').nth(1)).toHaveText('A101');
	await expect(roomRow.getByRole('cell').nth(2)).toHaveText('3');

	await page.getByRole('tab', { name: '评价统计' }).click();
	await expect(page.getByRole('heading', { name: '评价统计', level: 2 })).toBeVisible();
	const ratedRow = page.getByRole('row', { name: /DB/ });
	await expect(ratedRow.getByRole('cell').nth(3)).toHaveText('2');
	await expect(ratedRow.getByRole('cell').nth(4)).toHaveText('4.5 / 5');
	const unratedRow = page.getByRole('row', { name: /OS/ });
	await expect(unratedRow.getByRole('cell').nth(3)).toHaveText('0');
	await expect(unratedRow.getByRole('cell').nth(4)).toHaveText('—');

	await page.getByRole('tab', { name: '改分日志' }).click();
	await expect(page.getByRole('heading', { name: '改分日志', level: 2 })).toBeVisible();
	const changeRow = page.getByRole('row', { name: /测试复核/ });
	await expect(changeRow.getByRole('cell').nth(0)).toHaveText('3');
	await expect(changeRow.getByRole('cell').nth(1)).toHaveText('2507');
	await expect(changeRow.getByRole('cell').nth(2)).toHaveText('101');
	await expect(changeRow.getByRole('cell').nth(3)).toHaveText('T01');
	await expect(changeRow.getByRole('cell').nth(4)).toHaveText('2026-12-22 19:19:17');
	await expect(changeRow.getByRole('cell').nth(5)).toHaveText('84');
	await expect(changeRow.getByRole('cell').nth(6)).toHaveText('85');
	await expect(changeRow.getByRole('cell').nth(7)).toHaveText('测试复核');

	expect(requested).toEqual([
		'/api/v1/admin/terms',
		'/api/v1/admin/reports/choices',
		'/api/v1/admin/reports/saturation',
		'/api/v1/admin/reports/teacher-workload',
		'/api/v1/admin/reports/room-usage',
		'/api/v1/admin/reports/ratings',
		'/api/v1/admin/grade-changes'
	]);
});

test('defaults reports to the current term and filters every tab by term', async ({ page }) => {
	await mockReports(page, {
		choices: [
			...choiceRows,
			{
				sid: '2508',
				full_name: '历史学生',
				cid: 'C2',
				tid: 'S1',
				oid: 201,
				code: 'DB',
				title: '历史课程',
				chosen_at: '2026-06-01T09:00:00'
			}
		],
		saturation: [
			...saturationRows,
			{
				tid: 'S1',
				oid: 201,
				code: 'DB',
				title: '历史课程',
				credits: 3,
				section_no: 1,
				teacher: 'T01',
				teacher_name: '周文',
				capacity: 10,
				taken: 5,
				free_seats: 5,
				fill_pct: 50,
				deadline: '2026-09-20T12:00:00'
			}
		],
		workload: [
			...workloadRows,
			{ tid: 'S1', teacher: 'T03', teacher_name: '历史教师', courses: 1, sections: 1, periods: 2 }
		],
		roomUsage: [...roomUsageRows, { tid: 'S1', rid: 'C303', periods: 1 }],
		ratings: [...ratingRows, { tid: 'S1', oid: 201, code: 'DB', votes: 1, mean_stars: 4 }],
		gradeChanges: [
			...gradeChangeRows,
			{
				log_id: 1,
				sid: '2508',
				oid: 201,
				tid: 'S1',
				editor: 'T01',
				changed_at: '2026-06-20T10:00:00',
				old_score: 70,
				new_score: 80,
				reason: '历史改分'
			}
		]
	});
	await mockAdminSession(page);

	await page.goto('/admin/reports');

	const termSelect = page.getByLabel('选择学期');
	await expect(termSelect).toHaveValue('S2');
	await expect(termSelect.locator('option')).toHaveCount(2);
	await expect(page.getByText(/共 2 条/)).toBeVisible();
	await expect(page.getByRole('row', { name: /历史学生/ })).toHaveCount(0);

	await termSelect.selectOption('S1');
	await expect(page.getByRole('row', { name: /历史学生/ })).toBeVisible();
	await expect(page.getByText(/共 1 条/)).toBeVisible();

	const tabsAndRows: Array<[string, RegExp]> = [
		['课程饱和度', /历史课程/],
		['教师工作量', /历史教师/],
		['教室占用', /C303/],
		['评价统计', /201/],
		['改分日志', /历史改分/]
	];
	for (const [tab, row] of tabsAndRows) {
		await page.getByRole('tab', { name: tab }).click();
		await expect(page.getByRole('row', { name: row })).toBeVisible();
		await expect(page.getByText(/共 1 条/)).toBeVisible();
	}
});

test('shows a friendly empty state for every report', async ({ page }) => {
	await mockReports(page, {
		choices: [],
		saturation: [],
		workload: [],
		roomUsage: [],
		ratings: [],
		gradeChanges: []
	});
	await mockAdminSession(page);

	await page.goto('/admin/reports');

	await expect(page.getByText('暂无选课记录。')).toBeVisible();
	await expect(page.getByText('学生完成选课后，选课明细会显示在这里。')).toBeVisible();
	await expect(page.getByRole('table')).toHaveCount(0);

	const emptyReports: Array<[string, string]> = [
		['课程饱和度', '暂无教学班容量数据。'],
		['教师工作量', '暂无教师工作量数据。'],
		['教室占用', '暂无教室占用数据。'],
		['评价统计', '暂无课程评价统计。'],
		['改分日志', '暂无改分日志。']
	];

	for (const [tab, message] of emptyReports) {
		await page.getByRole('tab', { name: tab }).click();
		await expect(page.getByText(message, { exact: true })).toBeVisible();
		await expect(page.getByRole('table')).toHaveCount(0);
		await expect(page.getByText(/共 0 条/)).toBeVisible();
	}
});

test('filters grade-change logs by sid and oid, validates input and clears filters', async ({
	page
}) => {
	const requested = await mockReports(page);
	await mockAdminSession(page);

	await page.goto('/admin/reports');
	await page.getByRole('tab', { name: '改分日志' }).click();
	await expect(page.getByRole('row', { name: /测试复核/ })).toBeVisible();
	await expect(page.getByRole('row', { name: /复核,加分/ })).toBeVisible();
	expect(requested).toContain('/api/v1/admin/grade-changes');

	const sidInput = page.getByLabel('学号', { exact: true });
	const oidInput = page.getByLabel('教学班编号', { exact: true });

	// 同时填写学号和教学班编号，按组合条件查询。
	await sidInput.fill('2507');
	await oidInput.fill('101');
	await page.getByRole('button', { name: '查询', exact: true }).click();
	await expect(page.getByRole('row', { name: /测试复核/ })).toBeVisible();
	await expect(page.getByRole('row', { name: /复核,加分/ })).toHaveCount(0);
	await expect(page.getByText(/共 1 条/)).toBeVisible();
	await expect(page.getByText(/学号 2507，教学班 101/)).toBeVisible();
	expect(requested).toContain('/api/v1/admin/grade-changes?sid=2507&oid=101');

	// 非法教学班编号在前端拦截，不发起请求，也不清空已展示的结果。
	const requestsBeforeInvalidOid = requested.length;
	await oidInput.fill('abc');
	await page.getByRole('button', { name: '查询', exact: true }).click();
	await expect(page.getByRole('alert')).toContainText('教学班编号必须为正整数。');
	expect(requested).toHaveLength(requestsBeforeInvalidOid);
	await expect(page.getByRole('row', { name: /测试复核/ })).toBeVisible();

	// 学号格式与后端一致：不允许空格或中文。
	await oidInput.fill('101');
	await sidInput.fill('学号 2507');
	await page.getByRole('button', { name: '查询', exact: true }).click();
	await expect(page.getByRole('alert')).toContainText(
		'学号需为 1–20 位字母、数字、下划线或短横线。'
	);
	expect(requested).toHaveLength(requestsBeforeInvalidOid);

	// 查询结果为空时给出可恢复的空状态。
	await sidInput.fill('9999');
	await oidInput.fill('');
	await page.getByRole('button', { name: '查询', exact: true }).click();
	await expect(page.getByRole('alert')).toHaveCount(0);
	await expect(page.getByText('没有符合筛选条件的改分记录。')).toBeVisible();
	await expect(page.getByText(/当前筛选：学号 9999/)).toBeVisible();
	await expect(page.getByRole('table')).toHaveCount(0);
	expect(requested).toContain('/api/v1/admin/grade-changes?sid=9999');

	await page.getByRole('button', { name: '清空筛选条件', exact: true }).click();
	await expect(sidInput).toHaveValue('');
	await expect(oidInput).toHaveValue('');
	await expect(page.getByRole('row', { name: /复核,加分/ })).toBeVisible();
	await expect.poll(() => requested.at(-1)).toBe('/api/v1/admin/grade-changes');

	// 表单上的“清空”同样会重置输入并重新加载全部日志。
	await sidInput.fill('2501');
	await page.getByRole('button', { name: '清空', exact: true }).click();
	await expect(sidInput).toHaveValue('');
	await expect.poll(() => requested.at(-1)).toBe('/api/v1/admin/grade-changes');
});

test('downloads CSV for every report with clear filenames and contents', async ({ page }) => {
	await mockReports(page);
	await mockAdminSession(page);

	await page.goto('/admin/reports');

	async function captureDownload(tab: string, buttonName: RegExp) {
		await page.getByRole('tab', { name: tab }).click();
		const [download] = await Promise.all([
			page.waitForEvent('download'),
			page.getByRole('button', { name: buttonName }).click()
		]);
		const filePath = await download.path();
		if (!filePath) throw new Error('下载文件路径为空');
		const content = (await readFile(filePath, 'utf8')).replace(/^\uFEFF/, '');
		return { filename: download.suggestedFilename(), content };
	}

	const choicesFile = await captureDownload('学生选课明细', /导出学生选课明细 CSV/);
	expect(choicesFile.filename).toBe('admin-report-choices.csv');
	expect(choicesFile.content.split('\r\n')).toEqual([
		'学号,姓名,行政班,学期,教学班编号,课程号,课程名称,选课时间',
		'2501,方晴,C1,S2,101,DB,数据库原理,2026-12-23T02:44:59',
		'2507,陈默,C2,S2,102,OS,操作系统,2026-12-23T03:10:00'
	]);

	const saturationFile = await captureDownload('课程饱和度', /导出课程饱和度 CSV/);
	expect(saturationFile.filename).toBe('admin-report-saturation.csv');
	expect(saturationFile.content.split('\r\n')).toEqual([
		'学期,教学班编号,课程号,课程名称,学分,教学班序号,教师工号,教师姓名,容量,已选人数,剩余名额,饱和度(%),选课截止时间',
		'S2,101,DB,数据库原理,3,1,T01,周文,10,7,3,70,2027-04-02T12:00:00',
		'S2,102,OS,操作系统,4,2,T02,林慧,5,5,0,100,2027-04-03T12:00:00'
	]);

	const workloadFile = await captureDownload('教师工作量', /导出教师工作量 CSV/);
	expect(workloadFile.filename).toBe('admin-report-teacher-workload.csv');
	expect(workloadFile.content.split('\r\n')).toEqual([
		'学期,教师工号,教师姓名,课程门数,教学班数,排课节次',
		'S2,T01,周文,2,3,4',
		'S2,T02,林慧,1,1,0'
	]);

	const roomUsageFile = await captureDownload('教室占用', /导出教室占用 CSV/);
	expect(roomUsageFile.filename).toBe('admin-report-room-usage.csv');
	expect(roomUsageFile.content.split('\r\n')).toEqual([
		'学期,教室,已排节次',
		'S2,A101,3',
		'S2,B202,0'
	]);

	const ratingsFile = await captureDownload('评价统计', /导出评价统计 CSV/);
	expect(ratingsFile.filename).toBe('admin-report-ratings.csv');
	expect(ratingsFile.content.split('\r\n')).toEqual([
		'学期,教学班编号,课程号,评价人数,平均星级',
		'S2,101,DB,2,4.5',
		'S2,102,OS,0,'
	]);

	const gradeFile = await captureDownload('改分日志', /导出改分日志 CSV/);
	expect(gradeFile.filename).toBe('admin-report-grade-changes.csv');
	expect(gradeFile.content.split('\r\n')).toEqual([
		'日志编号,学号,教学班编号,操作人,改分时间,原成绩,新成绩,改分原因',
		'3,2507,101,T01,2026-12-22T19:19:17,84,85,测试复核',
		'2,2501,102,T02,2026-12-21T10:00:00,78,80.5,"复核,加分"'
	]);

	// 筛选后的导出只包含当前结果，文件名带上已生效的筛选条件。
	await page.getByLabel('学号', { exact: true }).fill('2507');
	await page.getByLabel('教学班编号', { exact: true }).fill('101');
	await page.getByRole('button', { name: '查询', exact: true }).click();
	await expect(page.getByRole('row', { name: /测试复核/ })).toBeVisible();
	await expect(page.getByRole('row', { name: /复核,加分/ })).toHaveCount(0);

	const filteredFile = await captureDownload('改分日志', /导出改分日志 CSV/);
	expect(filteredFile.filename).toBe('admin-report-grade-changes-sid-2507-oid-101.csv');
	expect(filteredFile.content.split('\r\n')).toEqual([
		'日志编号,学号,教学班编号,操作人,改分时间,原成绩,新成绩,改分原因',
		'3,2507,101,T01,2026-12-22T19:19:17,84,85,测试复核'
	]);
});

test('shows an error with retry and recovers per tab', async ({ page }) => {
	let choiceCalls = 0;

	await mockAdminSession(page);
	await page.route('**/api/v1/admin/**', async (route) => {
		const url = new URL(route.request().url());

		if (url.pathname === '/api/v1/admin/terms') {
			await route.fulfill(jsonReply(reportTerms));
			return;
		}
		if (url.pathname === '/api/v1/admin/reports/choices') {
			choiceCalls += 1;
			if (choiceCalls === 1) {
				await route.fulfill(
					jsonReply(null, {
						status: 503,
						code: 'DATABASE_UNAVAILABLE',
						message: '数据库暂不可用'
					})
				);
				return;
			}
			await route.fulfill(jsonReply(choiceRows));
			return;
		}
		if (url.pathname === '/api/v1/admin/reports/saturation') {
			await route.fulfill(
				jsonReply(null, { status: 500, code: 'INTERNAL_ERROR', message: '饱和度统计失败' })
			);
			return;
		}
		await route.fulfill(
			jsonReply(null, { status: 404, code: 'NOT_FOUND', message: '未模拟该接口' })
		);
	});

	await page.goto('/admin/reports');

	await expect(page.getByRole('heading', { name: '学生选课明细', level: 2 })).toBeVisible();
	await expect(page.getByRole('alert')).toContainText('数据库暂不可用');
	await expect(page.getByRole('table')).toHaveCount(0);
	await page.getByRole('button', { name: '重试', exact: true }).click();

	await expect(page.getByRole('row', { name: /方晴/ })).toBeVisible();
	expect(choiceCalls).toBe(2);

	await page.getByRole('tab', { name: '课程饱和度' }).click();
	await expect(page.getByRole('heading', { name: '课程饱和度', level: 2 })).toBeVisible();
	await expect(page.getByRole('alert')).toContainText('饱和度统计失败');
	await expect(page.getByRole('table')).toHaveCount(0);
	await expect(page.getByRole('button', { name: /导出课程饱和度 CSV/ })).toBeDisabled();
});

test('redirects to the login page when a report request returns 401', async ({ page }) => {
	await mockAdminSession(page);
	await page.route('**/api/v1/admin/terms', (route) => route.fulfill(jsonReply(reportTerms)));
	await page.route('**/api/v1/admin/reports/choices', (route) =>
		route.fulfill(jsonReply(null, { status: 401, code: 'UNAUTHORIZED', message: '登录状态已失效' }))
	);

	await page.goto('/admin/reports');

	await expect(page).toHaveURL('/');
	await expect(page.getByRole('button', { name: '登录', exact: true })).toBeVisible();
	expect(await page.evaluate((key) => sessionStorage.getItem(key), SESSION_KEY)).toBeNull();
});

test('redirects to change-password when a report request requires a password change', async ({
	page
}) => {
	let meCalls = 0;

	await seedAdminSession(page);
	await page.route('**/api/v1/users/me', async (route) => {
		meCalls += 1;
		await route.fulfill(jsonReply({ ...admin, must_change_password: meCalls > 1 }));
	});
	await page.route('**/api/v1/admin/terms', (route) => route.fulfill(jsonReply(reportTerms)));
	await page.route('**/api/v1/admin/reports/choices', (route) =>
		route.fulfill(
			jsonReply(null, {
				status: 403,
				code: 'PASSWORD_CHANGE_REQUIRED',
				message: '请先修改初始密码'
			})
		)
	);

	await page.goto('/admin/reports');

	await expect(page).toHaveURL('/change-password');
	await expect(page.getByRole('heading', { name: '请修改初始密码', level: 1 })).toBeVisible();
	expect(meCalls).toBe(2);
});
