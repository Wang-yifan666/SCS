import { expect, test } from '@playwright/test';
import { MOCK_DEMO_ACCOUNT } from '../lib/auth/mock-auth';

test('renders the login entry page', async ({ page }) => {
	await page.goto('/');
	await expect(page.getByRole('heading', { name: '学生课程管理系统', level: 1 })).toBeVisible();
	await expect(page.getByLabel('用户名', { exact: true })).toBeVisible();
	await expect(page.getByLabel('密码', { exact: true })).toBeVisible();
	await expect(page.getByRole('button', { name: '登录', exact: true })).toBeVisible();
});

test('logs in with the demo account', async ({ page }) => {
	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill(MOCK_DEMO_ACCOUNT.username);
	await page.getByLabel('密码', { exact: true }).fill(MOCK_DEMO_ACCOUNT.password);
	await page.getByRole('button', { name: '登录', exact: true }).click();
	await expect(page.getByRole('status')).toContainText('登录成功');
});
