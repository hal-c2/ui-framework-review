# Mail in Declare (DOM renderer)

## Versions and licences

- Declare v0.7.1 (MIT), pinned at commit `6b3607c9cc8bbf52e4bf047bc3bd8cba129fe8bf`. It is not vendored: `build.sh` clones it into `upstream/` (git-ignored) and runs `npm install` there.
- Node 26.13.1. `esbuild` (from Declare's own `node_modules`) bundles the MIME worker and the page module.
- Libraries: `postal-mime` 4.2.1 (MIT-0) parses MIME; `dompurify` 3.5.0 (MPL-2.0 or Apache-2.0) sanitises HTML.
- Production build: `builds/declare/` is 1.5 MB in all, rebuilt with the filling window (from main `1b5d936` plus that change). `app.10512da1.js` is 1 210 569 B (306 123 gzipped), `mime-worker.js` 96 706 B (31 510), `mail-host.js` 671 B. declarec also copies the sibling `.ts` files into the build as source assets. It loads everything from `./` and fetches `store/<Folder>.mbox` and `store/flags.json`.

## Build and run

```sh
cd declare && CAPPED_MIN_FREE_G=90 $S/bin/capped ./build.sh dom     # writes ../builds/declare
node harness/web/server.mjs builds/declare 8901 --store $S/review3/corpus-large
```

- `./build.sh canvas` writes `../builds/declare-canvas` from the same source, `./build.sh both` writes both.
- No `--canvas` and no `--isolate` for this entry.
- `node test/search-cases.mjs <store> small|large` runs the search cases against the app's own store and search code.

## Structure

- `app/mail.declare` is the interface: the folder strip, the list (a library `Table`), the reading pane, the composer and the dialogs.
- `app/app.ts` is the script block it imports: the store, threads, rows, the open message, the composer rules.
- `app/host.ts` is the page's own module (`mail-host.js`); it mounts the HTML frame into the `mail` DOMIsland.
- The store, MIME, search, sanitiser and draft code (`mbox.ts`, `mail.ts`, `loader.ts`, `worker.ts`, `search.ts`, `sanitise.ts`, `draft.ts`, `text.ts`) is the same logic as the Solid entry.

## MIME: postal-mime, in a worker pool

- `mbox.ts` is a small named mboxrd reader. It splits on `From ` lines and removes one `>` from quoted `>From ` lines.
- At start-up a pool of workers (`mime-worker.js`) parses every message with postal-mime and sends back a summary, in byte-balanced slices. Opening a message parses it again, in full, on the main thread.
- What postal-mime handled: UTF-8 and ISO-8859-1 bodies, quoted-printable and base64, RFC 2047 headers (Q and B), `format=flowed` with `delsp`, multipart/alternative, multipart/related (`cid:` parts) and multipart/mixed attachments, address lists.
- What it didn't do: no mbox (our reader). It does not say which text parts a message really has, so `mail.ts` reads its internal `textTypes` set (a private field). It joins parts through `new Blob(chunks).arrayBuffer()`, which in Chromium costs a browser-process round trip per read, so the worker replaces `Blob` with an in-memory class.

## HTML

- **Means:** a DOMIsland (Declare's embedding mechanism) whose element the page module `host.ts` fills with `<iframe sandbox="allow-popups allow-popups-to-escape-sandbox" srcdoc>`, no `allow-scripts`. The island provides two values, `doc` (the sanitised document) and `label` (the frame's accessible name), and the frame follows them.
- **Sanitiser:** DOMPurify first, over the whole document, with forms, inputs, frames, objects, `base`, `meta` and `link` forbidden, and `srcset`, `action`, `formaction` removed. The frame then gets its own CSP: `default-src 'none'`, inline styles, images from `data:` and `blob:` only, and `store/remote/` after Load images.
- **Renders:** tables, inline CSS and `<style>`, background colours, `dir`/RTL, `cid:` images as blob URLs from the message's parts, links (open a new tab).
- **Does not render:** remote images until Load images (then only through `store/remote/`), web fonts (CSP), CSS `url()` backgrounds (replaced with `none`), forms, frames, scripts and `on*` handlers (removed), `javascript:` links (href removed). On the hostile message none of `<script>`, `onload=`, `<form>`, `<iframe>` or `javascript:` reaches the `srcdoc`.
- The plain-text view and the "Load images" bar are Declare views; only the HTML body is in the island.

## The rest

- **Search:** a scan with no debounce, as SPEC §3. Small 28/28 and large 28/28 against `corpus/search.py` (`test/search-cases.mjs`, 12 012 messages read in 2.4 s in Node), with no differences in row fields. The highlight is a `Mark` view inside the row's text (`tagViews`).
- **List:** the library `Table` with `MailRow [ datapath = :rows[], virtualize = true ]`, 72 px rows, exposed as `option` rows (40 on a fresh load). A new query or folder scrolls it to the top.
- **i18n:** a plain catalogue (en, ja) in `i18n.ts`; dates, numbers and sizes through `Intl`.
- **Motion:** the library's Floating/Dialog springs; with reduced motion (the setting or `prefers-reduced-motion`) the dialog's scale is overridden so it only fades.
- **Icons:** `corpus/icons`, copied in at build time, drawn through `Icon` subclasses or tinted `Image`s.
- **Code measures** (`harness/code-measures.py declare --print`, TypeScript through prettier 3.10.1, `.declare` through Declare's own `tools/format.mjs`): 20 355 tokens, 78 115 formatted characters, 22 061 gzip bytes, 14 files (19 695 / 76 110 / 21 734 before the window filled).

## The session (SPEC §9, large store)

`session.mjs … --name declare`, no `--canvas`, no `--isolate`, on build `59a9017`. The machine's load average was about 30 on 32 cores during the run (other lanes' builds).

- All 28 steps ran, exit 0, and every step has a lag and a settle. First contentful paint 404 ms, answers 493 ms. 321 671 B over 44 requests, plus the 75.5 MB store.
- "open row 0": 580 ms (one 317 ms long task: the first full parse and the frame). The previous build's run showed no change for this step.
- "2000 rows down": lag 9 ms, settle 34 819 ms, 166 long tasks. "search": lag 3 587 ms, settle 4 072 ms. "search attachment": 490 / 2 068 ms. "focus search" 165 ms, "japanese" 156 ms. Every other step lagged 0–53 ms.
- Idle CPU 5.58 % over the whole browser tree (the previous run, at a load average of 54–65: 11.99 %). Not traced further.
- PSS 552 MB, RSS 883 MB (previous run: 1.63 GB PSS).
- No errors. 12 blocked scripts: the harness's probe trying to run in the sandboxed frame.
- Wheel: p95 16.8 ms, 100 px per notch, 40 `option` rows for the accessibility tree.

**What is still slow, and why.**
1. **Fixed:** `rowsFor` rebuilds every result row on each key, and each row's date made new `Intl` formatters. `format.ts` now keeps one per language and options. The first key, "q", on a fresh load: 360 ms (was 1 262 ms), and `Intl` no longer shows in its profile.
2. **The library's behaviour:** Declare's `Table` keeps every row view it has built, and the app has no handle to release them. After 200 PageDowns the first key "q" took 7 958 ms (at a load average of 62), 4 003 ms of it in the browser's native `remove`, replacing the dataset under the 2 000-odd retained rows. That is why "search" in the session, which comes after "2000 rows down", still lags 3.6 s. It is not the app's code and it is not fixed here.

## Screenshots

`$S/tmp/r3-l6b.60wp/shots/declare/`, 1280×800, light and dark, not committed, from build `59a9017`. Checked by eye:
- In Japanese the toolbar labels elide ("アー…", "テキ…") in the pinned 80 px buttons; English fits.
- The Settings "Close" label sits in about 7 px of a 40 px button's height.
- The list's focus ring outlines the whole Table (library).
- `7a`–`7d`: an HTML message with a PDF card, its Open/Save Menu, and Settings over it. The large store has no HTML message with an attachment card, so these use a copy of `corpus/small` with one such message added (`$S/tmp/r3-l6b.60wp/store-menu`). While the Menu or Settings is open the HTML body is hidden (below), and it comes back when they close.

## What is missing from SPEC

- The theme switch has no cross-fade (optional in the SPEC).
- Search lag after a deep scroll is far over budget, for the library reason above.

## DECISIONs

- DECISION: the App has no size line, so it fills its host, as Declare's guide says; `minWidth = 924, minHeight = 480` is its floor, below which the host pans. The panes are constraints on `app.width` and `app.height` (`listW`, `paneX`, `paneW` on the App): the sidebar keeps 220, the list keeps 480 and gives way to 360 first below 1280 wide, and the message pane takes the rest. At 1280 x 800 every value is the old pinned one, so the measured runs do not move.
- DECISION: below 1140 wide (a message pane under 560, `app.compact`) Cc has no room beside To, so once shown it takes its own row above the buttons, the full width, and the message ends 52 higher (`app.ccRow`); wider, it keeps its place beside To. The measures were re-taken with prettier 3.6.2, which formats `loader.ts` and `mbox.ts` one character longer than 3.10.1; those two files keep their 3.10.1 numbers and only `mail.declare` (Declare's own formatter) moved, by 86 tokens and 270 characters, and gzip by that run's 70 bytes.
- DECISION: under a 560 px message pane, Reply and Archive keep only their icons (their names stay as accessibility labels) and Star and Unread move up, so HTML | Plain keeps its place at the right.
- DECISION: the Settings dialog is centred on a 360 px box (`y = app.height / 2 - 180`, 220 at 800 high); the image preview is 80 % of the window, as before.
- DECISION: i18n is a plain catalogue in `i18n.ts`, not a library.
- DECISION: HTML mail is a DOMIsland holding a sandboxed iframe, mounted by the page module `host.ts`, as Declare's embedding guide describes.
- DECISION: the search highlight is a `Mark` view through `tagViews`.
- DECISION: search is a scan with no debounce.
- DECISION: earlier messages in a thread are 36 px rows that expand in place.
- DECISION: Cc sits in the To row behind a "Cc" link, so the pinned boxes stay where they are.
- DECISION: icons are `corpus/icons`, through `Icon` subclasses or tinted `Image`s.
- DECISION: an image card opens a full-presentation Dialog; other cards open a Menu with Open and Save.
- DECISION: "+ n more" is measured with canvas `measureText`.
- DECISION: the expanded message is the newest one in the thread outside Drafts.
- DECISION: the theme switch is instant.
- DECISION: a new query or folder scrolls the list to the top.
- DECISION: toolbar Star and Unread are icon-only, with accessible names.
- DECISION: dialog motion is the library Spring, with a reduced-motion scale override.
- DECISION: ArrowDown in search moves focus to the list a frame later; Return in search opens the selection.
- DECISION: toolbar buttons use 12 px labels to fit the pinned 80 px.
- DECISION: Intl formatters are made once per language and options (`format.ts`), not once per row.
- DECISION: the HTML island is hidden while Settings, the image preview or the card Menu is `shown`. The canvas build needs it (`../declare-canvas/NOTES.md`); the DOM build shares the source and does the same, so its message body blanks while one of them is open.
- DECISION: the Menu-over-HTML pictures use a copy of the small store with one HTML message carrying a PDF, because no corpus message has both.
- DECISION: one source for the DOM and canvas entries (`build.sh dom|canvas|both`).
