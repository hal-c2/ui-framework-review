#!/usr/bin/env bash
# fair.sh: both native passes and both list-shown probes, every app given the driver environment
# Ljós gives itself (NVIDIA's EGL vendor and Vulkan driver left out; this machine has NVIDIA's
# user-space package and no NVIDIA card). Results in results/native-fair, native-gpu-fair and
# native-shown{,-gpu}-fair.json.
set -euo pipefail
# LJOS_CUA_GPU names the render node the GPU passes get (default /dev/dri/renderD128).
h="$(cd "$(dirname "$0")" && pwd)"
r="${RESULTS:-$h/../../results}"
gpu="${LJOS_CUA_GPU:-/dev/dri/renderD128}"
list=ljos,qtquick,slint,egui,iced,gpui-x11,flutter
echo "== llvmpipe pass $(date +%T)"
APPS="$h/apps-fair.json" OUT="$r/native-fair" LJOS_CUA_HOME="$h/cua" "$h/run.sh" "$list"
echo "== llvmpipe shown $(date +%T)"
APPS="$h/apps-fair.json" LJOS_CUA_HOME="$h/cua" python3 "$h/shown.py" --runs 5 --out "$r/native-shown-fair.json" --save "$r/shown-fair-caps" "$list"
echo "== GPU pass $(date +%T)"
APPS="$h/apps-gpu-fair.json" OUT="$r/native-gpu-fair" LJOS_CUA_HOME="$h/cua-gpu" LJOS_CUA_GPU="$gpu" "$h/run.sh" "$list"
echo "== GPU shown $(date +%T)"
APPS="$h/apps-gpu-fair.json" LJOS_CUA_HOME="$h/cua-gpu" LJOS_CUA_GPU="$gpu" python3 "$h/shown.py" --runs 5 --out "$r/native-shown-gpu-fair.json" --save "$r/shown-gpu-fair-caps" "$list"
echo "== done $(date +%T)"
