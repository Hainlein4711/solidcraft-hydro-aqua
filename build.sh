#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/hydro_aqua.wasm -o hydro-aqua/hydro-aqua.wasm
"$CLI" plugin check hydro-aqua
"$CLI" plugin test hydro-aqua --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs hydro-aqua
rm -f hydro-aqua.zip
(cd hydro-aqua && zip -rq ../hydro-aqua.zip plugin.json hydro-aqua.wasm icons)
echo "done: hydro-aqua.zip"