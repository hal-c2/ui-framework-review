# ljos-web-compile: the Ljós inbox compiled in the browser

The same app as `../ljos-web` (`app/` copied, sources byte-identical), but its QML is not compiled at build time. The page ships ljos-web's runtime and its QML compiler as wasm (`ljos-web/compiler`, LJOS_WEB.md A15: the compiler `qmlc` is, built for wasm32). On load the page fetches the 15 `.qml` files and `logic/inbox.ts` from `dist/src/`, compiles them in the page, links the result as blob-URL modules against the page's runtime, and mounts it. This is the path an editor's preview or a program that changes its own QML takes. The kernel is Solid's (the default).

- Versions: ljos-web clone at `9955b1b` (2026-11-28), unmodified, nothing pushed; ljos-ui pin `3bdb194e`; Solid 2.0.0, Vite 8. Licence: ljos-web MIT, the app is Ljós's own bench app.
- Host: `host/index.html` + `host/main.js` (41 lines): fetch sources → `createCompiler({ modules, base }).compile({ files, entry: "Main.qml" })` → `mount`; languages started as build:site starts them, with `i18n/ja.po` fetched as text. `build.mjs` runs the clone's Vite with ljos-web's own Vite plugin, which builds the runtime's QML library (`Ljos.Controls`, `Ljos.Design`) with native `qmlc` ahead of time: that is the toolkit, not the app.
- Build (capped). In the clone, once: `mise run packages`, then `CARGO_TARGET_DIR=$S/fix-targets/compare-2/ljos-web-wasm CAPPED_MIN_FREE_G=90 $S/bin/capped mise run build:wasm-compiler` (40 s; it builds `qmlc` along the way through the `build:site` run of ljos-web-wasm). Then:
  `cd $S/compare/ljos-web-compile && LJOS_WEB_DIR=$S/tmp/c2build.IaVI/ljos-web QMLC=$S/fix-targets/compare-2/ljos-web-wasm/debug/qmlc CAPPED_MIN_FREE_G=90 $S/bin/capped node build.mjs` (12 s). `host/node_modules/ljos-web` is a link to the clone's `packages/runtime`.
- Serve: `node $S/compare/harness/web/server.mjs $S/compare/ljos-web-compile/dist <port>` (no special headers; a page with a CSP would need `script-src blob:`).
- Size: compiler wasm 4,325,156 B raw / 1,233,054 gzip (A15 budgets 1,300 kB gzip). `dist/` is 25 MB because the default module list is every module the runtime exports, each its own chunk (201 JS files, 2.37 MB raw / 717 KB gzip in all, plus physx/sql wasm nobody fetches). Transfer at start 2,297,635 B in 156 requests, against 849,246 B / 5 for the AOT build. The difference is the compiler wasm plus per-module chunks.
- Compile time in the page: 155–164 ms (3 fresh loads, Chromium, SwiftShader; `globalThis.__ljosCompileMs`, compile and link only, fetch excluded).
- cloc: app as `../ljos-web` (1,712); host 41 lines of JS + `build.mjs`.
- Session check (DOM mode, Chromium): fcp 404 ms, answers 617 ms; 19 of 20 steps measured, lag 4–56 ms ("open it" none, as in `../ljos-web`). Idle CPU 2.74 % at the end of the session (`../ljos-web` 0.00 %; cause not traced), PSS 393 MB, no errors, a11y rows 17. Start screenshot matches `../ljos-web` pixel for pixel by eye.

## Missing from SPEC
- Nothing in the session: every step answers, as in `../ljos-web`.
- The idle CPU after the session is above the AOT build's; not traced.

## DECISIONs
- DECISION: the compile gets `ljos-web/Ljos/Controls`, `…/Controls/Basic` and `ljos-web/Ljos/Design` on top of the default modules. Without them the compile refuses `import Ljos.Controls`/`Ljos.Design` ("module … is not in this page"; A15 says a page gives such modules itself). These modules are ljos-web's QML library, compiled by its Vite plugin at build time. Only the app's own QML is compiled in the browser.
- DECISION: `createCompiler`'s default modules are kept whole (every runtime module a lazy chunk), as the docs ship them, so the page is not hand-trimmed to this app. Trimming the list would cut the 156 requests.
- DECISION: sources served as plain files under `dist/src/` and fetched, as an editor's files would be; the 7 MB fixture JSON sits there too (`src/data/issues.json`, read by the app's `JsonListModel` relative to `base`).
