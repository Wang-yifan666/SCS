import http from 'node:http';
import process from 'node:process';

function envPort(name, fallback) {
	const value = Number(process.env[name] ?? fallback);
	if (!Number.isInteger(value) || value < 1 || value > 65535) {
		throw new Error(`${name} must be a valid TCP port`);
	}
	return value;
}

const gatewayHost = process.env.GATEWAY_HOST ?? '127.0.0.1';
const gatewayPort = envPort('GATEWAY_PORT', 3000);
const webPort = envPort('WEB_PORT', 3001);
const apiPort = envPort('API_PORT', 8081);

function forward(request, response, port) {
	const headers = { ...request.headers };

	if (!headers['x-forwarded-host'] && headers.host) {
		headers['x-forwarded-host'] = headers.host;
	}
	if (!headers['x-forwarded-proto']) {
		headers['x-forwarded-proto'] = 'http';
	}

	const forwardedFor = headers['x-forwarded-for'];
	const remoteAddress = request.socket.remoteAddress ?? '';
	headers['x-forwarded-for'] = forwardedFor ? `${forwardedFor}, ${remoteAddress}` : remoteAddress;

	const upstream = http.request(
		{
			hostname: '127.0.0.1',
			port,
			method: request.method,
			path: request.url,
			headers
		},
		(upstreamResponse) => {
			response.writeHead(upstreamResponse.statusCode ?? 502, upstreamResponse.headers);
			upstreamResponse.pipe(response);
		}
	);

	upstream.on('error', (error) => {
		console.error(`[gateway] :${port} ${error.message}`);
		if (response.headersSent) {
			response.destroy();
			return;
		}

		response.writeHead(502, { 'content-type': 'application/json; charset=utf-8' });
		response.end(
			JSON.stringify({
				code: 'GATEWAY_ERROR',
				message: '本地服务暂时不可用',
				data: null
			})
		);
	});

	request.on('aborted', () => upstream.destroy());
	request.pipe(upstream);
}

const server = http.createServer((request, response) => {
	const pathname = new URL(request.url ?? '/', 'http://localhost').pathname;
	const isApi = pathname === '/api' || pathname.startsWith('/api/');
	forward(request, response, isApi ? apiPort : webPort);
});

server.on('error', (error) => {
	console.error(`[gateway] ${error.message}`);
	process.exit(1);
});

server.listen(gatewayPort, gatewayHost, () => {
	console.log(
		`[gateway] http://${gatewayHost}:${gatewayPort} -> web:${webPort}, api:${apiPort}`
	);
});

for (const signal of ['SIGINT', 'SIGTERM']) {
	process.on(signal, () => server.close(() => process.exit(0)));
}
