import { expect, test } from '@playwright/test';
import type { Right } from '../../../lib/api/admin';
import { jsonReply, person, profile, session } from '../../../lib/test/e2e-fixtures';

const admin = profile({
	uid: 'A01',
	full_name: '赵宁',
	kind: 'ADM',
	must_change_password: false
});

const admins = [
	person('A01', { full_name: '赵宁', kind: 'ADM', state: 'ACTIVE', must_change_password: false }),
	person('A02', { full_name: '钱江', kind: 'ADM', state: 'ACTIVE', must_change_password: false }),
	person('A03', { full_name: '孙琳', kind: 'ADM', state: 'ACTIVE', must_change_password: false }),
	person('A04', { full_name: '周停', kind: 'ADM', state: 'DISABLED', must_change_password: false })
];

const initialRights: Right[] = [
	{ admin_id: 'A01', resource_type: 'STU', can_add: true, can_edit: true, can_del: true },
	{ admin_id: 'A01', resource_type: 'TEA', can_add: true, can_edit: true, can_del: true },
	{ admin_id: 'A01', resource_type: 'ADV', can_add: true, can_edit: true, can_del: true },
	{ admin_id: 'A01', resource_type: 'COURSE', can_add: true, can_edit: true, can_del: true },
	{ admin_id: 'A02', resource_type: 'STU', can_add: true, can_edit: true, can_del: true },
	{ admin_id: 'A02', resource_type: 'TEA', can_add: true, can_edit: true, can_del: true },
	{ admin_id: 'A02', resource_type: 'COURSE', can_add: true, can_edit: true, can_del: true },
	{ admin_id: 'A03', resource_type: 'ADV', can_add: true, can_edit: true, can_del: true },
	{ admin_id: 'A03', resource_type: 'COURSE', can_add: true, can_edit: true, can_del: true },
	{ admin_id: 'A04', resource_type: 'STU', can_add: true, can_edit: false, can_del: false }
];

test('admin sees the rights matrix and backend rejection when granting rights', async ({
	page
}) => {
	await page.setViewportSize({ width: 1440, height: 900 });
	const rights: Right[] = initialRights.map((item) => ({ ...item }));
	const puts: Array<{ path: string; body: Record<string, unknown> }> = [];

	await page.route('**/api/v1/auth/login', (route) => route.fulfill(jsonReply(session(admin))));
	await page.route('**/api/v1/users/me', (route) => route.fulfill(jsonReply(admin)));
	await page.route('**/api/v1/admin/**', async (route) => {
		const request = route.request();
		const path = new URL(request.url()).pathname;
		const method = request.method();

		if (method === 'GET' && path === '/api/v1/admin/people') {
			await route.fulfill(
				jsonReply({ items: admins, total: admins.length, page: 1, page_size: 100 })
			);
			return;
		}
		if (method === 'GET' && path === '/api/v1/admin/rights') {
			await route.fulfill(jsonReply(rights));
			return;
		}

		const putMatch = path.match(/^\/api\/v1\/admin\/rights\/([^/]+)\/([A-Z]+)$/);
		if (method === 'PUT' && putMatch) {
			const adminId = decodeURIComponent(putMatch[1]);
			const resource = putMatch[2] as Right['resource_type'];
			const body = request.postDataJSON() as {
				can_add: boolean;
				can_edit: boolean;
				can_del: boolean;
			};
			puts.push({ path, body });

			if (adminId === 'A03' && resource === 'STU') {
				await route.fulfill(
					jsonReply(null, { status: 403, code: 'FORBIDDEN', message: '没有操作权限' })
				);
				return;
			}

			const updated: Right = {
				admin_id: adminId,
				resource_type: resource,
				can_add: body.can_add,
				can_edit: body.can_edit,
				can_del: body.can_del
			};
			const index = rights.findIndex(
				(item) => item.admin_id === adminId && item.resource_type === resource
			);
			if (index >= 0) rights[index] = updated;
			else rights.push(updated);
			await route.fulfill(jsonReply(updated));
			return;
		}

		await route.fulfill(
			jsonReply(null, { status: 404, code: 'NOT_FOUND', message: '未模拟该管理接口' })
		);
	});

	await page.goto('/');
	await page.getByLabel('用户名', { exact: true }).fill('A01');
	await page.getByLabel('密码', { exact: true }).fill('STGU@A01');
	await page.getByRole('button', { name: '登录', exact: true }).click();

	await expect(page).toHaveURL('/admin/people');
	await page.goto('/admin/rights');
	await expect(page.getByRole('heading', { name: '权限管理', level: 1 })).toBeVisible();
	await expect(
		page.getByRole('navigation', { name: '角色工作台导航' }).getByRole('link', { name: '权限管理' })
	).toHaveAttribute('aria-current', 'page');
	await expect(page.getByText('仅列出正常状态的管理员；非正常状态账号无法被授权。')).toHaveCount(0);
	await expect(page.getByText('三项全部取消即视为不授权该资源；三个权限位互不联动。')).toHaveCount(
		0
	);

	// 权限矩阵展示全部管理员及当前权限；停用管理员不可被授权。
	await expect(page.getByRole('heading', { name: '权限矩阵' })).toBeVisible();
	await expect(page.getByLabel('A02 学生：新增是，编辑是，删除是')).toBeVisible();
	await expect(page.getByLabel('A03 学生：新增否，编辑否，删除否')).toBeVisible();
	const disabledRow = page.getByRole('row', { name: /A04/ });
	await expect(disabledRow).toContainText('已停用');
	await expect(page.getByLabel('A04 学生：新增是，编辑否，删除否')).toBeVisible();

	const assignee = page.getByLabel('授权对象');
	const assigneeOptions = assignee.locator('option');
	await expect(assigneeOptions).toHaveCount(3);
	await expect(assigneeOptions.filter({ hasText: 'A04' })).toHaveCount(0);
	await expect(assignee).toHaveValue('A02');
	await expect(page.getByLabel('资源类型')).toHaveValue('STU');
	await expect(page.getByLabel('可新增')).toBeChecked();
	await expect(page.getByLabel('可编辑')).toBeChecked();
	await expect(page.getByLabel('可删除')).toBeChecked();

	// 切换资源类型时复选框同步为已保存权限：A02 没有 ADV 权限。
	await page.getByLabel('资源类型').selectOption('ADV');
	await expect(page.getByLabel('可新增')).not.toBeChecked();
	await expect(page.getByLabel('可编辑')).not.toBeChecked();
	await expect(page.getByLabel('可删除')).not.toBeChecked();
	await expect(page.getByLabel('A02 辅导员：新增否，编辑否，删除否')).toBeVisible();

	// 选择自己时，不显示额外解释，保存按钮不可用且不会发起请求。
	await assignee.selectOption('A01');
	await expect(page.getByText(/当前选择的是你自己/)).toHaveCount(0);
	await expect(
		page.getByText(
			'管理员不能给自己授权，且只能分配自己拥有完整权限（新增、编辑、删除）的资源；不符合规则时后端会拒绝并在此显示原因。'
		)
	).toHaveCount(0);
	const saveButton = page.getByRole('button', { name: '保存权限', exact: true });
	await expect(saveButton).toBeDisabled();
	await expect(page.getByLabel('可新增')).toBeChecked();
	expect(puts.find((put) => put.path.endsWith('/rights/A01/ADV'))).toBeUndefined();

	// 为 A02 授权 ADV：保存成功后刷新权限矩阵。
	await assignee.selectOption('A02');
	const alert = page.getByRole('alert');
	await expect(alert).toHaveCount(0);
	await expect(saveButton).toBeEnabled();
	await page.getByLabel('可新增').check();
	await page.getByLabel('可编辑').check();
	await expect(page.getByLabel('可新增')).toBeChecked();
	await expect(page.getByLabel('可编辑')).toBeChecked();
	await expect(page.getByLabel('可删除')).not.toBeChecked();
	await saveButton.click();
	await expect(page.getByText(/已更新 A02 · 钱江 的「辅导员」权限/)).toBeVisible();
	await expect(page.getByLabel('A02 辅导员：新增是，编辑是，删除否')).toBeVisible();
	await expect(page.getByRole('row', { name: /A02/ })).toContainText('增✓');
	expect(puts.find((put) => put.path.endsWith('/rights/A02/ADV'))?.body).toEqual({
		can_add: true,
		can_edit: true,
		can_del: false
	});

	// 非本人目标的规则拒绝仍由后端返回，并在页面上显示原因。
	await assignee.selectOption('A03');
	await page.getByLabel('资源类型').selectOption('STU');
	await saveButton.click();
	await expect(alert).toContainText('没有操作权限');
	expect(puts.find((put) => put.path.endsWith('/rights/A03/STU'))?.body).toEqual({
		can_add: false,
		can_edit: false,
		can_del: false
	});
});
