export interface ApiEnvelope<T> {
	code: string;
	message: string;
	data: T | null;
}

export class ApiError extends Error {
	readonly status: number;
	readonly code: string;

	constructor(status: number, code: string, message: string) {
		super(message);
		this.name = 'ApiError';
		this.status = status;
		this.code = code;
	}
}

export interface RequestOptions {
	method?: 'GET' | 'POST' | 'PATCH' | 'PUT' | 'DELETE';
	body?: unknown;
	token?: string;
	fetcher?: typeof fetch;
}

export function errorMessage(error: unknown, fallback = '操作失败，请稍后重试。'): string {
	if (error instanceof Error && error.message) return error.message;
	return fallback;
}

export function isAuthExpired(error: unknown): boolean {
	return error instanceof ApiError && error.status === 401;
}

export function isPasswordChangeRequired(error: unknown): boolean {
	return error instanceof ApiError && error.code === 'PASSWORD_CHANGE_REQUIRED';
}

export async function apiRequest<T>(path: string, options: RequestOptions = {}): Promise<T> {
	const { method = 'GET', body, token, fetcher = fetch } = options;
	const headers: Record<string, string> = { Accept: 'application/json' };

	if (body !== undefined) headers['Content-Type'] = 'application/json';
	if (token) headers.Authorization = `Bearer ${token}`;

	let response: Response;
	try {
		response = await fetcher(`/api/v1${path}`, {
			method,
			headers,
			body: body === undefined ? undefined : JSON.stringify(body)
		});
	} catch {
		throw new ApiError(0, 'NETWORK_ERROR', '无法连接后端服务，请确认服务已启动后重试。');
	}

	let payload: unknown = null;
	const text = await response.text();
	if (text) {
		try {
			payload = JSON.parse(text);
		} catch {
			payload = null;
		}
	}

	const envelope =
		payload && typeof payload === 'object' ? (payload as Partial<ApiEnvelope<T>>) : null;

	if (envelope && typeof envelope.code === 'string' && envelope.code !== 'OK') {
		throw new ApiError(
			response.status,
			envelope.code,
			typeof envelope.message === 'string' && envelope.message
				? envelope.message
				: '请求失败，请稍后重试。'
		);
	}

	if (!response.ok || !envelope || envelope.code !== 'OK') {
		throw new ApiError(
			response.status,
			envelope?.code ?? `HTTP_${response.status}`,
			typeof envelope?.message === 'string' && envelope.message
				? envelope.message
				: `请求失败（HTTP ${response.status}）。`
		);
	}

	return envelope.data as T;
}
