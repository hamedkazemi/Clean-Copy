param([string]$WixBin = "${env:ProgramFiles(x86)}\WiX Toolset v3.14\bin")
$ErrorActionPreference = 'Stop'
$root = (Get-Item $PSScriptRoot).Parent.Parent.FullName
$build = Join-Path $root 'target\windows-installer'
$binary = Get-Item -LiteralPath (Join-Path $root 'target\release\clean-copy.exe')
$version = ($binary.VersionInfo.ProductVersion -split '\+')[0]
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw "Unexpected executable version: $version" }
$msi = Join-Path $build "Clean-Copy-$version-x64.msi"
New-Item -ItemType Directory -Force -Path $build | Out-Null
$license = (Get-Content -Raw -LiteralPath (Join-Path $root 'LICENSE')).Trim()
$rtf = '{\rtf1\ansi ' + ($license -replace '\r?\n', '\par ') + '}'
$licensePath = Join-Path $build 'license.rtf'
Set-Content -LiteralPath $licensePath -Value $rtf -Encoding ascii
$obj = Join-Path $build 'setup.wixobj'
& "$WixBin\candle.exe" -nologo -arch x64 "-dVersion=$version" "-dBinaryPath=$($binary.FullName)" "-dIconPath=$PSScriptRoot\clean-copy.ico" "-dLicensePath=$licensePath" -out $obj "$PSScriptRoot\setup.wxs"
if ($LASTEXITCODE) { throw "WiX compilation failed ($LASTEXITCODE)" }
& "$WixBin\light.exe" -nologo -sval -ext WixUIExtension -out $msi $obj
if ($LASTEXITCODE) { throw "WiX linking failed ($LASTEXITCODE)" }
Write-Output $msi
