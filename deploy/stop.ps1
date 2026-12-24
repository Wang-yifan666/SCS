param(
	[int]$GatewayPort = 3000,
	[int]$WebPort = 3001,
	[int]$ApiPort = 8081
)

$ErrorActionPreference = 'Stop'

function Stop-Listener([int]$Port, [string]$Name) {
	$connections = Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue
	foreach ($connection in $connections) {
		$process = Get-Process -Id $connection.OwningProcess -ErrorAction SilentlyContinue
		if ($process) {
			Write-Host "Stopping $Name ($($process.ProcessName), PID $($process.Id)) on port $Port"
			Stop-Process -Id $process.Id -Force
		}
	}
}

Stop-Listener $GatewayPort 'gateway'
Stop-Listener $WebPort 'web'
Stop-Listener $ApiPort 'backend'

Get-CimInstance Win32_Process -Filter "Name = 'cloudflared.exe'" -ErrorAction SilentlyContinue |
	Where-Object { $_.CommandLine -match 'tunnel\s+run\s+scs' } |
	ForEach-Object {
		Write-Host "Stopping Cloudflare Tunnel (PID $($_.ProcessId))"
		Stop-Process -Id $_.ProcessId -Force
	}

Write-Host 'Stopped SCS production services.'
