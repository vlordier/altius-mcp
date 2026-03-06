#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd)"
BINARY="$PROJECT_DIR/target/release/altius-mcp"

if [[ -x "$BINARY" ]]; then
  exec "$BINARY"
fi

exec cargo run --quiet --manifest-path "$PROJECT_DIR/Cargo.toml"
