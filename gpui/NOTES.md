# Mail in GPUI

> **Status: built and run** (2026-11-29, rustc 1.98.1). The search tests pass on both stores, the scripted session runs to the end as an X11 client, and the pictures were taken in light and dark. This replaces round 2's issue tracker.

## Versions and licences

- GPUI through **gpui-kit 0.11.0**, which pins **gpui-pre 0.3.14** (Zed's gpui republished, since the crates.io `gpui` name is stale) and **gpui-component 0.11.0** (re-exported as `gpui_kit::component`). Apache-2.0.
  - On wgpu 30.0.1 (Vulkan; llvmpipe in the sandbox), cosmic-text 0.19.0, x11rb 0.13.2, accesskit 0.24.1.
- The mail core is the egui entry's, copied: `mail.rs` is identical, and `rich.rs` differs in its header comment.
  - mail-parser 1.0.2, mail-builder 2.0.1 (no default features), ammonia 4.2.5, html2text 0.17.4 (`css`), html5ever 0.40.1, image 0.25.10 (PNG, JPEG), ehttp 0.7.3, rust-i18n 4.2.4 (the version gpui-component reads its own locale with), chrono, serde_json, crc32fast.
- The crate is MIT. The release profile is opt-level 3, thin LTO, stripped. The binary is 48.8 MB.

## Build and run

```sh
cd gpui
CARGO_TARGET_DIR=$S/fix-targets/review-3/gpui CAPPED_MIN_FREE_G=90 $S/bin/capped \
  mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ cargo build --release
MAIL_STORE=$S/review3/corpus-large $S/fix-targets/review-3/gpui/release/mail-gpui
```

- **Harness entry:** `gpui/apps.json`. It runs `{target:gpui}/release/mail-gpui` through `harness/native/x11.sh` (an X11 client of the sandbox's XWayland), with NVIDIA's EGL vendor and Vulkan driver left out. The binary takes no argument; the store comes from `MAIL_STORE`. App id `mail-gpui`.
- The environment variables are egui's: `MAIL_STORE`, `MAIL_DRAFTS_DIR`, `MAIL_SAVE_DIR`.
- **Search check:** `MAIL_STORE_LARGE=$S/review3/corpus-large cargo test --release` runs `search_cases_small` and `search_cases_large`. Both agree with SPEC's cases, 28 of 28 on each store.

## MIME: mail-parser

The same as `../egui/NOTES.md`. `platform::load` runs `Store::open_dir` on GPUI's background executor, which parses the `.eml` files on up to 16 threads. Threading, `format=flowed` and the HTML search text are our own.

## HTML

**How it is shown**
- The part is sanitised with ammonia (`mail::sanitize`) and laid out as lines by html2text's rich renderer (`rich::lines`), as in egui and Iced.
- `view::message_body` draws each text line as one `StyledText` on the white sheet. `html_runs` turns the spans into highlight runs (weight, italic, colour, background, strike-through, underline), mono runs and link ranges. `rich_line` makes the links clickable through `InteractiveText`.
- gpui-component's `TextView` (markdown and a subset of HTML) was not used: it would be a second HTML path beside the shared core's.

**What renders** (seen in the pictures)
- Bold and semibold, italic, code in the mono face, strike-through, text and span background colour, headings h1–h6.
- Links, opened with `xdg-open`. `javascript:` is gone before drawing (the hostile picture shows the link text and no script).
- `cid:` images at their declared size, capped to the sheet. Remote images after Load images, fetched with ehttp. A blocked remote image is a box with its alt text.
- RTL: every line of a right-to-left paragraph, its left-to-right lines too, is `text_right`. GPUI shapes right-to-left text (bidi inside a line, so links stay clickable) but starts each line at the left, which the first RTL picture showed. A paragraph's direction is its first strong character; a blank line or a change of quote depth starts a new one.

**What does not render**
- These are html2text's limits, as in egui and Iced: tables (one cell per line), `<style>` blocks (ammonia removes them), web fonts, and block backgrounds, widths, padding, borders and alignment.

**Sanitiser:** ammonia, configured as in egui.

## The rest

- **i18n:** `rust-i18n` with the egui entry's `locales/app.yml` (en, ja).
- **Virtualisation:** gpui-component's `v_virtual_list`, given each row's height. The archived row is a ghost row whose height shrinks.
- **Search:** egui's vocabulary index, searched on each `InputEvent::Change` of gpui-component's `InputState`, with no debounce.
- **Highlight and elision:** matches are `StyledText` highlights. GPUI's `truncate` ends a line with "…". Attachment names use `text_ellipsis_middle`.
- **Icons:** the `corpus/icons` SVGs, served through the app's `AssetSource` and tinted by GPUI's `svg` mask.
- **Motion:** frames are requested only while something animates. The app keeps its own reduce-motion setting, so GPUI's own is set off.
- **Caret:** it blinks, then rests after 3 s (`CursorBlink::with_idle_timeout`), so an idle composer draws nothing.
- **Focus:** GPUI focus handles, plus the app's own `Focus` for rings and Tab order across the toolbar, list and composer.
- **Accessibility:** rows, buttons and fields carry `.role(...)` and `aria_*` names, and accesskit 0.24.1 is in the build. Not checked with AT-SPI in this round.
- **Theme:** Light, Dark or System; System follows `observe_window_appearance`.
- **Header:** the From, To and Cc lines are 18 px lines. GPUI's default line height for 13 px text overflowed SPEC's 96 px header and clipped Cc.

## The session

`harness/native/run.sh ljos,gpui session`, round 0 of 1, large store, `TARGETS=$S/fix-targets/review-3`, with the lane's `apps.json`; report `smoke-gpui/session/round-0/report.md` in the lane's directory. The machine was shared and loaded (one-minute load 70 to 79), so times are high for both runtimes. The session ran on the build before the RTL changes, which moves only right-to-left lines.

- First frame 350 ms, first frame that answers input 458 ms, CPU to first frame 298 ms.
- Peak cgroup memory while starting 132 MiB, settled PSS 233 MiB, settled private 155 MiB, PSS after driving 353 MiB.
- Idle: 0.34 % of one core, 67 wakeups a second, no frames.
- Driven: 32.5 % of one core; median input-to-frame 22.7 ms, p95 1113 ms; median frame interval 33.1 ms.
- Every step ran. The 2000-rows PageDown step showed 168 frames (p50 33.0 ms, 16 over 50 ms).
- Three steps drew no changed frame: "open row 0" (the first click after start is dropped; the PageDown step still reached the list), "plain", and "to typed" (as with Iced on its loaded run). The search and body typing steps drew a frame per key. Why "plain" and "to typed" show none is in "The session's pace" below.

## Re-measure lane (2026-12-04)

Spot checks on the shared machine, not published numbers: one-minute load 201 to 286 while they ran (`sess-sw4` 201 to 234, the two `sess2-` runs 228 to 286). Sessions with `harness/native/run.sh` (ROUNDS=1, the large store) in this lane's `evidence/gpui/sess-sw4/`, `sess2-sw-4/` and `sess2-gpu/`; single steps replayed with the lane's step probe in `probe-plain/` and `probe-to/`.

- **"plain" draws.** Replayed alone with the step probe (`harness/shots/probe.py`), the click on "plain" draws the plain-text body: the first changed picture, `probe-plain/0000084-plain-or-html.png`, was asked for 84 ms after the step started, about 53 ms after the press (31.3 ms in `probe-plain/inputs.txt`; the "html" click came at 112.6 ms, while that picture was being grabbed, and the body in it is still the plain one). The probe's grabs take CPU of their own, so this is not a lag. Each key typed into To draws too (`probe-to/`, one picture per key). GPUI is not dropping these frames.
- **Idle wakeups.** About 60 of the ~66 idle wakeups a second are GPUI's: on X11 every window gets a calloop timer at the monitor's refresh rate that calls `window.refresh()` whether or not anything changed (gpui-pre 0.3.14, `src/linux/x11/client.rs`, `start_refresh_loop`). Nothing is drawn when nothing is dirty, so it costs 0.33 % of one core and no frames. It is the framework's; written up as a draft for GPUI, not changed here.

### The session's pace

`ljos bench` sends every native entry's inputs at a fixed pace, whatever the app has drawn: a step lasts 80 ms an input by default (`KEY_EVERY`; the PageDown step sets 33 ms). A key is sent at its step's start; a click's press comes about 31 ms in and its release 40 ms later. The report then bounds a step two ways (`ljos_bench::session::timings`):

- Its frames, and the intervals between them, are counted from the step's start to the next step's start: about 49 ms after a click.
- Its lag and settle are measured from its inputs' own timestamps and run to the next step's first input: when that step is a click, about 31 ms after it starts.

So a frame drawn between the next step's start and its click counts as this step's lag but in the next step's frames, and a frame after the next click counts in the next step only. The three gpui sessions show each case for "plain" and "html":

- `sess2-gpu`: "plain" has a 65.5 ms lag and 0 frames; "html" has 1 frame and no lag. A changed frame landed in that gap; the timings place it there by timestamp alone, not by what it showed.
- `sess-sw4`: "plain" has no lag and 0 frames; "html" has 1 frame, 6.6 ms after its click.
- `sess2-sw-4`: "plain" has no lag and 0 frames; "html" has a 67.5 ms lag and 0 frames (its frame came after the next step started).

No picture was kept in these sessions, so what those frames showed is not known. The probe above, a separate run, drew the plain body at that step; it suggests the gap frame was the plain answer but does not confirm it.

Two things follow, for every native entry alike:

- A step can show no frame while the app drew its answer, which is then counted in the next step's frames.
- "focus to" is a click on the composer's To field 80 ms after "reply" opens the composer. When the composer has not been laid out by then, the click lands on what was there before, and Ctrl+A, BackSpace and the 28 typed keys reach no field. The saved draft shows it: in three gpui sessions (`sess-sw4`, `sess2-sw-4`, `sess2-gpu`; drafts kept beside them in the lane's `evidence/gpui/`) the draft kept the reply's To (`Þórður Ólafsson <thordur@example.org>`) and the body typed after it; egui under the same load kept it in one session of three. When the click lands, To holds the typed `"Nia Mensah" <nia@example.org>`.

So the session's pace under load is a possible explanation for the published "0 frames" for "plain" and "to typed", not an established one. What was shown: the separate probe run drew the plain body at that step, and the saved drafts of three gpui sessions kept the reply's To, so in those sessions the "focus to" click missed and "to typed" reached no field. The recorded sessions cannot say what their gap frame showed. The session was not changed (that would move every entry's numbers); the note is in `harness/caveats3.json`.

## Pictures

In the lane's `shots/gpui/` (not committed): inbox, newsletter, newsletter-images, survey, hostile, composer-error and settings-ja, each light and dark; rtl and rtl-plain (the Arabic message, light).

## What is missing from SPEC

- Accessibility names are set but were not checked against a screen reader.
- Tables keep no layout, as in egui and Iced.
- The native Wayland backend cannot run the bench (see below), so the entry runs under XWayland.

## DECISIONs

- DECISION: gpui-kit 0.11.0 as the published GPUI, with gpui-component 0.11.0 for the list, inputs and textarea.
- DECISION: the egui entry's mail core copied in; HTML through html2text's lines, not gpui-component's `TextView`.
- DECISION: run as an X11 client. The Wayland panic was checked once: gpui-pre 0.3.14 panics at `src/linux/wayland/client.rs:2099:64` (`keymap_state.as_mut().unwrap()`) when the bench's virtual keyboard sends Modifiers before a Keymap.
- DECISION: the pictures were driven with xdotool (XTEST on the sandbox's XWayland), since the lane's picture tool's wtype and virtual-pointer input did not reach the X11 client; each picture run sends one wake click first, as the first click after start is dropped.
- DECISION: the caret rests after 3 s of blinking.
- DECISION: `set_reduce_motion(false)`, with the app's own setting deciding motion.
- DECISION: RTL lines are placed with `text_right`, since GPUI leaves right-to-left lines at the left.
- DECISION: 18 px header lines, so SPEC's 96 px header holds From, To and Cc.
- DECISION: a change of quote depth starts a plain-text paragraph, so a quote under an English "wrote:" line takes its own direction (egui's `app.rs` keeps the old rule).
- DECISION: round 2's issue tracker removed with `git rm -r`.
- DECISION: the window fills whatever size it is given. `render` reads `window.viewport_size()` each frame; the sidebar keeps 220 px with Settings anchored to its bottom, the list keeps 480 px and gives way to 360 below 1280 wide, and the message pane takes the rest, its virtual list taking the height with `flex_1`. Below 560 px the pane's toolbar keeps only icons. The window opens at 1280 × 800 with a 924 × 480 minimum (`window_min_size`), and at 1280 × 800 every value is the old pinned one.
- DECISION: the fill pictures at 1024 × 700 and 1920 × 1200 (`proof/fill-all/gpui/`) are driven from the keyboard. After sway resizes the X11 window, XWayland stops delivering gpui's button presses (hover and keys still arrive); the build before the fill does the same, so it is not the change.
- DECISION: the idle refresh-loop wakeups and the "0 frames" steps are recorded, not changed: the first is GPUI's X11 backend; for the second the session's pace (which applies to every entry) is a possible explanation, not an established cause, since no session kept a picture of its gap frame.
