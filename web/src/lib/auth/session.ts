import { getMe, type LoginResult, type Profile } from '../api/auth';
import { ApiError } from '../api/client';

export const SESSION_KEY = 'scs.session';

export interface StoredSession {
	token: string;
	expiresAt: number;
	user: Profile;
}

function storage(): Storage | null {
	if (typeof sessionStorage === 'undefined') return null;

	try {
		return sessionStorage;
	} catch {
		return null;
	}
}

function isProfile(value: unknown): value is Profile {
	if (!value || typeof value !== 'object') return false;

	const candidate = value as Record<string, unknown>;
	const { uid, full_name, kind, state, must_change_password } = candidate;
	return (
		typeof uid === 'string' &&
		typeof full_name === 'string' &&
		(kind === 'STU' || kind === 'TEA' || kind === 'ADV' || kind === 'ADM') &&
		(state === 'PENDING' || state === 'ACTIVE' || state === 'REJECTED' || state === 'DISABLED') &&
		typeof must_change_password === 'boolean'
	);
}

function isStoredSession(value: unknown): value is StoredSession {
	if (!value || typeof value !== 'object') return false;

	const candidate = value as Record<string, unknown>;
	return (
		typeof candidate.token === 'string' &&
		typeof candidate.expiresAt === 'number' &&
		isProfile(candidate.user)
	);
}

function write(session: StoredSession): void {
	try {
		storage()?.setItem(SESSION_KEY, JSON.stringify(session));
	} catch {
		// Storage can be unavailable in restricted browser modes.
	}
}

export function saveLoginSession(result: LoginResult): StoredSession {
	const session: StoredSession = {
		token: result.access_token,
		expiresAt: Date.now() + result.expires_in * 1000,
		user: result.user
	};
	write(session);
	return session;
}

export function saveSession(session: StoredSession): void {
	write(session);
}

export function readSession(): StoredSession | null {
	const store = storage();
	if (!store) return null;

	try {
		const raw = store.getItem(SESSION_KEY);
		if (!raw) return null;

		const parsed: unknown = JSON.parse(raw);
		if (isStoredSession(parsed) && parsed.expiresAt > Date.now()) return parsed;

		store.removeItem(SESSION_KEY);
	} catch {
		try {
			store.removeItem(SESSION_KEY);
		} catch {
			// Ignore storage cleanup failures.
		}
	}

	return null;
}

export function updateSessionUser(user: Profile): StoredSession | null {
	const session = readSession();
	if (!session) return null;

	const updated = { ...session, user };
	write(updated);
	return updated;
}

export function clearSession(): void {
	try {
		storage()?.removeItem(SESSION_KEY);
	} catch {
		// Ignore storage cleanup failures.
	}
}

/**
 * Re-checks the token and the account flags against the backend before a
 * protected screen renders. A 401 means the session is no longer usable and is
 * cleared; other failures are returned so the page can show an error state.
 */
export async function requireSession(fetcher: typeof fetch = fetch): Promise<StoredSession | null> {
	const session = readSession();
	if (!session) return null;

	try {
		const user = await getMe(session.token, fetcher);
		const refreshed = { ...session, user };
		write(refreshed);
		return refreshed;
	} catch (error) {
		if (error instanceof ApiError && error.status === 401) {
			clearSession();
			return null;
		}
		throw error;
	}
}
