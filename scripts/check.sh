#!/usr/bin/env bash
# Run exactly what CI runs, before you push. If this is green, CI will be green.
set -euo pipefail
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-run
if compgen -G "projects/*/Cargo.toml" > /dev/null; then
  # Keep this line identical to the "Run tests" step in .github/workflows/ci.yml
  cargo test --workspace --exclude m01-basics
fi
echo "All checks passed."