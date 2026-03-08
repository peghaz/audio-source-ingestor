#!/usr/bin/env bash
set -euo pipefail

# Render PlantUML diagrams to PNG/SVG
# Requires: plantuml (apt install plantuml / brew install plantuml)

DOCS_DIR="$(cd "$(dirname "$0")/../docs" && pwd)"
OUTPUT_DIR="${DOCS_DIR}/rendered"
mkdir -p "$OUTPUT_DIR"

for puml in "$DOCS_DIR"/**/*.puml "$DOCS_DIR"/*.puml; do
    [ -f "$puml" ] || continue
    echo "Rendering: $puml"
    plantuml -tsvg -o "$OUTPUT_DIR" "$puml"
done

echo "Done. Output in: $OUTPUT_DIR"
