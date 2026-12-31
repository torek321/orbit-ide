Set shell = CreateObject("WScript.Shell")
launcher = shell.ExpandEnvironmentStrings("%LOCALAPPDATA%\OrbitIDE\Orbit-Launcher.ps1")
cmd = "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File """ & launcher & """"
shell.Run cmd, 0, False
