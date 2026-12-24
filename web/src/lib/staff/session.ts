import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import type { Profile } from '../api/auth';
import { isAuthExpired, isPasswordChangeRequired } from '../api/client';
import { homePathFor } from '../auth/roles';
import { clearSession, requireSession } from '../auth/session';

export type StaffRole = 'TEA' | 'ADV' | 'ADM';

export interface StaffSession {
	user: Profile;
	token: string;
}

export async function redirectOnAuthFailure(cause: unknown): Promise<boolean> {
	if (isPasswordChangeRequired(cause)) {
		await goto(resolve('/change-password'), { replaceState: true });
		return true;
	}
	if (isAuthExpired(cause)) {
		clearSession();
		await goto(resolve('/'), { replaceState: true });
		return true;
	}
	return false;
}

export async function loadStaffSession(role: StaffRole): Promise<StaffSession | null> {
	try {
		const session = await requireSession();
		if (!session) {
			await goto(resolve('/'), { replaceState: true });
			return null;
		}
		if (session.user.must_change_password) {
			await goto(resolve('/change-password'), { replaceState: true });
			return null;
		}
		if (session.user.kind !== role) {
			await goto(resolve(homePathFor(session.user.kind)), { replaceState: true });
			return null;
		}
		return { user: session.user, token: session.token };
	} catch (cause) {
		if (await redirectOnAuthFailure(cause)) return null;
		throw cause;
	}
}
