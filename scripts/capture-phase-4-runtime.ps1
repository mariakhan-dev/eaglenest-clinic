# Phase 4 native runtime evidence capture.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\capture-phase-4-runtime.ps1
$ErrorActionPreference = "Continue"
$root = "M:\clinical management system"
$exe = "$root\src-tauri\target\debug\eaglenest-clinic.exe"
$out = "$root\docs\phase-4-evidence\runtime"
$runner = "$root\scripts\capture-phase-4-runtime.cjs"
$data = "$out\data"
$port = 9232

if (-not (Test-Path $exe)) { throw "Built exe not found: $exe`nRun: cargo tauri build --debug --no-bundle (or npm run tauri build -- --debug --no-bundle)" }
New-Item -ItemType Directory -Force -Path $out,$data | Out-Null
Remove-Item "$out\app.stdout.log", "$out\app.stderr.log", "$out\runtime-results.json", "$out\cdp-events.json" -ErrorAction SilentlyContinue
Remove-Item "$data\clinic.db", "$data\clinic.db-shm", "$data\clinic.db-wal" -ErrorAction SilentlyContinue

Get-Process | Where-Object { $_.ProcessName -like '*eaglenest-clinic*' } | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1

$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=$port"
$env:EAGLENEST_DB_PATH = "$data\clinic.db"
$proc = Start-Process -FilePath $exe -PassThru -RedirectStandardOutput "$out\app.stdout.log" -RedirectStandardError "$out\app.stderr.log"
"pid=$($proc.Id)"

try {
    Start-Sleep -Seconds 8
    & node $runner $port $out
    "node_exit=$LASTEXITCODE"
}
finally {
    Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS -ErrorAction SilentlyContinue
    Remove-Item Env:EAGLENEST_DB_PATH -ErrorAction SilentlyContinue
}

"--- app.stderr.log (tail) ---"
Get-Content "$out\app.stderr.log" -Tail 10 -ErrorAction SilentlyContinue
