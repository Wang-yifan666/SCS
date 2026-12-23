import { expect, test } from '@playwright/test';
import { jsonReply, profile, session } from '../../lib/test/e2e-fixtures';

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
