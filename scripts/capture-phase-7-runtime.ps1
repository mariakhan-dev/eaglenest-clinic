# Phase 7 native runtime evidence capture.
$ErrorActionPreference = "Continue"
$root = "M:\clinical management system"
$exe = "$root\src-tauri\target\debug\eaglenest-clinic.exe"
$out = "$root\docs\phase-7-evidence\runtime"
$runner = "$root\scripts\capture-phase-7-runtime.cjs"
$data = "$out\data"
$port = 9235

if (-not (Test-Path $exe)) { throw "Built exe not found: $exe" }
New-Item -ItemType Directory -Force -Path $out,$data | Out-Null
Remove-Item "$out\app.stdout.log", "$out\app.stderr.log", "$out\runtime-results.json" -ErrorAction SilentlyContinue
Get-ChildItem $out -Filter *.png -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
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
    Get-Process | Where-Object { $_.ProcessName -like '*eaglenest-clinic*' } | Stop-Process -Force -ErrorAction SilentlyContinue
    Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS -ErrorAction SilentlyContinue
    Remove-Item Env:EAGLENEST_DB_PATH -ErrorAction SilentlyContinue
}
