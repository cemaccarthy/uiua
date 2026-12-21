#!/usr/bin/env bash
# Rebuilds uiua.wasm and uiua.js in the folder above.
# Needs: rustup target add wasm32-unknown-unknown, wasm-bindgen-cli (same version as in Cargo.lock), binaryen (wasm-opt).
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target no-modules --no-typescript --out-dir pkg target/wasm32-unknown-unknown/release/uiua_web.wasm
wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals \
  --enable-reference-types --enable-multivalue -o ../uiua.wasm pkg/uiua_web_bg.wasm
cp pkg/uiua_web.js ../uiua.js
echo "Built ../uiua.wasm and ../uiua.js"
