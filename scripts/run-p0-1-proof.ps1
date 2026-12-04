# P0-1 evidence capture: typed Tauri command proof.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-p0-1-proof.ps1
$ErrorActionPreference = "Continue"

$root = "M:\clinical management system\proofs\p0-1-tauri-command"
$evidence = "M:\clinical management system\docs\phase-0-evidence\P0-1-tauri-command"
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"

New-Item -ItemType Directory -Force -Path $evidence | Out-Null

function Invoke-Capture {
    param(
        [Parameter(Mandatory = $true)][string]$File,
        [string[]]$ArgList = @(),
        [Parameter(Mandatory = $true)][string]$WorkDir,
        [Parameter(Mandatory = $true)][string]$OutFile
    )

    $errFile = "$OutFile.stderr"
    $proc = Start-Process -FilePath $File -ArgumentList $ArgList -WorkingDirectory $WorkDir `
        -NoNewWindow -Wait -PassThru -RedirectStandardOutput $OutFile -RedirectStandardError $errFile

    if (Test-Path $errFile) {
        $errText = Get-Content -Path $errFile -Raw
        if ($errText) { Add-Content -Path $OutFile -Value $errText }
        Remove-Item -Path $errFile -Force
    }

    return $proc.ExitCode
}

Write-Host "== Toolchain =="
& rustc -Vv | Out-File -FilePath "$evidence\toolchain.txt" -Encoding utf8
& cargo -V | Out-File -FilePath "$evidence\toolchain.txt" -Encoding utf8 -Append

Write-Host "== Frontend build (must run before cargo build: assets are embedded) =="
$code = Invoke-Capture -File "npm.cmd" -ArgList @("run", "build") `
    -WorkDir $root -OutFile "$evidence\npm-build.log"
if ($code -ne 0) { throw "npm run build failed with exit $code" }

Write-Host "== cargo test =="
$code = Invoke-Capture -File "cargo" -ArgList @("test", "--color", "never") `
    -WorkDir "$root\src-tauri" -OutFile "$evidence\cargo-test.log"
if ($code -ne 0) { throw "cargo test failed with exit $code" }

Write-Host "== cargo build (native debug) =="
$code = Invoke-Capture -File "cargo" -ArgList @("build", "--color", "never") `
    -WorkDir "$root\src-tauri" -OutFile "$evidence\cargo-build.log"
if ($code -ne 0) { throw "cargo build failed with exit $code" }

Write-Host "P0-1 build evidence captured under $evidence"
