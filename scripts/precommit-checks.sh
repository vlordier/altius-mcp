#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$PROJECT_DIR"

echo "[pre-commit] running rustfmt check"
cargo fmt --all -- --check

echo "[pre-commit] running clippy"
cargo clippy --all-targets --all-features -- -D warnings

echo "[pre-commit] running cargo check"
cargo check

echo "[pre-commit] running shell checks"
if find scripts -type f -name "*.sh" | grep -q .; then
  if command -v shellcheck >/dev/null 2>&1; then
    find scripts -type f -name "*.sh" -print0 | xargs -0 shellcheck
  else
    echo "[pre-commit] shellcheck not found, skipping shellcheck"
  fi

  if command -v shfmt >/dev/null 2>&1; then
    find scripts -type f -name "*.sh" -print0 | xargs -0 shfmt -d
  else
    echo "[pre-commit] shfmt not found, skipping shfmt check"
  fi
fi

echo "[pre-commit] all checks passed"
