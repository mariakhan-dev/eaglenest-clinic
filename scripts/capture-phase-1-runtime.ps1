# Phase 1 native runtime evidence capture.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\capture-phase-1-runtime.ps1
# Requires a built debug app at src-tauri\target\debug\eaglenest-clinic.exe:
#   npx tauri build --debug --no-bundle
$ErrorActionPreference = "Continue"

$root = "M:\clinical management system"
$exe = "$root\src-tauri\target\debug\eaglenest-clinic.exe"
$outRoot = "$root\docs\phase-1-evidence\runtime"
$runner = "$root\scripts\capture-phase-1-runtime.cjs"

if (-not (Test-Path $exe)) {
    throw "Built exe not found: $exe`nRun: npx tauri build --debug --no-bundle"
}

New-Item -ItemType Directory -Force -Path "$outRoot\health", "$outRoot\safe-error" | Out-Null

function Capture-Run {
    param(
        [Parameter(Mandatory = $true)][string]$Mode,
        [Parameter(Mandatory = $true)][int]$Port,
        [Parameter(Mandatory = $true)][string]$OutDir,
        [string]$DatabaseOverride
    )

    Get-Process | Where-Object { $_.ProcessName -like "eaglenest-clinic*" } |
        Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 1
    Remove-Item "$OutDir\app.stdout.log", "$OutDir\app.stderr.log", "$OutDir\runtime-results.json" -ErrorAction SilentlyContinue

    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=$Port"
    if ($DatabaseOverride) {
        $env:EAGLENEST_DB_PATH = $DatabaseOverride
    } else {
        Remove-Item Env:EAGLENEST_DB_PATH -ErrorAction SilentlyContinue
    }

    $proc = Start-Process -FilePath $exe -PassThru `
        -RedirectStandardOutput "$OutDir\app.stdout.log" -RedirectStandardError "$OutDir\app.stderr.log"
    "mode=$Mode pid=$($proc.Id) port=$Port"

    try {
        Start-Sleep -Seconds 5
        & node $runner $Port $OutDir $Mode
        "node_exit=$LASTEXITCODE"
    }
    finally {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS -ErrorAction SilentlyContinue
        Remove-Item Env:EAGLENEST_DB_PATH -ErrorAction SilentlyContinue
        Start-Sleep -Seconds 1
    }

    "--- app.stderr.log (tail) ---"
    Get-Content "$OutDir\app.stderr.log" -Tail 10 -ErrorAction SilentlyContinue
}

Capture-Run -Mode "health" -Port 9226 -OutDir "$outRoot\health"
Capture-Run -Mode "safe-error" -Port 9227 -OutDir "$outRoot\safe-error" -DatabaseOverride "\\server\share\clinic.db"

Write-Host "Phase 1 runtime evidence captured under $outRoot"
