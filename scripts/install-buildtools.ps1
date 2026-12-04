$ErrorActionPreference = 'Stop'

$logDir = 'C:\Users\Windows\AppData\Local\Temp\opencode'
New-Item -ItemType Directory -Force -Path $logDir | Out-Null
$log = Join-Path $logDir 'vs-buildtools-install.log'

Start-Transcript -Path $log -Append
try {
    $winget = 'C:\Users\Windows\AppData\Local\Microsoft\WindowsApps\winget.exe'
    if (-not (Test-Path $winget)) {
        $winget = 'winget'
    }

    & $winget install --id Microsoft.VisualStudio.2022.BuildTools -e `
        --accept-source-agreements --accept-package-agreements `
        --override "--quiet --wait --norestart --nocache --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

    $code = $LASTEXITCODE
    Write-Host "winget exit code: $code"
    exit $code
}
finally {
    Stop-Transcript
}
