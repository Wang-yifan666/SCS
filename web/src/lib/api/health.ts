export interface HealthResponse {
	status: string;
	service: string;
	version: string;
}

export async function getHealth(fetcher: typeof fetch = fetch): Promise<HealthResponse> {
	const response = await fetcher('/api/v1/health');

	if (!response.ok) {
		throw new Error(`后端健康检查失败（HTTP ${response.status}）`);
	}

	return (await response.json()) as HealthResponse;
}
