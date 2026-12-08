$ErrorActionPreference = "Stop"

$AppName     = "Note Pad"
$AppKey      = "MinimalNotepad"
$ExeName     = "MinimalNotepad.exe"
$ProgId      = "MinimalNotepad.Document"
$InstallDir  = Join-Path $env:LOCALAPPDATA "Programs\$AppKey"
$TargetExe   = Join-Path $InstallDir $ExeName
$SourceExe   = Join-Path $PSScriptRoot "target\release\notepad.exe"
$UninstallPs = Join-Path $InstallDir "uninstall.ps1"
$StartMenu   = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\$AppName.lnk"
$IconRef     = "$env:SystemRoot\System32\imageres.dll,-102"

$Extensions = @(".txt", ".log", ".md", ".ini", ".cfg", ".conf", ".json", ".xml", ".csv", ".toml", ".yaml", ".yml")

if (-not (Test-Path $SourceExe)) {
    throw "Release binary not found at $SourceExe. Run 'cargo +stable-x86_64-pc-windows-gnu build --release' first."
}

# 1. Copy executable and uninstaller into per-user Programs directory
New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
Copy-Item -Path $SourceExe -Destination $TargetExe -Force
Copy-Item -Path (Join-Path $PSScriptRoot "uninstall.ps1") -Destination $UninstallPs -Force

$SizeKB = [int][math]::Ceiling((Get-Item $TargetExe).Length / 1KB)

# Remove previous 'Minimal Notepad' shortcut/registration if present
$OldStartMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Minimal Notepad.lnk"
if (Test-Path $OldStartMenu) { Remove-Item $OldStartMenu -Force -ErrorAction SilentlyContinue }
Remove-ItemProperty -Path "HKCU:\Software\RegisteredApplications" -Name "Minimal Notepad" -Force -ErrorAction SilentlyContinue

# 2. Create Start Menu shortcut (makes it searchable in Start & pinnable to Taskbar)
$WshShell = New-Object -ComObject WScript.Shell
$Shortcut = $WshShell.CreateShortcut($StartMenu)
$Shortcut.TargetPath       = $TargetExe
$Shortcut.WorkingDirectory = $env:USERPROFILE
$Shortcut.Description      = "Ultra-lightweight native Windows Notepad in Rust"
$Shortcut.IconLocation     = $IconRef
$Shortcut.Save()

# 3. Register ProgID for file opening
$ProgIdKey = "HKCU:\Software\Classes\$ProgId"
New-Item -Path "$ProgIdKey\DefaultIcon" -Force | Out-Null
New-Item -Path "$ProgIdKey\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path $ProgIdKey -Name "(Default)" -Value "Text Document"
Set-ItemProperty -Path $ProgIdKey -Name "FriendlyTypeName" -Value "Text Document"
Set-ItemProperty -Path "$ProgIdKey\DefaultIcon" -Name "(Default)" -Value $IconRef
Set-ItemProperty -Path "$ProgIdKey\shell\open\command" -Name "(Default)" -Value "`"$TargetExe`" `"%1`""

# 4. Register Applications\MinimalNotepad.exe for Open With
$AppClassesKey = "HKCU:\Software\Classes\Applications\$ExeName"
New-Item -Path "$AppClassesKey\shell\open\command" -Force | Out-Null
New-Item -Path "$AppClassesKey\SupportedTypes" -Force | Out-Null
Set-ItemProperty -Path $AppClassesKey -Name "FriendlyAppName" -Value $AppName
Set-ItemProperty -Path "$AppClassesKey\shell\open\command" -Name "(Default)" -Value "`"$TargetExe`" `"%1`""

# 5. Register Default Apps Capabilities
$CapKey = "HKCU:\Software\$AppKey\Capabilities"
New-Item -Path "$CapKey\FileAssociations" -Force | Out-Null
Set-ItemProperty -Path $CapKey -Name "ApplicationName" -Value $AppName
Set-ItemProperty -Path $CapKey -Name "ApplicationDescription" -Value "Ultra-lightweight native Windows Notepad remake in Rust."

foreach ($ext in $Extensions) {
    Set-ItemProperty -Path "$CapKey\FileAssociations" -Name $ext -Value $ProgId
    Set-ItemProperty -Path "$AppClassesKey\SupportedTypes" -Name $ext -Value ""
    $OpenWithKey = "HKCU:\Software\Classes\$ext\OpenWithProgids"
    New-Item -Path $OpenWithKey -Force | Out-Null
    New-ItemProperty -Path $OpenWithKey -Name $ProgId -PropertyType String -Value "" -Force | Out-Null
}

$RegAppsKey = "HKCU:\Software\RegisteredApplications"
New-Item -Path $RegAppsKey -Force | Out-Null
Set-ItemProperty -Path $RegAppsKey -Name $AppName -Value "Software\$AppKey\Capabilities"

# 6. Register App Paths (allows launching 'MinimalNotepad' from Win+R)
$AppPathsKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\$ExeName"
New-Item -Path $AppPathsKey -Force | Out-Null
Set-ItemProperty -Path $AppPathsKey -Name "(Default)" -Value $TargetExe
Set-ItemProperty -Path $AppPathsKey -Name "Path" -Value $InstallDir

# 7. Register in Windows Settings -> Apps -> Installed apps
$UninstKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$AppKey"
New-Item -Path $UninstKey -Force | Out-Null
Set-ItemProperty -Path $UninstKey -Name "DisplayName"      -Value $AppName
Set-ItemProperty -Path $UninstKey -Name "DisplayVersion"   -Value "0.1.0"
Set-ItemProperty -Path $UninstKey -Name "Publisher"        -Value "Local Rust Build"
Set-ItemProperty -Path $UninstKey -Name "InstallLocation"  -Value $InstallDir
Set-ItemProperty -Path $UninstKey -Name "DisplayIcon"      -Value $IconRef
Set-ItemProperty -Path $UninstKey -Name "EstimatedSize"    -Type DWord -Value $SizeKB
Set-ItemProperty -Path $UninstKey -Name "NoModify"         -Type DWord -Value 1
Set-ItemProperty -Path $UninstKey -Name "NoRepair"         -Type DWord -Value 1
Set-ItemProperty -Path $UninstKey -Name "UninstallString"  -Value "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$UninstallPs`""

# 8. Notify Windows Shell of association changes
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class ShellNotify {
    [DllImport("shell32.dll")]
    public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
}
"@
[ShellNotify]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)

Write-Host "Installed '$AppName' to: $TargetExe"
Write-Host "Start Menu shortcut: $StartMenu"
Write-Host "Registered in Installed Apps, App Paths, Open With, and Default Apps."
