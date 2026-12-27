# Downloads ANGLE for Windows (x64 and arm64) from kivy/angle-builder (chromium-7151_rev2).
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
Set-Location $PSScriptRoot
$tag = "chromium-7151_rev2"

function Fetch-Angle([string]$Name, [string]$Out, [string]$Sha256) {
    $tgz = Join-Path ([IO.Path]::GetTempPath()) "angle-$Name.tar.gz"
    Invoke-WebRequest "https://github.com/kivy/angle-builder/releases/download/$tag/angle-$Name.tar.gz" -OutFile $tgz -UseBasicParsing
    if ((Get-FileHash $tgz -Algorithm SHA256).Hash -ne $Sha256) { throw "Checksum mismatch for $Name" }
    New-Item -ItemType Directory -Force $Out | Out-Null
    # Windows 10+ ships bsdtar as tar.exe
    tar -xzf $tgz -C $Out ./libEGL.dll ./libGLESv2.dll ./LICENSE
    Remove-Item $tgz
    Write-Host "ANGLE installed in $Out"
}

Fetch-Angle "windows-x64"   "angle\windows-x86_64" "FD13DA4C77973F622E5417BF1EC4555995D5ECE475420D7AEF6EBAA43CCC715F"
Fetch-Angle "windows-arm64" "angle\windows-aarch64" "9C8A53FD1447F4A59EE1B7DB88F237AAEB5D7E1EEA2338404B9A38377A37E8C3"
