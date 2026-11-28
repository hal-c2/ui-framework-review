#!/usr/bin/env bash
# Builds app/inbox.declare into dist/ with Declare's own compiler. Declare is not vendored: the
# first run clones it at the commit the app was measured with (v0.7.1) into upstream/ (git-ignored)
# and runs npm install there.
#   declare/build.sh
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
DECLARE_URL=https://github.com/davidtemkin/declarelang.git
DECLARE_REV=6b3607c9cc8bbf52e4bf047bc3bd8cba129fe8bf
if [ ! -d "$HERE/upstream/.git" ]; then
  git clone "$DECLARE_URL" "$HERE/upstream"
  git -C "$HERE/upstream" checkout --detach "$DECLARE_REV"
  (cd "$HERE/upstream" && npm install)
fi
[ -f "$HERE/app/data/issues.json" ] || "$HERE/../bin/data.sh"
cd "$HERE"
node upstream/tools/declarec.mjs app/inbox.declare -o dist
echo "run: node $HERE/../harness/web/server.mjs $HERE/dist 8931"
