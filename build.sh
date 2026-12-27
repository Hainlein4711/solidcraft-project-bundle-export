#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/project_bundle_export.wasm -o project-bundle-export/project-bundle-export.wasm
"$CLI" plugin check project-bundle-export
"$CLI" plugin test project-bundle-export --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs project-bundle-export
rm -f project-bundle-export.zip
(cd project-bundle-export && zip -rq ../project-bundle-export.zip plugin.json project-bundle-export.wasm icons)
echo "done: project-bundle-export.zip"
