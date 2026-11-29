#!/usr/bin/env bash
# KCodecs and KMime 6.31.0 as static libraries for the Qt 6.11.2 wasm_singlethread kit, installed in
# $S/sdk/kf-wasm/install (sources from download.kde.org in $S/sdk/kcodecs/src and $S/sdk/kmime/src).
# KF refuses platforms it does not list, Emscripten among them; KF_IGNORE_PLATFORM_CHECK builds anyway.
set -euo pipefail
: "${S:?S is the scratch root}"
export TMPDIR=$S/tmp
source "$S/sdk/emsdk/emsdk_env.sh" > /dev/null 2>&1
QTW=$S/qt-6.11.2/6.11.2/wasm_singlethread
PREFIX=$S/sdk/kf-wasm/install
common=(-G Ninja -DCMAKE_BUILD_TYPE=Release -DQT_HOST_PATH=$S/qt-6.11.2/6.11.2/gcc_64
  -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_QCH=OFF -DBUILD_PYTHON_BINDINGS=OFF -DKF_IGNORE_PLATFORM_CHECK=ON
  -DECM_DIR=/usr/share/ECM/cmake -DCMAKE_INSTALL_PREFIX=$PREFIX -DCMAKE_PREFIX_PATH=$PREFIX
  -DCMAKE_FIND_ROOT_PATH=$PREFIX)
bash "$QTW/bin/qt-cmake" -S $S/sdk/kcodecs/src/kcodecs-6.31.0 -B $S/sdk/kf-wasm/build-kcodecs "${common[@]}"
CAPPED_MIN_FREE_G=90 "$S/bin/capped" cmake --build $S/sdk/kf-wasm/build-kcodecs
cmake --install $S/sdk/kf-wasm/build-kcodecs
# KMime's configure check for strcasestr fails to link under Emscripten although its libc has it
# (string.h declares it), and KMime's static fallback then clashes with that declaration.
bash "$QTW/bin/qt-cmake" -S $S/sdk/kmime/src/kmime-6.31.0 -B $S/sdk/kf-wasm/build-kmime "${common[@]}" -DKF6Codecs_DIR=$PREFIX/lib/cmake/KF6Codecs \
  -DHAVE_STRCASESTR=1
CAPPED_MIN_FREE_G=90 "$S/bin/capped" cmake --build $S/sdk/kf-wasm/build-kmime
cmake --install $S/sdk/kf-wasm/build-kmime
