#!/usr/bin/env bash
# Copies dx's web release into builds/dioxus/ with paths relative to the page, so the build runs
# from any sub-path (dx writes `/./assets/…`). Only the files the page loads are copied: dx keeps
# earlier builds' hashed files in its output. Run after `dx build --platform web --release` with
# the same CARGO_TARGET_DIR.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
pub="${CARGO_TARGET_DIR:-$here/target}/dx/mail-dioxus/release/web/public"
out="$here/../builds/dioxus"
mkdir -p "$out/assets"
js="$(grep -o 'assets/[^"]*\.js' "$pub/index.html" | head -1)"
wasm="$(grep -ao 'assets/[^"]*\.wasm' "$pub/$js" | head -1)"
cp "$pub/index.html" "$out/index.html"
cp "$pub/$js" "$out/$js"
cp "$pub/$wasm" "$out/$wasm"
sed -i 's#"/\./assets/#"./assets/#g; s#"/assets/#"./assets/#g' "$out/index.html" "$out/$js"
