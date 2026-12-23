import { apiRequest } from './client';

export type Role = 'STU' | 'TEA' | 'ADV' | 'ADM';

export type AccountState = 'PENDING' | 'ACTIVE' | 'REJECTED' | 'DISABLED';

export interface Profile {
	uid: string;
	full_name: string;
	kind: Role;
	state: AccountState;
	phone: string | null;
	email: string | null;
	must_change_password: boolean;
}

export interface LoginResult {
	access_token: string;
	token_type: string;
	expires_in: number;
	user: Profile;
}

export function login(
	uid: string,
	password: string,
	fetcher: typeof fetch = fetch
): Promise<LoginResult> {
	return apiRequest<LoginResult>('/auth/login', {
		method: 'POST',
		body: { uid, password },
		fetcher
	});
}

export function getMe(token: string, fetcher: typeof fetch = fetch): Promise<Profile> {
	return apiRequest<Profile>('/users/me', { token, fetcher });
}

export function changePassword(
	token: string,
	oldPassword: string | null,
	newPassword: string,
	fetcher: typeof fetch = fetch
): Promise<Profile> {
	return apiRequest<Profile>('/auth/change-password', {
		method: 'POST',
		token,
		body:
			oldPassword === null
				? { new_password: newPassword }
				: { old_password: oldPassword, new_password: newPassword },
		fetcher
	});
}
