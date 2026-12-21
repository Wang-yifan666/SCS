export interface HealthResponse {
	status: string;
	service: string;
	version: string;
}

interface ApiResponse<T> {
	code: string;
	message: string;
	data: T | null;
}

export async function getHealth(fetcher: typeof fetch = fetch): Promise<HealthResponse> {
	const response = await fetcher('/api/v1/health');

	if (!response.ok) {
		throw new Error(`后端健康检查失败（HTTP ${response.status}）`);
	}

	const payload = (await response.json()) as ApiResponse<HealthResponse>;

	if (payload.code !== 'OK' || !payload.data) {
		throw new Error(payload.message || '后端健康检查返回异常');
	}

	return payload.data;
}
