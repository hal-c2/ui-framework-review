#!/usr/bin/env bash
# Runs a program as an X11 client of the sandbox's XWayland, for a toolkit
# whose Wayland backend cannot run under the bench's virtual keyboard.
set -euo pipefail
home="${LJOS_CUA_HOME:-$(dirname "$0")/cua-gpu}"
exec env -u WAYLAND_DISPLAY DISPLAY="$(< "$home/display")" "$@"
