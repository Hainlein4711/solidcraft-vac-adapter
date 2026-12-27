#!/usr/bin/env bash
# Builds the component, checks and tests the package and packs vac-adapter.zip (without tests).
# Needs: Rust with wasm32-unknown-unknown, wasm-tools, solidcraft-cli (on PATH or in $SOLIDCRAFT_CLI).
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/vac_adapter.wasm -o vac-adapter/vac-adapter.wasm
"$CLI" plugin check vac-adapter
"$CLI" plugin test vac-adapter --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs vac-adapter
rm -f vac-adapter.zip
(cd vac-adapter && zip -rq ../vac-adapter.zip plugin.json vac-adapter.wasm icons choices)
echo "done: vac-adapter.zip"
