#!/usr/bin/env bash
# Phase 4, native: every framework's release mail app in one `ljos bench` run,
# interleaved, in a headless sway sandbox of its own (LJOS_CUA_HOME), so the
# same load falls on every column. Two reports:
#   session/  SPEC §9: `--gesture session` (startup, every step's lag and
#             settle, frames while scrolling, idle CPU and memory after step 18)
#   scroll/   SPEC §9's separate wheel run: `--gesture scroll`, 10 notches down
#             and 10 up over the window's centre (inside the list), 50 ms apart
#
#   run.sh [runtimes, comma separated; default: every entry of apps.json] [session|scroll|all]
#
# apps.json (or APPS=<file>): {"<runtime>": {"command": [program, args…], "note": "…"}}; the
# runtime `ljos` is `ljos run ljos/Main.ljos -- --store …`, as ljos/run.sh starts it, and needs no entry. Every runtime gets MAIL_STORE,
# MAIL_DRAFTS_DIR and MAIL_SAVE_DIR through --app-env (SPEC §1). Placeholders in apps.json
# ({repo}, {target:<app>}) are filled in by apps.py.
# ROUNDS (default: as many as runtimes) rounds of one run per runtime, each round a `ljos bench`
# call of its own with the runtime order rotated by one, so every runtime
# takes every place in the order once and a load that rises or falls over a
# round lands on each of them alike; the first round warms up first.
set -euo pipefail
source "$(dirname "$0")/../env.sh"
apps="${APPS:-$here/apps.json}"
out="${OUT:-$repo/results/native}"
export LJOS_CUA_HOME="${LJOS_CUA_HOME:-$here/cua}"
runtimes="${1:-}"
which="${2:-all}"
rounds="${ROUNDS:-}"
# DRIVER_ENV="K=V K=V …": the driver environment, given to every runtime alike (Ljós included) through
# `ljos bench --app-env`, so no app gets a variable another does not. The commands in apps-like*.json
# carry only what an app needs to find its data and its window system.
driver_env=()
set -f  # VK_LOADER_DRIVERS_DISABLE=*nvidia* is a value, not a glob
for kv in ${DRIVER_ENV:-}; do driver_env+=(--app-env "$kv"); done
set +f

# The large mail store every runtime reads (SPEC §1, §9): MAIL_STORE, else store/large here, written by
# the generator the first time and checked against corpus/HASHES every time.
store="${MAIL_STORE:-$repo/store/large}"
if ! python3 "$repo/corpus/generate.py" "$store" --set large --check >/dev/null 2>&1; then
  python3 "$repo/corpus/generate.py" "$store" --set large
fi
# Each run's drafts and saved files go to a directory of their own, never into the measured store.
scratch="$(mktemp -d "${TMPDIR:?}/mail-run.XXXX")"
mkdir -p "$scratch/drafts" "$scratch/saved"
mail_env=(--app-env "MAIL_STORE=$store" --app-env "MAIL_DRAFTS_DIR=$scratch/drafts" --app-env "MAIL_SAVE_DIR=$scratch/saved")
# "Load images" fetches from here; the only network a run uses (SPEC §1).
python3 "$repo/corpus/serve-remote.py" "$store" > "$scratch/remote.log" 2>&1 &
remote=$!
trap 'kill "$remote" 2>/dev/null || true' EXIT

mkdir -p "$out"
runtimes="$(MAIL_STORE="$store" MAIL_DRAFTS_DIR="$scratch/drafts" MAIL_SAVE_DIR="$scratch/saved" \
  python3 - "$repo" "$apps" "$out/mail.json" "$runtimes" <<'PY'
import json, os, sys
repo, apps_path, manifest, wanted = sys.argv[1:]
sys.path.insert(0, os.path.join(repo, "harness", "native"))
import apps as apps_file
apps = apps_file.load(apps_path) if os.path.exists(apps_path) else {}
names = [n for n in wanted.split(",") if n] if wanted else ["ljos", *apps]
missing = [n for n in names if n != "ljos" and n not in apps]
if missing:
    sys.exit(f"run.sh: no command in apps.json for {', '.join(missing)}")
apps_file.check(apps, [n for n in names if n != "ljos"], "run.sh")
main = os.path.join(repo, "ljos", "Main.ljos")
store, drafts, saved = (os.environ[k] for k in ("MAIL_STORE", "MAIL_DRAFTS_DIR", "MAIL_SAVE_DIR"))
# Ljós's app takes the store as arguments, its dialect reading no environment (ljos/NOTES.md G1), and
# reads and writes its files with fetch, which reaches what the run lets it, as ljos/run.sh starts it.
mail = {"id": "mail", "file": main, "imports": [os.path.dirname(main)], "qt": False,
         "size": "1280x800",
         "ljos_args": [f"--allow-read={store}", f"--allow-read={drafts}", f"--allow-write={drafts}",
                       f"--allow-read={saved}", f"--allow-write={saved}",
                       "--", "--store", store, "--drafts", drafts, "--save", saved],
         "session": json.load(open(os.path.join(repo, "harness", "session.json"))),
         "commands": {n: apps[n]["command"] for n in names if n != "ljos"}}
json.dump({"apps": [mail]}, open(manifest, "w"), indent=1)
print(",".join(names))
PY
)"

"$sandbox_script" exec true >/dev/null
sandbox="$("$sandbox_script" env)"
value() { sed -n "s/^$1=//p" <<< "$sandbox"; }

notes=(--note "ljos: $("$ljos" --version 2>/dev/null | head -1) at $(git -C "$LJOS_UI" rev-parse --short HEAD 2>/dev/null), mise run build --release"
       --note "all on a headless sway of their own (${LJOS_CUA_GPU:-pixman/llvmpipe}), as Wayland clients unless apps.json says otherwise; a shared, loaded machine"
       --note "driver environment, the same for every runtime: ${DRIVER_ENV:-none}")
while IFS= read -r n; do [ -n "$n" ] && notes+=(--note "$n"); done < <(
  python3 -c 'import json,sys; [print(f"{k}: {v.get(\"note\",\"\")}") for k,v in json.load(open(sys.argv[1])).items()]' "$apps" 2>/dev/null || true)

bench() {
  local name="$1" r order rotated
  shift
  IFS=, read -r -a list <<< "$runtimes"
  [ -n "$rounds" ] || rounds=${#list[@]}
  for ((r = 0; r < rounds; r++)); do
    rotated=("${list[@]:r % ${#list[@]}}" "${list[@]:0:r % ${#list[@]}}")
    order="$(IFS=,; echo "${rotated[*]}")"
    warm=()
    [ "$r" -eq 0 ] && warm=(--warm-up)
    echo "== $name round $r: $order (load $(cut -d' ' -f1 /proc/loadavg))"
    mkdir -p "$out/$name/round-$r"
    "$ljos" bench --manifest "$out/mail.json" --runtime "$order" --profile desktop \
      --sway "$(value SWAYSOCK)" --wayland "$(value WAYLAND_DISPLAY)" \
      --app-env "DBUS_SESSION_BUS_ADDRESS=$(value DBUS_SESSION_BUS_ADDRESS)" \
      --app-env "XDG_CONFIG_HOME=$(value XDG_CONFIG_HOME)" --app-env "XDG_DATA_HOME=$(value XDG_DATA_HOME)" \
      --app-env "XDG_STATE_HOME=$(value XDG_STATE_HOME)" \
      --app-env "LJOS_SCREEN_READER=$(value LJOS_SCREEN_READER)" \
      "${mail_env[@]}" ${driver_env[@]+"${driver_env[@]}"} \
      "$@" --repeat 1 ${warm[@]+"${warm[@]}"} "${notes[@]}" --note "round $r of $rounds, order $order" \
      --out "$out/$name/round-$r" || status=$?
  done
}
status=0
case "$which" in
  session|all) bench session --gesture session --load 2 ;;
esac
case "$which" in
  scroll|all) bench scroll --gesture scroll --load 2 ;;
esac
echo "run.sh: reports in $out (status $status)"
exit "$status"
