import { describe, expect, it } from 'vitest';
import {
	createEvaluation,
	dropCourse,
	enrollCourse,
	getAvailableOfferings,
	updateContact
} from './student';

type Captured = { input: RequestInfo | URL; init?: RequestInit };

function fetcher(
	respond: (input: RequestInfo | URL, init?: RequestInit) => Promise<Response>,
	captured: Captured[]
): typeof fetch {
	return (input, init) => {
		captured.push({ input, init });
		return respond(input, init);
	};
}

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

function requestBody(init?: RequestInit): unknown {
	return typeof init?.body === 'string' ? JSON.parse(init.body) : null;
}

describe('student action API', () => {
	it('loads available offerings from the student endpoint', async () => {
		const captured: Captured[] = [];
		const request = fetcher(
			() => Promise.resolve(jsonResponse({ code: 'OK', message: 'Success', data: [] })),
			captured
		);

		await getAvailableOfferings('token-1', request);

		expect(requestUrl(captured[0].input)).toBe('/api/v1/student/offerings/available');
		expect(captured[0].init?.method).toBe('GET');
		expect(captured[0].init?.headers).toMatchObject({ Authorization: 'Bearer token-1' });
	});

	it('posts the offering id when enrolling', async () => {
		const captured: Captured[] = [];
		const request = fetcher(
			() =>
				Promise.resolve(
					jsonResponse({
						code: 'OK',
						message: 'Success',
						data: { oid: 103, title: '数据库实践' }
					})
				),
			captured
		);

		await enrollCourse('token-1', 103, request);

		expect(requestUrl(captured[0].input)).toBe('/api/v1/student/enrollments');
		expect(captured[0].init?.method).toBe('POST');
		expect(requestBody(captured[0].init)).toEqual({ oid: 103 });
		expect(captured[0].init?.headers).toMatchObject({ Authorization: 'Bearer token-1' });
	});

	it('deletes the enrollment path when dropping a course', async () => {
		const captured: Captured[] = [];
		const request = fetcher(
			() =>
				Promise.resolve(
					jsonResponse({
						code: 'OK',
						message: 'Success',
						data: { oid: 101, title: '数据库原理' }
					})
				),
			captured
		);

		await dropCourse('token-1', 101, request);

		expect(requestUrl(captured[0].input)).toBe('/api/v1/student/enrollments/101');
		expect(captured[0].init?.method).toBe('DELETE');
		expect(captured[0].init?.body).toBeUndefined();
	});

	it('posts stars and remark when creating an evaluation', async () => {
		const captured: Captured[] = [];
		const request = fetcher(
			() =>
				Promise.resolve(
					jsonResponse({
						code: 'OK',
						message: 'Success',
						data: { oid: 102, stars: 5, remark: '讲解清晰' }
					})
				),
			captured
		);

		await createEvaluation('token-1', { oid: 102, stars: 5, remark: '讲解清晰' }, request);

		expect(requestUrl(captured[0].input)).toBe('/api/v1/student/evaluations');
		expect(captured[0].init?.method).toBe('POST');
		expect(requestBody(captured[0].init)).toEqual({ oid: 102, stars: 5, remark: '讲解清晰' });
	});

	it('patches contact fields, including empty strings for clearing', async () => {
		const captured: Captured[] = [];
		const request = fetcher(
			() =>
				Promise.resolve(
					jsonResponse({
						code: 'OK',
						message: 'Success',
						data: { phone: null, email: null }
					})
				),
			captured
		);

		await updateContact('token-1', { phone: '', email: '' }, request);

		expect(requestUrl(captured[0].input)).toBe('/api/v1/student/contact');
		expect(captured[0].init?.method).toBe('PATCH');
		expect(requestBody(captured[0].init)).toEqual({ phone: '', email: '' });
	});
});
