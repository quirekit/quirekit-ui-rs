#!/bin/sh
# Build the component gallery for a browser.
#
# Usage: scripts/web-gallery.sh [OUT]   writes a static site to OUT, target/web-gallery by default.
# Needs the wasm target and wasm-bindgen:
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version 0.2.130 --locked
# wasm-opt is left out: the file gets smaller, but what a browser downloads after brotli gets larger.
set -eu
cd "$(dirname "$0")/.."
out=${1:-target/web-gallery}
target=wasm32-unknown-unknown
app=apps/gallery-web

# Laying out nested elements in a browser needs more stack than the usual 1 MB.
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS='-C link-arg=-zstack-size=8388608' \
    cargo build --locked --profile web --target "$target" --target-dir target -p quirekit-gallery-web

mkdir -p "$out/fonts"
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-dir "$out" --out-name gallery \
    "target/$target/web/quirekit_gallery_web.wasm"
cp "$app"/www/* "$out/"
cp "$app"/fonts/* "$out/fonts/"
cp apps/gallery/assets/app-icon.svg "$out/icon.svg"
ls -l "$out"
