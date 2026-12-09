# Phase 12 native runtime evidence capture.
Continue = "Continue"
 = "M:\clinical management system"
 = "\src-tauri\target\debug\eaglenest-clinic.exe"
 = "\docs\phase-12-evidence\runtime"
 = "\scripts\capture-phase-12-runtime.cjs"
 = "\data"
 = 9240
if (-not (Test-Path )) { throw "Built exe not found: " }
New-Item -ItemType Directory -Force -Path , | Out-Null
Remove-Item "\app.stdout.log", "\app.stderr.log", "\runtime-results.json" -ErrorAction SilentlyContinue
Get-ChildItem  -Filter *.png -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
Get-ChildItem  -Filter *.csv -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
Remove-Item "\clinic.db", "\clinic.db-shm", "\clinic.db-wal" -ErrorAction SilentlyContinue
Get-Process | Where-Object { .ProcessName -like '*eaglenest-clinic*' } | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1
 = "--remote-debugging-port="
 = "\clinic.db"
 = Start-Process -FilePath  -PassThru -RedirectStandardOutput "\app.stdout.log" -RedirectStandardError "\app.stderr.log"
"pid="
try {
    Start-Sleep -Seconds 8
    & node   
    "node_exit="
}
finally {
    Stop-Process -Id .Id -Force -ErrorAction SilentlyContinue
    Get-Process | Where-Object { .ProcessName -like '*eaglenest-clinic*' } | Stop-Process -Force -ErrorAction SilentlyContinue
    Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS -ErrorAction SilentlyContinue
    Remove-Item Env:EAGLENEST_DB_PATH -ErrorAction SilentlyContinue
}
