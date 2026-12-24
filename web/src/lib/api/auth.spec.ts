import { describe, expect, it } from 'vitest';
import { changePassword, login } from './auth';

function jsonResponse(body: unknown, status = 200): Response {
	return new Response(JSON.stringify(body), {
		status,
		headers: { 'content-type': 'application/json' }
	});
}

function requestUrl(input: RequestInfo | URL): string {
	if (typeof input === 'string') return input;
	if (input instanceof URL) return input.toString();
	return input.url;
}

function requestBody(init?: RequestInit): string {
	return typeof init?.body === 'string' ? init.body : '';
}

function requestHeader(init: RequestInit | undefined, name: string): string {
	const headers = init?.headers;
	if (!headers || headers instanceof Headers || Array.isArray(headers)) return '';
	return headers[name] ?? '';
}

describe('auth API', () => {
	it('posts credentials to /auth/login and returns the session payload', async () => {
		let capturedUrl = '';
		let capturedBody = '';
		const fetcher: typeof fetch = (input, init) => {
			capturedUrl = requestUrl(input);
			capturedBody = requestBody(init);
			return Promise.resolve(
				jsonResponse({
					code: 'OK',
					message: 'Success',
					data: {
						access_token: 'jwt-token',
						token_type: 'Bearer',
						expires_in: 900,
						user: {
							uid: 'A01',
							full_name: '管理员',
							kind: 'ADM',
							state: 'ACTIVE',
							phone: null,
							email: null,
							must_change_password: true
						}
					}
				})
			);
		};

		const result = await login('A01', 'STGU@A01', fetcher);

		expect(capturedUrl).toBe('/api/v1/auth/login');
		expect(JSON.parse(capturedBody)).toEqual({ uid: 'A01', password: 'STGU@A01' });
		expect(result.user.must_change_password).toBe(true);
		expect(result.access_token).toBe('jwt-token');
	});

	it('sends the current and new password to /auth/change-password', async () => {
		let capturedBody = '';
		let capturedAuthorization = '';
		const fetcher: typeof fetch = (_input, init) => {
			capturedBody = requestBody(init);
			capturedAuthorization = requestHeader(init, 'Authorization');
			return Promise.resolve(
				jsonResponse({
					code: 'OK',
					message: 'Success',
					data: {
						uid: 'A01',
						full_name: '管理员',
						kind: 'ADM',
						state: 'ACTIVE',
						phone: null,
						email: null,
						must_change_password: false
					}
				})
			);
		};

		const result = await changePassword('token-1', 'STGU@A01', 'Admin-pass-2026', fetcher);

		expect(capturedAuthorization).toBe('Bearer token-1');
		expect(JSON.parse(capturedBody)).toEqual({
			old_password: 'STGU@A01',
			new_password: 'Admin-pass-2026'
		});
		expect(result.must_change_password).toBe(false);
	});

	it('omits old_password for a forced first-login change', async () => {
		let capturedBody = '';
		const fetcher: typeof fetch = (_input, init) => {
			capturedBody = requestBody(init);
			return Promise.resolve(
				jsonResponse({
					code: 'OK',
					message: 'Success',
					data: {
						uid: 'A01',
						full_name: '管理员',
						kind: 'ADM',
						state: 'ACTIVE',
						phone: null,
						email: null,
						must_change_password: false
					}
				})
			);
		};

		await changePassword('token-1', null, 'Admin-pass-2026', fetcher);

		expect(JSON.parse(capturedBody)).toEqual({ new_password: 'Admin-pass-2026' });
	});
});
