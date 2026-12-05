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
- `npm run test:transfer` posts a slice's bodies the way the worker does, through a `MessageChannel` with `transferOf`'s list. The message has an inline `cid:` image, a plain attachment, and a calendar attachment, which postal-mime re-encodes as a `Uint8Array`. The test checks that the list holds whole `ArrayBuffer`s only, that the buffers move rather than being copied, and that each part's bytes arrive. With `ownBytes` handing back the calendar view itself, `postMessage` throws the start-up's `DataCloneError` and 8 of its 10 checks fail, the check that each part holds a whole `ArrayBuffer` among them.

## MIME: postal-mime, in a worker pool

**How the store loads**
- `mbox.ts` is a small named mboxrd reader. It splits each `.mbox` on `From ` lines and removes one `>` from quoted `>From ` lines.
- At start-up, workers parse every message with postal-mime and send back a summary. Each worker takes byte-balanced slices of up to 500 messages or 4 MB, and there are as many workers as cores, up to 12.
- The workers send back each message's body too: whether it has HTML, the HTML and plain text, To and Cc, and the parts opening it needs: each attachment, and each part with a Content-ID, with its name, type, `cid` and bytes (`Body`, `mail.ts`). Other inline parts are not kept. The part bytes cross as transferred `ArrayBuffer`s, and the rest is structured-cloned. So opening a message parses nothing: `opened.ts` builds its `cid:` map and attachment cards from the kept parts, and Reply quotes the kept text. Once the slices are in, the main thread lets the mbox bytes go.
- A saved draft is the one message parsed on the main thread, once, when it is saved, so it joins the kept bodies.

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

## Idle CPU (FAIRNESS B26, traced 2026-12-04)

The probe is `$S/fix-targets/ufr-remeasure/flutterjs/b/probe/idle-trace.mjs`. It replays `harness/session.json` up to "idle" on the committed build, then records an 8 s Chromium trace over the idle window. The traces are `…/results/trace/solid-before{,2}.trace.json`, with a summary beside each. These are spot checks, 1 run each, at load averages of 176 and 219 on 32 cores.

- The renderer used 1.12 % and 1.49 % of a core. Over the 8 s the renderer main thread ran 428 tasks, 256 ms in all.
- Most of that is V8's garbage collector finishing after the session:
  - one major mark-compact, 163 ms;
  - 224–243 incremental marking steps;
  - background marking and sweeping on the worker threads.
- Nothing of the app's own ran: no animation (`document.getAnimations()` empty), no caret (focus on `BODY`), no timer callback or ResizeObserver in the trace. Two later 8 s windows measured 0 % in the renderer.
- So the idle number is the collector tidying the session's garbage. There is nothing of ours to fix. A harness that waits longer before its idle window would read 0 %, for every entry alike; that is the lead's call and is not changed here.

## Opening without parsing (FAIRNESS B26, A/B 2026-12-04)

Before, the workers sent back summaries only, and opening a message parsed it again with postal-mime on the main thread. Now the workers send each message's body, attachments and Content-ID parts with its summary (`Body`, `mail.ts`), and opening reads those.

**What keeping them costs, measured before the change** (`probe/keep-cost.mjs` on the large store, 1 run, load about 186):
- 12 012 messages; 113 MB of mbox. The kept bodies are 5.1 M characters of HTML, 3.5 M of text and 70.7 MB of parts.
- Cloned the way the pool sends them (500 messages a slice), that is 81.4 MB: 190 ms to serialise in the workers and 211 ms to deserialise on the main thread, spread over about 25 slices.
- So the part bytes cross as transferred `ArrayBuffer`s rather than copies. postal-mime gives a re-encoded text attachment as a `Uint8Array`, which a transfer list refuses (`DataCloneError`); `bodyOf` copies such a view into an `ArrayBuffer` of exactly its bytes (178 of the 2 492 parts in the large store).
- In return the main thread drops the mbox bytes once the slices are in.

**The session, after and before, back to back** (`harness/web/run.sh solid chromium` with `REPEAT=1` and the large store, inside `unshare -rn`; the before build is the committed one, served with `DISTS`). Two rounds, after then before each time. Spot checks, 1 run each, while other lanes' builds pushed the load average from 61 to 92 on 32 cores:

| | after 1 | before 1 | after 2 | before 2 |
|---|---|---|---|---|
| load average | 61.3 | 77.1 | 84.0 | 91.8 |
| input ready | 11 598 ms | 12 150 ms | 9 519 ms | 14 598 ms |
| "open row 0", lag / settle | 87 / 218 ms | 33 / 281 ms | 104 / 258 ms | 100 / 367 ms |
| "open large attachment", lag / settle | 59 / 192 ms | 110 / 110 ms | 107 / 232 ms | 324 / 324 ms |
| idle PSS | 256 MiB | 228 MiB | 257 MiB | 233 MiB |
| idle CPU | 1.36 % | 1.97 % | 0.49 % | 2.43 % |

- Input became ready sooner in both after runs, though the load moved too much between runs to put a number on the gain.
- Opening row 0 took longer to respond (lag 87 against 33 ms, and 104 against 100 ms) and settled sooner in both rounds (by 63 and 109 ms).
- "open large attachment" is mixed: better in round 2, worse in round 1, which is within what this load moves a single run.
- Memory is the price: about 24–28 MiB more PSS at idle (10–12 %), the kept bodies.
- All 28 steps ran with no errors in all four runs. The reports are `$S/fix-targets/ufr-remeasure/flutterjs/b/results/ab-{after,before}/{1,2}/solid.chromium.json`, and the script is `…/logs/gate2.sh`.
- An earlier gate run of the after build failed at start-up with the `DataCloneError` above, before `bodyOf` copied views. It is kept, with its reason, in `…/results/web/failed-1/`.

## What is missing

- The theme switch has no cross-fade. The SPEC makes it optional.

## DECISIONs

- DECISION: postal-mime runs in a pool of up to 12 workers at start-up, with an in-memory `Blob`. The workers keep every message's parsed body, attachments and Content-ID parts, and the main thread parses none of them (FAIRNESS B26; it replaces "the main thread parses only the message being opened"). The other way the brief named, parsing the opened message in a worker, was not needed: see "Opening without parsing" for the A/B. That A/B is two rounds of one run each, at loads 61–92, and it timed opening on row 0 and on the large attachment only. Row 0 settled sooner in both rounds (by 63 and 109 ms), but its first response was later in both (lag 87 against 33 ms, 104 against 100 ms). The large attachment was mixed: better in round 2, worse in round 1. Input became ready sooner in both rounds. So it does not show that opening is faster in general. The price is 24–28 MiB more PSS at idle.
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
