# Ljós on the web (ljos-web): the inbox, unchanged but for one file

This is not a rewrite. `app/` is a copy of the Ljós native inbox
(`bench/inbox/` in the ljos-ui checkout), built for the browser by
ljos-web's production site builder. The point is how far the same Ljós
source runs on the web; every change from the native source is listed
under "Portability gaps". `../ljos/` is the native app as it was copied;
exactly one file differs (`Avatar.qml`): `diff -r ../ljos app`.

## Versions

| thing | version |
|---|---|
| ljos-web | clone of hal-c2/ljos-web at `e7fa0c3015ce71c0b7810cc4c3ac92f7adab63b2` (2026-11-27), used unmodified, nothing pushed |
| app source | `bench/inbox/` as at 2026-11-27 (ljos-ui commit 33a6bf858), read-only |
| compiler front end | ljos-ui's `qml_syntax`/`qml_front` pinned by ljos-web at ljos-ui `3bdb194e` |
| Rust | 1.98.1 (mise pin), cargo through the build cap |
| Node / pnpm | 24.21.0 / 12.8.1 (mise pins) |
| Solid (`solid-js`, `@solidjs/web`) | 2.0.0; Vite 8 (the site builder's bundler) |
| Browsers (harness) | Chromium 159.0.8154.6, Firefox 159.0 (Playwright's builds) |
| Licence | ljos-web: MIT. The app is Ljós's own bench app. |

How it works, for the record: `qmlc` (Rust, native, at build time)
compiles each `.qml` file to a Solid component against the runtime's
`Ljos.Ui`/`Ljos.Layout`/`Ljos.Core`/`Ljos.Controls`/`Ljos.Models`
modules; `Ljos.Design`'s QML is the runtime's own copy of ljos-ui's
(ljos-web `docs/LJOS_WEB.md` A29–A34). No QML is interpreted at run
time. The page's reactive kernel is Solid's own signals, the default;
ljos-web's optional wasm kernel (`LJOS_KERNEL=wasm`) was not used
(DECISION: build what the default production path builds).
`JsonListModel` is the runtime's TypeScript model, fetching the JSON
the bundler emitted as an asset.

## Build and run

```sh
# Prerequisites once, in the ljos-web clone:  mise run packages   (pnpm install)
LJOS_WEB_DIR=<ljos-web clone> ljos-web/build.sh   # manifest + `mise run build:site app --out dist`
node harness/web/server.mjs ljos-web/dist 8931
# then http://127.0.0.1:8931/ in a 1280x800 window
```

`build.sh` first regenerates `app/ljos-site.json` (see "The manifest"),
then runs, in the clone:

```sh
mise run build:site ljos-web/app --out ljos-web/dist
```

The static harness server serves `dist/` as built; no special server is
needed (no COOP/COEP headers, no wasm in this configuration, the JSON
is an ordinary fetched asset, the avatars are inlined `data:` URLs).

## Headline numbers

All timings are single measurements on this shared, heavily loaded
machine (load average 20–40 from the other comparison lanes; the
build-cap queue alone was 5–7 deep). Task times inside the cap are
given, with wall-clock including the queue where it matters.

| measure | value |
|---|---|
| Clean build, `qmlc` (cargo, dev profile as `build:compiler` builds it, dependencies included) | 23.0 s of cargo inside the cap; 4 m 06 s wall including the queue |
| Clean production site build, qmlc already built (`mise run build:site`) | 11.9 s inside the cap; 2 m 25 s wall |
| `pnpm install --frozen-lockfile` (workspace, cached store) | 3.7 s |
| Incremental site build after touching `app/Main.qml` | 17.3 s inside the cap; 1 m 52 s wall. The site build is a full Vite production build each time, so "incremental" ≈ the site half of clean |
| `dist/` | 5 files, 7,735,307 B raw |
| Transfer, gzip, everything (harness's own count) | 847,395 B at startup; 849,246 B for the whole session (the Japanese catalogue chunk loads on the language switch). By file at gzip-9: JS 214,392 B, `issues.json` 616,947 B, ja chunk 1,614 B, CSS 145 B, HTML 309 B — 833,407 B total |
| Fixture | copied with the app; `generate.py --check` passes, sha256 `1bba809e…86365` as SPEC pins |
| LOC, app's own code (`cloc` 2.10, code lines, fixture and generated files excluded) | QML 1,371 in 15 files + TypeScript 341 in `logic/inbox.ts` = **1,712**. The Japanese catalogue `i18n/ja.po` is another 123 code lines. As copied from native, before the one change: 1,686 (QML 1,345 + TS 341) |
| Time to write | ~20 min wall from starting (21:25) to the session walking clean in Chromium, ~35 min to everything below finished. The app needed no writing; the time went to reading how ljos-web builds an app (its README and `docs/LJOS_WEB.md` A12/A19/A29–A34), the three capped builds' queue waits (~8 min of wall between them), and the avatar investigation |

## The session (SPEC §9)

Checked two ways: `walk.mjs` (my own Playwright walk by window
fraction, asserting the visible outcome of each step) and the harness
(`server.mjs` + `session.mjs`, `--repeat 1`, Chromium then Firefox,
`session-check.json`, `session-check-firefox.json`, and a second
Firefox run `session-check-firefox2.json`). Screenshots in `shots/`.

The walk passes every check: 7,017 issues at start; row click fills
the detail pane; PageDown moves by 10; "render crash" narrows to the
final count as typed; Down+Return opens; Edit tab; clearing the title
shows "Title is required" with Save `[disabled]` in the accessibility
tree; typing in the title and the 3-paragraph body; Save returns to
Conversation with the record at the top of the list and the edited
body; theme toggle recolours everything; Insights shows the 12-week
chart with value and week labels and the tallies; Settings is modal
with a scrim; 日本語 translates the whole window (受信トレイ, 134 件,
3 時間前, dialog included) with no tofu; Close issue removes the row
(count 7,017 → 7,016); New issue opens Edit on 無題の課題. No page
errors, no failed requests. Beyond the session I also checked: the
Starred filter (792), the labels list, "No issues match", Escape
clearing the search, and the sort selector's popup listing all four
sorts.

Harness, Chromium (one repeat): FCP 784 ms, first answering frame
815 ms, idle CPU 0.00 %, PSS 543,890 KiB for the browser tree, errors
`[]`. Every named step has a `lag_ms` but two: the opening 1 s wait
("settle"), and "open it" (Return in the list sets the tab to
Conversation, which is already showing — a step that truly changes
nothing). Scroll step (200×PageDown): lag 18.5 ms, frame p95 50 ms,
max 133 ms, 34 long frames of 906. Search key-to-final: step lag
98.9 ms, settle 1,462 ms for the whole typed query.

Harness, Firefox (one repeat, run twice): the first run was FCP
7,668 ms / answers 9,314 ms; a repeat minutes later was FCP 703 ms /
answers 1,318 ms, so the first is a cold-start-plus-loaded-machine
artifact (load average 40 at the time), not a page property. Both
runs: every step has a lag but "open it", errors `[]`. Idle CPU was
4.97 % and 3.60 % for the whole Firefox process tree, against
Chromium's 0.00 % — on this loaded machine I cannot tell how much of
that is Firefox's own housekeeping; RESULTS' ≥3-run protocol should
judge it. Firefox scroll frames were rougher (p95 150 ms, 218 long
frames of 735 in run 1).

Two SPEC numbers do not match the fixture either runtime shows: SPEC
says 7,051 open and 221 for "render crash", the generator's output
(hash-pinned, verified) has 7,017 open and 133. The same logic and
data give the same counts natively, so this is SPEC prose gone stale
against its own generator, not a web divergence.

## Means used (all the app's own, unchanged from native)

- **List virtualisation**: the keyed `ListView` over slim `{id, at}`
  keys (see `app/README.md`). On the web it is ljos-web runtime's
  ListView over Solid: at 7,017 rows the page holds 17 `[role=
  listitem]` elements and 1,115 DOM elements in all, and the harness
  counts `a11y_rows: 17`.
- **Search**: no debounce (the app's choice, kept); `Inbox.shown`
  filters the sorted records on every key.
- **i18n**: Ljós's `t`…`` messages and `plural`, compiled to ICU
  MessageFormat and formatted in the page with `Intl`; the site
  builder found `app/i18n/ja.po` in the bundle by itself and made it
  a lazily loaded catalogue; `App.language = "ja"` from the settings
  radio switches every binding, numbers (`7,017` / `134 件`) and
  relative dates included.
- **Chart**: rectangles and text, as native; renders identically
  (bars, value labels, baseline, week labels, tallies).
- **Dialog**: `Ljos.Controls`' `Dialog`, modal with scrim; the walk
  dismissed it with its Close button, as the session does (Escape is
  the app's `closePolicy`, not separately pressed).
- **Animations**: `Behavior`/animations on opacity and position run
  (sampled: the tab switch passes through intermediate opacities
  0.15…0.85, `motion.mjs`). The `ListView` row transitions do not —
  see gaps.
- **Theme switching**: `Colors.dark` on ljos-ui's design tokens; the
  toggle and the dialog's Light/Dark/System all recolour at once,
  no restart; `App.hints.colorScheme` backs "system".
- **Accessibility**: checked with Chromium's accessibility tree
  (Playwright `ariaSnapshot`) and the harness's row count. The list
  is a `list` of named `listitem`s with the position as the
  accessible description (`aria-description="1 of 7017"`); every
  control has a name; the edit errors are the fields' descriptions;
  Save reads `[disabled]` while invalid. Not separately verified:
  the selected row's selected marker, and the sort popup's items did
  not appear as `option`s in one aria snapshot of the open popup
  (they are visible and clickable; possibly a snapshot-timing
  artifact).

## Portability gaps (every change, and what could not be done)

1. **Runtime-built file names are invisible to the bundle** — the one
   change. `Avatar.qml` built its picture's path at run time
   (`"data/" + avatar.source`). The site builder emits only what the
   compiler and bundler can see: a literal `url` becomes an asset
   (`new URL(..., import.meta.url)`, which Vite then emits or
   inlines), but a computed string is resolved at run time against
   the JS chunk and 404s (`/assets/data/avatars/01.png`). Nothing
   warned about the 24 missing files at build time; the rows just
   showed the grey placeholder circle. Smallest app change: name
   each of the 24 pictures as its own `url` property and pick by the
   `NN` in `avatars/NN.png` (+33 lines, +26 code lines, one file).
   The same change is valid native Ljós. A `list<url>` of literals
   does not work — the compiler leaves array elements as plain
   strings (checked against `qmlc`), only a `url`-typed property's
   literal is rewritten. A bundle that copied listed non-code files
   to a known place, or warned when a listed file is neither
   compiled nor emitted, would have made this a no-op.
2. **`ListView` `enter`/`exit`/`displaced` transitions compile and
   silently do nothing.** SPEC §7's row insert (fade+grow, rows
   below slide) and row remove (fade, gap closes) do not happen on
   the web: rows appear and vanish at once. ljos-web says so itself
   (`docs/LJOS_WEB.md` A29: "the runtime's views have no `add`/
   `remove` transitions in either API to rename"; the same sentence
   is the comment in `packages/runtime/Ljos/Ui/views.js`), but
   `qmlc` accepts the three properties without a word — every file
   of this app compiles with empty stderr — so a team porting an app
   learns of it only by watching closely. Verified by sampling
   computed opacity in the list region across a Close-issue remove:
   no intermediate values; the same sampling sees the panel fades
   that do run. Per instructions ljos-web was not modified; the
   transitions are left in the source, doing nothing. Reduced-motion
   behaviour for rows is therefore moot on the web; for panels and
   the dialog it is the app's own `Motion`/checkbox logic, which
   runs.
3. **The manifest is hand-written.** `build-site` builds a directory
   holding `ljos-site.json` (every file with its size, the entry,
   the imports, ljos-web's commit) and refuses anything it does not
   say. Nothing in ljos-web writes that manifest for an existing app
   directory — it is the format an exporter is expected to produce —
   so `manifest.mjs` here writes it the way ljos-web's own site
   tests do (`packages/runtime/site-tests/bundle.js`). One extra
   generated file and one small script is the whole cost, but it is
   a step a team would not expect between "the app" and "the site".
4. Nothing else. For the avoidance of doubt, these all worked
   unchanged, several of them places I expected trouble: the Ljós
   dialect itself (`fill:`, `align:`/`wrap:`, `font.size`, `Tap`/
   `Hover`, `Object`, typed TS handlers, `list<T>` of TS interfaces,
   `KeyEvent` annotations), `JsonListModel` over a 7 MB file with
   the app's 1,000-a-turn `later()` decode, `MultiEffect` round
   avatar masks, `Icon` by name, `ComboBox`/`TabBar`/`Dialog`/
   `CheckBox`/`RadioButton`/`ButtonGroup`/`ScrollView`/`TextArea`
   in Ljós's own control style, the keyed list keeping rows across
   sort/search, `Behavior on fill`, CJK/Greek/Cyrillic text, and
   focus/keyboard (PageUp/PageDown ×10, Home/End, Escape) through
   Playwright's keyboard.

DECISION: built with the production defaults throughout (Solid
kernel, Ljós's control style, no prerender). The wasm kernel and
`--prerender` exist and are one flag each; neither is what an
unadorned `mise run build:site` produces, so neither is measured
here.

DECISION: `app/` carries two files no web build needs
(`fixture/generate.py`, `session.json`, plus `README.md` and
`.gitignore`) because the task said copy the app; the manifest lists
them and the builder simply never emits them. The 7 MB
`data/issues.json` is emitted (the model's literal `source`), the
avatars are inlined into the JS as `data:` URLs.

## What was hard, what was easy

Easy, to a degree that is itself the finding: the unmodified app —
15 QML files in Ljós's own dialect and a typed TypeScript module —
compiled with no errors and no warnings on the first build, and ran
with its layout at the pinned pixels (an `Item`-rooted 1280×800
`Rectangle` keeps its size in a 1280×800 viewport), its data, its
chart, its dialog, both themes and both languages. The work was
finding the build path (the README's "A site from a directory") and
writing its manifest, not persuading the app to compile.

Hard, such as it was: the avatar 404s, because the failure is silent
at build time and only a console full of 404s at run time; and
telling real Firefox numbers from a machine at load 40, which took
one repeat run. Queueing for the shared build cap cost more wall
time than any technical step.

## SPEC requirements not met on the web

- §7 row insert/remove/displaced motion: rows appear and vanish at
  once (gap 2). Panel, fade and dialog motion meet §7 as written in
  the app; theme cross-fade is the app's `Behavior on fill` where it
  has one.
- §9 step outcomes all hold; the "221" and "7,051" in SPEC's prose
  match neither runtime (133 and 7,017 from the pinned fixture).
- §10's 0 % idle: met in Chromium (0.00 %); Firefox showed
  3.6–5.0 % for the whole browser tree on a loaded machine —
  unresolved between browser and page from one run each.

## Files here

- `app/` — the app as built (one file changed from native, marked in
  its comment); `app/ljos-site.json` is generated by `manifest.mjs`.
- `dist/` — the production build.
- `build.sh`, `manifest.mjs` — the build. The checks described above
  (`probe.mjs`, `walk.mjs`, `motion.mjs`), their screenshots and the
  `session-check*.json` runs were the implementer's working files and are
  not in this repository.
