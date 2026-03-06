#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$PROJECT_DIR"

cargo doc --workspace --no-deps

echo "Generated docs at: $PROJECT_DIR/target/doc"
