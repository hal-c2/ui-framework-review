# Mail in Declare (canvas renderer)

The same program as `../declare`: `app/mail.declare`, its script block and the store, MIME, search and sanitiser code, unchanged. Only the renderer differs. Everything in `../declare/NOTES.md` about MIME, the sanitiser, search and the DECISIONs holds here too; this file says what the canvas changes.

## Versions, build and run

- Declare v0.7.1 (MIT) at `6b3607c9`, `postal-mime` 4.2.1, `dompurify` 3.5.0, Node 26.13.1. Declare's renderers (guide/24-renderers.md): DOM (`../declare`), canvas (this entry), and a native Mac host.
- Build: `cd declare && CAPPED_MIN_FREE_G=90 $S/bin/capped ./build.sh canvas` runs `declarec app/mail.declare -o ../builds/declare-canvas --render=canvas` and bundles the same `mime-worker.js` and `mail-host.js`.
- Size: `builds/declare-canvas/` is 1.5 MB; `app.5423d7a0.js` is 1 283 272 B (326 917 gzipped), against 1 202 902 B for the DOM build.
- Serve: `node harness/web/server.mjs builds/declare-canvas 8902 --store $S/review3/corpus-large`. The session needs `--canvas`; no `--isolate`.
- `code.json` and `excerpts.json` point at `../declare`, because that is the source.

## What the canvas does differently

- **Drawing:** the whole program paints into one `<canvas>`. The browser ran on SwiftShader (no GPU).
- **Text input** (search, the composer fields) is a native input laid over the canvas, glued to its view's box every frame. That is Declare's design, measured as it is.
- **HTML mail:** the `mail` DOMIsland is "a positioned overlay above the canvas" (guide/24-renderers.md, the renderer table; guide/25-embedding.md). `host.ts` mounts the same sandboxed iframe into it, so HTML renders, and is blocked, exactly as in the DOM build.
- **What canvas cannot do here:**
  - **The island sits above every canvas layer.** An overlay cannot be drawn under a canvas Dialog or Menu, so when Settings or an attachment Menu opens over an HTML message, the frame stays on top and covers part of the dialog. The closest documented thing is to hide the island while a Floating is shown (`visible = { app.hasHtmlBody && app.view == "html" && !app.dialog.shown && … }`, using the library's `shown`). That change is written down, not built: capped exited 75 (84 G free under the 90 G floor), so the build keeps the plain `visible`.
  - **Accessibility:** the canvas is one opaque element, and the docs say a screen reader sees nothing of it (guide/24-renderers.md). A fresh load's ARIA snapshot is one line, and the session's `a11y_rows` is 0. The DOM build exposes 40 option rows.

## The session (SPEC §9, large store)

`session.mjs … --name declare-canvas --canvas`, on the same loaded machine as `../declare`.

- All 28 steps ran, exit 0. First contentful paint 344 ms, answers 350 ms. 338 833 B over 24 requests at start-up, plus the 75.5 MB store. The harness's first-canvas-frame time came out as −1.6 ms, before the paint it is measured from.
- "close settings" now changes a frame: lag 45 ms, settle 245 ms. Round 2 saw no change for this step. "archive" 3 / 237 ms.
- "2000 rows down": lag 926 ms, settle 25 192 ms. "search": lag 1 685 ms, settle 4 168 ms. The causes are the ones in `../declare/NOTES.md` (a new formatter per row, and the Table's retained rows).
- Idle CPU 0.12 % (the DOM build: 11.99 %). PSS 3.32 GB.
- 14 errors, all "Blocked script execution in 'about:blank'/'about:srcdoc'": the harness's probe in the sandboxed frame.
- Wheel: p95 16.8 ms; the harness reports no px per notch for a canvas.

## Screenshots

`$S/tmp/r3-l6.V63z/shots/declare-canvas/`, 1280×800, light and dark, not committed. They match the DOM shots, except that in `6-settings-ja-*` the HTML frame of the open message covers the settings dialog, as described above.

## What is missing from SPEC

- Accessibility: no tree for assistive technology (renderer limit).
- The island over Dialogs and Menus (fix written down, not built).
- Everything listed under "What is missing" in `../declare/NOTES.md`.

## DECISIONs

- DECISION: one source tree; this build is `../declare` with `--render=canvas`, so the two entries cannot drift.
- DECISION: text input stays the native input Declare lays over the canvas.
- DECISION: on canvas, HTML mail stays in a DOMIsland, Declare's documented overlay, because the canvas cannot draw an HTML document itself. Its stacking above Dialogs is documented, and the fix (hide it while a Floating is `shown`) is not built after capped's exit 75.
- DECISION: the Mac host is not built: it is macOS only, and this machine is Linux.
- DECISION: all DECISIONs in `../declare/NOTES.md` apply here unchanged.
