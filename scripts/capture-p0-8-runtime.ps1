# P0-8 native runtime evidence capture.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\capture-p0-8-runtime.ps1
# Requires a built debug app at src-tauri\target\debug\p0-8-installer-updater.exe.
$ErrorActionPreference = "Continue"

$root = "M:\clinical management system\proofs\p0-8-installer-updater"
$exe = "$root\src-tauri\target\debug\p0-8-installer-updater.exe"
$out = "M:\clinical management system\docs\phase-0-evidence\P0-8-windows-installer-update\runtime"
$runner = "M:\clinical management system\scripts\capture-p0-8-runtime.js"

if (-not (Test-Path $exe)) { throw "Built exe not found: $exe`nRun: cargo build --manifest-path src-tauri\Cargo.toml" }
New-Item -ItemType Directory -Force -Path $out | Out-Null
Remove-Item "$out\app.stdout.log", "$out\app.stderr.log", "$out\runtime-results.json" -ErrorAction SilentlyContinue

Get-Process | Where-Object { $_.ProcessName -like "*p0-8*" } | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1

# Loopback-only CDP port; no external network listener is exposed.
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9225"
$proc = Start-Process -FilePath $exe -PassThru `
    -RedirectStandardOutput "$out\app.stdout.log" -RedirectStandardError "$out\app.stderr.log"
"pid=$($proc.Id)"

try {
    Start-Sleep -Seconds 8
    & node $runner 9225 $out
    "node_exit=$LASTEXITCODE"
}
finally {
    Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS -ErrorAction SilentlyContinue
}

"--- app.stderr.log (tail) ---"
Get-Content "$out\app.stderr.log" -Tail 10 -ErrorAction SilentlyContinue
