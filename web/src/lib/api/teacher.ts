import { apiRequest } from './client';

export interface TeacherOffering {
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
	is_current: boolean;
}

export interface TeacherRosterEntry {
	tid: string;
	oid: number;
	title: string;
	sid: string;
	full_name: string;
	cid: string;
	score: number | null;
}

export interface TeacherGradeStats {
	tid: string;
	oid: number;
	title: string;
	graded: number;
	mean_score: number | null;
	highest: number | null;
	lowest: number | null;
	pass_pct: number | null;
	b90: number;
	b80: number;
	b70: number;
	b60: number;
	fail_n: number;
}

export interface TeacherRatingSummary {
	tid: string;
	oid: number;
	code: string;
	votes: number;
	mean_stars: number | null;
}

export function listTeacherOfferings(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<TeacherOffering[]> {
	return apiRequest<TeacherOffering[]>('/teacher/offerings', { token, fetcher });
}

export function getTeacherRoster(
	token: string,
	oid: number,
	fetcher: typeof fetch = fetch
): Promise<TeacherRosterEntry[]> {
	return apiRequest<TeacherRosterEntry[]>(`/teacher/offerings/${oid}/roster`, { token, fetcher });
}

export function getTeacherStats(
	token: string,
	oid: number,
	fetcher: typeof fetch = fetch
): Promise<TeacherGradeStats> {
	return apiRequest<TeacherGradeStats>(`/teacher/offerings/${oid}/stats`, { token, fetcher });
}

export function getTeacherRatings(
	token: string,
	oid: number,
	fetcher: typeof fetch = fetch
): Promise<TeacherRatingSummary> {
	return apiRequest<TeacherRatingSummary>(`/teacher/offerings/${oid}/ratings`, { token, fetcher });
}

export function updateTeacherGrade(
	token: string,
	oid: number,
	sid: string,
	input: { score: number; reason?: string },
	fetcher: typeof fetch = fetch
): Promise<TeacherRosterEntry> {
	return apiRequest<TeacherRosterEntry>(
		`/teacher/offerings/${oid}/grades/${encodeURIComponent(sid)}`,
		{
			method: 'PATCH',
			token,
			body: input,
			fetcher
		}
	);
}
