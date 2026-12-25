$ErrorActionPreference = 'SilentlyContinue'

$InstallDir = Join-Path $env:LOCALAPPDATA 'LockIn'
$ConfigDir  = Join-Path $env:APPDATA 'LockIn'
$StartMenu  = [Environment]::GetFolderPath('Programs')
$LnkPath    = Join-Path $StartMenu 'LockIn.lnk'

Write-Host ''
Write-Host '  Uninstalling LockIn...' -ForegroundColor Yellow

Get-Process -Name 'lockin-agent' | Stop-Process -Force
Start-Sleep -Milliseconds 400

Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'LockInAgent'

if (Test-Path $LnkPath) { Remove-Item $LnkPath -Force }

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if ($userPath) {
    $filtered = ($userPath -split ';' | Where-Object { $_ -and ($_ -ne $InstallDir) }) -join ';'
    [Environment]::SetEnvironmentVariable('Path', $filtered, 'User')
}

if (Test-Path $InstallDir) { Remove-Item $InstallDir -Recurse -Force }
if (Test-Path $ConfigDir)  { Remove-Item $ConfigDir  -Recurse -Force }

Write-Host '  LockIn has been removed.' -ForegroundColor Green
Write-Host ''
