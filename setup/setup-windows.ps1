# Rust journey setup for Windows 10/11 (PowerShell, run as your normal user).
#   powershell -ExecutionPolicy Bypass -File setup\setup-windows.ps1
$ErrorActionPreference = "Stop"

Write-Host "==> Installing Visual Studio C++ Build Tools (the MSVC linker Rust uses)" -ForegroundColor Cyan
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

Write-Host "==> Installing Git and rustup" -ForegroundColor Cyan
winget install --id Git.Git -e
winget install --id Rustlang.Rustup -e

# Make cargo visible in this session
$env:Path += ";$env:USERPROFILE\.cargo\bin"

rustup default stable
rustup update stable
rustup component add rustfmt clippy rust-analyzer rust-src

Write-Host "==> Installing cargo tools" -ForegroundColor Cyan
cargo install --locked cargo-binstall
cargo binstall -y bacon cargo-nextest cargo-expand cargo-audit

Write-Host "==> Done. Open a NEW terminal, then run: cargo m1" -ForegroundColor Green
