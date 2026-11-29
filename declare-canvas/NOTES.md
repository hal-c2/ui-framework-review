# Mail in Declare (canvas renderer)

The same program as `../declare`: `app/mail.declare`, its script block and the store, MIME, search and sanitiser code, unchanged. Only the renderer differs. Everything in `../declare/NOTES.md` about MIME, the sanitiser, search and the DECISIONs holds here too; this file says what the canvas changes.

## Versions, build and run

- Declare v0.7.1 (MIT) at `6b3607c9`, `postal-mime` 4.2.1, `dompurify` 3.5.0, Node 26.13.1. Declare's renderers (guide/24-renderers.md): DOM (`../declare`), canvas (this entry), and a native Mac host.
- Build: `cd declare && CAPPED_MIN_FREE_G=90 $S/bin/capped ./build.sh canvas` runs `declarec app/mail.declare -o ../builds/declare-canvas --render=canvas` and bundles the same `mime-worker.js` and `mail-host.js`.
- Size: `builds/declare-canvas/` is 1.6 MB, rebuilt with the filling window (main `1b5d936` plus that change); `app.9683fed8.js` is 1 290 112 B (330 527 gzipped), against 1 209 740 B for the DOM build.
- Serve: `node harness/web/server.mjs builds/declare-canvas 8902 --store $S/review3/corpus-large`. The session needs `--canvas`; no `--isolate`.
- `code.json` and `excerpts.json` point at `../declare`, because that is the source.

## What the canvas does differently

- **Drawing:** the whole program paints into one `<canvas>`. The browser ran on SwiftShader (no GPU).
- **Text input** (search, the composer fields) is a native input laid over the canvas, glued to its view's box every frame. That is Declare's design, measured as it is.
- **HTML mail:** the `mail` DOMIsland is "a positioned overlay above the canvas" (guide/24-renderers.md, the renderer table; guide/25-embedding.md). `host.ts` mounts the same sandboxed iframe into it, so HTML renders, and is blocked, exactly as in the DOM build.
- **What canvas cannot do here:**
  - **The island sits above every canvas layer.** An overlay cannot be drawn under a canvas Dialog or Menu, so before this build, Settings opened over an HTML message was partly covered by the frame. The island now hides while any Floating that can open over it is shown, through the library's `shown`: `visible = { app.hasHtmlBody && app.view == "html" && !app.dialog.shown && !app.preview.shown && !app.cardMenu.shown }` (`../declare/app/mail.declare`). Checked in pictures and through the island element's `display`: Settings and the card Menu now draw over an empty body, and the frame comes back when they close. The cost is that the message body blanks while a dialog or menu is open, where a DOM page would show it dimmed behind.
  - **Accessibility:** the canvas is one opaque element, and the docs say a screen reader sees nothing of it (guide/24-renderers.md). A fresh load's ARIA snapshot is one line, and the session's `a11y_rows` is 0. The DOM build exposes 40 option rows.

## The session (SPEC §9, large store)

`session.mjs … --name declare-canvas --canvas`, on build `59a9017`, on the same loaded machine as `../declare` (load average about 30).

- All 28 steps ran, exit 0. First contentful paint 628 ms, answers 628 ms, first changed canvas frame 9.7 ms. 340 678 B over 31 requests, plus the 75.5 MB store.
- "2000 rows down": lag 1 641 ms, settle 20 124 ms, 209 long tasks. "search": lag 780 ms, settle 3 047 ms (previous build: 1 685 / 4 168 ms). "search attachment": 210 / 1 327 ms. "image preview" 121 ms, "focus search" 115 ms. Every other step lagged 2–48 ms.
- **Three steps have no lag or settle:** "open row 0" (as in the previous run), "to cleared" and "to typed". The harness's canvas detector recorded no changed frame in their windows. The app does change: one probe that ran the session's own clicks and keys found the To field empty after Ctrl+A Backspace, with "Add a recipient" drawn and Save draft disabled, and holding `Nia Mensah <nia@example.org>` after typing (`$S/tmp/r3-l6b.60wp/probe/to-*.png`). The cause of the missed frames was not found.
- Idle CPU 3.10 % over the browser tree (previous run 0.12 %). PSS 650 MB, RSS 926 MB (previous run 3.32 GB PSS).
- No errors. 14 blocked scripts: the harness's probe in the sandboxed frame.
- Wheel: p95 49.9 ms; the harness reports no px per notch for a canvas, and 0 accessibility rows.
- What is still slow is what `../declare/NOTES.md` says: the Table keeps every row view it has built (the library's behaviour), so search after a deep scroll is far over budget. The formatter fix is in this build.
- **Code measures:** the same 14 files as `../declare` (20 269 tokens, 77 845 formatted characters, 21 991 gzip bytes).

## Screenshots

`$S/tmp/r3-l6b.60wp/shots/declare-canvas/`, 1280×800, light and dark, not committed, from build `59a9017`. They match the DOM shots. `6-settings-ja-*` shows Settings over the hostile HTML message with the frame hidden. `7a`–`7d` show an HTML message with a PDF card, its Open/Save Menu, Settings over it, and the frame back after closing. They use a copy of `corpus/small` with one such message added, because the corpus has no HTML message with an attachment card.

## What is missing from SPEC

- Accessibility: no tree for assistive technology (renderer limit).
- While a Dialog or Menu is open the HTML body is hidden, not shown behind it (the island's stacking, above).
- Everything listed under "What is missing" in `../declare/NOTES.md`.

## DECISIONs

- DECISION: the window fills the browser the same way as `../declare` (the same `mail.declare`), on the canvas renderer too.
- DECISION: one source tree; this build is `../declare` with `--render=canvas`, so the two entries cannot drift.
- DECISION: text input stays the native input Declare lays over the canvas.
- DECISION: on canvas, HTML mail stays in a DOMIsland, Declare's documented overlay, because the canvas cannot draw an HTML document itself. Its stacking above Dialogs is documented, so it is hidden while a Dialog or Menu is `shown`.
- DECISION: the Mac host is not built: it is macOS only, and this machine is Linux.
- DECISION: all DECISIONs in `../declare/NOTES.md` apply here unchanged.
