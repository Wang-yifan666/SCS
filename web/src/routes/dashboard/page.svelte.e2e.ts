import { expect, test } from '@playwright/test';
import { MOCK_DEMO_ACCOUNT } from '../../lib/auth/mock-auth';

test('redirects visitors without a mock session to the login page', async ({ page }) => {
	await page.goto('/dashboard');
	await expect(page).toHaveURL('/');
	await expect(page.getByRole('heading', { name: '学生课程管理系统', level: 1 })).toBeVisible();
});

test('shows the student workbench after mock login', async ({ page }) => {
	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill(MOCK_DEMO_ACCOUNT.username);
	await page.getByLabel('密码', { exact: true }).fill(MOCK_DEMO_ACCOUNT.password);
	await page.getByRole('button', { name: '登录', exact: true }).click();

	await expect(page).toHaveURL('/dashboard');
	await expect(page.getByRole('heading', { level: 1 })).toContainText('欢迎回来');
	await expect(page.getByRole('region', { name: '本学期数据概览' })).toContainText('在修课程');
	await expect(page.getByText('演示数据', { exact: true })).toBeVisible();
	await expect(page.getByRole('heading', { name: '本周课表', level: 2 })).toBeVisible();
});
