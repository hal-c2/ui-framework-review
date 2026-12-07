#!/usr/bin/env bash
# Why do Slint's "close issue" and "new issue" steps change nothing? Hypothesis: the SPEC's
# "close settings" click (0.6406 × 1280 = 819.97) lands at the right edge of Slint's Close
# button (x 740–820), misses it, and the modal layer stays and swallows the next clicks.
# Two short sessions, one clicking at the SPEC's x and one 4 px inside (0.6375 = 816), each
# with the screen captured by grim every 250 ms. Run in the llvmpipe sandbox after the
# measured runs, never during them.
#
#   slint-close.sh  → results/slint-close/{spec,inside}/ (report + captures)
set -euo pipefail
source "$(dirname "$0")/../env.sh"
out="$repo/results/slint-close"
export LJOS_CUA_HOME="${LJOS_CUA_HOME:-$here/cua}"

"$sandbox_script" exec true >/dev/null
sandbox="$("$sandbox_script" env)"
value() { sed -n "s/^$1=//p" <<< "$sandbox"; }

for variant in spec:0.6406 inside:0.6375; do
  name="${variant%%:*}"
  x="${variant#*:}"
  mkdir -p "$out/$name/caps"
  python3 - "$repo" "$here/apps-fair.json" "$out/$name/inbox.json" "$x" <<'PY'
import json, os, sys
repo, apps_path, manifest, x = sys.argv[1:]
sys.path.insert(0, os.path.join(repo, "harness", "native"))
import apps as apps_file
main = os.path.join(repo, "ljos", "Main.ljos")
session = [
    {"name": "settle", "wait": 1500},
    {"name": "settings", "click": [0.0859, 0.9550]},
    {"name": "japanese", "click": [0.4375, 0.3950]},
    {"name": "close settings", "click": [float(x), 0.6850]},
    {"name": "after close", "wait": 2000},
    {"name": "new issue", "click": [0.6938, 0.0350]},
    {"name": "idle", "wait": 2000},
]
json.dump({"apps": [{"id": "inbox", "file": main, "imports": [os.path.dirname(main)], "qt": False,
                     "size": "1280x800", "session": session,
                     "commands": {"slint": apps_file.load(apps_path)["slint"]["command"]}}]},
          open(manifest, "w"), indent=1)
PY
  (
    t0=$(date +%s%N)
    while :; do
      t=$(( ($(date +%s%N) - t0) / 1000000 ))
      WAYLAND_DISPLAY="$(value WAYLAND_DISPLAY)" grim "$out/$name/caps/$(printf %06d "$t").png" 2>/dev/null || true
      sleep 0.25
    done
  ) &
  grabber=$!
  "$ljos" bench --manifest "$out/$name/inbox.json" --runtime slint --profile desktop \
    --sway "$(value SWAYSOCK)" --wayland "$(value WAYLAND_DISPLAY)" \
    --app-env "DBUS_SESSION_BUS_ADDRESS=$(value DBUS_SESSION_BUS_ADDRESS)" \
    --app-env "XDG_CONFIG_HOME=$(value XDG_CONFIG_HOME)" --app-env "XDG_DATA_HOME=$(value XDG_DATA_HOME)" \
    --app-env "XDG_STATE_HOME=$(value XDG_STATE_HOME)" \
    --app-env "LJOS_SCREEN_READER=$(value LJOS_SCREEN_READER)" \
    --gesture session --repeat 1 --note "slint-close probe, close click x $x" \
    --out "$out/$name" || echo "bench exit $?"
  kill "$grabber"
  wait "$grabber" 2>/dev/null || true
done
echo "slint-close: $out"
