#!/usr/bin/env bash
# chain2.sh (COMPARE-2): one measurement at a time on this machine. Waits for the native like.sh run to
# finish (its log ends in "== done"), then the web rounds, then the supplementary native run of the
# Qt-from-Rust entries with Ljós and Qt Quick repeated as anchors (results/like-<pass>-qtrust).
#
# LOGS names the directory of the logs (default: RESULTS, else results/ in the repository); the native
# run is expected to log to $LOGS/results-like.log. Run it with chain2's own output in
# $LOGS/results-chain2.log, which chain3.sh waits on.
set -uo pipefail
h="$(cd "$(dirname "$0")" && pwd)"
logs="${LOGS:-${RESULTS:-$(cd "$h/.." && pwd)/results}}"
until grep -q "^== done" "$logs/results-like.log"; do sleep 60; done
echo "== chain: web $(date +%T)"
"$h/web/like.sh" >> "$logs/results-web-like.log" 2>&1
echo "== chain: web exit $? $(date +%T)"
echo "== chain: qtrust $(date +%T)"
LIKE_TAG=-qtrust "$h/native/like2.sh" ljos,qtquick,cxx-qt,qt-bridge >> "$logs/results-qtrust.log" 2>&1
echo "== chain: qtrust exit $? $(date +%T)"
echo "== chain done $(date +%T)"
