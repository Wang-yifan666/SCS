import type { AccountState, Role } from './auth';
import { apiRequest } from './client';

export type PersonKind = Exclude<Role, 'ADM'>;

export interface Person {
	uid: string;
	full_name: string;
	kind: Role;
	state: AccountState;
	reviewer: string | null;
	reviewed_at: string | null;
	cid: string | null;
	must_change_password: boolean;
}

export interface PeoplePage {
	items: Person[];
	total: number;
	page: number;
	page_size: number;
}

export interface Cohort {
	cid: string;
	cname: string;
	mid: string;
	advisor: string;
}

export interface PeopleFilters {
	page?: number;
	page_size?: number;
	kind?: Role | '';
	state?: AccountState | '';
	q?: string;
}

export interface CreatePersonInput {
	uid: string;
	full_name: string;
	kind: PersonKind;
	cid?: string;
}

export function listPeople(
	token: string,
	filters: PeopleFilters = {},
	fetcher: typeof fetch = fetch
): Promise<PeoplePage> {
	const params = new URLSearchParams();
	if (filters.page) params.set('page', String(filters.page));
	if (filters.page_size) params.set('page_size', String(filters.page_size));
	if (filters.kind) params.set('kind', filters.kind);
	if (filters.state) params.set('state', filters.state);
	if (filters.q) params.set('q', filters.q);

	const query = params.toString();
	return apiRequest<PeoplePage>(`/admin/people${query ? `?${query}` : ''}`, { token, fetcher });
}

export function listCohorts(token: string, fetcher: typeof fetch = fetch): Promise<Cohort[]> {
	return apiRequest<Cohort[]>('/admin/cohorts', { token, fetcher });
}

export function createPerson(
	token: string,
	input: CreatePersonInput,
	fetcher: typeof fetch = fetch
): Promise<Person> {
	const body: Record<string, string> = {
		uid: input.uid,
		full_name: input.full_name,
		kind: input.kind
	};
	if (input.kind === 'STU') body.cid = input.cid ?? '';

	return apiRequest<Person>('/admin/people', {
		method: 'POST',
		token,
		body,
		fetcher
	});
}

export function approveRegistration(
	token: string,
	uid: string,
	fetcher: typeof fetch = fetch
): Promise<Person> {
	return apiRequest<Person>(`/admin/registrations/${encodeURIComponent(uid)}/approve`, {
		method: 'POST',
		token,
		body: {},
		fetcher
	});
}

export function rejectRegistration(
	token: string,
	uid: string,
	fetcher: typeof fetch = fetch
): Promise<Person> {
	return apiRequest<Person>(`/admin/registrations/${encodeURIComponent(uid)}/reject`, {
		method: 'POST',
		token,
		body: {},
		fetcher
	});
}

export function resetPersonPassword(
	token: string,
	uid: string,
	fetcher: typeof fetch = fetch
): Promise<Person> {
	return apiRequest<Person>(`/admin/people/${encodeURIComponent(uid)}/reset-password`, {
		method: 'POST',
		token,
		fetcher
	});
}

export function disablePerson(
	token: string,
	uid: string,
	fetcher: typeof fetch = fetch
): Promise<Person> {
	return apiRequest<Person>(`/admin/people/${encodeURIComponent(uid)}/disable`, {
		method: 'POST',
		token,
		fetcher
	});
}

export function updatePerson(
	token: string,
	uid: string,
	input: { full_name?: string; cid?: string },
	fetcher: typeof fetch = fetch
): Promise<Person> {
	return apiRequest<Person>(`/admin/people/${encodeURIComponent(uid)}`, {
		method: 'PATCH',
		token,
		body: input,
		fetcher
	});
}

export interface Major {
	mid: string;
	mname: string;
}

export function listMajors(token: string, fetcher: typeof fetch = fetch): Promise<Major[]> {
	return apiRequest<Major[]>('/admin/majors', { token, fetcher });
}

export function createMajor(
	token: string,
	input: Major,
	fetcher: typeof fetch = fetch
): Promise<Major> {
	return apiRequest<Major>('/admin/majors', { method: 'POST', token, body: input, fetcher });
}

export function updateMajor(
	token: string,
	mid: string,
	mname: string,
	fetcher: typeof fetch = fetch
): Promise<Major> {
	return apiRequest<Major>(`/admin/majors/${encodeURIComponent(mid)}`, {
		method: 'PATCH',
		token,
		body: { mname },
		fetcher
	});
}

export function deleteMajor(
	token: string,
	mid: string,
	fetcher: typeof fetch = fetch
): Promise<Major> {
	return apiRequest<Major>(`/admin/majors/${encodeURIComponent(mid)}`, {
		method: 'DELETE',
		token,
		fetcher
	});
}

export interface CreateCohortInput {
	cid: string;
	cname: string;
	mid: string;
	advisor: string;
}

export function createCohort(
	token: string,
	input: CreateCohortInput,
	fetcher: typeof fetch = fetch
): Promise<Cohort> {
	return apiRequest<Cohort>('/admin/cohorts', { method: 'POST', token, body: input, fetcher });
}

export function updateCohort(
	token: string,
	cid: string,
	input: { cname?: string; mid?: string; advisor?: string },
	fetcher: typeof fetch = fetch
): Promise<Cohort> {
	return apiRequest<Cohort>(`/admin/cohorts/${encodeURIComponent(cid)}`, {
		method: 'PATCH',
		token,
		body: input,
		fetcher
	});
}

export function deleteCohort(
	token: string,
	cid: string,
	fetcher: typeof fetch = fetch
): Promise<Cohort> {
	return apiRequest<Cohort>(`/admin/cohorts/${encodeURIComponent(cid)}`, {
		method: 'DELETE',
		token,
		fetcher
	});
}

export interface Term {
	tid: string;
	starts: string;
	ends: string;
	opens: string;
	closes: string;
}

export type CreateTermInput = Term;

export function listTerms(token: string, fetcher: typeof fetch = fetch): Promise<Term[]> {
	return apiRequest<Term[]>('/admin/terms', { token, fetcher });
}

export function createTerm(
	token: string,
	input: CreateTermInput,
	fetcher: typeof fetch = fetch
): Promise<Term> {
	return apiRequest<Term>('/admin/terms', { method: 'POST', token, body: input, fetcher });
}

export function updateTerm(
	token: string,
	tid: string,
	input: Partial<Omit<Term, 'tid'>>,
	fetcher: typeof fetch = fetch
): Promise<Term> {
	return apiRequest<Term>(`/admin/terms/${encodeURIComponent(tid)}`, {
		method: 'PATCH',
		token,
		body: input,
		fetcher
	});
}

export function deleteTerm(
	token: string,
	tid: string,
	fetcher: typeof fetch = fetch
): Promise<Term> {
	return apiRequest<Term>(`/admin/terms/${encodeURIComponent(tid)}`, {
		method: 'DELETE',
		token,
		fetcher
	});
}

export interface Room {
	rid: string;
	seats: number;
}

export function listRooms(token: string, fetcher: typeof fetch = fetch): Promise<Room[]> {
	return apiRequest<Room[]>('/admin/rooms', { token, fetcher });
}

export function createRoom(
	token: string,
	input: Room,
	fetcher: typeof fetch = fetch
): Promise<Room> {
	return apiRequest<Room>('/admin/rooms', { method: 'POST', token, body: input, fetcher });
}

export function updateRoom(
	token: string,
	rid: string,
	seats: number,
	fetcher: typeof fetch = fetch
): Promise<Room> {
	return apiRequest<Room>(`/admin/rooms/${encodeURIComponent(rid)}`, {
		method: 'PATCH',
		token,
		body: { seats },
		fetcher
	});
}

export function deleteRoom(
	token: string,
	rid: string,
	fetcher: typeof fetch = fetch
): Promise<Room> {
	return apiRequest<Room>(`/admin/rooms/${encodeURIComponent(rid)}`, {
		method: 'DELETE',
		token,
		fetcher
	});
}

export interface Course {
	code: string;
	title: string;
	credits: number;
}

export function listCourses(token: string, fetcher: typeof fetch = fetch): Promise<Course[]> {
	return apiRequest<Course[]>('/admin/courses', { token, fetcher });
}

export function createCourse(
	token: string,
	input: Course,
	fetcher: typeof fetch = fetch
): Promise<Course> {
	return apiRequest<Course>('/admin/courses', { method: 'POST', token, body: input, fetcher });
}

export function updateCourse(
	token: string,
	code: string,
	input: { title?: string; credits?: number },
	fetcher: typeof fetch = fetch
): Promise<Course> {
	return apiRequest<Course>(`/admin/courses/${encodeURIComponent(code)}`, {
		method: 'PATCH',
		token,
		body: input,
		fetcher
	});
}

export function deleteCourse(
	token: string,
	code: string,
	fetcher: typeof fetch = fetch
): Promise<Course> {
	return apiRequest<Course>(`/admin/courses/${encodeURIComponent(code)}`, {
		method: 'DELETE',
		token,
		fetcher
	});
}

export interface Offering {
	oid: number;
	code: string;
	tid: string;
	section_no: number;
	teacher: string;
	capacity: number;
	deadline: string;
}

export type CreateOfferingInput = Offering;

export function listOfferings(token: string, fetcher: typeof fetch = fetch): Promise<Offering[]> {
	return apiRequest<Offering[]>('/admin/offerings', { token, fetcher });
}

export function createOffering(
	token: string,
	input: CreateOfferingInput,
	fetcher: typeof fetch = fetch
): Promise<Offering> {
	return apiRequest<Offering>('/admin/offerings', { method: 'POST', token, body: input, fetcher });
}

export function updateOffering(
	token: string,
	oid: number,
	input: Partial<Omit<Offering, 'oid'>>,
	fetcher: typeof fetch = fetch
): Promise<Offering> {
	return apiRequest<Offering>(`/admin/offerings/${oid}`, {
		method: 'PATCH',
		token,
		body: input,
		fetcher
	});
}

export function deleteOffering(
	token: string,
	oid: number,
	fetcher: typeof fetch = fetch
): Promise<Offering> {
	return apiRequest<Offering>(`/admin/offerings/${oid}`, {
		method: 'DELETE',
		token,
		fetcher
	});
}

export interface Slot {
	oid: number;
	lesson_day: string;
	period_no: number;
	rid: string;
}

export function listSlots(
	token: string,
	oid: number,
	fetcher: typeof fetch = fetch
): Promise<Slot[]> {
	return apiRequest<Slot[]>(`/admin/offerings/${oid}/slots`, { token, fetcher });
}

export function createSlot(
	token: string,
	oid: number,
	input: { lesson_day: string; period_no: number; rid: string },
	fetcher: typeof fetch = fetch
): Promise<Slot> {
	return apiRequest<Slot>(`/admin/offerings/${oid}/slots`, {
		method: 'POST',
		token,
		body: input,
		fetcher
	});
}

export function deleteSlot(
	token: string,
	oid: number,
	lessonDay: string,
	periodNo: number,
	fetcher: typeof fetch = fetch
): Promise<Slot> {
	return apiRequest<Slot>(
		`/admin/offerings/${oid}/slots/${encodeURIComponent(lessonDay)}/${periodNo}`,
		{ method: 'DELETE', token, fetcher }
	);
}

export interface Prereq {
	code: string;
	required_code: string;
}

export function listPrereqs(token: string, fetcher: typeof fetch = fetch): Promise<Prereq[]> {
	return apiRequest<Prereq[]>('/admin/prereqs', { token, fetcher });
}

export function createPrereq(
	token: string,
	input: Prereq,
	fetcher: typeof fetch = fetch
): Promise<Prereq> {
	return apiRequest<Prereq>('/admin/prereqs', { method: 'POST', token, body: input, fetcher });
}

export function deletePrereq(
	token: string,
	prereq: Prereq,
	fetcher: typeof fetch = fetch
): Promise<Prereq> {
	return apiRequest<Prereq>(
		`/admin/prereqs/${encodeURIComponent(prereq.code)}/${encodeURIComponent(prereq.required_code)}`,
		{ method: 'DELETE', token, fetcher }
	);
}

export type ResourceType = 'STU' | 'TEA' | 'ADV' | 'COURSE';

export interface Right {
	admin_id: string;
	resource_type: ResourceType;
	can_add: boolean;
	can_edit: boolean;
	can_del: boolean;
}

export function listRights(token: string, fetcher: typeof fetch = fetch): Promise<Right[]> {
	return apiRequest<Right[]>('/admin/rights', { token, fetcher });
}

export function setRight(
	token: string,
	adminId: string,
	resource: ResourceType,
	input: { can_add: boolean; can_edit: boolean; can_del: boolean },
	fetcher: typeof fetch = fetch
): Promise<Right> {
	return apiRequest<Right>(`/admin/rights/${encodeURIComponent(adminId)}/${resource}`, {
		method: 'PUT',
		token,
		body: input,
		fetcher
	});
}

export interface GradeChange {
	log_id: number;
	sid: string;
	oid: number;
	tid: string;
	editor: string;
	changed_at: string;
	old_score: number;
	new_score: number;
	reason: string;
}

export interface ChoiceReportRow {
	sid: string;
	full_name: string;
	cid: string;
	tid: string;
	oid: number;
	code: string;
	title: string;
	chosen_at: string;
}

export interface SaturationReportRow {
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

export interface WorkloadReportRow {
	tid: string;
	teacher: string;
	teacher_name: string;
	courses: number;
	sections: number;
	periods: number;
}

export interface RoomUsageReportRow {
	tid: string;
	rid: string;
	periods: number;
}

export interface RatingReportRow {
	tid: string;
	oid: number;
	code: string;
	votes: number;
	mean_stars: number | null;
}

export function listGradeChanges(
	token: string,
	filters: { sid?: string; oid?: number } = {},
	fetcher: typeof fetch = fetch
): Promise<GradeChange[]> {
	const params = new URLSearchParams();
	if (filters.sid) params.set('sid', filters.sid);
	if (filters.oid) params.set('oid', String(filters.oid));
	const query = params.toString();
	return apiRequest<GradeChange[]>(`/admin/grade-changes${query ? `?${query}` : ''}`, {
		token,
		fetcher
	});
}

export function listChoices(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<ChoiceReportRow[]> {
	return apiRequest<ChoiceReportRow[]>('/admin/reports/choices', { token, fetcher });
}

export function listSaturation(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<SaturationReportRow[]> {
	return apiRequest<SaturationReportRow[]>('/admin/reports/saturation', { token, fetcher });
}

export function listWorkload(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<WorkloadReportRow[]> {
	return apiRequest<WorkloadReportRow[]>('/admin/reports/teacher-workload', { token, fetcher });
}

export function listRoomUsage(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<RoomUsageReportRow[]> {
	return apiRequest<RoomUsageReportRow[]>('/admin/reports/room-usage', { token, fetcher });
}

export function listRatingReport(
	token: string,
	fetcher: typeof fetch = fetch
): Promise<RatingReportRow[]> {
	return apiRequest<RatingReportRow[]>('/admin/reports/ratings', { token, fetcher });
}
