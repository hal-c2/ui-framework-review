#!/usr/bin/env bash
# Builds app/mail.declare with Declare's own compiler, twice: the DOM renderer into
# ../builds/declare and the canvas renderer into ../builds/declare-canvas. Both share this
# source. Declare is not vendored: the first run clones it at the pinned commit (v0.7.1) into
# upstream/ (git-ignored) and runs npm install there. DECLARE_URL may name a local clone.
#   declare/build.sh [dom|canvas|both]
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
DECLARE_URL=${DECLARE_URL:-https://github.com/davidtemkin/declarelang.git}
DECLARE_REV=6b3607c9cc8bbf52e4bf047bc3bd8cba129fe8bf
WHICH=${1:-both}
if [ ! -d "$HERE/upstream/.git" ]; then
  git clone "$DECLARE_URL" "$HERE/upstream"
  git -C "$HERE/upstream" checkout --detach "$DECLARE_REV"
  (cd "$HERE/upstream" && npm install)
fi
[ "$(git -C "$HERE/upstream" rev-parse HEAD)" = "$DECLARE_REV" ] || { echo "upstream is not at $DECLARE_REV" >&2; exit 1; }
cd "$HERE"
[ -d node_modules/postal-mime ] || npm install
# The corpus icons, beside the program so `source = "icons/…"` finds them.
mkdir -p app/icons
cp ../corpus/icons/*.svg app/icons/

build() { # <out> <canvas: true|false> [declarec flags…]
  local out=$1 canvas=$2; shift 2
  node upstream/tools/declarec.mjs app/mail.declare -o "$out" "$@"
  # postal-mime parses the store in workers; the worker is its own bundle.
  upstream/node_modules/.bin/esbuild app/worker.ts --bundle --format=esm --minify \
    --outfile="$out/mime-worker.js" --log-level=warning
  # The page's own module, which mounts the HTML frame into the "mail" DOMIsland; it hides
  # the island under Dialogs and Menus only on the canvas renderer.
  upstream/node_modules/.bin/esbuild app/host.ts --bundle --format=esm --minify \
    --define:CANVAS="$canvas" --outfile="$out/mail-host.js" --log-level=warning
  grep -q mail-host.js "$out/index.html" ||
    printf '<script type="module" src="./mail-host.js"></script>\n' >> "$out/index.html"
  mkdir -p "$out/icons"
  cp app/icons/*.svg "$out/icons/"
}
case $WHICH in
  dom) build ../builds/declare false ;;
  canvas) build ../builds/declare-canvas true --render=canvas ;;
  both) build ../builds/declare false; build ../builds/declare-canvas true --render=canvas ;;
esac
echo "run: node harness/web/server.mjs builds/declare <port> --store <store>"
