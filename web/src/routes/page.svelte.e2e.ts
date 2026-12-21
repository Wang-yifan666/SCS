import { expect, test } from '@playwright/test';
import { MOCK_DEMO_ACCOUNT } from '../lib/auth/mock-auth';

test('renders the login entry page', async ({ page }) => {
	await page.goto('/');
	await expect(page.getByRole('heading', { name: '学生课程管理系统', level: 1 })).toBeVisible();
	await expect(page.getByLabel('用户名', { exact: true })).toBeVisible();
	await expect(page.getByLabel('密码', { exact: true })).toBeVisible();
	await expect(page.getByRole('button', { name: '登录', exact: true })).toBeVisible();
});

test('logs in with the demo account and locks the fields while loading', async ({ page }) => {
	await page.goto('/');
	const username = page.getByLabel('用户名', { exact: true });
	const password = page.getByLabel('密码', { exact: true });
	await username.fill(MOCK_DEMO_ACCOUNT.username);
	await password.fill(MOCK_DEMO_ACCOUNT.password);
	await page.getByRole('button', { name: '登录', exact: true }).click();
	await expect(username).toBeDisabled();
	await expect(password).toBeDisabled();
	await expect(page.getByRole('status')).toContainText('登录成功');
	await expect(username).toBeEnabled();
	await expect(password).toBeEnabled();
});
