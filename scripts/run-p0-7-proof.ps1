# P0-7 evidence capture: signed Tauri updater metadata + artifact verification.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-p0-7-proof.ps1
#
# A throwaway Tauri Minisign key is generated per run, used to sign the proof
# artifact and a unit-test vector, then destroyed. Only the public key is kept
# in evidence. Production keys live in CI/release secrets only (D-010).
$ErrorActionPreference = "Continue"

$root = "M:\clinical management system\proofs\p0-7-signed-updater"
$evidence = "M:\clinical management system\docs\phase-0-evidence\P0-7-signed-updater"
$demo = "$evidence\demo"
$cli = "M:\clinical management system\proofs\p0-1-tauri-command\node_modules\.bin\tauri.cmd"
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"

New-Item -ItemType Directory -Force -Path $evidence, $demo, "$root\testdata" | Out-Null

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

if (-not (Test-Path $cli)) { throw "Tauri CLI not found: $cli" }

Write-Host "== Toolchain =="
& rustc -Vv | Out-File -FilePath "$evidence\toolchain.txt" -Encoding utf8
& cargo -V | Out-File -FilePath "$evidence\toolchain.txt" -Encoding utf8 -Append

$keyDir = Join-Path $env:TEMP ("eaglenest-p0-7-" + [Guid]::NewGuid().ToString("N"))
$password = [Guid]::NewGuid().ToString("N")
$privateKey = "$keyDir\proof.key"
$publicKeyFile = "$keyDir\proof.key.pub"
New-Item -ItemType Directory -Force -Path $keyDir | Out-Null

try {
    Write-Host "== Generate throwaway Tauri signing key =="
    & $cli signer generate --ci -p $password -w $privateKey 2>&1 |
        Out-File -FilePath "$evidence\signer-generate.log" -Encoding utf8

    # Unit-test vector: the same data/signature/version pair is asserted in lib.rs.
    $vectorData = "P0-7 proof artifact bytes"
    $vectorPath = "$root\testdata\vector.bin"
    [IO.File]::WriteAllBytes($vectorPath, [Text.Encoding]::UTF8.GetBytes($vectorData))
    & $cli signer sign --app-version 1.1.0 -f $privateKey -p $password $vectorPath 2>&1 |
        Out-File -FilePath "$evidence\signer-vector.log" -Encoding utf8

    $vectorSig = (Get-Content "$vectorPath.sig" -Raw).Trim()
    $publicKey = (Get-Content $publicKeyFile -Raw).Trim()
    @($vectorSig, $publicKey, $vectorData) |
        Out-File -FilePath "$root\testdata\signature.txt" -Encoding ascii

    Write-Host "== Sign proof updater artifact =="
    $artifactName = "EagleNest_1.1.0_x64-setup.exe"
    $artifact = "$demo\$artifactName"
    [IO.File]::WriteAllBytes(
        $artifact,
        [Text.Encoding]::UTF8.GetBytes(
            "P0-7 fictional EagleNest Clinic 1.1.0 NSIS installer payload.`nNot an installer.`n"
        )
    )
    & $cli signer sign --app-version 1.1.0 -f $privateKey -p $password $artifact 2>&1 |
        Out-File -FilePath "$evidence\signer-artifact.log" -Encoding utf8

    Copy-Item "$artifact.sig" "$demo\artifact.sig" -Force
    Set-Content -Path "$demo\public-key.txt" -Value $publicKey -Encoding ascii
    "$publicKey" | Out-File -FilePath "$evidence\public-key.txt" -Encoding ascii

    # A legacy-format signature without `--app-version`. It proves policy can
    # reject a missing signed version while still allowing an explicitly
    # configured legacy release.
    & $cli signer sign -f $privateKey -p $password $artifact 2>&1 |
        Out-File -FilePath "$evidence\signer-artifact-no-version.log" -Encoding utf8
    Copy-Item "$artifact.sig" "$demo\artifact-no-version.sig" -Force

    $signature = (Get-Content "$demo\artifact.sig" -Raw).Trim()
    $sigText = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($signature))
    $sigText | Out-File -FilePath "$evidence\signature-decoded.txt" -Encoding utf8

    Write-Host "== cargo test =="
    $code = Invoke-Capture -File "cargo" -ArgList @("test", "--color", "never") `
        -WorkDir $root -OutFile "$evidence\cargo-test.log"
    if ($code -ne 0) { throw "cargo test failed with exit $code" }

    Write-Host "== cargo run (metadata + signature + tamper + offline + install guard) =="
    $code = Invoke-Capture -File "cargo" -ArgList @(
        "run", "--quiet", "--bin", "p0_7_inspect", "--color", "never", "--",
        "--artifact", "`"$artifact`"",
        "--signature", "`"$demo\artifact.sig`"",
        "--signature-no-version", "`"$demo\artifact-no-version.sig`"",
        "--public-key", "`"$demo\public-key.txt`"",
        "--demo", "`"$demo`""
    ) -WorkDir $root -OutFile "$evidence\inspect.log"
    if ($code -ne 0) { throw "inspection harness failed with exit $code" }

    Write-Host "== Private signing key absence scan =="
    $keyLines = @((Get-Content $privateKey) | Where-Object { $_ -and -not $_.StartsWith("untrusted comment") })
    $secretMarker = $keyLines[0].Substring(0, 40)
    $appExe = "$root\target\debug\p0_7_inspect.exe"

    function Test-BinaryContains([string]$path, [string]$needle) {
        if (-not (Test-Path $path)) { return "MISSING" }
        $bytes = [IO.File]::ReadAllBytes($path)
        $text = [Text.Encoding]::UTF8.GetString($bytes)
        if ($text.Contains($needle)) { return "PRESENT" } else { return "ABSENT" }
    }

    $appMarker = Test-BinaryContains $appExe $secretMarker
    $keyMarker = Test-BinaryContains $privateKey $secretMarker
    @(
        "app_binary=$appExe"
        "app_binary_contains_private_key_marker=$appMarker (expected ABSENT)"
        "positive_control_private_key_file=$keyMarker (expected PRESENT)"
        "signature_decoded=$evidence\signature-decoded.txt"
        "note=throwaway key destroyed after this run; production keys are CI/release-secret only (D-010)"
    ) | Out-File -FilePath "$evidence\key-absence.txt" -Encoding utf8

    if ($appMarker -ne "ABSENT") { throw "private key material found in app binary" }
    if ($keyMarker -ne "PRESENT") { throw "positive control failed: marker missing from private key file" }
}
finally {
    if (Test-Path $keyDir) {
        Remove-Item -Path $keyDir -Recurse -Force -ErrorAction SilentlyContinue
    }
    "private_key_destroyed=$(-not (Test-Path $keyDir))"
}

Write-Host "P0-7 evidence captured under $evidence"
