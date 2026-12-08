# Phase 10 native runtime evidence capture (serves built dist for Tauri devUrl).
$ErrorActionPreference = "Continue"
$root = "M:\clinical management system"
$exe = "$root\src-tauri\target\debug\eaglenest-clinic.exe"
$out = "$root\docs\phase-10-evidence\runtime"
$runner = "$root\scripts\capture-phase-10-runtime.cjs"
$data = "$out\data"
$debugPort = 9238
$webPort = 5173
if (-not (Test-Path $exe)) { throw "Built exe not found: $exe" }
if (-not (Test-Path "$root\dist\index.html")) { throw "Built dist not found: run npm run build" }
New-Item -ItemType Directory -Force -Path $out,$data | Out-Null
Remove-Item "$out\app.stdout.log", "$out\app.stderr.log", "$out\runtime-results.json", "$out\dist-server.log", "$out\dist-server.err.log" -ErrorAction SilentlyContinue
Get-ChildItem $out -Filter *.png -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
Remove-Item "$data\clinic.db", "$data\clinic.db-shm", "$data\clinic.db-wal" -ErrorAction SilentlyContinue
Get-Process | Where-Object { $_.ProcessName -like '*eaglenest-clinic*' } | Stop-Process -Force -ErrorAction SilentlyContinue
try {
  $conn = Get-NetTCPConnection -LocalPort $webPort -State Listen -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($conn) { Stop-Process -Id $conn.OwningProcess -Force -ErrorAction SilentlyContinue }
} catch {}
Start-Sleep -Seconds 1
$web = Start-Process -FilePath python -ArgumentList @('-m','http.server',"$webPort",'--bind','127.0.0.1') -PassThru -RedirectStandardOutput "$out\dist-server.log" -RedirectStandardError "$out\dist-server.err.log" -WindowStyle Hidden -WorkingDirectory "$root\dist"
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=$debugPort"
$env:EAGLENEST_DB_PATH = "$data\clinic.db"
$proc = Start-Process -FilePath $exe -PassThru -RedirectStandardOutput "$out\app.stdout.log" -RedirectStandardError "$out\app.stderr.log"
"pid=$($proc.Id) web=$($web.Id)"
try {
    Start-Sleep -Seconds 8
    & node $runner $debugPort $out
    "node_exit=$LASTEXITCODE"
}
finally {
    Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    if ($web) { Stop-Process -Id $web.Id -Force -ErrorAction SilentlyContinue }
    Get-Process | Where-Object { $_.ProcessName -like '*eaglenest-clinic*' } | Stop-Process -Force -ErrorAction SilentlyContinue
    Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS -ErrorAction SilentlyContinue
    Remove-Item Env:EAGLENEST_DB_PATH -ErrorAction SilentlyContinue
}
