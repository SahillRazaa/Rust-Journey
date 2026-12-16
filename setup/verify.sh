#!/usr/bin/env bash
# Checks that every tool the course needs is installed and the workspace builds.
set -uo pipefail
ok=0; bad=0
check() {
  if command -v "$1" >/dev/null 2>&1; then
    printf "  \033[32m✔\033[0m %-14s %s\n" "$1" "$($1 --version 2>/dev/null | head -n1)"; ok=$((ok+1))
  else
    printf "  \033[31m✘\033[0m %-14s missing\n" "$1"; bad=$((bad+1))
  fi
}
echo "Toolchain:"
for t in rustup rustc cargo rustfmt cargo-clippy rust-analyzer git; do check "$t"; done
echo "Course tools:"
for t in bacon cargo-nextest cargo-expand cargo-audit; do check "$t"; done

echo
echo "Building the workspace..."
if cargo build --workspace --quiet; then
  echo "  ✔ workspace compiles"
else
  echo "  ✘ workspace failed to build"; bad=$((bad+1))
fi

echo
if [ "$bad" -eq 0 ]; then
  echo "All good ($ok tools). Start Module 1 with:  cargo m1"
else
  echo "$bad problem(s). Fix them, or send me this output."
  exit 1
fi
