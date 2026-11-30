# Mail in Dioxus desktop (wry, WebKitGTK)

The `dioxus` entry's code, built with `--features desktop`; this directory holds only the launch command
(`apps.json`) and these notes. Everything the web entry's NOTES.md says about MIME, HTML, sanitising,
i18n, virtualisation, search and icons holds here, and the stylesheet is the same:
**one shared stylesheet, dioxus/assets/mail.css**.

## Versions, licences

- Dioxus 0.7.10 desktop renderer: wry 0.53.5 (Apache-2.0 OR MIT) over the system's WebKitGTK 2.54.1
  (webkit2gtk-4.1, LGPL-2.1, not bundled: the machine must have it), tao windowing. Rust 1.98.1.
- mail-parser 1.0.2, mail-builder 2.0.1, ammonia 4.2.5, dioxus-i18n 0.6.0, as the web entry.

## Build and run

```sh
# from dioxus/; [profile.native]: opt-level 3, thin LTO, codegen-units 16, strip
CAPPED_MIN_FREE_G=90 $S/bin/capped mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ \
  env CARGO_TARGET_DIR=$S/fix-targets/review-3/dioxus-desktop cargo build --profile native --features desktop
MAIL_STORE=<store dir> MAIL_DRAFTS_DIR=<dir> $S/fix-targets/review-3/dioxus-desktop/native/mail-dioxus
```

The binary is 7 746 904 B; an incremental build takes 13 s. `apps.json` names it `{target:dioxus-desktop}/native/mail-dioxus` (TARGETS=$S/fix-targets/review-3, apps.py),
and `harness/native/apps.py` fills that in under the CARGO_TARGET_DIR above. The window is 1280×800 and
undecorated, with no menu bar.

## Session (large store, headless sway, one run with Ljós, `$S/tmp/r3-L4.ZWVW/desktop/smoke2/session/round-0/report.md`)

```sh
LJOS_UI=$S/review3/ljos-ui LJOS=$S/fix-targets/review-3/ljos/release/ljos APPS=<apps.json filled by apps.py> \
  OUT=<dir> ROUNDS=1 LJOS_CUA_HOME=<own sandbox> MAIL_STORE=$S/review3/corpus-large MAIL_DRAFTS_DIR=<dir> \
  harness/native/run.sh ljos,dioxus-desktop session
```

- Startup:
  - first frame 970 ms, answering input at 988 ms;
  - 467 ms of CPU to the first frame;
  - 132 MiB peak while starting.
- Memory: settled PSS 271 MiB, 206 MiB after idling, 227 MiB after driving.
- Idle: 11.0 % of one core, 275 wakeups/s, 9.1 frames shown and 17.8 sent each second. The same page in
  Chromium idles at 0 %, so this is WebKitGTK's.
- Driven: 31 % CPU.
- The session runs to its end. Every step has lag and settle except:
  - step 1 "open row 0": one frame, no lag. The click comes 1 s after start, while `Store::load_dir` is still
    reading the 12 000 `.eml` files on its thread.
  - step 24 "to cleared" (BackSpace): no frame. Step 23 (Ctrl+A) gets a frame but selects nothing, and step 25
    then appends to the To that was never cleared, with 1 036 ms of lag.
  - A probe (`$S/tmp/r3-L4.ZWVW/probe-keys/`) sent the same keys through wtype and they were lost too; that was
    wtype's keyboard per call (see Screenshots), but the bench types with one keyboard of its own, so these
    steps are to be looked at again in the next run. The Ljós column of the same run also has no frame for
    steps 1 and 23–25.

## Screenshots (`screenshots/dioxus-desktop/`, small store, 14 PNGs, looked at)

- Right in both themes: all seven. They match the web pictures; the same CSS draws them.
- The first set (`$S/tmp/r3-L4.ZWVW/shots/dioxus-desktop/`) had survey, hostile and composer-error wrong: the
  shot driver sent keys through wtype, which makes a new virtual keyboard with a keymap of its own for every
  call, and WebKitGTK dropped the first key after each keymap change, so Ctrl+A selected nothing, the searches ran
  together and To was never cleared. The driver now holds one keyboard with the US layout's real keycodes
  (`harness/shots/keyboard.py`), as the bench's own keyboard does, and the retake has the right search, message
  and "Add a recipient" error in both themes.

## HTML

As the web entry: the ammonia output in a `srcdoc` iframe sandboxed without `allow-scripts`. It renders tables,
inline CSS, `<style>`, background colours, cid: (data URLs), RTL and links. Web fonts are blocked by the CSP.
Remote images load directly from the corpus's remote server after Load images (`Remote::Direct`: no page server).
Attachments are data URLs, because the bytes live in Rust and the webview is handed text.

## What was hard

- Keys typed while a patch was on its way were lost: wry patches the DOM asynchronously, so a controlled
  `value` written back after `oninput` overwrote newer keys. The fields became uncontrolled (`initial_value`).
- Idle CPU stays at 11 %, and the cause is inside WebKitGTK; the app runs no timers when idle.

## Missing from SPEC

- Step 1's settle: the store is not loaded 1 s after start. `load_dir` reads and parses each file in turn;
  doing that in parallel would shorten it, but it is untried.
- Idle CPU above 0 % (SPEC wants nothing to run when idle).
- The settles of steps 23–25 (above): not yet told apart from the bench's key delivery.

## DECISIONs

- DECISION: no source of its own: the `dioxus` entry's code, built with `--features desktop`; excerpts.json points at `dioxus/…` and code.json at `../dioxus/…`.
- DECISION: the system WebKitGTK 4.1, as wry requires on Linux. No bundled engine, and no system packages were installed.
- DECISION: attachments and cid: images are data URLs rather than blob URLs.
- DECISION: "System" theme follows the stylesheet's `prefers-color-scheme` query; Rust has no synchronous way to ask.
- DECISION: an undecorated 1280×800 window with no menu, so the window's picture is the app.
- DECISION: code.json was measured with the Comment.Preproc-keeping copy of code-measures.py (see ../dioxus/NOTES.md).
- DECISION: the window fills whatever size it is given (see ../dioxus/NOTES.md): 1280 × 800 at start, a 924 × 480 minimum (`with_min_inner_size`), the list's height from `onresize`.
