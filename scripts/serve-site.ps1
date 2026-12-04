# Serve ./_site on http://127.0.0.1:1430 (matches isoflow-ui tauri devUrl).
param(
    [switch]$SkipAssemble,
    [int]$Port = 1430
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$Site = Join-Path $Root "_site"
if (-not $SkipAssemble -or -not (Test-Path $Site)) {
    & (Join-Path $PSScriptRoot "assemble-site.ps1")
}

function Stop-ListenersOnPort {
    param([int]$ListenPort)

    $processIds = @()
    try {
        $connections = Get-NetTCPConnection -LocalPort $ListenPort -State Listen -ErrorAction SilentlyContinue
        if ($connections) {
            $processIds = @(
                $connections |
                    Select-Object -ExpandProperty OwningProcess -Unique |
                    Where-Object { $_ -and $_ -ne $PID }
            )
        }
    } catch {
        Write-Host "Note: Get-NetTCPConnection unavailable ($_)."
    }

    if ($processIds.Count -eq 0) {
        $netstatLine = netstat -ano | Select-String ":$ListenPort\s+.*LISTENING" | Select-Object -First 5
        foreach ($line in $netstatLine) {
            if ($line -match '\s+(\d+)\s*$') {
                $candidate = [int]$Matches[1]
                if ($candidate -ne $PID) {
                    $processIds += $candidate
                }
            }
        }
        $processIds = $processIds | Select-Object -Unique
    }

    foreach ($processId in $processIds) {
        $process = Get-Process -Id $processId -ErrorAction SilentlyContinue
        $name = if ($process) { $process.ProcessName } else { "unknown" }
        Write-Host "Stopping process on port ${ListenPort}: $name (PID $processId)"
        Stop-Process -Id $processId -Force -ErrorAction SilentlyContinue
    }

    if ($processIds.Count -gt 0) {
        Start-Sleep -Milliseconds 600
    }
}

Stop-ListenersOnPort -ListenPort $Port

Write-Host ""
Write-Host "Serving $Site"
Write-Host "Local:   http://127.0.0.1:${Port}/"
Write-Host "API:     http://127.0.0.1:${Port}/api/"
Write-Host "Press Ctrl+C to stop."
Write-Host ""

$listenUri = "tcp://127.0.0.1:${Port}"
npx --yes serve $Site -l $listenUri --no-port-switching