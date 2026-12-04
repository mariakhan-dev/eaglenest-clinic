$ErrorActionPreference = "Continue"
$exe = "M:\clinical management system\proofs\p0-1-tauri-command\src-tauri\target\debug\app.exe"
$out = "M:\clinical management system\docs\phase-0-evidence\P0-1-tauri-command\runtime"

Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public class WinFind2 {
    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr lParam);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder text, int max);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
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

$proc = Start-Process -FilePath $exe -PassThru
$handle = [IntPtr]::Zero
$deadline = (Get-Date).AddSeconds(40)
while ((Get-Date) -lt $deadline) {
    $handle = [WinFind2]::FindByTitle("EagleNest P0-1 Proof")
    if ($handle -ne [IntPtr]::Zero) { break }
    Start-Sleep -Milliseconds 500
}

if ($handle -eq [IntPtr]::Zero) { "WINDOW NOT FOUND"; exit 2 }
Start-Sleep -Seconds 9

$root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
$all = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
$names = @()
foreach ($el in $all) {
    try {
        $n = $el.Current.Name
        if ($n -and $n.Trim().Length -gt 0) { $names += $n.Trim() }
    } catch {}
}
$names = $names | Select-Object -Unique
$names | Out-File -FilePath "$out\ui-text.txt" -Encoding utf8
"UIA elements: $($all.Count); unique names: $($names.Count)"
$names | ForEach-Object { $_ }

$proc.CloseMainWindow() | Out-Null
Start-Sleep -Seconds 2
if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force }
