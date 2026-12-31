$ErrorActionPreference = "Stop"

$repo = "torek321/orbit-ide"
$installDir = Join-Path $env:LOCALAPPDATA "OrbitIDE"
$exePath = Join-Path $installDir "orbit-ide.exe"
$versionFile = Join-Path $installDir "version.txt"
$tempExe = Join-Path $installDir "orbit-ide.new.exe"

$versionUrl = "https://github.com/$repo/releases/download/latest/version.txt"
$exeUrl = "https://github.com/$repo/releases/download/latest/orbit-ide.exe"

New-Item -ItemType Directory -Force -Path $installDir | Out-Null

$localVersion = ""
if (Test-Path $versionFile) {
    $localVersion = (Get-Content $versionFile -Raw).Trim()
}

$remoteVersion = ""
try {
    $resp = Invoke-WebRequest -Uri $versionUrl -UseBasicParsing -TimeoutSec 8
    $remoteVersion = ($resp.Content | Out-String).Trim()
} catch {
    # Offline or timeout: continue with local copy
}

$needsDownload = (-not (Test-Path $exePath)) -or ($remoteVersion -and $remoteVersion -ne $localVersion)

if ($needsDownload -and $remoteVersion) {
    try {
        Get-Process -Name "orbit-ide" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 300

        Invoke-WebRequest -Uri $exeUrl -OutFile $tempExe -UseBasicParsing -TimeoutSec 120
        Move-Item -Path $tempExe -Destination $exePath -Force
        Set-Content -Path $versionFile -Value $remoteVersion -NoNewline
    } catch {
        if (Test-Path $tempExe) { Remove-Item $tempExe -Force -ErrorAction SilentlyContinue }
    }
}

if (Test-Path $exePath) {
    Start-Process -FilePath $exePath -WorkingDirectory $HOME
}
