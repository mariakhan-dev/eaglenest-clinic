# OCR + ink-coverage check for rendered document screenshots.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\ocr-image.ps1 -Path <png>
param(
    [Parameter(Mandatory = $true)][string]$Path
)

$ErrorActionPreference = "Stop"

Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Runtime.WindowsRuntime

$null = [Windows.Storage.StorageFile, Windows.Storage, ContentType = WindowsRuntime]
$null = [Windows.Graphics.Imaging.BitmapDecoder, Windows.Foundation, ContentType = WindowsRuntime]
$null = [Windows.Media.Ocr.OcrEngine, Windows.Media.Ocr, ContentType = WindowsRuntime]

$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
        $_.Name -eq "AsTask" -and
        $_.GetParameters().Count -eq 1 -and
        $_.GetParameters()[0].ParameterType.Name -eq "IAsyncOperation``1"
    })[0]

function Await($WinRtTask, $ResultType) {
    $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
    $netTask = $asTask.Invoke($null, @($WinRtTask))
    $netTask.Wait(-1) | Out-Null
    return $netTask.Result
}

# --- Ink coverage ---
$bmp = [System.Drawing.Bitmap]::FromFile((Resolve-Path $Path).Path)
$width = $bmp.Width
$height = $bmp.Height
$ink = 0
$leftInk = 0
$rightInk = 0
$latinInk = 0
$urduBandInk = 0
$step = 2
for ($y = 0; $y -lt $height; $y += $step) {
    for ($x = 0; $x -lt $width; $x += $step) {
        $c = $bmp.GetPixel($x, $y)
        $lum = (0.299 * $c.R) + (0.587 * $c.G) + (0.114 * $c.B)
        if ($lum -lt 200) {
            $ink++
            if ($x -lt ($width / 2)) { $leftInk++ } else { $rightInk++ }
        }
    }
}
$sampled = [math]::Ceiling($width / $step) * [math]::Ceiling($height / $step)
$coverage = [math]::Round(($ink / [math]::Max(1, $sampled)) * 100, 3)
$bmp.Dispose()

# --- OCR (English + whatever the installed OCR languages support) ---
$ocrText = ""
try {
    $file = Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync((Resolve-Path $Path).Path)) ([Windows.Storage.StorageFile])
    $stream = Await ($file.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
    $decoder = Await ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
    $bitmap = Await ($decoder.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
    $engine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()
    if ($engine) {
        $result = Await ($engine.RecognizeAsync($bitmap)) ([Windows.Media.Ocr.OcrResult])
        $ocrText = $result.Text
    } else {
        $ocrText = "<no OCR engine>"
    }
} catch {
    $ocrText = "<OCR failed: $($_.Exception.Message)>"
}

Write-Output "image=$Path width=$width height=$height"
Write-Output "ink_coverage_pct=$coverage left_ink=$leftInk right_ink=$rightInk"
Write-Output "--- ocr ---"
Write-Output $ocrText
