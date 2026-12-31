# Muestra el sitio en esta computadora:  http://localhost:8018
#   .\ver.ps1              construye la versión final y la sirve
#   .\ver.ps1 -Rapido      compila en segundos, para ir viendo cambios
#   .\ver.ps1 -SoloServir  sirve lo último que se construyó
param([switch]$Rapido, [switch]$SoloServir, [int]$Puerto = 8018)
$ErrorActionPreference = 'Stop'
# En esta PC conviven dos toolchains; este proyecto necesita el que trae wasm32 (no cambiar el predeterminado).
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-gnu'
# Lo compilado va fuera de la carpeta del proyecto.
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'lospradoshn-sitio'
$op = @('--puerto', $Puerto)
if ($Rapido) { $op += '--rapido' }
if ($SoloServir) { $op += 'servir' }
Push-Location $PSScriptRoot
try { & cargo run -q -p taller -- @op } finally { Pop-Location }
