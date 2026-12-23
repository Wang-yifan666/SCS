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
