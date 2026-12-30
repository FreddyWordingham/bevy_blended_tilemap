#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

target=wasm32-unknown-unknown
target_dir=${CARGO_TARGET_DIR:-target}
cargo build --locked --release --target "$target" --target-dir "$target_dir"

# Always package a fresh copy of the site so removed files stay out of the deployment.
out=$(mktemp -d ./dist.XXXXXXXX)
trap 'rm -rf "$out"' EXIT
cp -R site/. "$out/"
cp ../assets/atlas.png "$out/"
wasm-bindgen --target web --remove-name-section --no-typescript --out-name tilemap --out-dir "$out" \
    "$target_dir/$target/release/blended_tilemap_web.wasm"

rm -rf dist
mv "$out" dist
