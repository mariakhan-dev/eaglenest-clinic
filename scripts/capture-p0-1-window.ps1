# Launch the built P0-1 proof app, capture its window and runtime logs.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\capture-p0-1-window.ps1
$ErrorActionPreference = "Continue"

$exe = "M:\clinical management system\proofs\p0-1-tauri-command\src-tauri\target\debug\app.exe"
$out = "M:\clinical management system\docs\phase-0-evidence\P0-1-tauri-command\runtime"
New-Item -ItemType Directory -Force -Path $out | Out-Null

$stdout = "$out\app.stdout.log"
$stderr = "$out\app.stderr.log"
Remove-Item $stdout, $stderr -ErrorAction SilentlyContinue

if (-not (Test-Path $exe)) { throw "Built exe not found: $exe" }

$proc = Start-Process -FilePath $exe -PassThru -RedirectStandardOutput $stdout -RedirectStandardError $stderr

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public class WinFind {
    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr lParam);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder text, int max);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }

    public static IntPtr FindByTitle(string title) {
        IntPtr found = IntPtr.Zero;
        EnumWindows(delegate (IntPtr hWnd, IntPtr lParam) {
            if (!IsWindowVisible(hWnd)) return true;
            var sb = new StringBuilder(512);
            GetWindowText(hWnd, sb, sb.Capacity);
            if (sb.ToString() == title) { found = hWnd; return false; }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
"@

# Wait for the Tauri window (up to 40s).
$handle = [IntPtr]::Zero
$deadline = (Get-Date).AddSeconds(40)
while ((Get-Date) -lt $deadline) {
    $handle = [WinFind]::FindByTitle("EagleNest P0-1 Proof")
    if ($handle -ne [IntPtr]::Zero) { break }
    Start-Sleep -Milliseconds 500
}

if ($handle -eq [IntPtr]::Zero) {
    "WINDOW NOT FOUND; captured stderr instead"
} else {
    [WinFind]::SetForegroundWindow($handle) | Out-Null
    # Allow the auto-run (valid, invalid, replay, denied probe) to finish.
    Start-Sleep -Seconds 8

    $rect = New-Object WinFind+RECT
    [WinFind]::GetWindowRect($handle, [ref]$rect) | Out-Null
    $width = $rect.Right - $rect.Left
    $height = $rect.Bottom - $rect.Top

    if ($width -gt 0 -and $height -gt 0) {
        $bmp = New-Object System.Drawing.Bitmap $width, $height
        $graphics = [System.Drawing.Graphics]::FromImage($bmp)
        $graphics.CopyFromScreen($rect.Left, $rect.Top, 0, 0, $bmp.Size)
        $png = "$out\p0-1-window.png"
        $bmp.Save($png, [System.Drawing.Imaging.ImageFormat]::Png)
        $graphics.Dispose()
        $bmp.Dispose()
        "CAPTURED ${width}x${height} -> $png"
    } else {
        "WINDOW RECT INVALID: ${width}x${height}"
    }
}

Start-Sleep -Seconds 1
$proc.CloseMainWindow() | Out-Null
Start-Sleep -Seconds 2
if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force }

"--- app.stderr.log ---"
Get-Content $stderr -ErrorAction SilentlyContinue
