#!/usr/bin/env bash
# SPEC §3's agreement check for this build: the qt entry's searchcheck (its store.cpp and
# text.cpp, the code the app runs) built with the same kit and run in headless Chromium over
# every case of corpus/search-cases.json, both sets; then store-write-check.mjs and order-check.mjs
# on the packaged page.
# build.sh has configured $BUILD and packaged builds/qt-wasm first.
#   S=<scratch> LARGE=<large store> qt-wasm/check.sh [small] [large]
#   PLAYWRIGHT   the playwright module (default: harness/web's node_modules)
#   IN_CAPPED=1  the caller already holds a capped slot, so the compile runs directly
#   ORDER_OUT    a directory for order-check.mjs's pictures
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
# The page's fetchStore when a write into the file system fails (store-write-check.mjs).
node "$HERE/store-write-check.mjs" "$HERE/../builds/qt-wasm/index.html" || rc=1
# The packaged page: its first frame comes before the store's requests, and a failed request
# shows in the window with a Retry that works (order-check.mjs).
node "$HERE/order-check.mjs" "$HERE/../builds/qt-wasm" "$HERE/../corpus/small" 8832 ${ORDER_OUT:+"$ORDER_OUT"} || rc=1
exit $rc
