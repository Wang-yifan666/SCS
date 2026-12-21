import { describe, expect, it } from 'vitest';
import { getHealth } from './health';

describe('getHealth', () => {
	it('returns the health payload from the API envelope', async () => {
		const fetcher = () =>
			Promise.resolve(
				new Response(
					JSON.stringify({
						code: 'OK',
						message: 'Success',
						data: { status: 'ok', service: 'scs-backend', version: '0.1.0' }
					}),
					{ status: 200, headers: { 'content-type': 'application/json' } }
				)
			);

		await expect(getHealth(fetcher)).resolves.toEqual({
			status: 'ok',
			service: 'scs-backend',
			version: '0.1.0'
		});
	});

	it('throws when the backend is unavailable', async () => {
		const fetcher = () => Promise.resolve(new Response(null, { status: 503 }));

		await expect(getHealth(fetcher)).rejects.toThrow('HTTP 503');
	});

	it('throws when the API returns an error envelope', async () => {
		const fetcher = () =>
			Promise.resolve(
				new Response(
					JSON.stringify({
						code: 'DATABASE_UNAVAILABLE',
						message: '数据库暂时不可用',
						data: null
					}),
					{ status: 200, headers: { 'content-type': 'application/json' } }
				)
			);

		await expect(getHealth(fetcher)).rejects.toThrow('数据库暂时不可用');
	});
});
