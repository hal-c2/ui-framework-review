#!/usr/bin/env bash
# Puts the shared fixture (fixture/issues.json and fixture/avatars/) where each app reads it.
# Run it once from anywhere, before building. Every copy is git-ignored.
#
#   bin/data.sh            copy into every app
#   bin/data.sh --check    also verify fixture/issues.json against its generator first
#
# Declare's DataSource reads a named root, so its copy is the same records wrapped as
# {"issues":[...]} on one line; nothing else is changed.
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
fixture="$repo/fixture"

if [ "${1:-}" = "--check" ]; then
  python3 "$fixture/generate.py" --check "$fixture"
fi

place() {
  local dest="$repo/$1"
  mkdir -p "$dest/avatars"
  cp "$fixture/issues.json" "$dest/issues.json"
  cp "$fixture"/avatars/*.png "$dest/avatars/"
  echo "data.sh: $1"
}

for dir in ljos/data ljos-web/app/data qt/data slint/data egui/data iced/data gpui/data flutter/data \
           solid/public/data dioxus/public/data leptos/data yew/data sycamore/data; do
  place "$dir"
done

mkdir -p "$repo/declare/app/data/avatars"
cp "$fixture"/avatars/*.png "$repo/declare/app/data/avatars/"
python3 - "$fixture/issues.json" "$repo/declare/app/data/issues.json" <<'PY'
import sys
raw = open(sys.argv[1], "rb").read()
# The fixture has one record per line; the measured copy had the line breaks dropped.
open(sys.argv[2], "wb").write(b'{"issues":' + raw.strip().replace(b"\n", b"") + b"}")
PY
echo "data.sh: declare/app/data"
