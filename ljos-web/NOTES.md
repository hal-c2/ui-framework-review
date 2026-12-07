# Ljós on the web: the mail app, three ways (round 3)

The three web entries build the same app as the native one, `../ljos/`: its `.ljos` files, TypeScript and `i18n/ja.po`, written in Ljós's dialect (`import Ljos.*`, TS, t``). Only `source/`, where the mail comes from, is this directory's. `../ljos/NOTES.md` covers the app itself: MIME, HTML, sanitiser, search, the stock means and the gaps. This file covers what differs on the web.

- **ljos-web:** a read-only clone of hal-c2/ljos-web at main `32a68ef6` (2026-12-07, the first main that reads `.ljos` files; before: `04d02307`, round 3: `c8e9f5ec`), MIT. Nothing was pushed to it.
- **qmlc:** that clone's, built debug through capped (`$S/shared-target/ljos-web/debug/qmlc`, copied out to `$R/ljos-entry/targets/ljos-web/qmlc`), rustc 1.98.1. It keeps its name; it compiles `.ljos` and `.qml` files alike.
- **Third-party code in the app:** none. The builds bundle ljos-web's runtime and Solid, as its site builder does.

## Build and run

```
LJOS_WEB_DIR=<ljos-web clone> QMLC=<its qmlc> ljos-web/build.sh [ljos-web|ljos-web-wasm|ljos-web-compile|app]…
```

`build.sh` puts the app together in `app/` (git-ignored): `../ljos/` less `source/`, `run.sh` and `check-search.py`, plus this `source/`. `manifest.mjs` writes its `ljos-site.json`. Then:

| Entry | Built by | Size |
|---|---|---:|
| `ljos-web` | `mise run build:site app --out builds/ljos-web` in the clone | 649 KB |
| `ljos-web-wasm` | the same, with `LJOS_KERNEL=wasm` | 738 KB |
| `ljos-web-compile` | `node compile/build.mjs app builds/ljos-web-compile` | 19 MB |

The clone needs, once:
- `mise run packages`;
- `build:compiler`, `build:kernel` and `build:wasm-compiler` (cargo through `CAPPED_MIN_FREE_G=90 $S/bin/capped`, `CARGO_TARGET_DIR=$S/shared-target/ljos-web`).

On ljos-web main `32a68ef6` the bundles are split differently (`Text` and `richedit` are chunks of their own) and are 2–4 % larger than at `04d02307` (624 KB, 713 KB, 18.2 MB): ljos-web's runtime changed, not the app. The `.ljos` port changes only names. The three builds were made once, at main, and never at an earlier head. Each one loaded once in headless Chromium (`unshare -rn`, small store): the list shows the Inbox and the page logs no error.

Each build loads from `./` and fetches `store/…` relative to the page. None carries a store of its own. Serve one with `node harness/web/server.mjs builds/<entry> <port> --store <store>`.

## How the Ljós files are compiled, per entry

All paths are in the ljos-web clone.

- **`ljos-web`: ahead of time, by qmlc, to Solid components.**
  - The Vite plugin compiles each `.ljos` import as it is loaded, by spawning `qmlc` (`packages/runtime/vite.js:1-25`, `:491-496`).
  - The `.ts` modules a `.ljos` file imports go through `qmlc` too.
  - The page ships JavaScript only. No Ljós file is parsed or compiled in the browser.
  - The reactive graph is Solid's signals, the default kernel (`vite.js:138-147`, `kernelNamed`).
- **`ljos-web-wasm`: the same compile, on another kernel.**
  - `LJOS_KERNEL=wasm` makes the bundle resolve `#kernel` to Ljós's own graph compiled to wasm (`vite.js:138-150`).
  - The `.ljos` files are still compiled by qmlc at build time. The page fetches and instantiates the kernel's wasm before mounting.
- **`ljos-web-compile`: compiled in the page.**
  - `compile/host/main.js` fetches the app's sources (`src/`, listed by `src/files.json`).
  - It compiles them with ljos-web's wasm compiler, `ljos-web/compiler` (`packages/runtime/compiler/index.js:1-12`: the wasm and the linker come with a dynamic import), then mounts the result.
  - Ljós's own modules (Ljos.Controls, Ljos.Design) are the runtime's library and are compiled ahead of time by the plugin, as `build:site` does. Only the app is compiled in the page.
  - The time taken is logged as "compiled in the page: N ms" and kept in `globalThis.__ljosCompileMs`.
  - The 18 MB is the runtime's whole module set, which the compiler may import. A page that compiles cannot know in advance what the app will import.

## Startup, per entry

Every entry first fetches `store/<Folder>.mbox` and `store/flags.json`: about 75 MB on the large store. It splits each mbox (`source/mbox.ts`) and hands the messages to the app's `Mail.add`, a few at a time. The list says "Loading mail… n of 12 012" until the last is in.

| Entry | Before first paint | First contentful paint | Answers input |
|---|---|---:|---:|
| `ljos-web` | the bundle (JS only) | 252 ms | 3115 ms |
| `ljos-web-wasm` | the bundle, plus fetching and instantiating the kernel's wasm | 1796 ms | 10485 ms |
| `ljos-web-compile` | the runtime, plus fetching the app's 30 sources, plus loading the wasm compiler and compiling the app | 1636 ms | 9107 ms |

One run each, Chromium, at machine load 30–50. The large store's parse comes after first paint in all three.

## Sessions (large store, one run each)

```
node harness/web/server.mjs builds/<entry> <port> --store $S/review3/corpus-large
PLAYWRIGHT_BROWSERS_PATH=$S/pw-browsers node harness/web/session.mjs --url http://127.0.0.1:<port>/ --browser chromium --repeat 1 --name <entry> --out <report>
```

Ports were 8800, 8801 and 8802. All three ran every step to the end with no page errors.

| | ljos-web | ljos-web-wasm | ljos-web-compile |
|---|---:|---:|---:|
| Idle CPU | 1.85 % | 2.71 % | 0 % |
| Idle PSS (browser, 6 processes) | 304 MiB | 369 MiB | 392 MiB |
| Wheel p95 | 16.7 ms (100 px a notch) | 33.4 ms (20 px a notch) | 16.8 ms (100 px a notch) |
| Search "quarterly report": lag / settle | 230 / 3340 ms | 243 / 2723 ms | 146 / 1934 ms |
| Search "site survey": lag / settle | 47 / 962 ms | 105 / 1576 ms | 78 / 1033 ms |
| Open heavy HTML: lag / settle | 298 / 402 ms | 196 / 306 ms | 268 / 376 ms |
| Archive: settle | 40 ms | 37 ms | 38 ms |
| "2000 rows down": settle | no change seen | 24.7 s | 1185 ms |

"open row 0" got no change on `ljos-web-wasm` and `ljos-web-compile`. Their stores were still loading, so the list was empty.

## Search

The search check runs the app's own `source/mbox.ts`, `logic/flags.ts`, `logic/mail.lts` and `logic/check.ts` in Node 26. Node strips TypeScript's types but has no `match` or `is`, so the script first compiles the modules to JavaScript with the build's qmlc, into `app/.node/` (round 4):

```
LJOS_WEB_DIR=… QMLC=… ljos-web/build.sh app
LJOS_WEB_DIR=… QMLC=… node ljos-web/search-check.mjs ljos-web/app <store> > log
python3 ljos/check-search.py small|large log
```

**Result: small 28/28, large 28/28.**

DECISION: the web search check runs in Node, not in the page. The web has no command line: `App.arguments` is always `[]` there (`packages/runtime/QtQml/application.ts:272`). The code it runs is the same code the page runs.

## HTML

DECISION: Ljós's stock rich text, as on native, not an `<iframe>`.
- `Text { format: Text.RichText }` is ljos-web's `richtext.js`, which renders the sanitised HTML into the DOM itself.
- So the newsletter looks much better than natively (shots `newsletter-*`): the browser applies the CSS that Ljós's native rich text ignores (G15).
- An `<iframe>` is what ljos-web's WebEngineView stands in with. A mail app gets rich text by default.
- The sanitiser is the app's own (`../ljos/logic/view.lts`, G14). The hostile message renders as inert text.

## What differs from native

- **`source/`:**
  - reads the mboxes over `fetch` and splits them (`mbox.ts`: mboxrd `>From` unquoting, LF to CRLF). The result is byte-identical to the `.eml` files on both stores.
  - Load images fetches `store/remote/<name>` beside the page (`remoteBase`).
- **`source/base64.ts`:** plain TS. qmlc ignores an ambient `declare function atob` and has no `atob` (G20). Natively it wraps the engine's.
- **Save and Save draft:** kept in memory, as natively. There is no download API in Ljós on the web (G19).
- **`new Map<…>()` in `.ljos` functions:** the maps come from TS helpers (`View.shownByIndex()`, `View.textByKey()`), because qmlc leaves `new` type arguments in (G21). Native uses the same helpers, so the app stays one.

## Shots

`$d/shots/<entry>/`, light and dark, from `harness/shots/web.mjs` on the small store. I looked at them. All three entries look alike: same layout, same colours, same Japanese. The HTML newsletter renders with its CSS and images on all three. One flaw: in Japanese, "テキスト" sits tight in the HTML/Plain toggle.

## Code measures

`LJOS=<ljos> PRETTIER=<prettier> python3 harness/code-measures.py ljos-web --print`: 25 719 tokens, 125 334 chars, 29 097 gzip bytes, 28 files (the shared app plus `source/`, as it is now: `.lts`, Promise answers). Before the `.ljos` rename: 25 720 / 125 322 / 29 087; round 3 measured 26 285 tokens, 121 785 chars, 28 461 gzip bytes.

## Gaps

G19–G21 are ljos-web's. They are in `$S/leads/launch/REVIEW-3-LJOS-GAPS.md`, each with a repro under the lane's scratch dir, beside Ljós's G1–G18.

## DECISIONs

- **DECISION:** the web entries are built with ljos-web at main `32a68ef6`, the first main that reads `.ljos` files, and not at an earlier PR head. ljos-web keeps the name `qmlc` for its compiler.
- **DECISION:** `source/Source.qml` is renamed by hand to `Source.ljos`, as the native `ljos/source/` is (`../ljos/NOTES.md`, On ljos-ui main).
- **DECISION:** one app for native and web; the web swaps `source/` only.
- **DECISION:** stock rich text for HTML, not an iframe.
- **DECISION:** the search check runs in Node over the app's own TS (no command line on the web).
- **DECISION:** drafts stay in memory; Save is not a download (G19).
- **DECISION:** `ljos-web-compile` compiles only the app in the page. Ljós's own modules are compiled ahead of time, as the site builder does.
