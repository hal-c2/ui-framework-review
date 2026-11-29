# declare-canvas: the Declare inbox on its canvas renderer

Same source as `../declare` (`app/inbox.declare` + `app/inbox-data.ts`, unchanged); only the renderer differs.

- Versions: Declare v0.7.1 (commit 6b3607c9), Node 26.13.1. Licence: Declare MIT; this app MIT.
- Renderers in Declare (docs/guide/24-renderers.md): DOM (the default, measured as `../declare`), canvas (this entry), and a Mac host on Core Animation (macOS only).
- Build (capped): `cd $S/compare/declare && CAPPED_MIN_FREE_G=90 $S/bin/capped node upstream/tools/declarec.mjs app/inbox.declare -o ../declare-canvas/dist --render=canvas` (2 s, the same 2 warnings as the DOM build).
- Serve: `node $S/compare/harness/web/server.mjs $S/compare/declare-canvas/dist <port>`
- Size (raw / gzip): app.0609491f.js 770,281 / 219,112 (DOM build: 687 KB / 193 KB). Transfer at start 865,562 B (34 requests: code, issues.json, avatars).
- cloc: as `../declare`: inbox.declare 407 + inbox-data.ts 180 = 587.
- Session check (`--canvas`, Chromium, SwiftShader): fcp 272 ms, first canvas frame 15 ms, answers 282 ms; 19 of 20 steps measured, lag 1–49 ms; "close settings" showed no change. Idle CPU 3.23 % (end of session, new-issue dialog open), PSS 425 MB, no errors, a11y rows 0. Screenshots `shots/start.png` and `shots/ja.png` match the DOM build's walk shots pixel for pixel (`../declare/walk/02-row0.png`, `15b-ja.png`), including the DOM build's quirks: the identicon avatars drawn off-centre in their circles and the Japanese "Close" button overhanging the dialog's right edge. Both come from the app, not the renderer.

## Missing from SPEC
- Accessibility: the canvas renderer is opaque to screen readers (the docs say so); 0 a11y rows, against 23 in the DOM build.
- "close settings": the session saw no frame change after the click. Not traced; the following "close issue" step ran normally.
- As `../declare`: 133 issues for the render-crash search (fixture).

## DECISIONs
- DECISION: the Mac host (Core Animation) is not built: macOS only, and this machine is Linux.
- DECISION: one source tree; the canvas dist is written from `../declare` with `--render=canvas`, so the two entries cannot drift.
- DECISION: text input stays a native input laid over the canvas (Declare's design); measured as is.
