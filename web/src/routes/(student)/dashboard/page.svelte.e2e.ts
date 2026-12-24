import { expect, test } from '@playwright/test';
import {
	jsonReply,
	mockStudentDashboard,
	mockStudentSession,
	profile,
	session
} from '../../../lib/test/e2e-fixtures';

test('redirects visitors without a session to the login page', async ({ page }) => {
	await page.goto('/dashboard');
	await expect(page).toHaveURL('/');
	await expect(page.getByRole('heading', { name: '学生课程管理系统', level: 1 })).toBeVisible();
});

test('redirects an administrator away from the student workbench', async ({ page }) => {
	const admin = profile({
		uid: 'A01',
		full_name: '系统管理员',
		kind: 'ADM',
		must_change_password: false
	});

	await page.route('**/api/v1/auth/login', (route) => route.fulfill(jsonReply(session(admin))));
	await page.route('**/api/v1/users/me', (route) => route.fulfill(jsonReply(admin)));
	await page.route('**/api/v1/admin/people*', (route) =>
		route.fulfill(jsonReply({ items: [], total: 0, page: 1, page_size: 100 }))
	);
	await page.route('**/api/v1/admin/cohorts', (route) =>
		route.fulfill(jsonReply([{ cid: 'C1', cname: '计算机一班', mid: 'CS', advisor: 'F01' }]))
	);

	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill('A01');
	await page.getByLabel('密码', { exact: true }).fill('STGU@A01');
	await page.getByRole('button', { name: '登录', exact: true }).click();

	await expect(page).toHaveURL('/admin/people');
	await expect(page.getByRole('heading', { name: '人员管理', level: 1 })).toBeVisible();

	await page.goto('/dashboard');
	await expect(page).toHaveURL('/admin/people');
});

test('keeps the student sidebar and only expands workbench submenu on the workbench', async ({
	page
}) => {
	const student = profile({ must_change_password: false });

	await mockStudentSession(page, student);
	await mockStudentDashboard(page);
	await page.route('**/api/v1/student/offerings/available', (route) =>
		route.fulfill(jsonReply([]))
	);

	await page.goto('/dashboard');
	const sidebar = page.getByRole('complementary', { name: '工作台侧边栏' });
	const nav = sidebar.getByRole('navigation', { name: '工作台导航' });
	await expect(page.getByText(/2 门课程 · 3 节课/)).toBeVisible();
	await expect(sidebar).toBeVisible();
	await sidebar.evaluate((element) => element.setAttribute('data-persist-check', 'keep'));

	const documentRequests: string[] = [];
	page.on('request', (request) => {
		if (request.resourceType() === 'document') documentRequests.push(request.url());
	});

	const groupLabels = (await nav.locator('p').allInnerTexts()).map((text) => text.trim());
	expect(groupLabels).toEqual(['学生服务']);

	const workbenchGroup = nav.getByRole('group', { name: '工作台子导航' });
	await expect(workbenchGroup).toBeVisible();
	for (const label of ['本周课表', '成绩记录', '学业进度', '待办事项']) {
		await expect(workbenchGroup.getByRole('link', { name: label })).toBeVisible();
	}
	await expect(workbenchGroup.getByRole('link', { name: '选课与退课' })).toHaveCount(0);

	const linkLabels = (await nav.locator('a').allInnerTexts()).map((text) =>
		text.replace(/\s+/g, ' ').trim()
	);
	expect(linkLabels).toEqual([
		'工作台',
		'本周课表',
		'成绩记录',
		'学业进度',
		'待办事项',
		'选课与退课',
		'课程评价',
		'联系方式'
	]);

	await nav.getByRole('link', { name: '选课与退课' }).click();

	await expect(page).toHaveURL('/student/enroll');
	await expect(page.getByRole('heading', { name: '选课与退课', level: 1 })).toBeVisible();
	await expect(sidebar).toBeVisible();
	await expect(sidebar).toHaveAttribute('data-persist-check', 'keep');
	expect(documentRequests).toEqual([]);
	await expect(nav.getByRole('link', { name: '选课与退课' })).toHaveAttribute(
		'aria-current',
		'page'
	);
	await expect(workbenchGroup).toHaveCount(0);
	await expect(nav.getByRole('link', { name: '工作台' })).toBeVisible();

	await nav.getByRole('link', { name: '工作台' }).click();
	await expect(page).toHaveURL('/dashboard');
	await expect(page.getByRole('group', { name: '工作台子导航' })).toBeVisible();
	await expect(sidebar).toHaveAttribute('data-persist-check', 'keep');
	expect(documentRequests).toEqual([]);
});
