import { describe, expect, it } from 'vitest';
import { ApiError, apiRequest } from './client';

type Captured = { input: RequestInfo | URL; init?: RequestInit };

function fetcher(
	respond: (input: RequestInfo | URL, init?: RequestInit) => Promise<Response>,
	captured?: Captured[]
): typeof fetch {
	return (input, init) => {
		captured?.push({ input, init });
		return respond(input, init);
	};
}

function jsonResponse(body: unknown, status = 200): Response {
	return new Response(JSON.stringify(body), {
		status,
		headers: { 'content-type': 'application/json' }
	});
}

describe('apiRequest', () => {
	it('unwraps the success envelope and sends the bearer token', async () => {
		const captured: Captured[] = [];
		const request = fetcher(
			() => Promise.resolve(jsonResponse({ code: 'OK', message: 'Success', data: { uid: 'A01' } })),
			captured
		);

		const data = await apiRequest<{ uid: string }>('/users/me', {
			token: 'token-1',
			fetcher: request
		});

		expect(data).toEqual({ uid: 'A01' });
		expect(captured[0].init?.headers).toMatchObject({ Authorization: 'Bearer token-1' });
	});

	it('passes method, headers, and body to fetch', async () => {
		const captured: Captured[] = [];
		const request = fetcher(
			() => Promise.resolve(jsonResponse({ code: 'OK', message: 'Success', data: null })),
			captured
		);

		await apiRequest('/admin/people', {
			method: 'POST',
			body: { uid: 'T01', full_name: '测试教师', kind: 'TEA' },
			token: 'token-1',
			fetcher: request
		});

		expect(captured).toHaveLength(1);
		expect(captured[0].input).toBe('/api/v1/admin/people');
		expect(captured[0].init?.method).toBe('POST');
		expect(captured[0].init?.headers).toMatchObject({
			Accept: 'application/json',
			'Content-Type': 'application/json',
			Authorization: 'Bearer token-1'
		});
		const body = captured[0].init?.body;
		expect(JSON.parse(typeof body === 'string' ? body : '')).toEqual({
			uid: 'T01',
			full_name: '测试教师',
			kind: 'TEA'
		});
	});

	it('throws an ApiError carrying the business code and message', async () => {
		const request = fetcher(() =>
			Promise.resolve(
				jsonResponse(
					{ code: 'PASSWORD_CHANGE_REQUIRED', message: '请先修改初始密码', data: null },
					403
				)
			)
		);

		await expect(
			apiRequest('/admin/people', { token: 't', fetcher: request })
		).rejects.toMatchObject({
			name: 'ApiError',
			status: 403,
			code: 'PASSWORD_CHANGE_REQUIRED',
			message: '请先修改初始密码'
		});
	});

	it('turns network failures into a readable error', async () => {
		const request = fetcher(() => Promise.reject(new TypeError('fetch failed')));

		await expect(apiRequest('/users/me', { fetcher: request })).rejects.toMatchObject({
			status: 0,
			code: 'NETWORK_ERROR'
		});
	});

	it('handles a non-envelope HTTP failure', async () => {
		const request = fetcher(() => Promise.resolve(new Response(null, { status: 502 })));

		await expect(apiRequest('/users/me', { fetcher: request })).rejects.toBeInstanceOf(ApiError);
	});
});
