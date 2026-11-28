#!/usr/bin/env bash
# Phase 4, web: every framework's production build, served gzip by server.mjs,
# measured by session.mjs in headless Chromium and Firefox (Playwright's own
# builds: `npx playwright install chromium firefox` in harness/web), one
# framework at a time so no two pages share the machine.
#
#   run.sh [frameworks, comma separated] [browsers, comma separated]
#   REPEAT=5 (default)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
out="${OUT:-$repo/results/web}"
fws="${1:-solid,declare,yew,sycamore,dioxus,leptos,ljos-web}"
browsers="${2:-chromium,firefox}"
repeat="${REPEAT:-5}"
mkdir -p "$out"
port=8790
status=0
IFS=, read -r -a fw_list <<< "$fws"
IFS=, read -r -a browser_list <<< "$browsers"
for fw in "${fw_list[@]}"; do
  port=$((port + 1))
  node "$here/server.mjs" "$repo/$fw/dist" "$port" > "$out/$fw.server.log" 2>&1 &
  server=$!
  for _ in $(seq 50); do
    curl -fsS -o /dev/null "http://127.0.0.1:$port/" && break
    sleep 0.1
  done
  for browser in "${browser_list[@]}"; do
    echo "== $fw $browser (load $(cut -d' ' -f1 /proc/loadavg))"
    node "$here/session.mjs" --url "http://127.0.0.1:$port/" --browser "$browser" --repeat "$repeat" \
      --name "$fw" --out "$out/$fw.$browser.json" || status=$?
  done
  kill "$server" 2>/dev/null || true
  wait "$server" 2>/dev/null || true
done
echo "run.sh: reports in $out (status $status)"
exit "$status"
