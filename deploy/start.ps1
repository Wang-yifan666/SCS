param(
	[int]$GatewayPort = 3000,
	[int]$WebPort = 3001,
	[int]$ApiPort = 8081
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$logs = Join-Path $PSScriptRoot 'logs'
New-Item -ItemType Directory -Force -Path $logs | Out-Null

$backend = Join-Path $root 'backend\target\release\scs-backend.exe'
$webDir = Join-Path $root 'web'
$gateway = Join-Path $root 'deploy\gateway.mjs'
$cloudflared = Join-Path $env:USERPROFILE '.cloudflared\cloudflared.exe'
$tunnelConfig = Join-Path $env:USERPROFILE '.cloudflared\config.yml'

function Test-Port([int]$Port) {
	return [bool](Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue)
}

function Start-WithEnvironment {
	param(
		[string]$FilePath,
		[string[]]$ArgumentList,
		[string]$WorkingDirectory,
		[hashtable]$Environment,
		[string]$OutLog,
		[string]$ErrorLog
	)

	$saved = @{}
	foreach ($key in $Environment.Keys) {
		$saved[$key] = [Environment]::GetEnvironmentVariable($key, 'Process')
		[Environment]::SetEnvironmentVariable($key, $Environment[$key], 'Process')
	}

	try {
		Start-Process -FilePath $FilePath -ArgumentList $ArgumentList -WorkingDirectory $WorkingDirectory `
			-WindowStyle Hidden -RedirectStandardOutput $OutLog -RedirectStandardError $ErrorLog | Out-Null
	} finally {
		foreach ($key in $saved.Keys) {
			[Environment]::SetEnvironmentVariable($key, $saved[$key], 'Process')
		}
	}
}

function Wait-ForHttp([string]$Url, [int]$TimeoutSeconds = 30) {
	$deadline = (Get-Date).AddSeconds($TimeoutSeconds)
	do {
		try {
			$response = Invoke-WebRequest -Uri $Url -UseBasicParsing -TimeoutSec 2
			if ($response.StatusCode -eq 200) { return $true }
		} catch {
			Start-Sleep -Milliseconds 500
		}
	} while ((Get-Date) -lt $deadline)
	return $false
}

function Show-LogTail([string]$Path) {
	if (Test-Path $Path) {
		Write-Host "--- $Path ---"
		Get-Content $Path -Tail 20
	}
}

if (-not (Test-Path $backend)) {
	throw "Missing backend release binary: $backend. Run 'cargo build --release' in backend."
}
if (-not (Test-Path (Join-Path $webDir 'build\index.js'))) {
	throw "Missing frontend production build: $webDir\build. Run 'pnpm build' in web."
}
if (-not (Test-Path $gateway)) {
	throw "Missing gateway script: $gateway"
}

if (-not (Test-Port $ApiPort)) {
	Start-WithEnvironment -FilePath $backend -ArgumentList @() -WorkingDirectory $root `
		-Environment @{ BIND_ADDR = "127.0.0.1:$ApiPort" } `
		-OutLog (Join-Path $logs 'backend.out.log') -ErrorLog (Join-Path $logs 'backend.err.log')
	Write-Host "Started backend on 127.0.0.1:$ApiPort"
} else {
	Write-Host "Backend already listening on 127.0.0.1:$ApiPort"
}

if (-not (Test-Port $WebPort)) {
	Start-WithEnvironment -FilePath (Get-Command node -ErrorAction Stop).Source -ArgumentList @('build') `
		-WorkingDirectory $webDir -Environment @{ HOST = '127.0.0.1'; PORT = "$WebPort" } `
		-OutLog (Join-Path $logs 'web.out.log') -ErrorLog (Join-Path $logs 'web.err.log')
	Write-Host "Started web on 127.0.0.1:$WebPort"
} else {
	Write-Host "Web already listening on 127.0.0.1:$WebPort"
}

if (-not (Test-Port $GatewayPort)) {
	Start-WithEnvironment -FilePath (Get-Command node -ErrorAction Stop).Source -ArgumentList @('deploy/gateway.mjs') `
		-WorkingDirectory $root `
		-Environment @{ GATEWAY_PORT = "$GatewayPort"; WEB_PORT = "$WebPort"; API_PORT = "$ApiPort" } `
		-OutLog (Join-Path $logs 'gateway.out.log') -ErrorLog (Join-Path $logs 'gateway.err.log')
	Write-Host "Started gateway on 127.0.0.1:$GatewayPort"
} else {
	Write-Host "Gateway already listening on 127.0.0.1:$GatewayPort"
}

if (-not (Wait-ForHttp "http://127.0.0.1:$GatewayPort/api/v1/ready")) {
	Show-LogTail (Join-Path $logs 'backend.err.log')
	Show-LogTail (Join-Path $logs 'gateway.err.log')
	throw "Gateway/API failed to become ready. Is MySQL running?"
}

if (-not (Wait-ForHttp "http://127.0.0.1:$GatewayPort/")) {
	Show-LogTail (Join-Path $logs 'web.err.log')
	Show-LogTail (Join-Path $logs 'gateway.err.log')
	throw "Frontend failed to become ready."
}

$tunnelProcess = Get-CimInstance Win32_Process -Filter "Name = 'cloudflared.exe'" -ErrorAction SilentlyContinue |
	Where-Object { $_.CommandLine -match 'tunnel\s+run\s+scs' } | Select-Object -First 1

if (-not $tunnelProcess -and (Test-Path $cloudflared) -and (Test-Path $tunnelConfig)) {
	Start-Process -FilePath $cloudflared -ArgumentList @('tunnel', 'run', 'scs') -WorkingDirectory $root `
		-WindowStyle Hidden -RedirectStandardOutput (Join-Path $logs 'cloudflared.out.log') `
		-RedirectStandardError (Join-Path $logs 'cloudflared.err.log') | Out-Null
	Write-Host 'Started Cloudflare Tunnel "scs".'
} elseif ($tunnelProcess) {
	Write-Host 'Cloudflare Tunnel "scs" is already running.'
} else {
	Write-Warning 'Cloudflare Tunnel is not configured; local site is running without the public hostname.'
}

Write-Host ''
Write-Host "Local site:  http://127.0.0.1:$GatewayPort"
Write-Host 'Public site: https://guoxiang1124.bond'
