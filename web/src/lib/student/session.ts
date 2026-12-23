import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { isAuthExpired, isPasswordChangeRequired } from '../api/client';
import { clearSession } from '../auth/session';

/**
 * Handles authentication failures from student page requests.
 * Returns true when a redirect was started and the caller should stop.
 */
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

export async function signOutStudent(): Promise<void> {
	clearSession();
	await goto(resolve('/'), { replaceState: true });
}
