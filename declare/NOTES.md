# Inbox in Declare

## What Declare is
A declarative UI language by David Temkin (https://davidtemkin.github.io/declarelang/), in the Laszlo/OpenLaszlo lineage, written with LLMs in mind. MIT, **v0.7.1** (commit 6b3607c9, 2026-11-25) — early, pre-1.0. `.declare` files: `[ ]` is the view tree, `{ }` holds TypeScript constraints (reactive expressions); `name: Type = value` declares an attribute; `datapath = :rows[]` replicates a node over data, `virtualize = true` windows it. Three run modes: dev server, static site, or an AOT package (`declarec app.declare -o dist` → `index.html` + `app.<hash>.js` + assets + BUILD.json). **Measured here as the AOT web package in DOM mode** (lead's DECISION; DOM is the default renderer, with a WebAssembly kernel). Targets Chrome 94+, Firefox 93+, Safari 16.4+.
Toolchain: Node 26.13.1, `declarec`/`declare-verify`/`declare-help` from the cloned repo in `upstream/` (npm-installed there). Written the way the docs write apps: `DataSource` + derived `Dataset`, library `Table`/`TabBar`/`Dialog`/`RadioGroup`/`Menu`, `Spring` for motion, theme tokens.

## Build / run
- Build: `declare/build.sh` (clones https://github.com/davidtemkin/declarelang at 6b3607c9cc8bbf52e4bf047bc3bd8cba129fe8bf into `declare/upstream/`, npm-installs it, then runs `node upstream/tools/declarec.mjs app/inbox.declare -o dist`)
- Run: `node ../harness/web/server.mjs dist <port>`
- `dist/`: `app.<hash>.js` 687 KB raw, **193 KB gzip**; harness cold-start transfer (code + issues.json + avatars, 22 requests): **834 419 B** (Chromium), 834 171 B (Firefox).
- Clean build ~14 s wall through capped (first build; declarec work 1.8 s); incremental (touch `inbox.declare`) **2.0 s wall**. Each measured once, shared machine — the queue in capped was empty for the incremental one, so these are not comparable to Solid's queue-dominated 3m27 / 2m35.

## LOC
`inbox.declare`: 407 code lines (non-blank, non-`//` lines; tokei has no `.declare` support, counted with grep -v); `inbox-data.ts`: 180 code lines (tokei). **587 total.** Fixture and dist not counted.

## Time to write
~16 min wall-clock from the `.start` stamp (21:48) to the last passing session (22:04), incl. the `declare-verify` loop. Longest: the compile rules (colours as numbers, `globalThis` for browser APIs, replicated children needing a parent View), animating a Table row's height, and pinning the Dialog to the SPEC geometry.

## How each requirement was met
- Virtualisation: `Table` + `IssueRow [ datapath = :rows[], virtualize = true ]` (framework's own). PageUp/PageDown overridden in `onKeyDown` to step exactly 10 rows.
- Search: plain AND over title/author/tag, **no debounce**; projection (filter → search → sort) is one derived `Dataset`, with a sort cache keyed by rev|sort|lang|length.
- i18n: plain two-language dictionary in `inbox-data.ts` (`tr(lang,key)`), `Intl` for numbers/dates/collation; Japanese relays out.
- Chart: Views over a `chart` Dataset (12 ISO-week bars + counts text), honours filter + search.
- Dialog: library `Dialog` (modal, focus trapped), content View with RadioGroups + Checkbox; `y = 220`, `width = 480`, content tuned so the box is 480×360 at (400,220) and controls sit at the SPEC pins (English (456,316), Reduce motion ~ (470,461), Close button spans y 521–561).
- Animations: library `Spring` per motion (row insert/remove, tab slide, select fade, dialog scale) — spring physics, not timed tweens. Reduced motion (matchMedia or the dialog switch) removes movement only, keeps opacity.
- Theme: `SanFrancisco`/`SanFranciscoDark` + `InboxTokens` theme, `AppearanceSwitch`.
- Accessibility: library controls give roles/labels; harness `a11y_rows` = 23 rows in Chromium's tree (visible window). Not checked with a real screen reader.

## §9 walk-through (`harness/web/walk.mjs`, screenshots `walk/`)
- "render crash": **133 issues** (Inbox filter; not the SPEC's 221 — same finding as in Solid's notes).
- Empty title: "Title is required", Save disabled. Works.
- Save: record moves to the top, switches to Conversation. Works.
- Japanese: whole UI relays out (button widths, "N 件", dialog). Works.
- Close issue (animated remove, selection moves to next) and New issue (animated insert, Edit tab): run without page errors and leave no animations running.

## Results (one repeat each, loaded shared machine)
- Chromium 159: FCP 200 ms, input ready 377 ms; **idle CPU 4.84 % at the end of the session run, but 0.00 / 0.00 / 0.24 % (fresh / fresh / focused search) and 0.12 / 0.00 % (after New issue) on fresh pages with the idle probe** — the 4.84 % is from the post-session state (cause not found; not reproduced). Declare's `Spring` loop runs only while a spring moves.
- Firefox 159: FCP 320 ms, input ready 596 ms, idle 0.50 %.
- All session steps ran with no page errors in either browser. "2000 rows down" settles in ~9.7 s (Chromium) / 12 s (Firefox): 200 PageDown key presses.

## DECISIONs
- Measured in DOM mode as an AOT web package (lead's decision).
- `declare-verify`'s R4 boot (needs puppeteer "kept Chrome") does not start here; I used R1–R3 and drove the AOT build with the Playwright harness instead.
- **The fixture is a bare JSON array but `DataSource` reads from a named schema root, so `app/data/issues.json` is the same 10 000 records wrapped as `{"issues":[…]}`** (a byte-level rewrite, nothing else changed).
- Motion uses Spring physics approximating the SPEC's 200/180/120/150 ms values, not exact timed tweens; reduced motion keeps opacity.
- No search debounce.
- Selection is by record id; a closing row stays in the projection (`keep`) until its animation ends.
- Table with `selects="single"`; ArrowDown in search selects the first result.
- Sort/priority/assignee use the library `Menu`.
- Reduced-motion scale = 1, opacity fade kept.
- Chart week labels use the Monday date; Save sets `updated` = 2026-11-27T12:00:00Z.
- Framework source: I read the docs (`docs/guide/*`), `declare-help` output and the library `.declare` files (`table`, `dialog`) in `upstream/` while debugging; no compiler/runtime source.

## Hard / easy / could not
- Easy: a derived Dataset for filter+search+sort; replication + virtualisation are one line; theme and dark mode; compile times.
- Hard: strict compile rules (hex colours, `globalThis`, enum casts, constraint-reachable names); library Table internals when animating row height; Dialog positioning (`y` defaults to a third of the host height, so pinned by overriding `y`); early version, small ecosystem.
- Could not: use `declare-verify`'s boot rung here; exact timed durations with Spring.

## Unmet SPEC items
- Motion durations are spring-approximate rather than exactly 200/180/120/150 ms.
- Idle CPU 4.84 % in one Chromium end-of-session sample (fresh-page probes 0–0.24 %).
- The "221" in §9 is unreachable on the fixture (133).
- Edit form: the "Description" label overlaps the body field top by a few pixels (cosmetic); a11y not verified with a screen reader.
