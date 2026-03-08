#!/usr/bin/env bash
set -euo pipefail

echo "Running formatter..."
cargo fmt --all -- --check

echo "Running clippy..."
cargo clippy --workspace -- -D warnings

echo "Lint passed."
