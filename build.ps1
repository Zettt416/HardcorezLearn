$ErrorActionPreference = "Stop"

$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ($env:Path -notlike "*$cargoBin*") {
    $env:Path = "$cargoBin;$env:Path"
}
$env:CARGO_TARGET_DIR = "D:\cargo-target"

$repoRoot = $PSScriptRoot
$srcExe = "D:\cargo-target\release\hardcorez-learn.exe"
$installDir = "D:\HardcorezLearnData\bin"
$destExe = Join-Path $installDir "HardcorezLearn.exe"
$iconPath = Join-Path $repoRoot "src-tauri\icons\icon.ico"
$shortcutPath = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Hardcorez Learn.lnk"

$running = Get-Process -Name "HardcorezLearn" -ErrorAction SilentlyContinue
if ($running) {
    throw "HardcorezLearn.exe sedang berjalan. Tutup dulu aplikasinya sebelum menjalankan .\build.ps1."
}

Set-Location $repoRoot
pnpm tauri build --no-bundle
if ($LASTEXITCODE -ne 0) {
    throw "Build Tauri gagal (exit code $LASTEXITCODE)."
}

New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Copy-Item -Force $srcExe $destExe

$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut($shortcutPath)
$shortcut.TargetPath = $destExe
$shortcut.WorkingDirectory = $installDir
$shortcut.IconLocation = "$iconPath,0"
$shortcut.Description = "HardcorezLearn — Offline Verified Study Desk"
$shortcut.Save()

Write-Host "Installed: $destExe"
Write-Host "Shortcut:  $shortcutPath"
