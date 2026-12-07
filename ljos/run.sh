#!/usr/bin/env bash
# Starts the mail app as SPEC §1 asks, from MAIL_STORE, MAIL_DRAFTS_DIR and
# MAIL_SAVE_DIR. Ljós's dialect has no way to read an environment variable
# (NOTES.md, gap G1), so they are handed to it as arguments. Its files are
# read and written with fetch, which reaches only what the run lets it:
# reading the store, reading and writing the drafts and save directories
# (a save looks for a free name first, so it never replaces a file).
#   run.sh [ljos run options…]      LJOS: the ljos binary (default: ljos on PATH)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
grants=(--allow-read="${MAIL_STORE:?}")
for dir in "${MAIL_DRAFTS_DIR:-}" "${MAIL_SAVE_DIR:-}"; do
  [ -n "$dir" ] && grants+=(--allow-read="$dir" --allow-write="$dir")
done
exec "${LJOS:-ljos}" run "${grants[@]}" "$@" "$here/Main.ljos" -- \
  --store "$MAIL_STORE" --drafts "${MAIL_DRAFTS_DIR:-}" --save "${MAIL_SAVE_DIR:-}"
