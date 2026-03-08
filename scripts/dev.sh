#!/usr/bin/env bash
set -euo pipefail

echo "Starting dev server..."
RUST_LOG=debug cargo run --bin app -- --port 3000
