# Build a static Tauri updater manifest (`latest.json`) for the P0-8/Vm proof.
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\make-p0-8-latest-json.ps1 `
#     -Version 1.1.0 -Artifact path\to\app.nsis.zip -SignatureFile path\to\app.nsis.zip.sig `
#     -BaseUrl https://updates.eaglenest.example/stable -OutFile path\to\latest.json
param(
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][string]$Artifact,
    [Parameter(Mandatory = $true)][string]$SignatureFile,
    [string]$BaseUrl = "https://updates.eaglenest.example/stable",
    [string]$Notes = "Signed EagleNest update.",
    [Parameter(Mandatory = $true)][string]$OutFile
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path $Artifact)) { throw "artifact not found: $Artifact" }
if (-not (Test-Path $SignatureFile)) { throw "signature not found: $SignatureFile" }

$signature = (Get-Content $SignatureFile -Raw).Trim()
$fileName = [IO.Path]::GetFileName($Artifact)
$encodedFileName = [uri]::EscapeDataString($fileName)
$manifest = [ordered]@{
    version = $Version
    notes = $Notes
    pub_date = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    platforms = [ordered]@{
        "windows-x86_64" = [ordered]@{
            signature = $signature
            url = "$BaseUrl/$encodedFileName"
        }
    }
}

$json = $manifest | ConvertTo-Json -Depth 5
[IO.File]::WriteAllText($OutFile, $json, (New-Object System.Text.UTF8Encoding($false)))
"wrote=$OutFile"
