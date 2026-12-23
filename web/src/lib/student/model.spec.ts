import { describe, expect, it } from 'vitest';
import type { StudentEnrollment } from '../api/student';
import {
	canDropCourse,
	EMAIL_ERROR,
	formatDateTime,
	groupEnrollmentsByTerm,
	PHONE_ERROR,
	validateContact
} from './model';

function course(overrides: Partial<StudentEnrollment> = {}): StudentEnrollment {
	return {
		tid: 'S2',
		oid: 101,
		code: 'DB',
		title: '数据库原理',
		credits: 3,
		teacher_name: '周文',
		chosen_at: '2026-12-24T03:00:00',
		score: null,
		stars: null,
		...overrides
	};
}

describe('canDropCourse', () => {
	it('allows dropping only ungraded and unevaluated courses', () => {
		expect(canDropCourse(course())).toBe(true);
		expect(canDropCourse(course({ score: 96 }))).toBe(false);
		expect(canDropCourse(course({ stars: 5 }))).toBe(false);
		expect(canDropCourse(course({ score: 96, stars: 5 }))).toBe(false);
	});
});

describe('groupEnrollmentsByTerm', () => {
	it('puts the current term first and sorts other terms', () => {
		const groups = groupEnrollmentsByTerm(
			[
				course({ tid: 'S1', oid: 201, title: '程序设计' }),
				course({ tid: 'S2', oid: 101 }),
				course({ tid: 'S0', oid: 100, title: '入学教育' })
			],
			'S2'
		);

		expect(groups.map((group) => group.tid)).toEqual(['S2', 'S0', 'S1']);
		expect(groups[0].current).toBe(true);
		expect(groups[0].courses.map((item) => item.title)).toEqual(['数据库原理']);
		expect(groups[1].current).toBe(false);
	});

	it('works when there is no current term or no enrollment', () => {
		expect(groupEnrollmentsByTerm([], 'S2')).toEqual([]);
		expect(groupEnrollmentsByTerm([course({ tid: 'S1' })], null)[0].current).toBe(false);
	});
});

describe('formatDateTime', () => {
	it('formats backend datetimes and keeps unexpected values', () => {
		expect(formatDateTime('2027-04-02T12:00:00')).toBe('2027-04-02 12:00');
		expect(formatDateTime('未设置')).toBe('未设置');
	});
});

describe('validateContact', () => {
	it('accepts valid phone and email values and trims them', () => {
		expect(validateContact('  +8613800000000  ', '  student@example.org ')).toEqual({
			phone: '+8613800000000',
			email: 'student@example.org',
			errors: {}
		});
		expect(validateContact('', '').errors).toEqual({});
	});

	it('rejects malformed phone values', () => {
		expect(validateContact('123', '').errors.phone).toBe(PHONE_ERROR);
		expect(validateContact('+', '').errors.phone).toBe(PHONE_ERROR);
		expect(validateContact('+86 13800000000', '').errors.phone).toBe(PHONE_ERROR);
		expect(validateContact('+8613800000000', '').errors).toEqual({});
	});

	it('rejects malformed email values', () => {
		expect(validateContact('', 'bad@').errors.email).toBe(EMAIL_ERROR);
		expect(validateContact('', 'a@b').errors.email).toBe(EMAIL_ERROR);
		expect(validateContact('', '.a@example.org').errors.email).toBe(EMAIL_ERROR);
		expect(validateContact('', 'a..b@example.org').errors.email).toBe(EMAIL_ERROR);
		expect(validateContact('', 'a@-example.org').errors.email).toBe(EMAIL_ERROR);
		expect(validateContact('', `${'a'.repeat(65)}@example.org`).errors.email).toBe(EMAIL_ERROR);
		expect(validateContact('', 'a@example.org').errors).toEqual({});
	});

	it('reports both fields when both are invalid', () => {
		const result = validateContact('abc', 'bad@');
		expect(result.errors).toEqual({ phone: PHONE_ERROR, email: EMAIL_ERROR });
	});
});
