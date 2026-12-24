import { expect, test } from '@playwright/test';
import { SESSION_KEY } from '../../lib/auth/session';
import { jsonReply, mockStudentDashboard, profile } from '../../lib/test/e2e-fixtures';

test('voluntary password change still asks for and sends the current password', async ({
	page
}) => {
	const student = profile({ must_change_password: false });
	let changeBody: unknown = null;

	await page.addInitScript(
		({ key, user }) => {
			sessionStorage.setItem(
				key,
				JSON.stringify({ token: 'e2e-token', expiresAt: Date.now() + 900_000, user })
			);
		},
		{ key: SESSION_KEY, user: student }
	);
	await page.route('**/api/v1/users/me', (route) => route.fulfill(jsonReply(student)));
	await page.route('**/api/v1/auth/change-password', async (route) => {
		changeBody = route.request().postDataJSON();
		await route.fulfill(jsonReply(student));
	});
	await mockStudentDashboard(page);

	await page.goto('/change-password');
	await expect(page.getByRole('heading', { name: '修改密码', level: 1 })).toBeVisible();
	await expect(page.getByLabel('当前密码', { exact: true })).toBeVisible();

	await page.getByLabel('新密码', { exact: true }).fill('Student-pass-2027');
	await page.getByLabel('确认新密码', { exact: true }).fill('Student-pass-2027');
	await page.getByRole('button', { name: '确认修改', exact: true }).click();
	await expect(page.getByRole('alert')).toContainText('请输入当前密码。');
	expect(changeBody).toBeNull();

	await page.getByLabel('当前密码', { exact: true }).fill('Student-pass-2026');
	await page.getByRole('button', { name: '确认修改', exact: true }).click();

	await expect(page).toHaveURL('/dashboard');
	await expect(page.getByRole('heading', { level: 1 })).toContainText('欢迎回来');
	expect(changeBody).toEqual({
		old_password: 'Student-pass-2026',
		new_password: 'Student-pass-2027'
	});
});
