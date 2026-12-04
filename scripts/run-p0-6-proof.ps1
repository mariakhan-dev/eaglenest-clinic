# P0-6 evidence capture: signed license verify + generator stub + binary key scan.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-p0-6-proof.ps1
$ErrorActionPreference = "Continue"

$libRoot = "M:\clinical management system\proofs\p0-6-signed-license"
$genRoot = "M:\clinical management system\proofs\p0-6-license-generator"
$evidence = "M:\clinical management system\docs\phase-0-evidence\P0-6-signed-license"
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

Write-Host "== cargo test (app-side verification library) =="
$code = Invoke-Capture -File "cargo" -ArgList @("test", "--color", "never") `
    -WorkDir $libRoot -OutFile "$evidence\cargo-test.log"
if ($code -ne 0) { throw "cargo test failed with exit $code" }

Write-Host "== generator (test key) =="
$code = Invoke-Capture -File "cargo" -ArgList @("run", "--quiet", "--color", "never") `
    -WorkDir $genRoot -OutFile "$evidence\generator.log"
if ($code -ne 0) { throw "generator failed with exit $code" }

Write-Host "== app-side verification harness =="
$code = Invoke-Capture -File "cargo" -ArgList @("run", "--quiet", "--bin", "p0_6_verify", "--color", "never") `
    -WorkDir $libRoot -OutFile "$evidence\verify.log"
if ($code -ne 0) { throw "verification harness failed with exit $code" }

Write-Host "== private-key marker scan =="
$marker = "eaglenest P0-6 proof-only signing key"
$appExe = Join-Path $libRoot "target\debug\p0_6_verify.exe"
$genExe = Join-Path $genRoot "target\debug\p0-6-license-generator.exe"

function Test-BinaryContains([string]$path, [string]$needle) {
    if (-not (Test-Path $path)) { return "MISSING" }
    $bytes = [IO.File]::ReadAllBytes($path)
    $text = [Text.Encoding]::UTF8.GetString($bytes)
    if ($text.Contains($needle)) { return "PRESENT" } else { return "ABSENT" }
}

$appMarker = Test-BinaryContains $appExe $marker
$genMarker = Test-BinaryContains $genExe $marker

@(
    "marker=$marker"
    "app_binary=$appExe"
    "app_binary_marker=$appMarker (expected ABSENT)"
    "generator_binary=$genExe"
    "generator_binary_marker=$genMarker (expected PRESENT)"
) | Out-File -FilePath "$evidence\key-absence.txt" -Encoding utf8

if ($appMarker -ne "ABSENT") { throw "private key marker found in app binary" }
if ($genMarker -ne "PRESENT") { throw "positive control failed: marker missing from generator binary" }

Write-Host "P0-6 evidence captured under $evidence"
