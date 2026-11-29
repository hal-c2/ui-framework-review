# Inbox in Dioxus native (Blitz)

The Dioxus inbox (`compare/dioxus-desktop/`, itself the web build's components and CSS) on Dioxus's native renderer:
the same VirtualDom and stylesheet, laid out and styled by Blitz (Stylo + Taffy) and drawn by vello on wgpu, in a winit
window. No WebView, no JS engine. Pair: `dioxus` (web) / `dioxus-desktop` (WebView).

- **Framework**: Dioxus 0.7.10 with `dioxus-native` 0.7.10, blitz-dom 0.2.4, blitz-shell 0.2.3, blitz-net 0.2.1,
  anyrender_vello 0.6.2, vello 0.6, wgpu 26.0.1, winit. Licence MIT OR Apache-2.0 throughout. This app: MIT.
- **Build** (exact):
  `cd $S/compare/dioxus-native && CARGO_TARGET_DIR=$S/fix-targets/compare-2/dioxus-native PATH=$HOME/.cargo/bin:$PATH CAPPED_MIN_FREE_G=90 $S/bin/capped cargo build --release`
  (opt-level 3, thin LTO, strip). Log: build.log.
- **Run**: `$S/fix-targets/compare-2/dioxus-native/release/inbox-dioxus-native <fixture dir>`, 1280×800, Wayland. Bench
  entry: `apps.json` here.
- **Size**: binary 31 663 152 B stripped, 11 993 813 B gzip -9 (everything, including the GPU renderer, Stylo and
  system-font lookup, is in the binary).
- **Code lines (tokei)**: Rust 881, CSS 147, Fluent 119 (as dioxus-desktop less the WebView glue).

## Status: unstable (builds, renders, crashes in most bench runs)
- Session smokes: 2 runs through `run.sh` (`OUT=$S/tmp/c2-dioxus-native-smoke{,2}`) both ended `exited, signal 11`
  at about 3.7 to 4 s, before or at step 3; first frame 3.7 to 3.9 s, peak 350 to 475 MiB. Direct `ljos bench` runs
  of the same session (probe in `$S/tmp/c2-dd-probe/dn{3,5,7,8}`): 4 of 6 ran all 25 steps, outcome ok.
  A run with no input at all crashed once at 8 to 12 s too.
- The crash is a panic in blitz-dom 0.2.4 `stylo.rs:78` (`invalid key`): the document's animation set still holds
  a node that a re-render removed (removing a node in `mutator.rs` does not drop its CSS animations and
  transitions), and the next restyle indexes the removed node. That is an upstream Blitz bug; the app's CSS uses
  transitions and keyframe animations on rows, panels and the dialog as SPEC asks.
- While I tested, another lane's Qt inbox was running in the same cua sandbox, which may account for the runs
  that differ. I disproved one idea: stripping was not the cause (a build with symbols also crashed under run.sh).

## Changes from dioxus-desktop
- Launch: `dioxus_native::launch_cfg` with winit `WindowAttributes` (title, 1280×800).
- Avatars: absolute `file://` URLs into the fixture directory (blitz-net reads the `file` scheme); no asset handler.
- `document::eval` is a no-op in dioxus-native, so everything that went through it does nothing.

## Missing from SPEC
- The Settings dialog cannot open or close (`showModal()`/`close()` went through eval).
- Keyboard focus moves to the list and the list's scroll restore do not happen (eval).
- The system colour scheme and reduced-motion preference are not read, and theme, motion and `lang` are not set on
  the root element, so the theme toggle changes nothing visible (eval).
- Titles are not sorted by locale (as dioxus-desktop).

## DECISIONs
- DECISION: kept the CSS animations and transitions in spite of the crash; dropping motion would hide the bug and
  break SPEC parity. Status recorded as unstable, not ok.
- DECISION: avatars as `file://` URLs instead of a custom protocol: Blitz has no asset-handler hook in 0.7.10.
- DECISION: time-boxed; no workaround for the eval features (doing it would mean rewriting the dialog and theme as
  Rust-state-driven markup, which then is no longer the same app as the other two Dioxus entries).
