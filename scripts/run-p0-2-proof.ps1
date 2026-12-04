# P0-2 evidence capture: SQLite via SQLx (WAL, migrations, FK, integrity).
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-p0-2-proof.ps1
$ErrorActionPreference = "Continue"

$root = "M:\clinical management system\proofs\p0-2-sqlite-wal"
$evidence = "M:\clinical management system\docs\phase-0-evidence\P0-2-sqlite-wal"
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

Write-Host "== cargo run (inspection: pragmas, migrations, WAL files) =="
$code = Invoke-Capture -File "cargo" -ArgList @("run", "--quiet", "--bin", "p0_2_inspect", "--color", "never") `
    -WorkDir $root -OutFile "$evidence\inspect.log"
if ($code -ne 0) { throw "inspection run failed with exit $code" }

Write-Host "P0-2 test evidence captured under $evidence"
