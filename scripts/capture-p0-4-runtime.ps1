# Launch the built P0-4 proof app, capture its window, runtime logs, and UI text.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\capture-p0-4-runtime.ps1
$ErrorActionPreference = "Continue"

$exe = "M:\clinical management system\proofs\p0-4-whatsapp-opener\src-tauri\target\debug\app.exe"
$out = "M:\clinical management system\docs\phase-0-evidence\P0-4-whatsapp-opener\runtime"
New-Item -ItemType Directory -Force -Path $out | Out-Null

$stdout = "$out\app.stdout.log"
$stderr = "$out\app.stderr.log"
Remove-Item $stdout, $stderr -ErrorAction SilentlyContinue

if (-not (Test-Path $exe)) { throw "Built exe not found: $exe" }

# Enable a loopback-only CDP port so a full-page screenshot can be captured
# without OS notifications or the window viewport cropping the case list.
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9224"

Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public class WinFindP04 {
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

$proc = Start-Process -FilePath $exe -PassThru -RedirectStandardOutput $stdout -RedirectStandardError $stderr

$handle = [IntPtr]::Zero
$deadline = (Get-Date).AddSeconds(40)
while ((Get-Date) -lt $deadline) {
    $handle = [WinFindP04]::FindByTitle("EagleNest P0-4 Proof")
    if ($handle -ne [IntPtr]::Zero) { break }
    Start-Sleep -Milliseconds 500
}

if ($handle -eq [IntPtr]::Zero) {
    "WINDOW NOT FOUND; captured stderr instead"
    Get-Content $stderr -ErrorAction SilentlyContinue
    if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force }
    exit 2
}

[WinFindP04]::SetForegroundWindow($handle) | Out-Null
# Allow the auto-run cases to finish.
Start-Sleep -Seconds 10

function Get-UiText {
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
    $all = $root.FindAll(
        [System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition
    )
    $names = @()
    foreach ($el in $all) {
        try {
            $n = $el.Current.Name
            if ($n -and $n.Trim().Length -gt 0) { $names += $n.Trim() }
        } catch {}
    }
    return ($names | Select-Object -Unique)
}

$before = Get-UiText
$before | Out-File -FilePath "$out\ui-text.txt" -Encoding utf8
"UI elements before open: $($before.Count)"

# Capture the completed automated-case list before opening any external app.
# Prefer a CDP full-page capture (loopback only) so notifications cannot crop it;
# fall back to the window screenshot if CDP is unavailable.
$cdpCapture = "M:\clinical management system\scripts\capture-cdp-fullpage.js"
$cdpPng = "$out\p0-4-fullpage.png"
if (Test-Path $cdpCapture) {
    $cdp = & node $cdpCapture 9224 $cdpPng 2>&1
    $cdp | Out-File -FilePath "$out\cdp-capture.log" -Encoding utf8
    "CDP capture: $($cdp | Select-Object -Last 1)"
}

$rect = New-Object WinFindP04+RECT
[WinFindP04]::GetWindowRect($handle, [ref]$rect) | Out-Null
$width = $rect.Right - $rect.Left
$height = $rect.Bottom - $rect.Top

if ($width -gt 0 -and $height -gt 0) {
    $bmp = New-Object System.Drawing.Bitmap $width, $height
    $graphics = [System.Drawing.Graphics]::FromImage($bmp)
    $graphics.CopyFromScreen($rect.Left, $rect.Top, 0, 0, $bmp.Size)
    $png = "$out\p0-4-window.png"
    $bmp.Save($png, [System.Drawing.Imaging.ImageFormat]::Png)
    $graphics.Dispose()
    $bmp.Dispose()
    "CAPTURED ${width}x${height} -> $png"
} else {
    "WINDOW RECT INVALID: ${width}x${height}"
}

# Exercise the approved open path once. This opens the default browser at the
# prepared wa.me URL; it never sends a message and the UI reports markedSent=false.
$root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
$buttons = $root.FindAll(
    [System.Windows.Automation.TreeScope]::Descendants,
    (New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button
    ))
)
$clicked = $false
foreach ($button in $buttons) {
    if ($button.Current.Name -like "Open approved WhatsApp URL*") {
        $pattern = $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
        $pattern.Invoke()
        $clicked = $true
        break
    }
}
"Approved-open button invoked: $clicked"
Start-Sleep -Seconds 6

$after = Get-UiText
$after | Out-File -FilePath "$out\ui-text-after-open.txt" -Encoding utf8

Start-Sleep -Seconds 1
$proc.CloseMainWindow() | Out-Null
Start-Sleep -Seconds 2
if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force }

"--- app.stderr.log (tail) ---"
Get-Content $stderr -ErrorAction SilentlyContinue | Select-Object -Last 15
