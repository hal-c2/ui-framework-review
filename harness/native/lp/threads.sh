#!/usr/bin/env bash
# threads.sh <app> [VAR=value…]: start one app of apps-fair.json in the cua sandbox with the given
# extra environment, wait 5 s, and print how many software-rasteriser threads (comm llvmpipe-*) its
# process tree runs. Used to check what llvmpipe's default is on this machine and that every app,
# Ljós included, runs the same number.
set -euo pipefail
source "$(dirname "$0")/../../env.sh"
h=$here
export LJOS_CUA_HOME=${LJOS_CUA_HOME:-$h/cua}
app=$1; shift
sb="$("$sandbox_script" env)"
if [ "$app" = ljos ]; then
  cmd=("$ljos" run "$repo/ljos/Main.ljos")
else
  mapfile -t cmd < <(python3 -c 'import sys; sys.path.insert(0, sys.argv[3]); import apps; print("\n".join(apps.load(sys.argv[1])[sys.argv[2]]["command"]))' "${APPS:-$h/apps-fair.json}" "$app" "$h")
fi
env $(echo "$sb" | tr '\n' ' ') "$@" "${cmd[@]}" >/dev/null 2>&1 &
pid=$!
sleep 5
n=0; total=0
for p in $pid $(pgrep -P $pid || true) $(pgrep -P "$(pgrep -P $pid | tr '\n' ',' | sed 's/,$//')" 2>/dev/null || true); do
  for t in /proc/$p/task/*; do
    total=$((total+1)); c=$(cat $t/comm 2>/dev/null || true)
    case "$c" in llvmpipe-*|lp*) n=$((n+1));; esac
  done
done
echo "$app ${*:-<none>}: llvmpipe threads $n of $total"
pkill -TERM -P $pid 2>/dev/null || true; kill -TERM $pid 2>/dev/null || true; sleep 1; kill -KILL $pid 2>/dev/null || true
