import { describe, expect, it } from 'vitest';
import { MOCK_DEMO_ACCOUNT, MockAuthError, mockLogin } from './mock-auth';

describe('mockLogin', () => {
	it('accepts the demo account and returns the mock user', async () => {
		const user = await mockLogin(MOCK_DEMO_ACCOUNT.username, MOCK_DEMO_ACCOUNT.password);

		expect(user.username).toBe('student');
		expect(user.displayName).toBe('示例学生');
		expect(user.role).toBe('student');
	});

	it('rejects invalid credentials', async () => {
		await expect(mockLogin('student', 'wrong-password')).rejects.toBeInstanceOf(MockAuthError);
	});
});
