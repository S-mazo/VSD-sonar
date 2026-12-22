$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$PluginDir = Join-Path $Root "com.smazo.sonar-volume.sdPlugin"
$BinDir = Join-Path $PluginDir "bin"
$ExeSrc = Join-Path $Root "target\release\sonar-volume-plugin.exe"
$ExeDst = Join-Path $BinDir "sonar-volume-plugin.exe"
$InstallRoot = Join-Path $env:APPDATA "HotSpot\StreamDock\plugins"
$InstallDir = Join-Path $InstallRoot "com.smazo.sonar-volume.sdPlugin"

Write-Host "Building release binary..."
Push-Location $Root
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
} finally {
    Pop-Location
}

New-Item -ItemType Directory -Force -Path $BinDir | Out-Null
Copy-Item -Force -Path $ExeSrc -Destination $ExeDst

if (-not (Test-Path $InstallRoot)) {
    New-Item -ItemType Directory -Force -Path $InstallRoot | Out-Null
}
if (Test-Path $InstallDir) {
    Remove-Item -Recurse -Force -Path $InstallDir
}
Copy-Item -Recurse -Force -Path $PluginDir -Destination $InstallDir

Write-Host "Installed to: $InstallDir"
Get-ChildItem -Recurse -File $InstallDir | Select-Object FullName, Length
