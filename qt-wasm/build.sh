#!/usr/bin/env bash
# Builds ../qt with Qt 6.11.2 for WebAssembly (single-threaded) and emscripten 4.0.7, KMime and
# KCodecs cross-built for it first (kf.sh), into ../builds/qt-wasm/:   qt-wasm/build.sh
#   S      the scratch root holding qt-6.11.2/, sdk/emsdk, sdk/kf-wasm/install and bin/capped
#   IN_CAPPED=1   the caller already holds a capped slot (a build round's one script), so the
#                 compile runs directly instead of queueing for a second slot
# For size: MinSizeRel at -Oz (compile and link), then binaryen's wasm-opt -Oz over the linked wasm.
set -euo pipefail
: "${S:?S is the scratch root}"
HERE=$(cd "$(dirname "$0")" && pwd)
OUT="$HERE/../builds/qt-wasm"
BUILD=${BUILD:-$S/tmp/qt-wasm-build}
QTW="$S/qt-6.11.2/6.11.2/wasm_singlethread"
KF="$S/sdk/kf-wasm/install"
export TMPDIR=$S/tmp
source "$S/sdk/emsdk/emsdk_env.sh" > /dev/null 2>&1
capped=("$S/bin/capped")
[[ ${IN_CAPPED:-} ]] && capped=()
bash "$QTW/bin/qt-cmake" -S "$HERE" -B "$BUILD" -G Ninja -DCMAKE_BUILD_TYPE=MinSizeRel \
  -DCMAKE_CXX_FLAGS_MINSIZEREL="-Oz -DNDEBUG" -DCMAKE_EXE_LINKER_FLAGS_MINSIZEREL=-Oz \
  -DQT_HOST_PATH="$S/qt-6.11.2/6.11.2/gcc_64" -DCMAKE_PREFIX_PATH="$KF" -DCMAKE_FIND_ROOT_PATH="$KF" \
  -DECM_DIR=/usr/share/ECM/cmake
CAPPED_MIN_FREE_G=${CAPPED_MIN_FREE_G:-125} "${capped[@]}" cmake --build "$BUILD" --target inbox
# The linked wasm has no target_features section left, so binaryen is told the features emscripten
# 4.0.7 built it with (the input validates with exactly these; no SIMD).
"$EMSDK/upstream/bin/wasm-opt" -Oz --enable-bulk-memory --enable-bulk-memory-opt --enable-sign-ext \
  --enable-mutable-globals --enable-nontrapping-float-to-int "$BUILD/qt/inbox.wasm" -o "$BUILD/inbox.opt.wasm"
mkdir -p "$OUT/fonts"
cp "$BUILD/qt/inbox.js" "$BUILD/qt/qtloader.js" "$HERE/index.html" "$OUT/"
gzip -9 -n -c "$BUILD/inbox.opt.wasm" > "$OUT/inbox.wasm.gz"
SUBSET_FONT=${SUBSET_FONT:-$S/compare/web-fonts/tool} node "$HERE/fonts.mjs" "$OUT/fonts" "$HERE/chars.txt"
python3 -I "$HERE/emoji.py" /usr/share/fonts/noto/NotoColorEmoji.ttf "$HERE/chars.txt" "$OUT/fonts/NotoColorEmoji.ttf"
du -sh "$OUT"
