# Sourced by the native harness scripts. Everything is relative to this repository, or named by
# an environment variable:
#
#   LJOS_UI   a checkout of https://github.com/hal-c2/ljos-ui (round 3 measured commit
#             cf0ded7e7; round 2, 33a6bf858). The Ljós entries are .ljos files and need d15df8203
#             or later. Its scripts/cua-sandbox.sh starts the headless sway the apps run in.
#   LJOS      the `ljos` binary built from that checkout (`mise run build --release` there);
#             default: `ljos` on PATH. `ljos bench` drives every app, Ljós or not.
#   LJOS_CUA_HOME   the sandbox's state directory; default harness/native/cua (git-ignored)
#   CARGO_TARGET_DIR   where the Rust apps were built, if not each in its own <app>/target
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
here="$repo/harness/native"
: "${LJOS_UI:?set LJOS_UI to a checkout of hal-c2/ljos-ui (see README.md)}"
ljos="${LJOS:-$(command -v ljos || true)}"
[ -x "$ljos" ] || { echo "harness: set LJOS to the ljos binary built from \$LJOS_UI" >&2; exit 2; }
sandbox_script="$LJOS_UI/scripts/cua-sandbox.sh"
