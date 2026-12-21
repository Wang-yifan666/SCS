/**
 * Mock authentication for the Phase 2 login entry page.
 *
 * This module is intentionally isolated from the UI and must not be treated as
 * real authentication or authorization. Phase 2 will replace it with the
 * backend API, Argon2id password verification, and JWT-based sessions.
 */

export interface MockUser {
	username: string;
	displayName: string;
	role: 'student' | 'teacher' | 'admin' | 'counselor';
	roleLabel: string;
}

export const MOCK_DEMO_ACCOUNT = {
	username: 'student',
	password: 'demo1234'
} as const;

const MOCK_ACCOUNT: MockUser & { password: string } = {
	username: MOCK_DEMO_ACCOUNT.username,
	password: MOCK_DEMO_ACCOUNT.password,
	displayName: '示例学生',
	role: 'student',
	roleLabel: '学生'
};

const MOCK_DELAY_MS = 500;

export class MockAuthError extends Error {
	constructor(message: string) {
		super(message);
		this.name = 'MockAuthError';
	}
}

export async function mockLogin(username: string, password: string): Promise<MockUser> {
	await new Promise((resolve) => setTimeout(resolve, MOCK_DELAY_MS));

	if (username.trim() !== MOCK_ACCOUNT.username || password !== MOCK_ACCOUNT.password) {
		throw new MockAuthError('用户名或密码不正确，请使用演示账号重试。');
	}

	return {
		username: MOCK_ACCOUNT.username,
		displayName: MOCK_ACCOUNT.displayName,
		role: MOCK_ACCOUNT.role,
		roleLabel: MOCK_ACCOUNT.roleLabel
	};
}
