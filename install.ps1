$ErrorActionPreference = 'Stop'

$Repo       = 'xKrysti4n/LockIn'
$PwaUrl     = 'https://xkrysti4n.github.io/LockIn'
$InstallDir = Join-Path $env:LOCALAPPDATA 'LockIn'
$ExePath    = Join-Path $InstallDir 'lockin-agent.exe'
$CmdPath    = Join-Path $InstallDir 'lockin.cmd'
$ConfigDir  = Join-Path $env:APPDATA 'LockIn'
$ConfigPath = Join-Path $ConfigDir 'config.json'

Write-Host ''
Write-Host '  ============================================' -ForegroundColor DarkYellow
Write-Host '    LockIn Installer (Windows)' -ForegroundColor Yellow
Write-Host '  ============================================' -ForegroundColor DarkYellow
Write-Host ''

# Use TLS 1.2 on Windows PowerShell 5.1 (.NET 4.8 breaks on Tls13 flag with GitHub CDN)
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

# 1. Resolve latest release download URL
$DownloadUrl = "https://github.com/$Repo/releases/latest/download/lockin-agent.exe"
$VersionTag  = 'latest'
try {
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ 'User-Agent' = 'LockIn-Installer' }
    if ($release.tag_name) { $VersionTag = $release.tag_name }
    $asset = $release.assets | Where-Object { $_.name -eq 'lockin-agent.exe' } | Select-Object -First 1
    if ($asset -and $asset.browser_download_url) {
        $DownloadUrl = $asset.browser_download_url
    }
} catch {
    Write-Host '  [i] Checking direct latest release URL...' -ForegroundColor DarkGray
}

# 2. Stop existing instance if running
$running = Get-Process -Name 'lockin-agent' -ErrorAction SilentlyContinue
if ($running) {
    Write-Host '  [i] Stopping running lockin-agent.exe...' -ForegroundColor Cyan
    $running | Stop-Process -Force
    Start-Sleep -Milliseconds 500
}

# 3. Download binary (prefer built-in Windows curl.exe, fallback to Invoke-WebRequest)
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$TmpPath = "$ExePath.tmp"
if (Test-Path $TmpPath) { Remove-Item $TmpPath -Force -ErrorAction SilentlyContinue }

Write-Host "  [1/4] Downloading lockin-agent.exe ($VersionTag)..." -ForegroundColor Cyan
$curlCmd = Get-Command 'curl.exe' -ErrorAction SilentlyContinue
if ($curlCmd) {
    & $curlCmd.Source -fSL --retry 2 -o $TmpPath $DownloadUrl
    if ($LASTEXITCODE -ne 0) {
        throw "Download failed (HTTP error from $DownloadUrl). Check https://github.com/$Repo/releases"
    }
} else {
    Invoke-WebRequest -Uri $DownloadUrl -OutFile $TmpPath -UseBasicParsing
}
Move-Item -Path $TmpPath -Destination $ExePath -Force

# 4. Create `lockin` CLI wrapper (defaults to --tunnel for zero-config HTTPS PWA)
$cmdContent = "@echo off`r`n`"$ExePath`" --tunnel %*`r`n"
Set-Content -Path $CmdPath -Value $cmdContent -Encoding ASCII

# 5. Pre-configure permanent GitHub Pages PWA URL (preserving existing token)
Write-Host '  [2/4] Configuring PWA pairing defaults...' -ForegroundColor Cyan
New-Item -ItemType Directory -Force -Path $ConfigDir | Out-Null
if (Test-Path $ConfigPath) {
    try {
        $cfg = Get-Content $ConfigPath -Raw | ConvertFrom-Json
        $cfg | Add-Member -NotePropertyName 'pwaUrl' -NotePropertyValue $PwaUrl -Force
        $cfg | ConvertTo-Json | Set-Content -Path $ConfigPath -Encoding UTF8
    } catch {
        # Agent will recreate valid config on startup
    }
} else {
    $bytes = New-Object byte[] 16
    [System.Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
    $token = ($bytes | ForEach-Object { $_.ToString('x2') }) -join ''
    $cfg = [ordered]@{
        token     = $token
        publicUrl = $null
        pwaUrl    = $PwaUrl
    }
    $cfg | ConvertTo-Json | Set-Content -Path $ConfigPath -Encoding UTF8
}

# 6. Add install directory to User PATH
Write-Host '  [3/4] Adding LockIn to user PATH...' -ForegroundColor Cyan
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not $userPath) { $userPath = '' }
$segments = $userPath -split ';' | Where-Object { $_ -ne '' }
if ($segments -notcontains $InstallDir) {
    $newPath = ($segments + $InstallDir) -join ';'
    [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
}
if (($env:Path -split ';') -notcontains $InstallDir) {
    $env:Path = "$env:Path;$InstallDir"
}

# 7. Create Start Menu shortcut
Write-Host '  [4/4] Creating Start Menu shortcut...' -ForegroundColor Cyan
try {
    $startMenu = [Environment]::GetFolderPath('Programs')
    $lnkPath   = Join-Path $startMenu 'LockIn.lnk'
    $shell     = New-Object -ComObject WScript.Shell
    $shortcut  = $shell.CreateShortcut($lnkPath)
    $shortcut.TargetPath       = $ExePath
    $shortcut.Arguments        = '--tunnel'
    $shortcut.WorkingDirectory = $InstallDir
    $shortcut.Description      = 'LockIn - League of Legends Mobile Companion'
    $shortcut.Save()
} catch {
    Write-Host '  [!] Could not create Start Menu shortcut (CLI still works).' -ForegroundColor Yellow
}

Write-Host ''
Write-Host '  LockIn installed successfully!' -ForegroundColor Green
Write-Host "  Location: $ExePath" -ForegroundColor DarkGray
Write-Host ''
Write-Host '  Run now:' -ForegroundColor White
Write-Host '    lockin          ' -NoNewline -ForegroundColor Cyan
Write-Host '# Live League of Legends + auto-HTTPS QR' -ForegroundColor Gray
Write-Host '    lockin --mock   ' -NoNewline -ForegroundColor Cyan
Write-Host '# Test full Ready Check / Champ Select flow without LoL' -ForegroundColor Gray
Write-Host ''
Write-Host '  You can also launch "LockIn" from the Windows Start Menu.' -ForegroundColor DarkGray
Write-Host ''
