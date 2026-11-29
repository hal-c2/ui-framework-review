# Mail in Declare (DOM renderer)

## Versions and licences

- Declare v0.7.1 (MIT), pinned at commit `6b3607c9cc8bbf52e4bf047bc3bd8cba129fe8bf`. It is not vendored: `build.sh` clones it into `upstream/` (git-ignored) and runs `npm install` there.
- Node 26.13.1. `esbuild` (from Declare's own `node_modules`) bundles the MIME worker and the page module.
- Libraries: `postal-mime` 4.2.1 (MIT-0) parses MIME; `dompurify` 3.5.0 (MPL-2.0 or Apache-2.0) sanitises HTML.
- Production build: `builds/declare/` is 1.5 MB in all. `app.6dccebe4.js` is 1 202 902 B (305 174 gzipped), `mime-worker.js` 96 706 B (31 510), `mail-host.js` 671 B. declarec also copies the sibling `.ts` files into the build as source assets. It loads everything from `./` and fetches `store/<Folder>.mbox` and `store/flags.json`.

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

- **Search:** a scan with no debounce, as SPEC §3. Small 28/28 and large 28/28 against `corpus/search.py` (`test/search-cases.mjs`, 12 012 messages read in 2.5 s in Node), with no differences in row fields. The highlight is a `Mark` view inside the row's text (`tagViews`).
- **List:** the library `Table` with `MailRow [ datapath = :rows[], virtualize = true ]`, 72 px rows, exposed as `option` rows (40 on a fresh load). A new query or folder scrolls it to the top.
- **i18n:** a plain catalogue (en, ja) in `i18n.ts`; dates, numbers and sizes through `Intl`.
- **Motion:** the library's Floating/Dialog springs; with reduced motion (the setting or `prefers-reduced-motion`) the dialog's scale is overridden so it only fades.
- **Icons:** `corpus/icons`, copied in at build time, drawn through `Icon` subclasses or tinted `Image`s.

## The session (SPEC §9, large store)

`session.mjs … --name declare`, no `--canvas`, no `--isolate`. The machine's load average was 54–65 on 32 cores during the run (other lanes' builds, and this lane's canvas build for part of it).

- All 28 steps ran, exit 0. First contentful paint 500 ms, answers 568 ms. 317 671 B over 32 requests, plus the 75.5 MB store.
- Every step but three lagged 0–263 ms. "close settings" 87 ms lag, 340 ms settle; "archive" 6 / 318 ms.
- "2000 rows down": lag 1 428 ms, settle 6 264 ms. "search": lag 4 347 ms in one long task. "search attachment": 723 / 2 195 ms.
- "open row 0" and "preview closed" show no frame change. The Solid entry shows the same, so it is the harness's detector.
- Idle CPU 11.99 % over the whole browser tree; a main-thread probe on the idle page measured about 1 %. The rest was not traced and may be the machine's load.
- PSS 1.63 GB (Solid: 326 MB); the JS heap is 40–76 MB. Most of the rest is likely the retained rows below.
- 15 errors, all "Blocked script execution in 'about:srcdoc'/'about:blank'": the harness's probe trying to run in the sandboxed frame.
- `a11y_rows` 0: the session ends with an empty list (it archives the only "site survey" result), and the harness's pattern does not allow Playwright's quoted `'option "…"'`. A fresh load has 40 option rows.
- Wheel: p95 33 ms, 0 px per notch (the harness waits a fixed 1.5 s before scrolling).

**Why search is slow here.** Two causes, measured with a probe:
1. `rowsFor` builds every result row again on each key, and each row's date makes new `Intl` formatters: 128–347 ms a key. A cached-formatter `format.ts` is written but not built (capped refused, below).
2. The library Table keeps every row view it has built. After "2000 rows down" there are 2 011 row views and 48 343 DOM nodes, and replacing the dataset spends about 1.8 s in native `remove`. The first key, "q", took 3 890 ms after the deep scroll and 1 262 ms on a fresh load. That is the library's behaviour; the app has no handle to release the rows.

## Screenshots

`$S/tmp/r3-l6.V63z/shots/declare/`, 1280×800, light and dark, not committed. Checked by eye:
- In Japanese the toolbar labels elide ("アー…", "テキ…") in the pinned 80 px buttons; English fits.
- The Settings "Close" label sits in about 7 px of a 40 px button's height.
- The list's focus ring outlines the whole Table (library).

## What is missing from SPEC

- The theme switch has no cross-fade (optional in the SPEC).
- Search lag after a deep scroll is far over budget, for the library reason above.
- The cached formatter fix is not in the build: `CAPPED_MIN_FREE_G=90 capped ./build.sh both` exited 75 (84 G free, under the 90 G floor). `app/format.ts` was put back to what the build has, so source and build agree; the fix is kept outside the repo.

## DECISIONs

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
- DECISION: after capped's exit 75 the build was not retried; the source was kept equal to the build.
- DECISION: one source for the DOM and canvas entries (`build.sh dom|canvas|both`).
