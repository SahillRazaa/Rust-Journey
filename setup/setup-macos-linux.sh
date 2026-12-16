#!/usr/bin/env bash
# Rust journey setup for macOS and Linux.
# Run from the repo root:  bash setup/setup-macos-linux.sh
set -euo pipefail

say() { printf "\n\033[1;36m==> %s\033[0m\n" "$1"; }

OS="$(uname -s)"

# 1. System build tools (Rust needs a C linker)
if [ "$OS" = "Darwin" ]; then
  say "Checking Xcode Command Line Tools (linker + git)"
  if ! xcode-select -p >/dev/null 2>&1; then
    xcode-select --install || true
    echo "Finish the Xcode tools installer popup, then re-run this script."
    exit 0
  fi
elif [ "$OS" = "Linux" ]; then
  say "Installing build essentials (needs sudo)"
  if command -v apt-get >/dev/null 2>&1; then
    sudo apt-get update && sudo apt-get install -y build-essential pkg-config libssl-dev git curl
  elif command -v dnf >/dev/null 2>&1; then
    sudo dnf install -y gcc gcc-c++ make pkgconf-pkg-config openssl-devel git curl
  elif command -v pacman >/dev/null 2>&1; then
    sudo pacman -S --needed --noconfirm base-devel openssl git curl
  else
    echo "Unknown package manager: install a C compiler, pkg-config, OpenSSL headers and git yourself."
  fi
fi

# 2. rustup: the official toolchain manager (never install Rust via Homebrew/apt for this course)
if ! command -v rustup >/dev/null 2>&1; then
  say "Installing rustup + stable Rust"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
fi
# shellcheck disable=SC1091
source "$HOME/.cargo/env"

say "Updating toolchain and components"
rustup update stable
rustup component add rustfmt clippy rust-analyzer rust-src

# 3. Developer tools used throughout the course
say "Installing cargo tools (first build takes a few minutes)"
cargo install --locked cargo-binstall || true
# binstall downloads prebuilt binaries instead of compiling them, much faster
cargo binstall -y bacon cargo-nextest cargo-expand cargo-audit || \
  cargo install --locked bacon cargo-nextest cargo-expand cargo-audit

say "Done. Now run:  bash setup/verify.sh"
