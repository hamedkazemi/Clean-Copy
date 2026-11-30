param([string]$Binary = (Join-Path $PSScriptRoot 'clean-copy.exe'))
$ErrorActionPreference = 'Stop'
$dir = Join-Path $env:LOCALAPPDATA 'Programs\CleanCopy'
$exe = Join-Path $dir 'clean-copy.exe'
New-Item -ItemType Directory -Force -Path $dir | Out-Null
if ((Resolve-Path -LiteralPath $Binary).Path -ne $exe) {
    Copy-Item -LiteralPath $Binary -Destination $exe -Force
}
$key = 'HKCU:\Software\Classes\Directory\shell\CleanCopy'
New-Item -Path "$key\command" -Force | Out-Null
Set-Item -LiteralPath $key -Value 'Clean Copy...'
New-ItemProperty -LiteralPath $key -Name Icon -Value $exe -Force | Out-Null
New-ItemProperty -LiteralPath $key -Name MultiSelectModel -Value Single -Force | Out-Null
Set-Item -LiteralPath "$key\command" -Value ('"{0}" copy "%1"' -f $exe)
$menu = [Environment]::GetFolderPath('Programs')
$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $menu 'Clean Copy.lnk'))
$shortcut.TargetPath = $exe
$shortcut.Save()
Write-Output "Installed. Right-click a folder, or open Clean Copy from Start for settings."

