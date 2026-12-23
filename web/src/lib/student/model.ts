import type { StudentEnrollment } from '../api/student';

export interface TermGroup {
	tid: string;
	current: boolean;
	courses: StudentEnrollment[];
}

export interface ContactValidation {
	phone: string;
	email: string;
	errors: {
		phone?: string;
		email?: string;
	};
}

export const PHONE_ERROR = '手机号需为 7–15 位数字，可带一个前导 +。';
export const EMAIL_ERROR = '请输入有效的邮箱地址（最长 100 个字符）。';

export function canDropCourse(course: StudentEnrollment): boolean {
	return course.score === null && course.stars === null;
}

export function groupEnrollmentsByTerm(
	enrollments: StudentEnrollment[],
	currentTid: string | null
): TermGroup[] {
	const groups = new Map<string, StudentEnrollment[]>();
	for (const course of enrollments) {
		const list = groups.get(course.tid) ?? [];
		list.push(course);
		groups.set(course.tid, list);
	}

	const ordered = [
		...[...groups.keys()].filter((tid) => tid === currentTid),
		...[...groups.keys()].filter((tid) => tid !== currentTid).sort((a, b) => a.localeCompare(b))
	];

	return ordered.map((tid) => ({
		tid,
		current: tid === currentTid,
		courses: groups.get(tid) ?? []
	}));
}

export function formatDateTime(value: string): string {
	const match = /^(\d{4}-\d{2}-\d{2})T(\d{2}:\d{2})/.exec(value);
	return match ? `${match[1]} ${match[2]}` : value;
}

export function validateContact(phoneInput: string, emailInput: string): ContactValidation {
	const phone = phoneInput.trim();
	const email = emailInput.trim();
	const errors: ContactValidation['errors'] = {};

	if (phone !== '') {
		const digits = phone.startsWith('+') ? phone.slice(1) : phone;
		if (!/^\d{7,15}$/.test(digits)) errors.phone = PHONE_ERROR;
	}

	if (email !== '' && !isValidEmail(email)) errors.email = EMAIL_ERROR;

	return { phone, email, errors };
}

function isValidEmail(value: string): boolean {
	if (value.length > 100) return false;

	const parts = value.split('@');
	if (parts.length !== 2) return false;
	const [user, host] = parts;

	if (user.length < 1 || user.length > 64) return false;
	if (user.startsWith('.') || user.endsWith('.') || user.includes('..')) return false;
	if (!/^[A-Za-z0-9._%+-]+$/.test(user)) return false;
	if (!host.includes('.')) return false;

	return host
		.split('.')
		.every(
			(part) =>
				part.length >= 1 &&
				part.length <= 63 &&
				/^[A-Za-z0-9-]+$/.test(part) &&
				!part.startsWith('-') &&
				!part.endsWith('-')
		);
}
