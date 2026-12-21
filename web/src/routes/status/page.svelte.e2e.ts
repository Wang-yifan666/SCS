import { expect, test } from '@playwright/test';

test('renders the system status page without the login cursor', async ({ page }) => {
	await page.goto('/status');
	await expect(page.getByRole('heading', { name: '系统状态', level: 1 })).toBeVisible();
	await expect(page.locator('.blend-cursor')).toHaveCount(0);
});
