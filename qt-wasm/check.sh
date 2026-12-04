#!/usr/bin/env bash
# SPEC §3's agreement check for this build: the qt entry's searchcheck (its store.cpp and
# text.cpp, the code the app runs) built with the same kit and run in headless Chromium over
# every case of corpus/search-cases.json, both sets. build.sh has configured $BUILD first.
#   S=<scratch> LARGE=<large store> qt-wasm/check.sh [small] [large]
#   PLAYWRIGHT   the playwright module (default: harness/web's node_modules)
#   IN_CAPPED=1  the caller already holds a capped slot, so the compile runs directly
set -euo pipefail
: "${S:?S is the scratch root}"
HERE=$(cd "$(dirname "$0")" && pwd)
BUILD=${BUILD:-$S/tmp/qt-wasm-build}
CHECK=$BUILD/check
export TMPDIR=$S/tmp
source "$S/sdk/emsdk/emsdk_env.sh" > /dev/null 2>&1
capped=("$S/bin/capped")
[[ ${IN_CAPPED:-} ]] && capped=()
CAPPED_MIN_FREE_G=${CAPPED_MIN_FREE_G:-125} "${capped[@]}" cmake --build "$BUILD" --target searchcheck
mkdir -p "$CHECK"
cp "$BUILD/qt/searchcheck.js" "$BUILD/qt/searchcheck.wasm" "$BUILD/qt/qtloader.js" "$HERE/check/index.html" \
  "$HERE/../corpus/search-cases.json" "$CHECK/"
sets=("$@")
(( ${#sets[@]} )) || sets=(small large)
rc=0
for set in "${sets[@]}"; do
  case $set in
    small) store=$HERE/../corpus/small ;;
    large) store=${LARGE:?LARGE is the large store} ;;
    *) echo "unknown set $set" >&2; exit 2 ;;
  esac
  node "$HERE/check/searchcheck.mjs" "$CHECK" "$set" "$store" 8831 || rc=1
done
exit $rc
