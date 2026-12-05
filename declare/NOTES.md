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
- The page module `host.ts` is bundled once per build with `--define:CANVAS=false` (this build) or `true` (the canvas build), so only the canvas build hides the HTML island under dialogs (below).
- No `--canvas` and no `--isolate` for this entry.
- `node test/search-cases.mjs <store> small|large` runs the search cases against the app's own store and search code.
- `node test/rows.mjs` checks that a row keeps its record while what it shows is unchanged, across a search that marks neither sender nor subject too, and gets a new one when its marks, language or flags change.
- `node test/arrowdown.mjs [dist] [store]` (in Chromium, through harness/web's Playwright) types three queries whose first result differs from the list before, presses ArrowDown inside the 150 ms pause and after it, and checks that the first result alone is `aria-selected`, the list has the focus, and Return there opens that row's message: the pane's sender and subject, after the app's own `stripPrefix` (`app/text.ts`), are exactly the row's, with only the row's state words after them. No conversation id reaches the DOM or the accessibility tree, so it compares what both show. Several results can share a subject, or start with another's. Its self-check reads synthetic panes back through Playwright's snapshot: a row `Ana, Invoice follow-up` against a pane `Ana, Invoice` must not match, and a row `Ana, Invoice` against `Re: Invoice` from Ana must.

## Structure

- `app/mail.declare` is the interface: the folder strip, the list (a library `Table`), the reading pane, the composer and the dialogs.
- `app/app.ts` is the script block it imports: the store, threads, rows, the open message, the composer rules.
- `app/host.ts` is the page's own module (`mail-host.js`); it mounts the HTML frame into the `mail` DOMIsland.
- The store, MIME, search, sanitiser and draft code (`mbox.ts`, `mail.ts`, `loader.ts`, `worker.ts`, `search.ts`, `sanitise.ts`, `draft.ts`, `text.ts`) is the same logic as the Solid entry.

## MIME: postal-mime, in a worker pool

- `mbox.ts` is a small named mboxrd reader. It splits on `From ` lines and removes one `>` from quoted `>From ` lines.
- At start-up a pool of workers (`mime-worker.js`) parses every message with postal-mime and sends back a summary, in byte-balanced slices. Opening a message parses it again, in full, on the main thread. The Solid entry keeps the workers' parts instead (`../solid/NOTES.md`, FAIRNESS B26); this entry was not changed that way (DECISION below).
- What postal-mime handled: UTF-8 and ISO-8859-1 bodies, quoted-printable and base64, RFC 2047 headers (Q and B), `format=flowed` with `delsp`, multipart/alternative, multipart/related (`cid:` parts) and multipart/mixed attachments, address lists.
- What it didn't do: no mbox (our reader). It does not say which text parts a message really has, so `mail.ts` reads its internal `textTypes` set (a private field). It joins parts through `new Blob(chunks).arrayBuffer()`, which in Chromium costs a browser-process round trip per read, so the worker replaces `Blob` with an in-memory class.

## HTML

- **Means:** a DOMIsland (Declare's embedding mechanism) whose element the page module `host.ts` fills with `<iframe sandbox="allow-popups allow-popups-to-escape-sandbox" srcdoc>`, no `allow-scripts`. The island provides `doc` (the sanitised document), `label` (the frame's accessible name) and `covered` (whether Settings, the image preview or the card Menu is `shown`). The frame follows `doc` and `label`. Only the canvas build follows `covered`; the DOM renderer stacks the island under Dialogs and Menus, so here the body stays visible behind them.
- **Sanitiser:** DOMPurify first, over the whole document, with forms, inputs, frames, objects, `base`, `meta` and `link` forbidden, and `srcset`, `action`, `formaction` removed. The frame then gets its own CSP: `default-src 'none'`, inline styles, images from `data:` and `blob:` only, and `store/remote/` after Load images.
- **Renders:** tables, inline CSS and `<style>`, background colours, `dir`/RTL, `cid:` images as blob URLs from the message's parts, links (open a new tab).
- **Does not render:** remote images until Load images (then only through `store/remote/`), web fonts (CSP), CSS `url()` backgrounds (replaced with `none`), forms, frames, scripts and `on*` handlers (removed), `javascript:` links (href removed). On the hostile message none of `<script>`, `onload=`, `<form>`, `<iframe>` or `javascript:` reaches the `srcdoc`.
- The plain-text view and the "Load images" bar are Declare views; only the HTML body is in the island.

## The rest

- **Search:** a scan, run once typing pauses for 150 ms (SPEC §3 allows a debounce of at most 150 ms). The field holds `query`, and each edit sets `searched` 150 ms later through `afterDelay`, keeping the wait's handle in `searchWait` and cancelling the one before it, as guide/22-time.md drops a wait a newer one replaces. So only the last edit's wait runs, 150 ms after that edit. (The guide's shorter form, which checks that the text is still the same when the wait runs, lets an older wait fire early when an edit returns the field to an earlier text: type `a`, add `b`, backspace, and the first wait searches `a` 70 ms after the last edit.) `test/debounce.mjs` runs that part of `app/mail.declare` on Declare's hand-driven clock (as upstream's test/after-delay.test.mjs does): one edit, type-add-backspace, Escape, and ArrowDown inside the pause. The list, its order line and the selection's neighbour read `searched`, and Escape clears both. ArrowDown inside the pause does not wait: `searchNow` drops the wait and searches the typed query, and the first row is taken from that search, so it is never a row of the results before it. Rows are reused by id: `rowOf` (`app/rows.ts`) keeps each conversation's row record while what it shows (language, newest message, thread length, flags, and the sender's and subject's marks) is unchanged; a new search that marks neither, because its terms match only the body, keeps the record too. The Table then matches the same object (the `id` convention, then `===`, guide/16-collections.md "Record identity"), and nothing under that row wakes. Small 28/28 and large 28/28 against `corpus/search.py` (`test/search-cases.mjs`, 12 012 messages read in 2.4 s in Node), with no differences in row fields. The highlight is a `Mark` view inside the row's text (`tagViews`).
- **List:** the library `Table` with `MailRow [ datapath = :rows[], virtualize = true ]`, 72 px rows, exposed as `option` rows (40 on a fresh load). A new query or folder scrolls it to the top. The app owns the selection (`selId`, which the reading pane and the u/s/e/r keys act on), so the Table's `selection` is derived down from it (`selection = { … }` with `commit` overridden, as the Table's own docs say for an owned value); each row's tint and `aria-selected` read `selection`. Until the review of #21 the app bound `selectedItem` instead, which rows do not read, so no row ever showed as selected. ArrowDown from the search field also sets the Table's keyboard position (`activeIndex` with `activeItem`) on the row it selects, so Return in the list opens it and the next ArrowDown moves on from it.
- **i18n:** a plain catalogue (en, ja) in `i18n.ts`; dates, numbers and sizes through `Intl`.
- **Motion:** the library's Floating/Dialog springs; with reduced motion (the setting or `prefers-reduced-motion`) the dialog's scale is overridden so it only fades.
- **Icons:** `corpus/icons`, copied in at build time, drawn through `Icon` subclasses or tinted `Image`s.
- **Code measures** (`harness/code-measures.py declare --print`, TypeScript through prettier 3.10.1, `.declare` through Declare's own `tools/format.mjs`): 20 766 tokens, 79 835 formatted characters, 22 563 gzip bytes, 15 files (20 355 / 78 115 / 22 061 and 14 files before `rows.ts` and the derived selection; 19 695 / 76 110 / 21 734 before the window filled).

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
3. **Fixed:** search waits for a 150 ms pause in typing, and an unchanged row keeps its record, so a key no longer rebuilds every result row (FAIRNESS B27).

### Where "2000 rows down" goes (FAIRNESS B27, attributed 2026-12-04)

The probes and their output are in `$S/fix-targets/ufr-remeasure/flutterjs/b/probe/` and `…/results/attr/`. They ran on the committed build before this change, 1 run each, at load averages of 140–230 on 32 cores. They are spot checks, not the published numbers.

- **The rows are kept because of Declare's rich text.** The rows are not ours to keep.
  - The row's two lines are `HTMLText [ maxLines = 1 ]`, the documented way to put a `Mark` view in text (`tagViews`).
  - `RichText.$rebuild` ends with a plain `this.layout = stack` (`upstream/runtime/src/rich-text.ts:1555`). In a replicated row that write counts as the author's touch and marks the row *diverged* (`attributes.ts:638`). The windowed reconciler keeps diverged rows alive (`attributes.ts:1320`).
  - Every row line rebuilds after it is armed: on its first width change (`$relayout` always rebuilds with `maxLines > 0`), and on each record a recycled row gets.
  - Evidence 1: a copy of the build that records each divergence saw 226 marks in 10 PageDowns, all on `layout` from `$rebuild ← $relayout ← rewidth` (`probe/diverge.mjs`).
  - Evidence 2: a copy that exempts only that write keeps 43 option rows after 200 PageDowns, against 2 011 (`declare-exempt.rows.json`, `declare-before.rows.json`). The unpatched build holds 48 268 elements.
  - Evidence 3: this change's build (rows kept by id, the 150 ms debounce) still keeps 2 011 option rows and 48 343 elements after 200 PageDowns, at a load average of 160 (`declare-after.rows.json`). Reusing a row record does not touch what the Table retains.
- **Memory.** PSS grows with the kept rows: 482 MB after "open row 0", 1 739 MB after 200 PageDowns. With the exemption it stays at 447 MB. The app's own row cache (`app.ts`, `rowCache`, one record per conversation it has shown, never pruned) is in both builds, so the difference is the Table's kept rows. On canvas it was 1 745 MB, against 542 MB with the exemption. That is the published 1.9 GB.
- **Long frames.** A Chromium trace with the V8 sampler over the 200 PageDowns (`declare-before.attr.json`) found:
  - The main thread was busy for the whole step.
  - In the tasks over 50 ms, the largest costs were script (113 s self, under tracing), forced layout (66 s) and paint and compositing (about 20 s).
  - The top functions are Declare's rich text measuring itself: `richMetrics` (`dom-rich.ts:112`; it reads `offsetHeight` and `getClientRects` on each new line) and the DOM backend's `insertBefore`/`appendChild`. Each forced layout costs more as the kept rows grow.
  - The app's own functions (`rowOf`, `rowsFor`, the open-message code) are not in the top 25.
  - On canvas, with the exemption, the last 100 PageDowns took 6.0 s instead of 71.9 s.
- **What is ours:** nothing found in the PageDown path. Every key moves the selection and opens the next message, as SPEC says.
- **Not changed, and why:** the row lines could be plain `Text` with no highlight, which would dodge the rebuild. That would make the port worse than the framework's documented highlight, only to avoid a library defect. It is written up as a draft in `$S/leads/upstream-reports/declare.md` (item 1, "Cause") and not filed.

## Screenshots

`$S/tmp/r3-l6b.60wp/shots/declare/`, 1280×800, light and dark, not committed, from build `59a9017`. Checked by eye:
- In Japanese the toolbar labels elide ("アー…", "テキ…") in the pinned 80 px buttons; English fits.
- The Settings "Close" label sits in about 7 px of a 40 px button's height.
- The list's focus ring outlines the whole Table (library).
- `7a`–`7d`: an HTML message with a PDF card, its Open/Save Menu, and Settings over it. The large store has no HTML message with an attachment card, so these use a copy of `corpus/small` with one such message added (`$S/tmp/r3-l6b.60wp/store-menu`). While the Menu or Settings is open the HTML body is hidden (below), and it comes back when they close.

## What is missing from SPEC

- The theme switch has no cross-fade (optional in the SPEC).
- Search lag after a deep scroll is far over budget, for the library reason above (its cause is traced in "Where 2000 rows down goes").

## DECISIONs

- DECISION: the App has no size line, so it fills its host, as Declare's guide says; `minWidth = 924, minHeight = 480` is its floor, below which the host pans. The panes are constraints on `app.width` and `app.height` (`listW`, `paneX`, `paneW` on the App): the sidebar keeps 220, the list keeps 480 and gives way to 360 first below 1280 wide, and the message pane takes the rest. At 1280 x 800 every value is the old pinned one, so the measured runs do not move.
- DECISION: below 1140 wide (a message pane under 560, `app.compact`) Cc has no room beside To, so once shown it takes its own row above the buttons, the full width, and the message ends 52 higher (`app.ccRow`); wider, it keeps its place beside To. The measures were re-taken with prettier 3.6.2, which formats `loader.ts` and `mbox.ts` one character longer than 3.10.1; those two files keep their 3.10.1 numbers and only `mail.declare` (Declare's own formatter) moved, by 86 tokens and 270 characters, and gzip by that run's 70 bytes.
- DECISION: under a 560 px message pane, Reply and Archive keep only their icons (their names stay as accessibility labels) and Star and Unread move up, so HTML | Plain keeps its place at the right.
- DECISION: the Settings dialog is centred on a 360 px box (`y = app.height / 2 - 180`, 220 at 800 high); the image preview is 80 % of the window, as before.
- DECISION: i18n is a plain catalogue in `i18n.ts`, not a library.
- DECISION: HTML mail is a DOMIsland holding a sandboxed iframe, mounted by the page module `host.ts`, as Declare's embedding guide describes.
- DECISION: the search highlight is a `Mark` view through `tagViews`.
- DECISION: search waits for a 150 ms pause in typing (`afterDelay`, each edit cancelling the wait before it through its handle, guide/22-time.md), the most SPEC §3 allows. The field shows each key at once, and Escape clears at once. (FAIRNESS B27; it replaces "a scan with no debounce".)
- DECISION: a row keeps its record while what it shows is unchanged (`rowOf`'s cache, keyed by conversation id), so the Table's id-then-identity match reuses the row as Declare's collections guide describes. (FAIRNESS B27.)
- DECISION: the PageDown long frames and the memory are Declare's (rich text marks recycled rows as touched, above). The row lines stay `HTMLText` with the `Mark` highlight. A draft line is in `$S/leads/upstream-reports/declare.md`, and nothing is filed upstream.
- DECISION: opening a message still parses it on the main thread here. The brief's B26 work was Solid's (`../solid/NOTES.md`); this entry's open path was left as it was.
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
- DECISION (review of #21): ArrowDown within 150 ms of an edit runs the search at once instead of selecting from the previous results.
- DECISION (review of #21): the list's selection is the Table's `selection`, derived from the app's `selId`, so the selected row shows (tint, `aria-selected`) after a click, ArrowDown from search, or Archive moving to the next row. Before, the app bound `selectedItem`, and no row showed as selected. The published numbers for declare and declare-canvas were measured before this change; the re-measure uses it.
- DECISION (review of #21): the derived selection was checked for a cost on the canvas build with the large store, because two gate sessions of the new build (load 172 and 210) had no answer to the row-0 probe within its 30 s while the build before answered at 28.5 s (load 162). A probe that clicks row 0 every 50 ms from navigation, as the session's does, and logs when the header opens and when the conversation count last changes (`$S/fix-targets/ufr-remeasure/flutterjs/b/probe-log.mjs`, results in `…/b/results/probe-log3/`; 2 runs per build, clicking and not clicking, interleaved, load 134–164, spot checks): the rows arrived at 12.6 and 18.4 s (new, clicking), 32.1 and 17.7 s (before, clicking), 29.7 and 33.3 s (new, not clicking), 18.9 and 25.3 s (before, not clicking), and row 0 opened within 1 s of them in every clicking run. So the large store's load on this machine, at this load, spreads across the probe's 30 s deadline for both builds; the selection adds no cost that shows. Those two sessions stay on disk (`…/b/results/web-select/`, `…/b/results/ab-new/`).
- Found while probing, not fixed here (both builds): on the canvas build, clicking the already open row again re-opens its message, and the header of a right-to-left message (row 0 of the large store, Arabic) is drawn left-aligned on some of those re-opens and right-aligned on others (`…/b/results/probe-log/m-new.png`, `m-old.png`).
- DECISION: toolbar buttons use 12 px labels to fit the pinned 80 px.
- DECISION: Intl formatters are made once per language and options (`format.ts`), not once per row.
- DECISION: only the canvas build hides the HTML island while Settings, the image preview or the card Menu is `shown` (FAIRNESS B27).
  - The program provides `covered`, and the page module `host.ts` sets the island's `visibility` from it when built with `CANVAS=true`.
  - The canvas renderer sets the island's `display` every frame, so the page uses `visibility`.
  - The program itself does not know which renderer draws it, as Declare's renderer guide has it.
  - In the DOM build the body stays visible behind a dialog, where the DOM renderer stacks it.
- DECISION: the Menu-over-HTML pictures use a copy of the small store with one HTML message carrying a PDF, because no corpus message has both.
- DECISION: one source for the DOM and canvas entries (`build.sh dom|canvas|both`).
