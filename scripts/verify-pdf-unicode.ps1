# Verify that Urdu codepoints are recorded in the PDF ToUnicode maps.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-pdf-unicode.ps1 -Path <pdf>
param(
    [Parameter(Mandatory = $true)][string]$Path
)

$ErrorActionPreference = "Stop"
$bytes = [IO.File]::ReadAllBytes((Resolve-Path $Path).Path)
$text = [Text.Encoding]::ASCII.GetString($bytes)

$streamMarker = "stream"
$endMarker = "endstream"
$all = New-Object System.Text.StringBuilder

$index = 0
while (($start = $text.IndexOf($streamMarker, $index)) -ge 0) {
    $dictStart = [math]::Max(0, $start - 400)
    $dict = $text.Substring($dictStart, $start - $dictStart)
    $dataStart = $start + $streamMarker.Length
    if ($dataStart -lt $text.Length -and $text[$dataStart] -eq "`r") { $dataStart++ }
    if ($dataStart -lt $text.Length -and $text[$dataStart] -eq "`n") { $dataStart++ }

    $end = $text.IndexOf($endMarker, $dataStart)
    if ($end -lt 0) { break }
    $length = $end - $dataStart

    if ($dict -match "/FlateDecode") {
        try {
            $raw = New-Object byte[] ($length - 2)
            [Array]::Copy($bytes, $dataStart + 2, $raw, 0, $length - 2)
            $input = New-Object IO.MemoryStream (,$raw)
            $deflate = New-Object IO.Compression.DeflateStream ($input, [IO.Compression.CompressionMode]::Decompress)
            $output = New-Object IO.MemoryStream
            $deflate.CopyTo($output)
            $deflate.Dispose()
            [void]$all.Append([Text.Encoding]::ASCII.GetString($output.ToArray()))
        } catch {
            # Non-text or unusual stream; ignore for this check.
        }
    }

    $index = $end + $endMarker.Length
}

$decoded = $all.ToString()
$checks = [ordered]@{
    "0627 (alef)"        = ([regex]::Matches($decoded, '0627')).Count
    "0645 (meem)"        = ([regex]::Matches($decoded, '0645')).Count
    "0644 (lam)"         = ([regex]::Matches($decoded, '0644')).Count
    "067E (peh)"         = ([regex]::Matches($decoded, '067E')).Count
    "0679 (tteh)"        = ([regex]::Matches($decoded, '0679')).Count
    "06CC (yeh)"         = ([regex]::Matches($decoded, '06CC')).Count
    "062D (hah)"         = ([regex]::Matches($decoded, '062D')).Count
    "06A9 (keheh)"       = ([regex]::Matches($decoded, '06A9')).Count
    "06AF (gaf)"         = ([regex]::Matches($decoded, '06AF')).Count
    "Urdu digits"        = ([regex]::Matches($decoded, '06F[0-9]')).Count
    "replacement U+FFFD" = ([regex]::Matches($decoded, 'FFFD')).Count
}

Write-Output "pdf=$Path"
Write-Output "flate_decoded_bytes=$($decoded.Length)"
foreach ($key in $checks.Keys) {
    Write-Output ("{0} = {1}" -f $key, $checks[$key])
}
