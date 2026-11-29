#!/usr/bin/env bash
# Starts the mail app as SPEC §1 asks, from MAIL_STORE, MAIL_DRAFTS_DIR and
# MAIL_SAVE_DIR. Ljós's dialect has no way to read an environment variable
# (NOTES.md, gap G1), so they are handed to it as arguments; and its file
# reads go through the compat XMLHttpRequest, which reads file: URLs only
# with QML_XHR_ALLOW_FILE_READ=1, as Qt's does (gap G2).
#   run.sh [ljos run options…]      LJOS: the ljos binary (default: ljos on PATH)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
export QML_XHR_ALLOW_FILE_READ=1
exec "${LJOS:-ljos}" run "$@" "$here/Main.qml" -- \
  --store "${MAIL_STORE:?}" --drafts "${MAIL_DRAFTS_DIR:-}" --save "${MAIL_SAVE_DIR:-}"
