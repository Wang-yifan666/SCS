import { expect, test } from '@playwright/test';
import { EMAIL_ERROR, PHONE_ERROR } from '../../../../lib/student/model';
import { jsonReply, mockStudentSession, profile } from '../../../../lib/test/e2e-fixtures';

test('validates, saves, syncs, and clears contact fields', async ({ page }) => {
	const student = profile({
		must_change_password: false,
		phone: '13800000000',
		email: 'old@example.org'
	});
	let contactBody: unknown = null;

	await mockStudentSession(page, student);
	await page.route('**/api/v1/student/contact', async (route) => {
		const body = route.request().postDataJSON() as { phone: string; email: string };
		contactBody = body;
		await route.fulfill(
			jsonReply({
				phone: body.phone === '' ? null : body.phone,
				email: body.email === '' ? null : body.email
			})
		);
	});

	await page.goto('/student/contact');

	await expect(page.getByRole('heading', { name: '联系方式', level: 1 })).toBeVisible();
	const phone = page.getByLabel('手机号', { exact: true });
	const email = page.getByLabel('邮箱', { exact: true });
	await expect(phone).toHaveValue('13800000000');
	await expect(email).toHaveValue('old@example.org');

	await phone.fill('123');
	await email.fill('bad@');
	await page.getByRole('button', { name: '保存联系方式' }).click();

	await expect(page.locator('#phone-error')).toHaveText(PHONE_ERROR);
	await expect(page.locator('#email-error')).toHaveText(EMAIL_ERROR);
	expect(contactBody).toBeNull();

	await phone.fill(' +8613800000000 ');
	await email.fill(' student@example.org ');
	await page.getByRole('button', { name: '保存联系方式' }).click();

	await expect(page.getByRole('status')).toContainText('联系方式已保存。');
	expect(contactBody).toEqual({ phone: '+8613800000000', email: 'student@example.org' });
	await expect(phone).toHaveValue('+8613800000000');
	await expect(email).toHaveValue('student@example.org');
	await expect(page.getByText('+8613800000000')).toHaveCount(1);

	const saved = await page.evaluate(
		(): {
			user: { phone: string | null; email: string | null };
		} | null => {
			const raw = sessionStorage.getItem('scs.session');
			return raw
				? (JSON.parse(raw) as { user: { phone: string | null; email: string | null } })
				: null;
		}
	);
	expect(saved?.user).toMatchObject({
		phone: '+8613800000000',
		email: 'student@example.org'
	});

	await phone.fill('');
	await email.fill('');
	await page.getByRole('button', { name: '保存联系方式' }).click();

	await expect(page.getByRole('status')).toContainText('联系方式已保存。');
	expect(contactBody).toEqual({ phone: '', email: '' });
	await expect(phone).toHaveValue('');
	await expect(email).toHaveValue('');
	await expect(page.getByText('未填写')).toHaveCount(2);

	const cleared = await page.evaluate(
		(): {
			user: { phone: string | null; email: string | null };
		} | null => {
			const raw = sessionStorage.getItem('scs.session');
			return raw
				? (JSON.parse(raw) as { user: { phone: string | null; email: string | null } })
				: null;
		}
	);
	expect(cleared?.user).toMatchObject({ phone: null, email: null });
});

test('redirects a non-student away from student service pages', async ({ page }) => {
	const teacher = profile({
		uid: 'T01',
		full_name: '周文',
		kind: 'TEA',
		must_change_password: false
	});

	await mockStudentSession(page, teacher);
	await page.route('**/api/v1/teacher/offerings', (route) => route.fulfill(jsonReply([])));
	await page.goto('/student/contact');

	await expect(page).toHaveURL('/teacher');
	await expect(page.getByRole('heading', { name: '教师工作台', level: 1 })).toBeVisible();
});
