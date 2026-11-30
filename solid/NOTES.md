# Mail in Solid 2

## Versions and licences

- `solid-js` 2.0.4 and `@solidjs/web` 2.0.4 (MIT). JSX goes through `@solidjs/vite-plugin` 3.0.1.
- Vite 8.4.0 and TypeScript 7.0.2, run on Node 26.13.1.
- Libraries:
  - `postal-mime` 4.2.1 (MIT-0) parses MIME.
  - `dompurify` 3.5.0 (MPL-2.0 or Apache-2.0) sanitises HTML.
  - `@solid-primitives/virtual` 1.1.0 (MIT) virtualises the list.
  - `@solid-primitives/i18n` 3.0.1 (MIT) handles translation.
- Production build: `builds/solid/` is 324 KB. That is 211 KB of JavaScript (77.5 KB gzipped), an 89 KB MIME worker and 12 KB of CSS. It loads everything from `./` and fetches `store/<Folder>.mbox` and `store/flags.json`.

## Build and run

```sh
cd solid && npm ci
CAPPED_MIN_FREE_G=90 $S/bin/capped npx vite build     # writes ../builds/solid
node harness/web/server.mjs builds/solid 8900 --store $S/review3/corpus-large
```

- The build needs no `--canvas` and no `--isolate`.
- `npm run check` type-checks the project.
- `npm run test:search` runs the search cases from `corpus/search-cases.json` against `search.ts`.

## MIME: postal-mime, in a worker pool

**How the store loads**
- `mbox.ts` is a small named mboxrd reader. It splits each `.mbox` on `From ` lines and removes one `>` from quoted `>From ` lines.
- At start-up, workers parse every message with postal-mime and send back a summary. Each worker takes byte-balanced slices of up to 500 messages or 4 MB, and there are as many workers as cores, up to 12.
- Opening a message parses it again, in full, on the main thread.

**What postal-mime handled**
- Charsets: UTF-8 and ISO-8859-1 bodies, through TextDecoder.
- Quoted-printable and base64 parts.
- RFC 2047 headers, in both Q and B encoding.
- `format=flowed`, including `delsp`.
- multipart/alternative, multipart/related (`cid:` parts with `contentId`) and multipart/mixed attachments.
- Address lists.

**What it didn't do, or did badly**
- No mbox. The reader above is our own.
- It does not say which text parts a message really has. It fills `text` from the HTML part and `html` from the plain part, so `mail.ts` reads the parser's internal `textTypes` set. That is a private field and could change.
- It joins each part through `new Blob(chunks).arrayBuffer()`. In Chromium every Blob read is a round trip to the browser process, so parsing 1 600 messages took 3.1 s. The worker replaces `Blob` with an in-memory `Joined` class (`worker.ts`), which brings the whole cold start to about 1.3 s, including a 330 ms fetch.

## HTML

**How it is shown**
- The platform's own DOM, in `<iframe sandbox="allow-popups allow-popups-to-escape-sandbox" srcdoc>`.
- The frame runs no scripts and has its own CSP: `default-src 'none'`, with images only from `data:`, `blob:` and, after Load images, `store/remote/`.

**What renders**
- Tables, inline CSS, `<style>` blocks, background colours, `dir`/RTL markup.
- `cid:` images, which become blob URLs made from the message's parts.
- Links, which open a new tab (`target=_blank`, `rel=noopener`).

**What is blocked or doesn't render**
- Remote images until Load images, and then only through `store/remote/`.
- Web fonts: CSP blocks them, so the mail's fallback fonts are used.
- CSS `url()` backgrounds, which are replaced with `none`.
- Forms, iframes, objects, scripts and `on*` handlers, which are removed.
- `javascript:` links, which lose their href.

**Sanitiser**
- DOMPurify runs first, over the whole document, with forms, frames, `base`, `meta` and `link` forbidden.
- A hook rewrites `img` sources, so blocked images become empty boxes of their declared size, and sets link targets.
- On the hostile message, nothing of `<script>`, `onload=`, `<form>`, `<iframe>` or `javascript:` reaches the `srcdoc`. The screenshot run checks this.

## The rest

- **i18n:** `@solid-primitives/i18n`, with two flat dictionaries (en, ja). Dates, numbers and sizes go through `Intl`. Rows set their direction explicitly from the first strong character: Chromium does not re-run `dir=auto` when a recycled element only changes its text, so Latin rows were drawn RTL after an Arabic search.
- **Virtualisation:** `createVirtualList` from `@solid-primitives/virtual`, with 72 px rows and an overscan of 3. Only the visible rows and the overscan exist in the DOM. A new query or folder scrolls the list to the top through the primitive's `scrollToIndex`: when the rows shrink, the browser clamps `scrollTop` without a scroll event, and the list kept an offset past its end, so it drew nothing.
- **Search:** a scan with no debounce. Every message's subject, sender and body words are built once at start-up, then every key scans and ranks them as SPEC §3 says. The result is small 28/28 and large 28/28 against `corpus/search.py`, with no differences in row fields.
- **Motion:** CSS for the row leaving, the earlier messages growing (`@starting-style`) and the row fades. WAAPI for the composer, the dialogs and the `::backdrop`. Reduce motion (the setting or `prefers-reduced-motion`) turns every movement into a fade.
- **Icons:** the `corpus/icons` SVGs, inlined through a small `Icon` component.
- **Accessibility:**
  - The list is a `listbox` of `option` rows with `aria-activedescendant`.
  - Composer errors are tied to their fields with `aria-describedby` and `aria-invalid`.
  - The dialogs are native `<dialog>` elements opened with `showModal`, and focus returns to Settings when the dialog closes.

## What was hard

- **The Solid 2 API shift.** `createEffect(source, apply)`, writes batched in microtasks (`flush()` before reading the DOM), and class objects that must be booleans.
- **The postal-mime Blob cost.** It was invisible in Node and took 3 s in Chromium.
- **Exact pinned geometry.** Borders moved children by 1 px, so the strip edge and the dialog edge are box-shadows.
- **Making the hostile screenshot.** "Claim your prize" exists only as HTML link text, and search reads the plain part (SPEC §3), so searching for it finds nothing. That matches `search.py`. The shot instead searches "gustavo mockups" and opens the hostile result.

## The session (SPEC §9, large store)

The last run is on the final build: `node harness/web/session.mjs … --name solid`, with no `--canvas` and no `--isolate`.
- All 28 steps ran and the exit code was 0.
- First contentful paint 112 ms. Input ready 2 711 ms. Idle CPU 0.12 %. PSS 326 MB.
- 83 KB over 18 requests, plus the 75.6 MB store.
- "close settings" changed a frame 160 ms after the input. "archive" settled 219 ms after it.
- The machine's load average was 34 on 32 cores during this run, from other lanes' builds. An earlier run of the same app on a quieter machine answered in 1 512 ms.
- The wheel run scrolled 0 px per notch. It waits a fixed 1.5 s and then scrolls, and under that load the rows were not there yet. The earlier run scrolled 100 px per notch, with a p95 of 33 ms.
- The 10 errors are all the same Chromium message, "Blocked script execution in 'about:srcdoc'". The harness's own probe tries to run in the mail frame, and the sandbox stops it.
- `a11y_rows` is 0. That has two causes:
  - The session ends by archiving the only "site survey" result, so the list really is empty.
  - Playwright quotes an option name that holds a colon (`- 'option "…"'`), and the harness's row pattern does not allow the quote.

## What is missing

- The theme switch has no cross-fade. The SPEC makes it optional.

## DECISIONs

- DECISION: postal-mime runs in a pool of up to 12 workers at start-up, with an in-memory `Blob`. The main thread parses only the message being opened.
- DECISION: earlier messages in a thread are 36 px rows that expand to plain text in place.
- DECISION: Cc sits in the To row, behind a "Cc" link, so the pinned To, error, Subject and Body boxes stay where they are.
- DECISION: the expanded message is the newest one in the thread outside Drafts, so a saved reply draft does not replace it.
- DECISION: the header limits the subject to 2 lines, so the From, To and Cc lines stay inside y 100–196.
- DECISION: rows get an explicit direction from their first strong character, not `dir=auto`.
- DECISION: search is a scan with no debounce.
- DECISION: a new query or folder scrolls the list to the top.
- DECISION: the theme switch is instant.
- DECISION: an image card opens a preview dialog. Other cards open a popover with Open and Save.
- DECISION: icons are `corpus/icons`, inlined.
- DECISION: the window fills whatever size it is given. `.window` sets `--lw: clamp(360px, 100vw − 800px, 480px)`, so the list keeps 480 px and gives way to 360 below 1280 wide; the message pane takes the rest, and Settings, the theme switch, the composer and its buttons are placed against the right and bottom edges. The virtual list reads its height from a ResizeObserver instead of 712. Below 1140 px the pane's toolbar keeps only its icons, packed left. The window keeps 924 × 480 at least (`min-width`/`min-height`), and at 1280 × 800 every box is the old pinned one.
- DECISION: the fill-all measures were re-taken with prettier 3.6.2. It reproduces the old tokens exactly but counts `loader.ts` and `mbox.ts`, which the fill does not touch, one character longer each than the committed numbers (81 287 chars, 23 101 gzip against 81 285 and 23 100).
