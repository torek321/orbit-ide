Option Explicit
Dim shell, fso, installDir, exePath, pendingExe, verPath, pendingVer, launcher

Set shell = CreateObject("WScript.Shell")
Set fso = CreateObject("Scripting.FileSystemObject")

installDir = shell.ExpandEnvironmentStrings("%LOCALAPPDATA%\OrbitIDE")
exePath = installDir & "\orbit-ide.exe"
pendingExe = installDir & "\orbit-ide.pending.exe"
verPath = installDir & "\version.txt"
pendingVer = installDir & "\pending_version.txt"
launcher = installDir & "\Orbit-Launcher.ps1"

' Apply any staged background update instantaneously (no PowerShell, < 5ms)
If fso.FileExists(pendingExe) Then
    On Error Resume Next
    If fso.FileExists(exePath) Then fso.DeleteFile exePath, True
    fso.MoveFile pendingExe, exePath
    If fso.FileExists(pendingVer) Then
        If fso.FileExists(verPath) Then fso.DeleteFile verPath, True
        fso.MoveFile pendingVer, verPath
    End If
    On Error GoTo 0
End If

' Fast path: launch orbit-ide.exe directly with ZERO PowerShell / ZERO network wait
If fso.FileExists(exePath) Then
    shell.CurrentDirectory = shell.ExpandEnvironmentStrings("%USERPROFILE%")
    shell.Run """" & exePath & """", 1, False
ElseIf fso.FileExists(launcher) Then
    shell.Run "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File """ & launcher & """", 0, False
End If
