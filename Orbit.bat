@echo off
set "DIR=%LOCALAPPDATA%\OrbitIDE"
set "EXE=%DIR%\orbit-ide.exe"
set "PENDING=%DIR%\orbit-ide.pending.exe"
set "VER=%DIR%\version.txt"
set "PVER=%DIR%\pending_version.txt"

if exist "%PENDING%" (
    move /Y "%PENDING%" "%EXE%" >nul 2>&1
    if exist "%PVER%" move /Y "%PVER%" "%VER%" >nul 2>&1
)

if exist "%EXE%" (
    start "" /D "%USERPROFILE%" "%EXE%"
) else (
    start "" /B powershell -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "%DIR%\Orbit-Launcher.ps1"
)
