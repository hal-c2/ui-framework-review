#!/usr/bin/env bash
# like2.sh: like.sh with LIKE_TAG appended to every report's name, so a later run of some runtimes
# (a supplement such as -qtrust, a rerun such as -r2) sits beside the first instead of over it.
#
# The native passes with one driver environment for every app, Ljós included (COMPARE-2).
# Each pass gives every runtime the same variables through DRIVER_ENV (run.sh, shown.py); the commands in
# apps-like*.json carry only what an app needs to find its data and window system.
#
#   sw-default  llvmpipe for everyone at llvmpipe's own default here (one thread per CPU, 32, set
#               explicitly so Ljós does not cap itself), Ljós told to draw with GL (LJOS_PAINTER=gl)
#   sw-4        the same at LP_NUM_THREADS=4 for everyone
#   sw-own      each toolkit's own choice without a GPU: Ljós's processor renderer (its default),
#               Slint's software renderer, Iced's tiny-skia, Qt Quick's software adaptation; the rest
#               (egui, gpui, Flutter, Dioxus desktop) have none and stay on llvmpipe at its default.
#               The variables naming them are given to every app; each is read by one toolkit only.
#   gpu         the machine's GPU (/dev/dri/renderD128), every app's default renderer on it
#
# run.sh's environment (harness/env.sh: LJOS_UI, LJOS) is needed; RESULTS names the reports'
# directory (default results/ in the repository).
#
#   LIKE_TAG=-x like2.sh [runtimes] [passes, comma separated; default sw-default,sw-4,sw-own,gpu]
# NVIDIA's EGL vendor and Vulkan driver are left out for everyone (this machine has NVIDIA's user-space
# drivers and no NVIDIA card; see RESULTS.md "The same drivers for everyone").
set -euo pipefail
h="$(cd "$(dirname "$0")" && pwd)"
r="${RESULTS:-$(cd "$h/../.." && pwd)/results}"
list="${1:-ljos,ljos-rust,qtquick,qtquick-jit,cxx-qt,qt-bridge,slint,egui,iced,gpui-x11,flutter,dioxus-desktop,dioxus-native}"
passes="${2:-sw-default,sw-4,sw-own,gpu}"
base="__EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json VK_LOADER_DRIVERS_DISABLE=*nvidia*"
IFS=, read -r -a plist <<< "$passes"
for pass in "${plist[@]}"; do
  gpu=()
  apps="$h/apps-like.json"; home="$h/cua"
  case "$pass" in
    sw-default) env="$base LJOS_PAINTER=gl LP_NUM_THREADS=32" ;;
    sw-4)       env="$base LJOS_PAINTER=gl LP_NUM_THREADS=4" ;;
    sw-own)     env="$base LP_NUM_THREADS=32 SLINT_BACKEND=winit-software ICED_BACKEND=tiny-skia QT_QUICK_BACKEND=software" ;;
    gpu)        env="$base LP_NUM_THREADS=32"; apps="$h/apps-like-gpu.json"; home="$h/cua-gpu"; gpu=(LJOS_CUA_GPU=/dev/dri/renderD128) ;;
    *) echo "like.sh: unknown pass $pass" >&2; exit 2 ;;
  esac
  echo "== $pass session+scroll $(date +%T) env: $env"
  env ${gpu[@]+"${gpu[@]}"} DRIVER_ENV="$env" APPS="$apps" OUT="$r/like-$pass${LIKE_TAG:-}" LJOS_CUA_HOME="$home" "$h/run.sh" "$list" || echo "== $pass run.sh status $?"
  echo "== $pass shown $(date +%T)"
  env ${gpu[@]+"${gpu[@]}"} DRIVER_ENV="$env" APPS="$apps" LJOS_CUA_HOME="$home" python3 "$h/shown.py" --runs 5 \
    --out "$r/like-shown-$pass${LIKE_TAG:-}.json" --save "$r/like-shown-$pass${LIKE_TAG:-}-caps" "$list" || echo "== $pass shown status $?"
done
echo "== done $(date +%T)"
