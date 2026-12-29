# Installs the release build of Lanjut for the current user: the exe in
# %LOCALAPPDATA%\Programs\Lanjut and a shortcut in the Start menu. It needs no
# administrator. Résumés live in %APPDATA%\Lanjut, and this script never
# touches them.
#
#   powershell -ExecutionPolicy Bypass -File apps\desktop\scripts\install.ps1
#   powershell -ExecutionPolicy Bypass -File apps\desktop\scripts\install.ps1 -Uninstall

param(
    [string]$Source = (Join-Path $PSScriptRoot "..\target\release\lanjut.exe"),
    [string]$Folder = (Join-Path $env:LOCALAPPDATA "Programs\Lanjut"),
    [string]$StartMenu = [Environment]::GetFolderPath("Programs"),
    [switch]$Uninstall
)

$ErrorActionPreference = "Stop"
$exe = Join-Path $Folder "lanjut.exe"
$shortcut = Join-Path $StartMenu "Lanjut.lnk"

if ($Uninstall) {
    foreach ($file in @($shortcut, $exe)) {
        if (Test-Path -LiteralPath $file) { Remove-Item -LiteralPath $file }
    }
    if ((Test-Path -LiteralPath $Folder) -and -not (Get-ChildItem -LiteralPath $Folder -Force)) {
        Remove-Item -LiteralPath $Folder
    }
    "Lanjut is removed. Your resumes stay in $(Join-Path $env:APPDATA 'Lanjut')."
    return
}

if (-not (Test-Path -LiteralPath $Source)) {
    throw "There is no release build at $Source. Run: cargo build --release"
}

New-Item -ItemType Directory -Force -Path $Folder | Out-Null
Copy-Item -LiteralPath $Source -Destination $exe -Force

$link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
$link.TargetPath = $exe
$link.WorkingDirectory = $Folder
$link.Description = "ATS-safe resume builder"
$link.Save()

"Lanjut is installed in $Folder. Open it from the Start menu."
