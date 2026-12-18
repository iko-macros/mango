<#
.SYNOPSIS
    Build a release of Mango and stage the distributable files in .\dist.

.DESCRIPTION
    Runs `cargo build --release` and copies mango.exe into dist\mango.exe and
    dist\mango-windows-x64.zip. Use this to produce a release locally; GitHub
    releases are normally built by .github\workflows\release.yml on tag pushes.
#>
param(
    [string]$Target = 'x86_64-pc-windows-msvc'
)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

Write-Host "Building release for $Target..." -ForegroundColor Cyan
& cargo build --release --locked --target $Target
if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)." }

$exe = Join-Path (Join-Path 'target' $Target) 'release\mango.exe'
if (-not (Test-Path $exe)) { throw "Built executable not found: $exe" }

New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item $exe (Join-Path 'dist' 'mango.exe') -Force
Compress-Archive -Path (Join-Path 'dist' 'mango.exe') -DestinationPath (Join-Path 'dist' 'mango-windows-x64.zip') -Force
Copy-Item 'install.ps1' (Join-Path 'dist' 'install.ps1') -Force

Write-Host "Done. Release files are in .\dist:" -ForegroundColor Green
Get-ChildItem dist | Select-Object Name, @{ n = 'Size'; e = { "{0:N1} MB" -f ($_.Length / 1MB) } }
