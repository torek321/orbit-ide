$ErrorActionPreference = "Stop"

$repo = "torek321/orbit-ide"
$installDir = Join-Path $env:LOCALAPPDATA "OrbitIDE"
$exePath = Join-Path $installDir "orbit-ide.exe"
$pendingExe = Join-Path $installDir "orbit-ide.pending.exe"
$versionFile = Join-Path $installDir "version.txt"
$pendingVersionFile = Join-Path $installDir "pending_version.txt"
$tempExe = Join-Path $installDir "orbit-ide.new.exe"

$versionUrl = "https://github.com/$repo/releases/download/latest/version.txt"
$exeUrl = "https://github.com/$repo/releases/download/latest/orbit-ide.exe"

New-Item -ItemType Directory -Force -Path $installDir | Out-Null

# 1. If a previous background update finished downloading, swap it in instantly (< 5ms)
if (Test-Path $pendingExe) {
    try {
        Move-Item -Path $pendingExe -Destination $exePath -Force
        if (Test-Path $pendingVersionFile) {
            Move-Item -Path $pendingVersionFile -Destination $versionFile -Force
        }
    } catch {
        # If running instance locks the exe, keep pending for next launch
    }
}

# 2. Fast path: launch local orbit-ide.exe IMMEDIATELY without waiting on network
$launched = $false
if (Test-Path $exePath) {
    Start-Process -FilePath $exePath -WorkingDirectory $HOME
    $launched = $true
}

# 3. Check & download updates in the background (or synchronously on first-ever install)
$localVersion = ""
if (Test-Path $versionFile) {
    $localVersion = (Get-Content $versionFile -Raw).Trim()
}

$remoteVersion = ""
try {
    $resp = Invoke-WebRequest -Uri $versionUrl -UseBasicParsing -TimeoutSec 6
    $remoteVersion = ($resp.Content | Out-String).Trim()
} catch {
    # Offline or timeout: keep running local copy
}

$needsDownload = (-not (Test-Path $exePath)) -or ($remoteVersion -and $remoteVersion -ne $localVersion)

if ($needsDownload -and $remoteVersion) {
    try {
        Invoke-WebRequest -Uri $exeUrl -OutFile $tempExe -UseBasicParsing -TimeoutSec 120
        if (-not $launched) {
            Move-Item -Path $tempExe -Destination $exePath -Force
            Set-Content -Path $versionFile -Value $remoteVersion -NoNewline
            Start-Process -FilePath $exePath -WorkingDirectory $HOME
        } else {
            # Stage update so it applies instantaneously on next launch (never kills active session)
            Move-Item -Path $tempExe -Destination $pendingExe -Force
            Set-Content -Path $pendingVersionFile -Value $remoteVersion -NoNewline
        }
    } catch {
        if (Test-Path $tempExe) { Remove-Item $tempExe -Force -ErrorAction SilentlyContinue }
    }
}
