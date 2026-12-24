import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { LoginResult, Profile } from '../api/auth';
import {
	clearSession,
	readSession,
	requireSession,
	saveLoginSession,
	updateSessionUser
} from './session';

class MemoryStorage {
	private readonly values = new Map<string, string>();

	getItem(key: string): string | null {
		return this.values.get(key) ?? null;
	}

	setItem(key: string, value: string): void {
		this.values.set(key, value);
	}

	removeItem(key: string): void {
		this.values.delete(key);
	}
}

const student: Profile = {
	uid: '2501',
	full_name: '方晴',
	kind: 'STU',
	state: 'ACTIVE',
	phone: null,
	email: null,
	must_change_password: true
};

function loginResult(user: Profile = student): LoginResult {
	return { access_token: 'jwt-token', token_type: 'Bearer', expires_in: 900, user };
}

function envelope(data: unknown, status = 200, code = 'OK'): Response {
	return new Response(
		JSON.stringify({
			code,
			message: code === 'OK' ? 'Success' : '请先修改初始密码',
			data
		}),
		{ status, headers: { 'content-type': 'application/json' } }
	);
}

describe('session storage', () => {
	beforeEach(() => {
		vi.useFakeTimers();
		vi.setSystemTime(new Date('2026-12-24T00:00:00Z'));
		vi.stubGlobal('sessionStorage', new MemoryStorage());
	});

	afterEach(() => {
		vi.useRealTimers();
		vi.unstubAllGlobals();
	});

	it('saves and restores a login session', () => {
		const session = saveLoginSession(loginResult());

		expect(session.token).toBe('jwt-token');
		expect(session.user.uid).toBe('2501');
		expect(readSession()).toEqual(session);
	});

	it('drops expired sessions', () => {
		saveLoginSession(loginResult());
		vi.advanceTimersByTime(901_000);

		expect(readSession()).toBeNull();
	});

	it('updates the cached user flags', () => {
		saveLoginSession(loginResult());
		const updated = updateSessionUser({ ...student, must_change_password: false });

		expect(updated?.user.must_change_password).toBe(false);
		expect(readSession()?.user.must_change_password).toBe(false);
	});

	it('clears a stored session', () => {
		saveLoginSession(loginResult());
		clearSession();

		expect(readSession()).toBeNull();
	});

	it('rechecks the token against /users/me', async () => {
		saveLoginSession(loginResult());
		const fetcher: typeof fetch = () =>
			Promise.resolve(envelope({ ...student, must_change_password: false }));

		const session = await requireSession(fetcher);

		expect(session?.user.must_change_password).toBe(false);
		expect(readSession()?.user.must_change_password).toBe(false);
	});

	it('clears the session when /users/me returns 401', async () => {
		saveLoginSession(loginResult());
		const fetcher: typeof fetch = () => Promise.resolve(envelope(null, 401, 'UNAUTHORIZED'));

		await expect(requireSession(fetcher)).resolves.toBeNull();
		expect(readSession()).toBeNull();
	});

	it('keeps the session when the backend is temporarily unreachable', async () => {
		saveLoginSession(loginResult());
		const fetcher: typeof fetch = () => Promise.reject(new TypeError('offline'));

		await expect(requireSession(fetcher)).rejects.toMatchObject({ code: 'NETWORK_ERROR' });
		expect(readSession()?.token).toBe('jwt-token');
	});
});
