import type { Page } from '@playwright/test';
import type { Person } from '../api/admin';
import type { AccountState, LoginResult, Profile, Role } from '../api/auth';
import type {
	CurrentTerm,
	StudentEnrollment,
	StudentOverview,
	StudentScheduleEntry
} from '../api/student';
import { SESSION_KEY } from '../auth/session';

export interface JsonReply {
	status: number;
	contentType: string;
	body: string;
}

export function envelope(data: unknown, code = 'OK', message = 'Success'): unknown {
	return { code, message, data };
}

export function jsonReply(
	data: unknown,
	options: { status?: number; code?: string; message?: string } = {}
): JsonReply {
	const { status = 200, code = 'OK', message = 'Success' } = options;
	return {
		status,
		contentType: 'application/json',
		body: JSON.stringify(envelope(data, code, message))
	};
}

export function profile(overrides: Partial<Profile> = {}): Profile {
	return {
		uid: '2501',
		full_name: '方晴',
		kind: 'STU',
		state: 'ACTIVE',
		phone: null,
		email: null,
		must_change_password: false,
		...overrides
	};
}

export function session(user: Profile = profile()): LoginResult {
	return {
		access_token: 'e2e-token',
		token_type: 'Bearer',
		expires_in: 900,
		user
	};
}

export function person(
	uid: string,
	overrides: Partial<{
		full_name: string;
		kind: Role;
		state: AccountState;
		must_change_password: boolean;
	}> = {}
): Person {
	return {
		uid,
		full_name: overrides.full_name ?? `测试人员 ${uid}`,
		kind: overrides.kind ?? 'TEA',
		state: overrides.state ?? 'PENDING',
		reviewer: null,
		reviewed_at: null,
		cid: null,
		must_change_password: overrides.must_change_password ?? true
	};
}

function pad(value: number): string {
	return String(value).padStart(2, '0');
}

function dateKey(date: Date): string {
	return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

function addDays(date: Date, days: number): Date {
	const copy = new Date(date);
	copy.setDate(copy.getDate() + days);
	return copy;
}

function currentWeekDate(offset: number): string {
	const now = new Date();
	const monday = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 12);
	monday.setDate(monday.getDate() - ((monday.getDay() + 6) % 7));
	return dateKey(addDays(monday, offset));
}

export function currentTerm(): CurrentTerm {
	const now = new Date();
	const starts = dateKey(addDays(now, -30));
	const ends = dateKey(addDays(now, 60));
	return {
		tid: 'S2',
		starts,
		ends,
		opens: `${starts}T00:00:00`,
		closes: `${ends}T23:59:59`
	};
}

export function studentOverview(overrides: Partial<StudentOverview> = {}): StudentOverview {
	return {
		uid: '2501',
		full_name: '方晴',
		major: '计算机科学与技术',
		cohort: 'C1',
		cohort_name: '计算机一班',
		advisor: 'F01',
		advisor_name: '薛凯',
		current_term: currentTerm(),
		...overrides
	};
}

export function studentEnrollments(term = currentTerm()): StudentEnrollment[] {
	return [
		{
			tid: term.tid,
			oid: 101,
			code: 'DB',
			title: '数据库原理',
			credits: 3,
			teacher_name: '周文',
			chosen_at: `${term.starts}T00:00:00`,
			score: 96,
			stars: 5
		},
		{
			tid: term.tid,
			oid: 102,
			code: 'DS',
			title: '数据结构',
			credits: 4,
			teacher_name: '林慧',
			chosen_at: `${term.starts}T00:00:00`,
			score: 94,
			stars: null
		}
	];
}

export function studentSchedule(term = currentTerm()): StudentScheduleEntry[] {
	const lessonDay = currentWeekDate(3);
	return [
		{
			tid: term.tid,
			oid: 101,
			code: 'DB',
			title: '数据库原理',
			teacher_name: '周文',
			lesson_day: lessonDay,
			period_no: 1,
			rid: 'A101'
		},
		{
			tid: term.tid,
			oid: 101,
			code: 'DB',
			title: '数据库原理',
			teacher_name: '周文',
			lesson_day: lessonDay,
			period_no: 2,
			rid: 'A101'
		},
		{
			tid: term.tid,
			oid: 102,
			code: 'DS',
			title: '数据结构',
			teacher_name: '林慧',
			lesson_day: lessonDay,
			period_no: 3,
			rid: 'A102'
		}
	];
}

export async function mockStudentDashboard(page: Page): Promise<void> {
	const term = currentTerm();
	await page.route('**/api/v1/student/overview', (route) =>
		route.fulfill(jsonReply(studentOverview({ current_term: term })))
	);
	await page.route('**/api/v1/student/enrollments', (route) =>
		route.fulfill(jsonReply(studentEnrollments(term)))
	);
	await page.route('**/api/v1/student/schedule', (route) =>
		route.fulfill(jsonReply(studentSchedule(term)))
	);
}

export async function seedStudentSession(page: Page, student: Profile = profile()): Promise<void> {
	await page.addInitScript(
		({ key, user }) => {
			sessionStorage.setItem(
				key,
				JSON.stringify({ token: 'e2e-token', expiresAt: Date.now() + 900_000, user })
			);
		},
		{ key: SESSION_KEY, user: student }
	);
}

export async function mockStudentSession(page: Page, student: Profile = profile()): Promise<void> {
	await seedStudentSession(page, student);
	await page.route('**/api/v1/users/me', (route) => route.fulfill(jsonReply(student)));
}
