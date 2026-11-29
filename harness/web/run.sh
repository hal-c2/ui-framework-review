#!/usr/bin/env bash
# Phase 4, web: every framework's production build, served gzip by server.mjs,
# measured by session.mjs in headless Chromium and Firefox (Playwright's own
# builds: `npx playwright install chromium firefox` in harness/web, or PLAYWRIGHT_BROWSERS_PATH),
# one framework at a time so no two pages share the machine.
#
#   run.sh [frameworks, comma separated] [browsers, comma separated]
#   REPEAT=5 (default)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
out="${OUT:-$repo/results/web}"
# The same drivers for every page and browser: Mesa's only (the measuring machine has NVIDIA's
# user-space drivers and no NVIDIA card), as the native passes do.
export __EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json VK_LOADER_DRIVERS_DISABLE='*nvidia*'
# Where each entry's dist is: <repo>/builds/<entry> (the measured builds the site serves), or
# DISTS=<dir> holding <entry>/dist. builds/flutter-web-skwasm holds only the files that differ from
# the CanvasKit build (builds/README.md), so it is served laid over a copy of that build.
dists="${DISTS:-}"
dist_of() {
  if [ -n "$dists" ]; then echo "$dists/$1/dist"; return; fi
  if [ "$1" = flutter-web-skwasm ]; then
    # One merged copy per commit of the two builds, so a rebuilt build is never served stale.
    local merged="${TMPDIR:?}/web-run-skwasm-$(cd "$repo" && git log -1 --format=%h -- builds/flutter-web-canvaskit builds/flutter-web-skwasm)"
    if [ ! -f "$merged/.done" ]; then
      mkdir -p "$merged"
      cp -r "$repo/builds/flutter-web-canvaskit/." "$merged/"
      cp -r "$repo/builds/flutter-web-skwasm/." "$merged/"
      : > "$merged/.done"
    fi
    echo "$merged"; return
  fi
  echo "$repo/builds/$1"
}
fws="${1:-solid,declare,yew,sycamore,dioxus,leptos,ljos-web}"
browsers="${2:-chromium,firefox}"
repeat="${REPEAT:-5}"
# GPU=1: Chromium on the machine's GPU (session.mjs --gpu), reports as <fw>.chromium-gpu.json.
gpu="${GPU:-}"
mkdir -p "$out"
# The large mail store, served beside every page as store/ (SPEC §1), the same bytes for every entry.
store="${MAIL_STORE:-$repo/store/large}"
if ! python3 "$repo/corpus/generate.py" "$store" --set large --check >/dev/null 2>&1; then
  python3 "$repo/corpus/generate.py" "$store" --set large
fi
port=8790
status=0
IFS=, read -r -a fw_list <<< "$fws"
IFS=, read -r -a browser_list <<< "$browsers"
# A UI drawn into one canvas is timed by its frames' pixels (session.mjs --canvas, Chromium only, so
# these run in Chromium alone); skwasm and Qt's threaded build need a cross-origin isolated page.
CANVAS=" egui-web iced-web slint-wasm flutter-web-canvaskit flutter-web-skwasm declare-canvas qt-wasm "
ISOLATE=" flutter-web-skwasm qt-wasm "
for fw in "${fw_list[@]}"; do
  port=$((port + 1))
  canvas=""; isolate=""
  [[ "$CANVAS" == *" $fw "* ]] && canvas=1
  [[ "$ISOLATE" == *" $fw "* ]] && isolate=1
  node "$here/server.mjs" "$(dist_of "$fw")" "$port" --store "$store" ${isolate:+--isolate} > "$out/$fw.server.log" 2>&1 &
  server=$!
  for _ in $(seq 50); do
    curl -fsS -o /dev/null "http://127.0.0.1:$port/" && break
    sleep 0.1
  done
  for browser in "${browser_list[@]}"; do
    if [ -n "$canvas" ] && [ "$browser" != chromium ]; then
      echo "== $fw $browser: skipped, a canvas UI is measured in Chromium only"; continue
    fi
    echo "== $fw $browser (load $(cut -d' ' -f1 /proc/loadavg))"
    node "$here/session.mjs" --url "http://127.0.0.1:$port/" --browser "$browser" --repeat "$repeat" \
      --name "$fw" ${gpu:+--gpu} ${canvas:+--canvas} --out "$out/$fw.$browser${gpu:+-gpu}.json" || status=$?
  done
  kill "$server" 2>/dev/null || true
  wait "$server" 2>/dev/null || true
done
echo "run.sh: reports in $out (status $status)"
exit "$status"
