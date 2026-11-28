#!/usr/bin/env bash
# Builds app/ (the Ljós inbox, ../ljos, with one file changed: see NOTES.md) into dist/ with
# ljos-web's own production path: `mise run build:site` in a ljos-web clone (qmlc + the site
# builder).
#
#   LJOS_WEB_DIR=<clone of hal-c2/ljos-web> ljos-web/build.sh
#
# The measurements used ljos-web e7fa0c3015ce71c0b7810cc4c3ac92f7adab63b2, with `mise run
# packages` (pnpm install) run once in the clone.
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
: "${LJOS_WEB_DIR:?set LJOS_WEB_DIR to a clone of hal-c2/ljos-web (see README.md)}"
[ -f "$HERE/app/data/issues.json" ] || "$HERE/../bin/data.sh"
LJOS_WEB_DIR="$LJOS_WEB_DIR" node "$HERE/manifest.mjs"
cd "$LJOS_WEB_DIR"
mise run build:site "$HERE/app" --out "$HERE/dist"
echo "built: $HERE/dist"
echo "run:   node $HERE/../harness/web/server.mjs $HERE/dist 8931   # then http://127.0.0.1:8931/ at 1280x800"
