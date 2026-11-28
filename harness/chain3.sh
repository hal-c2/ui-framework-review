#!/usr/bin/env bash
# chain3.sh (COMPARE-2): after chain2 (web, then the Qt-from-Rust supplement), one rerun of the
# software pass whose first run shared the machine with other lanes' test runs (load averages up to
# 43; GPU and sw-own ran at 4-13), with all ten native apps, in 4 rounds (tag -r2). The first run stays
# in RESULTS.json under earlier_runs.
#
# Decided before the result was seen: the rerun is published if its highest load average stays under
# 15. It did not (30.3-157.6); it was published all the same, marked loaded, beside the first run.
#
# LOGS as in chain2.sh: waits for "== chain done" in $LOGS/results-chain2.log.
set -uo pipefail
h="$(cd "$(dirname "$0")" && pwd)"
logs="${LOGS:-${RESULTS:-$(cd "$h/.." && pwd)/results}}"
until grep -q "^== chain done" "$logs/results-chain2.log"; do sleep 60; done
echo "== chain3: r2 $(date +%T)"
ROUNDS=4 LIKE_TAG=-r2 "$h/native/like2.sh" ljos,qtquick,cxx-qt,qt-bridge,slint,egui,iced,gpui-x11,flutter,dioxus-desktop sw-default >> "$logs/results-r2.log" 2>&1
echo "== chain3 done exit $? $(date +%T)"
