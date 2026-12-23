import type { AccountState, Role } from '../api/auth';

// SvelteKit 3 的 resolve() 把以 / 开头的参数当作路由 ID；学生端页面位于 (student) 路由组。
export type HomePath = '/(student)/dashboard' | '/admin/people' | '/workspace';

export const ROLE_LABELS: Record<Role, string> = {
	STU: '学生',
	TEA: '教师',
	ADV: '辅导员',
	ADM: '管理员'
};

export const STATE_LABELS: Record<AccountState, string> = {
	PENDING: '待审核',
	ACTIVE: '正常',
	REJECTED: '已驳回',
	DISABLED: '已停用'
};

export const ROLE_FILTERS: ReadonlyArray<{ value: Role; label: string }> = [
	{ value: 'STU', label: '学生' },
	{ value: 'TEA', label: '教师' },
	{ value: 'ADV', label: '辅导员' },
	{ value: 'ADM', label: '管理员' }
];

export const STATE_FILTERS: ReadonlyArray<{ value: AccountState; label: string }> = [
	{ value: 'PENDING', label: '待审核' },
	{ value: 'ACTIVE', label: '正常' },
	{ value: 'REJECTED', label: '已驳回' },
	{ value: 'DISABLED', label: '已停用' }
];

export function homePathFor(kind: Role): HomePath {
	switch (kind) {
		case 'ADM':
			return '/admin/people';
		case 'TEA':
		case 'ADV':
			return '/workspace';
		default:
			return '/(student)/dashboard';
	}
}

export function initialPasswordFor(uid: string): string {
	return `STGU@${uid}`;
}

export function workspaceTitle(kind: Role): string {
	switch (kind) {
		case 'TEA':
			return '教师工作台';
		case 'ADV':
			return '辅导员工作台';
		case 'ADM':
			return '管理员工作台';
		default:
			return '学生工作台';
	}
}
