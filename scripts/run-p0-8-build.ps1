# P0-8 evidence capture: real signed NSIS installer + Tauri updater artifact.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-p0-8-build.ps1
#
# A throwaway Tauri Minisign key is generated per run, used to sign the NSIS
# updater artifact, then destroyed. Only the public key and public artifacts
# remain in evidence. Production keys live in CI/release secrets only (D-010).
$ErrorActionPreference = "Continue"

$root = "M:\clinical management system\proofs\p0-8-installer-updater"
$evidence = "M:\clinical management system\docs\phase-0-evidence\P0-8-windows-installer-update"
$cli = "M:\clinical management system\proofs\p0-1-tauri-command\node_modules\.bin\tauri.cmd"
$conf = "$root\src-tauri\tauri.conf.json"
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"

New-Item -ItemType Directory -Force -Path $evidence, "$evidence\bundle" | Out-Null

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

Write-Host "== Format / lint =="
& cargo fmt --manifest-path "$root\src-tauri\Cargo.toml" -- --check 2>&1 |
    Out-File -FilePath "$evidence\cargo-fmt-check.log" -Encoding utf8
& cargo clippy --manifest-path "$root\src-tauri\Cargo.toml" --all-targets --color never -- -D warnings 2>&1 |
    Out-File -FilePath "$evidence\cargo-clippy.log" -Encoding utf8

$keyDir = Join-Path $env:TEMP ("eaglenest-p0-8-build-" + [Guid]::NewGuid().ToString("N"))
$password = [Guid]::NewGuid().ToString("N")
$privateKey = "$keyDir\proof.key"
$publicKeyFile = "$keyDir\proof.key.pub"
New-Item -ItemType Directory -Force -Path $keyDir | Out-Null

try {
    Write-Host "== Generate throwaway updater signing key =="
    & $cli signer generate --ci -p $password -w $privateKey 2>&1 |
        Out-File -FilePath "$evidence\signer-generate.log" -Encoding utf8
    if (-not (Test-Path $publicKeyFile)) { throw "signer key generation failed" }

    $publicKey = (Get-Content $publicKeyFile -Raw).Trim()
    $publicKey | Out-File -FilePath "$evidence\proof-public-key.txt" -Encoding ascii

    # Keep config pubkey and the throwaway signing key in sync, write without BOM.
    $text = [IO.File]::ReadAllText($conf)
    $text = $text.TrimStart([char]0xFEFF)
    $text = [regex]::Replace($text, '"pubkey"\s*:\s*"[^"]*"', ('"pubkey": "' + $publicKey + '"'))
    [IO.File]::WriteAllText($conf, $text, (New-Object System.Text.UTF8Encoding($false)))

    $env:TAURI_SIGNING_PRIVATE_KEY = $privateKey
    $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = $password

    Write-Host "== tauri build (NSIS + updater artifact) =="
    $code = Invoke-Capture -File $cli -ArgList @("build") `
        -WorkDir $root -OutFile "$evidence\tauri-build.log"
    "tauri_build_exit=$code" | Out-File -FilePath "$evidence\tauri-build-result.txt" -Encoding utf8

    Write-Host "== Collect public artifacts =="
    $bundle = Get-ChildItem "$root\src-tauri\target\release\bundle" -Recurse -File -ErrorAction SilentlyContinue
    $bundle | Select-Object FullName, Length | Out-File -FilePath "$evidence\bundle\artifact-list.txt" -Encoding utf8

    $hashes = @()
    foreach ($file in $bundle) {
        $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $file.FullName).Hash.ToLowerInvariant()
        $hashes += "$hash  $($file.Name)"
        if ($file.Extension -in @(".exe", ".msi", ".zip", ".sig")) {
            Copy-Item -LiteralPath $file.FullName -Destination "$evidence\bundle\$($file.Name)" -Force
        }
    }
    $hashes | Out-File -FilePath "$evidence\bundle\sha256.txt" -Encoding utf8
}
finally {
    Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY -ErrorAction SilentlyContinue
    Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue
    if (Test-Path $keyDir) {
        Remove-Item -Path $keyDir -Recurse -Force -ErrorAction SilentlyContinue
    }
    "private_key_destroyed=$(-not (Test-Path $keyDir))" |
        Out-File -FilePath "$evidence\key-absence.txt" -Encoding utf8
}

Write-Host "P0-8 build evidence captured under $evidence"
