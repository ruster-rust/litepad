$ErrorActionPreference = "SilentlyContinue"

$AppName    = "Note Pad"
$AppKey     = "MinimalNotepad"
$ExeName    = "MinimalNotepad.exe"
$ProgId     = "MinimalNotepad.Document"
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\$AppKey"
$StartMenu  = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\$AppName.lnk"

$Extensions = @(".txt", ".log", ".md", ".ini", ".cfg", ".conf", ".json", ".xml", ".csv", ".toml", ".yaml", ".yml")

# Stop running instances if any
Get-Process -Name "MinimalNotepad" -ErrorAction SilentlyContinue | Stop-Process -Force

# Remove Start Menu shortcut
if (Test-Path $StartMenu) { Remove-Item $StartMenu -Force }

# Remove registry entries
Remove-Item -Path "HKCU:\Software\Classes\$ProgId" -Recurse -Force
Remove-Item -Path "HKCU:\Software\Classes\Applications\$ExeName" -Recurse -Force
Remove-Item -Path "HKCU:\Software\$AppKey" -Recurse -Force
Remove-ItemProperty -Path "HKCU:\Software\RegisteredApplications" -Name $AppName -Force
Remove-Item -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\$ExeName" -Recurse -Force
Remove-Item -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$AppKey" -Recurse -Force

foreach ($ext in $Extensions) {
    Remove-ItemProperty -Path "HKCU:\Software\Classes\$ext\OpenWithProgids" -Name $ProgId -Force
}

# Remove install folder (schedule deletion if running from inside it)
if (Test-Path $InstallDir) {
    Start-Process -WindowStyle Hidden -FilePath "cmd.exe" -ArgumentList "/c ping 127.0.0.1 -n 2 >nul & rmdir /s /q `"$InstallDir`""
}

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class ShellNotifyUninstall {
    [DllImport("shell32.dll")]
    public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
}
"@
[ShellNotifyUninstall]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)

Write-Host "Uninstalled '$AppName'."
