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
