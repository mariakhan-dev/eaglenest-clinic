# P0-5 evidence capture: verified live backup + restore smoke.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-p0-5-proof.ps1
$ErrorActionPreference = "Continue"

$root = "M:\clinical management system\proofs\p0-5-verified-backup"
$evidence = "M:\clinical management system\docs\phase-0-evidence\P0-5-verified-backup"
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

Write-Host "== cargo test =="
$code = Invoke-Capture -File "cargo" -ArgList @("test", "--color", "never") `
    -WorkDir $root -OutFile "$evidence\cargo-test.log"
if ($code -ne 0) { throw "cargo test failed with exit $code" }

Write-Host "== cargo run (backup + verify + restore smoke) =="
$code = Invoke-Capture -File "cargo" -ArgList @("run", "--quiet", "--bin", "p0_5_inspect", "--color", "never") `
    -WorkDir $root -OutFile "$evidence\inspect.log"
if ($code -ne 0) { throw "inspection run failed with exit $code" }

Write-Host "P0-5 evidence captured under $evidence"
