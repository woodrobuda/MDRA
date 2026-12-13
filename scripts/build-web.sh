#!/bin/sh
# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
set -eu
cd "$(dirname "$0")/.."
cargo build -p mdra-wasm --release --target wasm32-unknown-unknown
mkdir -p web/pkg web/pkg-node
wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/mdra_wasm.wasm
wasm-bindgen --target nodejs --out-dir web/pkg-node target/wasm32-unknown-unknown/release/mdra_wasm.wasm
cp web/pkg-node/mdra_wasm.js web/pkg-node/mdra_wasm.cjs
node scripts/bundle-html.mjs
