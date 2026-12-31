$ErrorActionPreference = "Stop"

$repo = "torek321/orbit-ide"
$installDir = Join-Path $env:LOCALAPPDATA "OrbitIDE"
$exePath = Join-Path $installDir "orbit-ide.exe"
$versionFile = Join-Path $installDir "version.txt"
$tempExe = Join-Path $installDir "orbit-ide.new.exe"

$versionUrl = "https://github.com/$repo/releases/download/latest/version.txt"
$exeUrl = "https://github.com/$repo/releases/download/latest/orbit-ide.exe"

New-Item -ItemType Directory -Force -Path $installDir | Out-Null

# Read local version if present
$localVersion = ""
if (Test-Path $versionFile) {
    $localVersion = (Get-Content $versionFile -Raw).Trim()
}

# Check remote version quickly (no hang if offline)
$remoteVersion = ""
try {
    $resp = Invoke-WebRequest -Uri $versionUrl -UseBasicParsing -TimeoutSec 8
    $remoteVersion = ($resp.Content | Out-String).Trim()
} catch {
    Write-Host "No se pudo verificar actualizaciones (continuando con version local)..." -ForegroundColor DarkGray
}

$needsDownload = (-not (Test-Path $exePath)) -or ($remoteVersion -and $remoteVersion -ne $localVersion)

if ($needsDownload -and $remoteVersion) {
    Write-Host "Descargando nueva version de Orbit..." -ForegroundColor Cyan
    try {
        # Close running instance so the exe can be replaced cleanly
        Get-Process -Name "orbit-ide" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 300

        Invoke-WebRequest -Uri $exeUrl -OutFile $tempExe -UseBasicParsing -TimeoutSec 120
        Move-Item -Path $tempExe -Destination $exePath -Force
        Set-Content -Path $versionFile -Value $remoteVersion -NoNewline
        Write-Host "Actualizado correctamente." -ForegroundColor Green
    } catch {
        Write-Host "Error al descargar la actualizacion: $_" -ForegroundColor Yellow
        if (Test-Path $tempExe) { Remove-Item $tempExe -Force -ErrorAction SilentlyContinue }
    }
}

if (Test-Path $exePath) {
    Start-Process -FilePath $exePath -WorkingDirectory $HOME
} else {
    Write-Host "Aun no hay orbit-ide.exe disponible en GitHub Releases." -ForegroundColor Yellow
    Write-Host "Espera ~2 minutos a que termine GitHub Actions y vuelve a abrir Orbit.bat." -ForegroundColor Yellow
    Read-Host "Presiona Enter para cerrar"
}
