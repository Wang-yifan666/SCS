import { apiRequest } from './client';

export interface CurrentTerm {
	tid: string;
	starts: string;
	ends: string;
	opens: string;
	closes: string;
}

export interface StudentOverview {
	uid: string;
	full_name: string;
	major: string;
	cohort: string;
	cohort_name: string;
	advisor: string | null;
	advisor_name: string | null;
	current_term: CurrentTerm | null;
}

export interface StudentEnrollment {
	tid: string;
	oid: number;
	code: string;
	title: string;
	credits: number;
	teacher_name: string;
	chosen_at: string;
	score: number | null;
	stars: number | null;
}

export interface StudentScheduleEntry {
	tid: string;
	oid: number;
	code: string;
	title: string;
	teacher_name: string;
	lesson_day: string;
	period_no: number;
	rid: string;
}

export interface AvailableOffering {
	tid: string;
	oid: number;
	code: string;
	title: string;
	credits: number;
	section_no: number;
	teacher: string;
	teacher_name: string;
	capacity: number;
	taken: number;
	free_seats: number;
	fill_pct: number;
	deadline: string;
}

export interface StudentEvaluation {
	oid: number;
	stars: number;
	remark: string | null;
}

export interface StudentContact {
	phone: string | null;
	email: string | null;
}

export interface EvaluationInput {
	oid: number;
	stars: number;
	remark?: string;
}

export interface ContactUpdate {
	phone?: string;
	email?: string;
}

export function getStudentOverview(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<StudentOverview> {
	return apiRequest<StudentOverview>('/student/overview', { token, fetcher });
}

export function getStudentEnrollments(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<StudentEnrollment[]> {
	return apiRequest<StudentEnrollment[]>('/student/enrollments', { token, fetcher });
}

export function getStudentSchedule(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<StudentScheduleEntry[]> {
	return apiRequest<StudentScheduleEntry[]>('/student/schedule', { token, fetcher });
}

export function getAvailableOfferings(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<AvailableOffering[]> {
	return apiRequest<AvailableOffering[]>('/student/offerings/available', { token, fetcher });
}

export function enrollCourse(
	token: string,
	oid: number,
	fetcher: typeof fetch = fetch
): Promise<StudentEnrollment> {
	return apiRequest<StudentEnrollment>('/student/enrollments', {
		method: 'POST',
		token,
		body: { oid },
		fetcher
	});
}

export function dropCourse(
	token: string,
	oid: number,
	fetcher: typeof fetch = fetch
): Promise<StudentEnrollment> {
	return apiRequest<StudentEnrollment>(`/student/enrollments/${oid}`, {
		method: 'DELETE',
		token,
		fetcher
	});
}

export function createEvaluation(
	token: string,
	input: EvaluationInput,
	fetcher: typeof fetch = fetch
): Promise<StudentEvaluation> {
	return apiRequest<StudentEvaluation>('/student/evaluations', {
		method: 'POST',
		token,
		body: input,
		fetcher
	});
}

export function updateContact(
	token: string,
	input: ContactUpdate,
	fetcher: typeof fetch = fetch
): Promise<StudentContact> {
	return apiRequest<StudentContact>('/student/contact', {
		method: 'PATCH',
		token,
		body: input,
		fetcher
	});
}
