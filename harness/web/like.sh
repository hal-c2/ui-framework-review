#!/usr/bin/env bash
# like.sh (web, COMPARE-2): every entry in every renderer, interleaved: round 1 runs each entry once in
# Chromium on the GPU, Chromium software and Firefox, then round 2 does the same, so a slow stretch of the
# machine lands on every entry alike. The aggregate merges the rounds.
#
#   like.sh [entries, comma separated] [rounds, default 5]
# DISTS as for run.sh. Reports: $RESULTS (default results/)/web-2/round-N/<entry>.<chromium|chromium-gpu|firefox>.json
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
results="${RESULTS:-$(cd "$here/../.." && pwd)/results}"
list="${1:-ljos-web,ljos-web-wasm,ljos-web-compile,solid,declare,declare-canvas,yew,sycamore,dioxus,leptos,egui-web,iced-web,slint-wasm,flutter-web-canvaskit,flutter-web-skwasm}"
rounds="${2:-5}"
for i in $(seq "$rounds"); do
  out="$results/web-2/round-$i"
  echo "== round $i $(date +%T) load $(cut -d' ' -f1 /proc/loadavg)"
  REPEAT=1 GPU=1 OUT="$out" "$here/run.sh" "$list" chromium || echo "== round $i gpu status $?"
  REPEAT=1 OUT="$out" "$here/run.sh" "$list" chromium,firefox || echo "== round $i sw status $?"
done
echo "== done $(date +%T)"
