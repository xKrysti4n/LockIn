# LockIn — Windows Uninstaller
# Usage: irm https://raw.githubusercontent.com/xKrysti4n/LockIn/main/uninstall.ps1 | iex

$ErrorActionPreference = 'SilentlyContinue'

$InstallDir = Join-Path $env:LOCALAPPDATA 'LockIn'
$ConfigDir  = Join-Path $env:APPDATA 'LockIn'
$StartMenu  = [Environment]::GetFolderPath('Programs')
$LnkPath    = Join-Path $StartMenu 'LockIn.lnk'

Write-Host ''
Write-Host '  Uninstalling LockIn...' -ForegroundColor Yellow

# Stop running processes
Get-Process -Name 'lockin-agent' | Stop-Process -Force
Start-Sleep -Milliseconds 400

# Remove autostart registry entry
Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'LockInAgent'

# Remove Start Menu shortcut
if (Test-Path $LnkPath) { Remove-Item $LnkPath -Force }

# Remove from User PATH
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if ($userPath) {
    $filtered = ($userPath -split ';' | Where-Object { $_ -and ($_ -ne $InstallDir) }) -join ';'
    [Environment]::SetEnvironmentVariable('Path', $filtered, 'User')
}

# Remove installed binary & config
if (Test-Path $InstallDir) { Remove-Item $InstallDir -Recurse -Force }
if (Test-Path $ConfigDir)  { Remove-Item $ConfigDir  -Recurse -Force }

Write-Host '  LockIn has been removed.' -ForegroundColor Green
Write-Host ''
