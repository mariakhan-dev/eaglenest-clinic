# P0-8: build a coherent signed update pair (v1.0.0 baseline + v1.1.0 update)
# with one throwaway key, then destroy the key. The v1.1.0 signature must verify
# against the pubkey embedded in the v1.0.0 installer for the clean-VM run.
#
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-p0-8-update-pair.ps1
$ErrorActionPreference = "Continue"

$root = "M:\clinical management system\proofs\p0-8-installer-updater"
$evidence = "M:\clinical management system\docs\phase-0-evidence\P0-8-windows-installer-update"
$cli = "M:\clinical management system\proofs\p0-1-tauri-command\node_modules\.bin\tauri.cmd"
$conf = "$root\src-tauri\tauri.conf.json"
$cargo = "$root\src-tauri\Cargo.toml"
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"

New-Item -ItemType Directory -Force -Path "$evidence\bundle\v1.0.0", "$evidence\bundle\v1.1.0" | Out-Null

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

function Set-ProofVersion([string]$version) {
    $cargoText = [IO.File]::ReadAllText($cargo).TrimStart([char]0xFEFF)
    $cargoText = [regex]::Replace($cargoText, '(?m)^version\s*=\s*"[^"]*"', ('version = "' + $version + '"'))
    [IO.File]::WriteAllText($cargo, $cargoText, (New-Object System.Text.UTF8Encoding($false)))

    $confText = [IO.File]::ReadAllText($conf).TrimStart([char]0xFEFF)
    $confText = [regex]::Replace($confText, '(?m)^(\s*)"version"\s*:\s*"[^"]*"', ('$1"version": "' + $version + '"'))
    [IO.File]::WriteAllText($conf, $confText, (New-Object System.Text.UTF8Encoding($false)))
}

if (-not (Test-Path $cli)) { throw "Tauri CLI not found: $cli" }

$keyDir = Join-Path $env:TEMP ("eaglenest-p0-8-pair-" + [Guid]::NewGuid().ToString("N"))
$password = [Guid]::NewGuid().ToString("N")
$privateKey = "$keyDir\proof.key"
$publicKeyFile = "$keyDir\proof.key.pub"
New-Item -ItemType Directory -Force -Path $keyDir | Out-Null

$summary = @()
try {
    Write-Host "== Generate throwaway key =="
    & $cli signer generate --ci -p $password -w $privateKey 2>&1 |
        Out-File -FilePath "$evidence\pair-signer-generate.log" -Encoding utf8
    if (-not (Test-Path $publicKeyFile)) { throw "key generation failed" }
    $publicKey = (Get-Content $publicKeyFile -Raw).Trim()
    $publicKey | Out-File -FilePath "$evidence\proof-public-key.txt" -Encoding ascii

    $confText = [IO.File]::ReadAllText($conf).TrimStart([char]0xFEFF)
    $confText = [regex]::Replace($confText, '"pubkey"\s*:\s*"[^"]*"', ('"pubkey": "' + $publicKey + '"'))
    [IO.File]::WriteAllText($conf, $confText, (New-Object System.Text.UTF8Encoding($false)))

    $env:TAURI_SIGNING_PRIVATE_KEY = $privateKey
    $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = $password

    foreach ($version in @("1.0.0", "1.1.0")) {
        Write-Host "== Build $version =="
        Set-ProofVersion $version
        $log = "$evidence\tauri-build-$version.log"
        $code = Invoke-Capture -File $cli -ArgList @("build") -WorkDir $root -OutFile $log
        $summary += "build_${version}_exit=$code"
        if ($code -ne 0) { throw "tauri build $version failed with exit $code" }

        $outDir = "$evidence\bundle\v$version"
        $bundle = Get-ChildItem "$root\src-tauri\target\release\bundle\nsis" -File |
            Where-Object { $_.Name -like "*$version*setup.exe*" }
        foreach ($file in $bundle) {
            Copy-Item -LiteralPath $file.FullName -Destination "$outDir\$($file.Name)" -Force
            $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $file.FullName).Hash.ToLowerInvariant()
            $summary += "$hash  v$version/$($file.Name)"
        }
    }

    Write-Host "== Generate static latest.json for 1.1.0 =="
    $artifact = Get-ChildItem "$evidence\bundle\v1.1.0" -File -Filter "*setup.exe" | Select-Object -First 1
    $signature = "$($artifact.FullName).sig"
    if (-not $artifact -or -not (Test-Path $signature)) { throw "1.1.0 artifact/signature missing" }
    & powershell -NoProfile -ExecutionPolicy Bypass -File `
        "M:\clinical management system\scripts\make-p0-8-latest-json.ps1" `
        -Version "1.1.0" `
        -Artifact $artifact.FullName `
        -SignatureFile $signature `
        -BaseUrl "https://updates.eaglenest.example/stable" `
        -OutFile "$evidence\bundle\latest.json" 2>&1 |
        Out-File -FilePath "$evidence\latest-json.log" -Encoding utf8

    $summary | Out-File -FilePath "$evidence\update-pair-sha256.txt" -Encoding utf8
}
finally {
    Set-ProofVersion "1.0.0"
    Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY -ErrorAction SilentlyContinue
    Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue
    if (Test-Path $keyDir) {
        Remove-Item -Path $keyDir -Recurse -Force -ErrorAction SilentlyContinue
    }
    "private_key_destroyed=$(-not (Test-Path $keyDir))" |
        Out-File -FilePath "$evidence\pair-key-absence.txt" -Encoding utf8
}

Write-Host "P0-8 update pair captured under $evidence\bundle"
