import { apiRequest } from './client';

export interface CounselorClass {
	cid: string;
	cname: string;
	students: number;
}

export interface CounselorCurrentTerm {
	tid: string;
	starts: string;
	ends: string;
	opens: string;
	closes: string;
}

export interface CounselorStudent {
	cid: string;
	cname: string;
	sid: string;
	full_name: string;
}

export interface CounselorStudentGrade {
	cid: string;
	cname: string;
	sid: string;
	full_name: string;
	tid: string;
	oid: number;
	code: string;
	title: string;
	score: number | null;
	result_flag: string;
}

export interface CounselorClassStat {
	cid: string;
	tid: string;
	graded: number;
	mean_score: number | null;
	pass_pct: number | null;
}

export interface CounselorTermStat {
	cid: string;
	tid: string;
	sid: string;
	full_name: string;
	selected_n: number;
	graded: number;
	mean_score: number | null;
	fail_n: number;
}

export interface CounselorTopCourse {
	cid: string;
	tid: string;
	code: string;
	title: string;
	fail_students: number;
	pos: number;
}

export interface CounselorRankedStudent {
	cid: string;
	tid: string;
	sid: string;
	full_name: string;
	mean_score: number | null;
	fail_n: number;
	pos: number;
}

function classPath(cid: string): string {
	return `/counselor/classes/${encodeURIComponent(cid)}`;
}

export function listCounselorClasses(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<CounselorClass[]> {
	return apiRequest<CounselorClass[]>('/counselor/classes', { token, fetcher });
}

export function getCounselorCurrentTerm(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<CounselorCurrentTerm | null> {
	return apiRequest<CounselorCurrentTerm | null>('/counselor/current-term', { token, fetcher });
}

export function listCounselorStudents(
	token: string,
	cid: string,
	fetcher: typeof fetch = fetch
): Promise<CounselorStudent[]> {
	return apiRequest<CounselorStudent[]>(`${classPath(cid)}/students`, { token, fetcher });
}

export function getCounselorStudentGrades(
	token: string,
	sid: string,
	fetcher: typeof fetch = fetch
): Promise<CounselorStudentGrade[]> {
	return apiRequest<CounselorStudentGrade[]>(
		`/counselor/students/${encodeURIComponent(sid)}/grades`,
		{ token, fetcher }
	);
}

export function getCounselorClassStats(
	token: string,
	cid: string,
	fetcher: typeof fetch = fetch
): Promise<CounselorClassStat[]> {
	return apiRequest<CounselorClassStat[]>(`${classPath(cid)}/stats`, { token, fetcher });
}

export function getCounselorTermStats(
	token: string,
	cid: string,
	fetcher: typeof fetch = fetch
): Promise<CounselorTermStat[]> {
	return apiRequest<CounselorTermStat[]>(`${classPath(cid)}/term-stats`, { token, fetcher });
}

export function getCounselorWarnings(
	token: string,
	cid: string,
	fetcher: typeof fetch = fetch
): Promise<CounselorTermStat[]> {
	return apiRequest<CounselorTermStat[]>(`${classPath(cid)}/warnings`, { token, fetcher });
}

export function getCounselorFocus(
	token: string,
	cid: string,
	fetcher: typeof fetch = fetch
): Promise<CounselorTermStat[]> {
	return apiRequest<CounselorTermStat[]>(`${classPath(cid)}/focus`, { token, fetcher });
}

export function getCounselorTopCourses(
	token: string,
	cid: string,
	fetcher: typeof fetch = fetch
): Promise<CounselorTopCourse[]> {
	return apiRequest<CounselorTopCourse[]>(`${classPath(cid)}/top-courses`, { token, fetcher });
}

export function getCounselorRanking(
	token: string,
	cid: string,
	fetcher: typeof fetch = fetch
): Promise<CounselorRankedStudent[]> {
	return apiRequest<CounselorRankedStudent[]>(`${classPath(cid)}/ranking`, { token, fetcher });
}

export function getCounselorScholars(
	token: string,
	cid: string,
	fetcher: typeof fetch = fetch
): Promise<CounselorRankedStudent[]> {
	return apiRequest<CounselorRankedStudent[]>(`${classPath(cid)}/scholars`, { token, fetcher });
}
