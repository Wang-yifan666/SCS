import { expect, test } from '@playwright/test';
import { jsonReply, mockStudentDashboard, profile, session } from '../lib/test/e2e-fixtures';

test('renders the login entry page with the initial-password rule', async ({ page }) => {
	await page.goto('/');
	await expect(page.getByRole('heading', { name: '学生课程管理系统', level: 1 })).toBeVisible();
	await expect(page.getByLabel('用户名', { exact: true })).toBeVisible();
	await expect(page.getByLabel('密码', { exact: true })).toBeVisible();
	await expect(page.getByText('初始密码', { exact: true })).toBeVisible();
	await expect(page.getByText(/首次登录后必须先修改密码/)).toBeVisible();
	await expect(page.getByRole('button', { name: '登录', exact: true })).toBeVisible();
});

test('treats malformed login input as a generic credential error', async ({ page }) => {
	let calls = 0;
	await page.route('**/api/v1/auth/login', async (route) => {
		calls += 1;
		await route.fulfill(
			jsonReply(null, { status: 401, code: 'INVALID_CREDENTIALS', message: '账号或密码错误' })
		);
	});

	await page.goto('/');
	const username = page.getByLabel('用户名', { exact: true });
	const password = page.getByLabel('密码', { exact: true });

	await username.fill('STGU@2501');
	await password.fill('12345678');
	await page.getByRole('button', { name: '登录', exact: true }).click();
	await expect(page.getByRole('alert')).toContainText('账号或密码错误');
	expect(calls).toBe(1);

	await username.fill('2501');
	await password.fill('123');
	await page.getByRole('button', { name: '登录', exact: true }).click();
	await expect(page.getByRole('alert')).toContainText('账号或密码错误');
	expect(calls).toBe(2);
	await expect(page).toHaveURL('/');
});

test('shows the backend error for invalid credentials', async ({ page }) => {
	await page.route('**/api/v1/auth/login', (route) =>
		route.fulfill(
			jsonReply(null, { status: 401, code: 'INVALID_CREDENTIALS', message: '账号或密码错误' })
		)
	);

	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill('A01');
	await page.getByLabel('密码', { exact: true }).fill('wrong-password');
	await page.getByRole('button', { name: '登录', exact: true }).click();

	await expect(page.getByRole('alert')).toContainText('账号或密码错误');
	await expect(page).toHaveURL('/');
});

test('logs in a student through the API and redirects to the workbench', async ({ page }) => {
	let releaseLogin!: () => void;
	const loginGate = new Promise<void>((resolve) => {
		releaseLogin = resolve;
	});

	await page.route('**/api/v1/auth/login', async (route) => {
		await loginGate;
		await route.fulfill(jsonReply(session(profile())));
	});
	await page.route('**/api/v1/users/me', (route) => route.fulfill(jsonReply(profile())));
	await mockStudentDashboard(page);

	await page.goto('/');
	const username = page.getByLabel('用户名', { exact: true });
	const password = page.getByLabel('密码', { exact: true });
	await username.fill('2501');
	await password.fill('STGU@2501');
	await page.getByRole('button', { name: '登录', exact: true }).click();

	await expect(username).toBeDisabled();
	await expect(password).toBeDisabled();
	releaseLogin();

	await expect(page).toHaveURL('/dashboard');
	await expect(page.getByRole('heading', { level: 1 })).toContainText('欢迎回来');
	await expect(page.getByText('数据库原理').first()).toBeVisible();
	await expect(page.getByText('数据结构').first()).toBeVisible();
	await expect(page.getByText('白露')).toBeVisible();
	await expect(page.getByText('评价《数据结构》')).toBeVisible();
	await expect(page.getByRole('link', { name: '选课与退课' })).toHaveAttribute(
		'href',
		'/student/enroll'
	);
	await expect(page.getByText('演示数据', { exact: true })).toHaveCount(0);
	await expect(
		page.getByRole('banner').getByRole('button', { name: '退出登录', exact: true })
	).toBeVisible();
	await expect(
		page.locator('aside').getByRole('button', { name: '退出登录', exact: true })
	).toHaveCount(0);
});

test('forces an initial-password change before entering the workbench', async ({ page }) => {
	let mustChange = true;
	let changeBody: unknown = null;

	await page.route('**/api/v1/auth/login', (route) =>
		route.fulfill(jsonReply(session(profile({ must_change_password: true }))))
	);
	await page.route('**/api/v1/users/me', (route) =>
		route.fulfill(jsonReply(profile({ must_change_password: mustChange })))
	);
	await page.route('**/api/v1/auth/change-password', async (route) => {
		changeBody = route.request().postDataJSON();
		mustChange = false;
		await route.fulfill(jsonReply(profile({ must_change_password: false })));
	});
	await mockStudentDashboard(page);

	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill('2501');
	await page.getByLabel('密码', { exact: true }).fill('STGU@2501');
	await page.getByRole('button', { name: '登录', exact: true }).click();

	await expect(page).toHaveURL('/change-password');
	await expect(page.getByRole('heading', { name: '请修改初始密码', level: 1 })).toBeVisible();
	await expect(page.getByLabel('当前密码', { exact: true })).toHaveCount(0);

	await page.getByLabel('新密码', { exact: true }).fill('Student-pass-2026');
	await page.getByLabel('确认新密码', { exact: true }).fill('Student-pass-2026');
	await page.getByRole('button', { name: '确认修改', exact: true }).click();

	await expect(page).toHaveURL('/dashboard');
	await expect(page.getByRole('heading', { level: 1 })).toContainText('欢迎回来');
	expect(changeBody).toEqual({ new_password: 'Student-pass-2026' });
});

test('redirects to the password page when the server reports a pending forced change', async ({
	page
}) => {
	// The cached login result says no change is required, but the authoritative
	// /users/me check says otherwise (for example after an admin reset).
	await page.route('**/api/v1/auth/login', (route) =>
		route.fulfill(jsonReply(session(profile({ must_change_password: false }))))
	);
	await page.route('**/api/v1/users/me', (route) =>
		route.fulfill(jsonReply(profile({ must_change_password: true })))
	);

	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill('2501');
	await page.getByLabel('密码', { exact: true }).fill('Student-pass-2026');
	await page.getByRole('button', { name: '登录', exact: true }).click();

	await expect(page).toHaveURL('/change-password');
	await expect(page.getByRole('heading', { name: '请修改初始密码', level: 1 })).toBeVisible();
});
