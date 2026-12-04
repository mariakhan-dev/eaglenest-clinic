# Capture the Phase 1 capability surface for review.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\capture-phase-1-capabilities.ps1
$ErrorActionPreference = "Continue"

$root = "M:\clinical management system"
$out = "$root\docs\phase-1-evidence\capability-manifest.txt"
$lines = New-Object System.Collections.Generic.List[string]

function Add-Line([string]$text = "") {
    $lines.Add($text) | Out-Null
}

Add-Line "=== capability config: src-tauri/capabilities/default.json ==="
Add-Line (Get-Content "$root\src-tauri\capabilities\default.json" -Raw)

Add-Line "=== registered Tauri plugins in Cargo.toml ==="
$plugins = @(Select-String -Path "$root\src-tauri\Cargo.toml" -Pattern "tauri-plugin" |
    ForEach-Object { $_.Line.Trim() })
if ($plugins.Count -eq 0) {
    Add-Line "(none)"
} else {
    $plugins | ForEach-Object { Add-Line $_ }
}

Add-Line "=== declared application commands ==="
Get-ChildItem "$root\src-tauri\src\commands" -Filter *.rs | ForEach-Object {
    $file = $_
    $content = Get-Content $file.FullName -Raw
    [regex]::Matches($content, '#\[tauri::command\][\s\S]*?pub\s+(?:async\s+)?fn\s+([a-z_]+)') |
        ForEach-Object { Add-Line "$($file.Name): $($_.Groups[1].Value)" }
}

Add-Line "=== frontend plugin packages in package.json ==="
$package = Get-Content "$root\package.json" -Raw | ConvertFrom-Json
$frontendPlugins = @($package.dependencies.PSObject.Properties.Name |
    Where-Object { $_ -like "@tauri-apps/plugin-*" })
if ($frontendPlugins.Count -eq 0) {
    Add-Line "(none)"
} else {
    $frontendPlugins | ForEach-Object { Add-Line $_ }
}

Add-Line "=== generated ACL manifest files ==="
Get-ChildItem "$root\src-tauri\gen\schemas" -File -ErrorAction SilentlyContinue |
    ForEach-Object { Add-Line $_.Name }

Add-Line "=== granted permissions in generated capabilities.json (actual ACL) ==="
$granted = @()
$capFile = "$root\src-tauri\gen\schemas\capabilities.json"
if (Test-Path $capFile) {
    $capJson = Get-Content $capFile -Raw | ConvertFrom-Json
    foreach ($capProp in $capJson.PSObject.Properties) {
        $cap = $capProp.Value
        foreach ($permission in $cap.permissions) {
            $name = if ($permission -is [string]) { $permission } else { $permission.identifier }
            $granted += "$($cap.identifier): $name"
        }
    }
}
if ($granted.Count -eq 0) {
    Add-Line "(none)"
} else {
    $granted | ForEach-Object { Add-Line $_ }
}

Add-Line "=== prohibited plugin grants in capabilities.json (expected: none) ==="
$matches = @($granted | Where-Object { $_ -match '(^|:\s)(fs|shell|http|opener):' })
if ($matches.Count -eq 0) {
    Add-Line "(none)"
} else {
    $matches | ForEach-Object { Add-Line $_ }
}

Add-Line "=== note ==="
Add-Line "desktop-schema.json / windows-schema.json are Tauri's complete permission dictionaries; they list every plugin permission that exists, not what this app grants. The actual grant set is capabilities.json above."

Set-Content -Path $out -Value ($lines -join "`r`n") -Encoding utf8
Write-Host "wrote $out"
