#!/usr/bin/env bash
# Build the demo for release with trunk and report .wasm size raw and gzipped.
set -euo pipefail
cd "$(dirname "$0")/.."

trunk build --release
wasm=$(ls dist/*_bg.wasm | head -n 1)
raw=$(wc -c < "$wasm")
gz=$(gzip -9 -c "$wasm" | wc -c)
printf "wasm: %s
raw:  %d bytes (%.1f KB)
gzip: %d bytes (%.1f KB)
"     "$wasm" "$raw" "$(awk "BEGIN {print $raw/1024}")" "$gz" "$(awk "BEGIN {print $gz/1024}")"
