### Reading the web tables

- **Startup.** ljos-web is the slowest to its first contentful paint and first answering frame in both browsers:
  Chromium 276 ms and 470 ms, Firefox 407 ms and 775 ms. The fastest are Leptos, Yew, Solid and
  Sycamore, at 64–76 ms to first paint in Chromium. ljos-web compiles nothing at start: `qmlc`
  compiles each QML file to a Solid component at build time, and this build uses no wasm
  (`ljos-web/NOTES.md`). So the time is its runtime's JavaScript (627 KB, 214 KB gzip) loading and
  building the first view; where it goes is not established here.
- **Idle.** ljos-web uses about 3.3 % of a CPU while idle in both browsers (Chromium 3.23 %, Firefox
  3.35 %), against 0.37–0.75 % for the rest except Declare. Something in ljos-web keeps running when
  nothing happens; it is not identified here. Declare idles at 4.48 % in Chromium but 0.37 % in
  Firefox; the cause is not identified either.
- **Memory** is the whole browser's, so the browser's own share is in every column. Firefox's
  process tree is about twice Chromium's for the same page. ljos-web is highest in Firefox (635 MiB);
  Declare is highest in Chromium (396 MiB).
- **PageDown in Firefox.** ljos-web drops frames while scrolling 2000 rows by PageDown in Firefox:
  frame p95 83.5 ms with a median of 196 frames over 50 ms per run, where every other framework
  holds about 17 ms. In Chromium it holds 16.8 ms like the rest (one run of five had 14 long frames).
  This is ljos-web's worst result here.
- **The wheel.** Every page scrolls 100 px per notch. In Chromium, ljos-web and Declare draw a frame
  every 16.8 ms while the wheel scrolls, the others every 33.4 ms: Chromium's own wheel scrolling,
  not jank. In Firefox all hold about 17.1 ms.
- **Search.** ljos-web filters the 10 000 records in script on every key, like Ljós natively, and
  its first key is answered in 73.5 ms in Chromium and 133 ms in Firefox, against 10–22 ms for
  Yew, Sycamore, Dioxus, Leptos and Solid. Declare is between, at 39.7 ms and 63 ms.
- **Other slow steps.** ljos-web takes 54.4 ms to save an edit, 54.9 ms to close an issue and 63.7 ms
  to create one in Chromium, where the rest take 6–24 ms.
- **Accessibility.** The "a11y rows exposed" row counts the list rows that the browser's
  accessibility tree exposes. ljos-web exposes 17, Declare 23–24, Dioxus 59, Solid 61, Leptos 64, Yew
  and Sycamore 76. A virtualised list exposes only the rows it has made, so the count reflects how
  many rows each keeps in the document as much as how it labels them. It is not a screen-reader test.

### Web steps whose numbers do not compare

- **Solid's "close settings"** (172.3 ms Chromium, 153 ms Firefox) is not slow. Solid fades the
  dialog out over 150 ms with the Web Animations API before it closes it
  (`solid/src/SettingsDialog.tsx:19–22`). An animation is not a DOM change, so the lag counts the
  fade as waiting.
- **Declare's "close settings"** is `—`: the click changed nothing. Declare draws its dialog's
  Close button partly outside the dialog (about x 860–946, y 521–561 at 1280×800, after the switch
  to Japanese), and the SPEC's click at (820, 548) lands on the dialog's own background. The
  dialog stays open, so **Declare's later steps ("close issue", "new issue") ran with the settings
  dialog still up**, and their numbers do not compare. The picture is from
  `harness/web/probe-declare.mjs`.
- **Firefox's 0.0 ms lags** (ljos-web "save", "settings", "close settings", "new issue"; Declare "theme",
  "close issue", "new issue") are artefacts. A change stamped in the same millisecond as its input
  cannot be the painted answer. Firefox's timestamps here are whole milliseconds, and its frames may
  run straight after an input, so a small change made at once (a pressed state, say) can be taken
  for the answer. The cause is not established. Read the Chromium column for those steps.
- **`—`** in a session row means no DOM change followed the input: a step that changes only CSS
  state (a focus ring) or a click that did nothing.
- **A typed step's web lag is its first key's.** The web session does not time every key, so there
  is no pooled per-key table for the web.
