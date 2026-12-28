$ErrorActionPreference = 'Stop'

& {
    $Repo        = 'xKrysti4n/LockIn'
    $PwaUrl      = 'https://xkrysti4n.github.io/LockIn'
    $RawBase     = "https://raw.githubusercontent.com/$Repo/main"
    $InstallDir  = Join-Path $env:LOCALAPPDATA 'LockIn'
    $ExePath     = Join-Path $InstallDir 'lockin-agent.exe'
    $IcoPath     = Join-Path $InstallDir 'lockin.ico'
    $CmdPath     = Join-Path $InstallDir 'lockin.cmd'
    $UninstPath  = Join-Path $InstallDir 'uninstall.ps1'
    $ConfigDir   = Join-Path $env:APPDATA 'LockIn'
    $ConfigPath  = Join-Path $ConfigDir 'config.json'
    $UninstKey   = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\LockIn'

    # Windows PowerShell 5.1 (.NET 4.8) must use Tls12 explicitly (Tls13 flag breaks Schannel with GitHub CDN)
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

    Write-Host ''
    Write-Host '   _               _    ___       ' -ForegroundColor Yellow
    Write-Host '  | |    ___   ___| | _|_ _|_ __  ' -ForegroundColor Yellow
    Write-Host '  | |   / _ \ / __| |/ /| || ''_ \ ' -ForegroundColor DarkYellow
    Write-Host '  | |__| (_) | (__|   < | || | | |' -ForegroundColor DarkYellow
    Write-Host '  |_____\___/ \___|_|\_\___|_| |_|' -ForegroundColor DarkYellow
    Write-Host '  League of Legends Mobile Companion' -ForegroundColor Cyan
    Write-Host ''

    function Download-File {
        param(
            [Parameter(Mandatory = $true)][string]$Uri,
            [Parameter(Mandatory = $true)][string]$OutFile,
            [switch]$Optional
        )
        $curl = Get-Command 'curl.exe' -ErrorAction SilentlyContinue
        if ($curl) {
            $prevEap = $ErrorActionPreference
            $ErrorActionPreference = 'Continue'
            try {
                & $curl.Source -fsSL --retry 2 --connect-timeout 15 -o $OutFile $Uri 2>$null
                $code = $LASTEXITCODE
            } finally {
                $ErrorActionPreference = $prevEap
            }
            if ($code -eq 0 -and (Test-Path $OutFile)) { return $true }
            if ($Optional) {
                Remove-Item $OutFile -Force -ErrorAction SilentlyContinue
                return $false
            }
            throw "Failed to download $Uri (curl exit $code)"
        }
        try {
            Invoke-WebRequest -Uri $Uri -OutFile $OutFile -UseBasicParsing
            return $true
        } catch {
            if ($Optional) {
                Remove-Item $OutFile -Force -ErrorAction SilentlyContinue
                return $false
            }
            throw
        }
    }

    # 1. Resolve latest release metadata
    $VersionTag  = 'latest'
    $DownloadUrl = "https://github.com/$Repo/releases/latest/download/lockin-agent.exe"
    $ShaUrl      = "https://github.com/$Repo/releases/latest/download/lockin-agent.exe.sha256"

    Write-Host '  [1/5] Checking latest release on GitHub...' -ForegroundColor Cyan
    try {
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ 'User-Agent' = 'LockIn-Installer' }
        if ($release.tag_name) { $VersionTag = $release.tag_name }
        $exeAsset = $release.assets | Where-Object { $_.name -eq 'lockin-agent.exe' } | Select-Object -First 1
        $shaAsset = $release.assets | Where-Object { $_.name -eq 'lockin-agent.exe.sha256' } | Select-Object -First 1
        if ($exeAsset -and $exeAsset.browser_download_url) { $DownloadUrl = $exeAsset.browser_download_url }
        if ($shaAsset -and $shaAsset.browser_download_url) { $ShaUrl = $shaAsset.browser_download_url }
    } catch {
        Write-Host '        API lookup skipped; using direct latest release URL.' -ForegroundColor DarkGray
    }

    # 2. Stop running agent cleanly so binary can be replaced
    $running = Get-Process -Name 'lockin-agent' -ErrorAction SilentlyContinue
    if ($running) {
        Write-Host '  [i]   Stopping running lockin-agent.exe...' -ForegroundColor DarkGray
        $running | Stop-Process -Force
        Start-Sleep -Milliseconds 500
    }

    # 3. Download binary, checksum, icon, and local uninstaller
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    $TmpExe = "$ExePath.tmp"
    $TmpSha = "$ExePath.sha256"
    Remove-Item $TmpExe, $TmpSha -Force -ErrorAction SilentlyContinue

    Write-Host "  [2/5] Downloading lockin-agent.exe ($VersionTag)..." -ForegroundColor Cyan
    try {
        [void](Download-File -Uri $DownloadUrl -OutFile $TmpExe)
    } catch {
        Write-Host ''
        Write-Host '  [X] Could not download lockin-agent.exe from GitHub Releases.' -ForegroundColor Red
        Write-Host "      If a release was just tagged, wait ~2 min for the build to finish:" -ForegroundColor Yellow
        Write-Host "      https://github.com/$Repo/actions" -ForegroundColor White
        Write-Host ''
        throw
    }

    if (Download-File -Uri $ShaUrl -OutFile $TmpSha -Optional) {
        $expectedHash = ((Get-Content $TmpSha -Raw).Trim() -split '\s+')[0].ToUpperInvariant()
        $actualHash   = (Get-FileHash -Path $TmpExe -Algorithm SHA256).Hash.ToUpperInvariant()
        Remove-Item $TmpSha -Force -ErrorAction SilentlyContinue
        if ($expectedHash -and ($expectedHash -ne $actualHash)) {
            Remove-Item $TmpExe -Force -ErrorAction SilentlyContinue
            throw "SHA-256 verification failed! Expected $expectedHash, got $actualHash"
        }
        Write-Host '        SHA-256 checksum verified.' -ForegroundColor Green
    }

    Move-Item -Path $TmpExe -Destination $ExePath -Force
    [void](Download-File -Uri "$RawBase/web/public/lockin.ico" -OutFile $IcoPath -Optional)
    [void](Download-File -Uri "$RawBase/uninstall.ps1" -OutFile $UninstPath -Optional)

    # 4. Create `lockin` CLI wrapper (`lockin`, `lockin --mock`, `lockin local`, `lockin update`, `lockin uninstall`)
    Write-Host '  [3/5] Installing CLI commands & PWA config...' -ForegroundColor Cyan
    $cmdLines = @(
        '@echo off',
        'setlocal',
        'if /I "%~1"=="update" (',
        "  powershell -NoProfile -ExecutionPolicy Bypass -Command ""[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; irm '$RawBase/install.ps1' | iex""",
        '  exit /b %ERRORLEVEL%',
        ')',
        'if /I "%~1"=="uninstall" (',
        "  powershell -NoProfile -ExecutionPolicy Bypass -File ""$UninstPath""",
        '  exit /b %ERRORLEVEL%',
        ')',
        'if /I "%~1"=="local" (',
        '  shift',
        "  start `"`" /B `"$ExePath`" %2 %3 %4 %5 %6 %7 %8 %9",
        '  exit /b 0',
        ')',
        "if `"%~1`"==`"`" (start `"`" /B `"$ExePath`" --tunnel) else (start `"`" /B `"$ExePath`" --tunnel %*)"
    )
    Set-Content -Path $CmdPath -Value ($cmdLines -join "`r`n") -Encoding ASCII

    # Pre-configure permanent GitHub Pages PWA URL while keeping any existing pairing token
    New-Item -ItemType Directory -Force -Path $ConfigDir | Out-Null
    $Utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    if (Test-Path $ConfigPath) {
        try {
            $rawCfg = [System.IO.File]::ReadAllText($ConfigPath).TrimStart([char]0xFEFF)
            $cfg = $rawCfg | ConvertFrom-Json
            $cfg | Add-Member -NotePropertyName 'pwaUrl' -NotePropertyValue $PwaUrl -Force
            [System.IO.File]::WriteAllText($ConfigPath, ($cfg | ConvertTo-Json), $Utf8NoBom)
        } catch {}
    } else {
        $bytes = New-Object byte[] 16
        [System.Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
        $token = ($bytes | ForEach-Object { $_.ToString('x2') }) -join ''
        $cfg = [ordered]@{
            token     = $token
            publicUrl = $null
            pwaUrl    = $PwaUrl
        }
        [System.IO.File]::WriteAllText($ConfigPath, ($cfg | ConvertTo-Json), $Utf8NoBom)
    }

    # 5. Update User PATH
    Write-Host '  [4/5] Adding LockIn to user PATH...' -ForegroundColor Cyan
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not $userPath) { $userPath = '' }
    $segments = $userPath -split ';' | Where-Object { $_ -ne '' }
    if ($segments -notcontains $InstallDir) {
        [Environment]::SetEnvironmentVariable('Path', (($segments + $InstallDir) -join ';'), 'User')
    }
    if (($env:Path -split ';') -notcontains $InstallDir) {
        $env:Path = "$env:Path;$InstallDir"
    }

    # 6. Start Menu shortcut + Windows Apps & Features registration (per-user HKCU, no admin required)
    Write-Host '  [5/5] Creating Start Menu shortcut & Windows App entry...' -ForegroundColor Cyan
    try {
        $startMenu = [Environment]::GetFolderPath('Programs')
        $lnkPath   = Join-Path $startMenu 'LockIn.lnk'
        $shell     = New-Object -ComObject WScript.Shell
        $shortcut  = $shell.CreateShortcut($lnkPath)
        $shortcut.TargetPath       = $ExePath
        $shortcut.Arguments        = '--tunnel'
        $shortcut.WorkingDirectory = $InstallDir
        $shortcut.Description      = 'LockIn - League of Legends Mobile Companion'
        if (Test-Path $IcoPath) { $shortcut.IconLocation = "$IcoPath,0" }
        $shortcut.Save()
    } catch {}

    try {
        $sizeKb = [int][math]::Ceiling((Get-Item $ExePath).Length / 1KB)
        $cleanVersion = $VersionTag.TrimStart('v')
        New-Item -Path $UninstKey -Force | Out-Null
        Set-ItemProperty -Path $UninstKey -Name 'DisplayName'     -Value 'LockIn'
        Set-ItemProperty -Path $UninstKey -Name 'DisplayVersion'  -Value $cleanVersion
        Set-ItemProperty -Path $UninstKey -Name 'Publisher'       -Value 'xKrysti4n'
        Set-ItemProperty -Path $UninstKey -Name 'URLInfoAbout'    -Value "https://github.com/$Repo"
        Set-ItemProperty -Path $UninstKey -Name 'InstallLocation' -Value $InstallDir
        Set-ItemProperty -Path $UninstKey -Name 'EstimatedSize'   -Value $sizeKb -Type DWord
        Set-ItemProperty -Path $UninstKey -Name 'NoModify'        -Value 1 -Type DWord
        Set-ItemProperty -Path $UninstKey -Name 'NoRepair'        -Value 1 -Type DWord
        if (Test-Path $IcoPath) {
            Set-ItemProperty -Path $UninstKey -Name 'DisplayIcon' -Value $IcoPath
        }
        $uninstCmd = if (Test-Path $UninstPath) {
            "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$UninstPath`""
        } else {
            "powershell.exe -NoProfile -ExecutionPolicy Bypass -Command `"[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; irm '$RawBase/uninstall.ps1' | iex`""
        }
        Set-ItemProperty -Path $UninstKey -Name 'UninstallString' -Value $uninstCmd
    } catch {}

    Write-Host ''
    Write-Host "  [OK] LockIn ($VersionTag) installed successfully!" -ForegroundColor Green
    Write-Host "       Installed to: $InstallDir" -ForegroundColor DarkGray
    Write-Host ''
    Write-Host '  Quick Commands:' -ForegroundColor White
    Write-Host '    lockin           ' -NoNewline -ForegroundColor Cyan
    Write-Host 'Start with League of Legends + auto-HTTPS QR' -ForegroundColor Gray
    Write-Host '    lockin --mock    ' -NoNewline -ForegroundColor Cyan
    Write-Host 'Demo Ready Check, Champ Select & Runes without LoL' -ForegroundColor Gray
    Write-Host '    lockin update    ' -NoNewline -ForegroundColor Cyan
    Write-Host 'Update to the latest GitHub Release' -ForegroundColor Gray
    Write-Host '    lockin uninstall ' -NoNewline -ForegroundColor Cyan
    Write-Host 'Cleanly uninstall LockIn' -ForegroundColor Gray
    Write-Host ''
    Write-Host '  Tip: You can also launch "LockIn" from the Windows Start Menu.' -ForegroundColor DarkGray
    Write-Host ''
}
