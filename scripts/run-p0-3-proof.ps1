# P0-3 evidence capture: Unicode English/Urdu PDF (A4 prescription + A5 invoice).
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-p0-3-proof.ps1
#
# Pipeline note: templates are HTML + print CSS with embedded OFL Unicode fonts and
# rendered through the Chromium print engine (same engine family as WebView2, which
# Tauri uses at runtime). Headless Edge is only the reproducibility harness here.
$ErrorActionPreference = "Stop"

$root = "M:\clinical management system\proofs\p0-3-unicode-pdf"
$evidence = "M:\clinical management system\docs\phase-0-evidence\P0-3-unicode-pdf"
New-Item -ItemType Directory -Force -Path $evidence | Out-Null

$edge = @(
    "C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    "C:\Program Files\Microsoft\Edge\Application\msedge.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $edge) { throw "Microsoft Edge not found." }

function Resolve-FileUrl([string]$path) {
    $full = (Resolve-Path $path).Path
    return ([Uri]$full).AbsoluteUri
}

function Invoke-Edge([string[]]$arguments) {
    # Edge writes progress to stderr; Windows PowerShell would treat that as a
    # terminating error while ErrorActionPreference is Stop.
    $previous = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        $out = & $edge @arguments 2>&1 | Out-String
        return @{ ExitCode = $LASTEXITCODE; Output = $out }
    } finally {
        $ErrorActionPreference = $previous
    }
}

function Get-PdfFacts([string]$pdf) {
    $bytes = [IO.File]::ReadAllBytes($pdf)
    $ascii = [Text.Encoding]::ASCII.GetString($bytes)
    return [ordered]@{
        Bytes       = $bytes.Length
        Pages       = ([regex]::Matches($ascii, '/Type /Page[^s]')).Count
        FontFiles   = ([regex]::Matches($ascii, '/FontFile')).Count
        Type0Fonts  = ([regex]::Matches($ascii, '/Subtype /Type0')).Count
        IdentityH   = ([regex]::Matches($ascii, '/Encoding /Identity-H')).Count
        ToUnicode   = ([regex]::Matches($ascii, '/ToUnicode')).Count
        Nastaliq    = ([regex]::Matches($ascii, 'NotoNastaliq')).Count
        Naskh       = ([regex]::Matches($ascii, 'NotoNaskh')).Count
        HasTofuChar = $ascii.Contains('.notdef') -and -not $ascii.Contains('/BaseFont')
    }
}

function Get-NormalizedHash([string]$pdf) {
    $bytes = [IO.File]::ReadAllBytes($pdf)
    $latin1 = [Text.Encoding]::GetEncoding(28591)
    $ascii = $latin1.GetString($bytes)
    $ascii = [regex]::Replace($ascii, '/CreationDate\s*\([^)]*\)', '/CreationDate ()')
    $ascii = [regex]::Replace($ascii, '/ModDate\s*\([^)]*\)', '/ModDate ()')
    $ascii = [regex]::Replace($ascii, '/ID\s*\[[^\]]*\]', '/ID []')
    $sha = [Security.Cryptography.SHA256]::Create()
    return ([BitConverter]::ToString($sha.ComputeHash($latin1.GetBytes($ascii)))).Replace('-', '')
}

$documents = @(
    @{ Name = "prescription-a4"; Template = "$root\templates\prescription-a4.html"; Pdf = "$evidence\prescription-a4.pdf"; Width = 794; Height = 1123 },
    @{ Name = "invoice-a5"; Template = "$root\templates\invoice-a5.html"; Pdf = "$evidence\invoice-a5.pdf"; Width = 559; Height = 794 }
)

$summary = @()
$failures = @()

foreach ($doc in $documents) {
    $url = Resolve-FileUrl $doc.Template
    Write-Host "== Rendering $($doc.Name) =="

    $r = Invoke-Edge @("--headless=new", "--disable-gpu", "--no-pdf-header-footer", "--print-to-pdf=$($doc.Pdf)", $url)
    if (-not (Test-Path $doc.Pdf)) {
        $failures += "$($doc.Name): PDF was not produced. $($r.Output)"
        continue
    }

    $png = "$evidence\$($doc.Name).png"
    $r2 = Invoke-Edge @("--headless=new", "--disable-gpu", "--force-device-scale-factor=1", "--hide-scrollbars", "--screenshot=$png", "--window-size=$($doc.Width),$($doc.Height)", $url)

    # Second render for reproducibility (normalized hash must match).
    $second = Join-Path $env:TEMP ("p0-3-" + $doc.Name + "-rerun.pdf")
    $r3 = Invoke-Edge @("--headless=new", "--disable-gpu", "--no-pdf-header-footer", "--print-to-pdf=$second", $url)
    $hashA = Get-NormalizedHash $doc.Pdf
    $hashB = if (Test-Path $second) { Get-NormalizedHash $second } else { "MISSING" }
    if (Test-Path $second) { Remove-Item $second -Force }

    $facts = Get-PdfFacts $doc.Pdf
    $facts["NormalizedHash"] = $hashA
    $facts["Reproducible"] = ($hashA -eq $hashB)
    $summary += [pscustomobject]@{ Document = $doc.Name; Facts = $facts }

    if ($facts.Pages -lt 1) { $failures += "$($doc.Name): no pages" }
    if ($facts.FontFiles -lt 1) { $failures += "$($doc.Name): no embedded font" }
    if ($facts.Type0Fonts -lt 1) { $failures += "$($doc.Name): no Type0 font" }
    if (-not $facts.Reproducible) { $failures += "$($doc.Name): normalized hash differs between runs" }
    if (-not (Test-Path $png)) { $failures += "$($doc.Name): screenshot missing" }
}

$report = foreach ($row in $summary) {
    "[$($row.Document)]"
    $row.Facts.GetEnumerator() | ForEach-Object { "  $($_.Key) = $($_.Value)" }
    ""
}
$report | Out-File -FilePath "$evidence\pdf-facts.txt" -Encoding utf8

& rustc -Vv | Out-File -FilePath "$evidence\toolchain.txt" -Encoding utf8
"" | Out-File -FilePath "$evidence\toolchain.txt" -Append
"Edge: $((& $edge --version 2>&1 | Out-String).Trim())" | Out-File -FilePath "$evidence\toolchain.txt" -Append -Encoding utf8

if ($failures.Count -gt 0) {
    $failures | Out-File -FilePath "$evidence\FAILURES.txt" -Encoding utf8
    throw ("P0-3 failures:`n" + ($failures -join "`n"))
}

Write-Host "P0-3 evidence captured under $evidence"
Get-Content "$evidence\pdf-facts.txt"
