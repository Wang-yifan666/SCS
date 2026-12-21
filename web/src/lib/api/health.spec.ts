import { describe, expect, it } from 'vitest';
import { getHealth } from './health';

describe('getHealth', () => {
	it('returns the backend health payload', async () => {
		const fetcher = () =>
			Promise.resolve(
				new Response(JSON.stringify({ status: 'ok', service: 'scs-backend', version: '0.1.0' }), {
					status: 200,
					headers: { 'content-type': 'application/json' }
				})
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
});
