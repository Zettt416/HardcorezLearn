$ErrorActionPreference = "Stop"

$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ($env:Path -notlike "*$cargoBin*") {
    $env:Path = "$cargoBin;$env:Path"
}
$env:CARGO_TARGET_DIR = "D:\cargo-target"

Set-Location $PSScriptRoot
pnpm tauri dev
