#!/usr/bin/env bash
# Builds the mail app for the web, the three ways ljos-web runs Ljós's files.
# The app is ../ljos: every .ljos and TypeScript file is shared, and only
# source/ (where the mail comes from) is this directory's. It is put
# together in app/ (git-ignored) and built into ../builds/<entry>/:
#
#   ljos-web          qmlc compiles the .ljos files to Solid components at build time
#   ljos-web-wasm     the same, with Ljós's reactive kernel as wasm
#   ljos-web-compile  the page compiles the .ljos files itself (compile/)
#   app               only puts app/ together (for search-check.mjs)
#
#   LJOS_WEB_DIR=<clone of hal-c2/ljos-web> QMLC=<its qmlc> ljos-web/build.sh [ljos-web|ljos-web-wasm|ljos-web-compile]…
#
# The clone needs, once: mise run packages, build:compiler, build:kernel and
# build:wasm-compiler (NOTES.md has the capped commands).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
ufr=$(cd "$here/.." && pwd)
: "${LJOS_WEB_DIR:?set LJOS_WEB_DIR to a clone of hal-c2/ljos-web}"
: "${QMLC:?set QMLC to the qmlc the clone built}"
export QMLC
entries=("$@")
[ ${#entries[@]} -gt 0 ] || entries=(ljos-web ljos-web-wasm ljos-web-compile)

# The native app's files, less what reads the disk, plus the web's source/.
mkdir -p "$here/app"
rsync -a --delete --exclude /source --exclude /.ljos --exclude /tsconfig.json --exclude /run.sh --exclude /check-search.py --exclude /ljos-site.json "$ufr/ljos/" "$here/app/"
rsync -a --delete "$here/source/" "$here/app/source/"
LJOS_WEB_DIR="$LJOS_WEB_DIR" node "$here/manifest.mjs" "$here/app"

for entry in "${entries[@]}"; do
  out="$ufr/builds/$entry"
  case $entry in
    ljos-web)
      (cd "$LJOS_WEB_DIR" && mise run build:site "$here/app" --out "$out") ;;
    ljos-web-wasm)
      (cd "$LJOS_WEB_DIR" && LJOS_KERNEL=wasm mise run build:site "$here/app" --out "$out") ;;
    ljos-web-compile)
      LJOS_WEB_DIR="$LJOS_WEB_DIR" node "$here/compile/build.mjs" "$here/app" "$out" ;;
    app) continue ;;
    *) echo "unknown entry $entry" >&2; exit 2 ;;
  esac
  echo "built $entry: $out ($(du -sh "$out" | cut -f1))"
done
