import type { Person } from '../api/admin';
import type { AccountState, LoginResult, Profile, Role } from '../api/auth';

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
