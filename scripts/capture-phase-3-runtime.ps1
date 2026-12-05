# Phase 3 runtime evidence capture.
$ErrorActionPreference = "Continue"
$root = "M:\clinical management system"
$exe = "$root\src-tauri\target\debug\eaglenest-clinic.exe"
$outRoot = "$root\docs\phase-3-evidence\runtime"
$dataDir = "$outRoot\data"
$runner = "$root\scripts\capture-phase-3-runtime.cjs"
$port = 9231
if (-not (Test-Path $exe)) { throw "Built exe not found: $exe" }
New-Item -ItemType Directory -Force -Path $outRoot | Out-Null
Get-Process | Where-Object { $_.ProcessName -like "eaglenest-clinic*" } | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1
Remove-Item $dataDir -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item "$outRoot\app.stdout.log", "$outRoot\app.stderr.log", "$outRoot\runtime-results.json" -ErrorAction SilentlyContinue
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=$port"
$env:EAGLENEST_DB_PATH = "$dataDir\clinic.db"
$proc = Start-Process -FilePath $exe -PassThru -RedirectStandardOutput "$outRoot\app.stdout.log" -RedirectStandardError "$outRoot\app.stderr.log"
"mode=phase-3 pid=$($proc.Id) port=$port"
try {
  Start-Sleep -Seconds 5
  & node $runner $port $outRoot
  "node_exit=$LASTEXITCODE"
} finally {
  Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
  Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS -ErrorAction SilentlyContinue
  Remove-Item Env:EAGLENEST_DB_PATH -ErrorAction SilentlyContinue
  Start-Sleep -Seconds 1
}
Get-Content "$outRoot\app.stderr.log" -Tail 10 -ErrorAction SilentlyContinue
Write-Host "Phase 3 runtime evidence captured under $outRoot"
