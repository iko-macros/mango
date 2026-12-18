<#
.SYNOPSIS
    Install Mango for the current user.

.DESCRIPTION
    Downloads the latest Mango release from GitHub, installs mango.exe into
    %LOCALAPPDATA%\Mango, adds it to your user PATH, and creates a Start Menu
    shortcut. No administrator rights are needed.

    Usage (paste in PowerShell):
        irm https://raw.githubusercontent.com/iko-macros/mango/main/install.ps1 | iex

    Or run a local copy:
        powershell -ExecutionPolicy Bypass -File .\install.ps1
#>
$ErrorActionPreference = 'Stop'
$repo = 'iko-macros/mango'
$api = "https://api.github.com/repos/$repo/releases/latest"
$installDir = Join-Path $env:LOCALAPPDATA 'Mango'
$shortcutDir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'

Write-Host "Fetching latest Mango release..." -ForegroundColor Cyan
$release = Invoke-RestMethod -Uri $api -Headers @{ 'User-Agent' = 'Mango-Installer' }
$asset = $release.assets | Where-Object { $_.name -like 'mango*.zip' } | Select-Object -First 1
if (-not $asset) {
    $asset = $release.assets | Where-Object { $_.name -eq 'mango.exe' } | Select-Object -First 1
}
if (-not $asset) { throw "No release asset found in $repo." }

$tmpFile = Join-Path $env:TEMP $asset.name
Write-Host "Downloading $($asset.name) ($([math]::Round($asset.size/1MB,1)) MB)..." -ForegroundColor Cyan
Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $tmpFile -UseBasicParsing

New-Item -ItemType Directory -Force -Path $installDir | Out-Null
if ($asset.name -like '*.zip') {
    Expand-Archive -Path $tmpFile -DestinationPath $installDir -Force
} else {
    Copy-Item $tmpFile (Join-Path $installDir 'mango.exe') -Force
}

$exe = Join-Path $installDir 'mango.exe'
if (-not (Test-Path $exe)) { throw "Mango executable not found after extraction." }

# Add install dir to user PATH (idempotent)
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if ($userPath -notlike "*$installDir*") {
    $newPath = ($userPath.TrimEnd(';') + ';' + $installDir)
    [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
    $env:Path = $env:Path + ';' + $installDir
    Write-Host "Added $installDir to your user PATH." -ForegroundColor Green
}

# Start Menu shortcut
try {
    $shell = New-Object -ComObject WScript.Shell
    $shortcut = $shell.CreateShortcut((Join-Path $shortcutDir 'Mango.lnk'))
    $shortcut.TargetPath = $exe
    $shortcut.WorkingDirectory = $installDir
    $shortcut.Description = 'Mango music player'
    $shortcut.Save()
    Write-Host "Created Start Menu shortcut." -ForegroundColor Green
} catch {
    Write-Host "Could not create Start Menu shortcut: $_" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "Mango installed to $exe" -ForegroundColor Green
Write-Host "Launch it with: mango   (or from the Start Menu)"
