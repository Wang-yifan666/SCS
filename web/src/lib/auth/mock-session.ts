/**
 * Demo-only session storage for the mock login flow.
 *
 * This is not authentication or authorization: it only lets the client-side
 * dashboard demo survive a page refresh within the same browser tab. Replace it
 * together with mock-auth when the backend API session is wired in.
 */

import { browser } from '$app/env';
import type { MockUser } from './mock-auth';

const STORAGE_KEY = 'scs.mock-session';

function isMockUser(value: unknown): value is MockUser {
	if (!value || typeof value !== 'object') return false;

	const candidate = value as Record<string, unknown>;
	const { username, displayName, role, roleLabel } = candidate;
	return (
		typeof username === 'string' &&
		typeof displayName === 'string' &&
		typeof roleLabel === 'string' &&
		(role === 'student' || role === 'teacher' || role === 'admin' || role === 'counselor')
	);
}

export function saveMockSession(user: MockUser): void {
	if (!browser) return;

	try {
		sessionStorage.setItem(STORAGE_KEY, JSON.stringify(user));
	} catch {
		// Storage can be unavailable in restricted browser modes.
	}
}

export function readMockSession(): MockUser | null {
	if (!browser) return null;

	try {
		const raw = sessionStorage.getItem(STORAGE_KEY);
		if (!raw) return null;

		const parsed: unknown = JSON.parse(raw);
		if (isMockUser(parsed)) return parsed;

		sessionStorage.removeItem(STORAGE_KEY);
	} catch {
		try {
			sessionStorage.removeItem(STORAGE_KEY);
		} catch {
			// Ignore storage cleanup failures.
		}
	}

	return null;
}

export function clearMockSession(): void {
	if (!browser) return;

	try {
		sessionStorage.removeItem(STORAGE_KEY);
	} catch {
		// Storage can be unavailable in restricted browser modes.
	}
}
