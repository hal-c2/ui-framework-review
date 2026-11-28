# Inbox in Solid.js 2.0

## Stack
- `solid-js` **2.0.4** + `@solidjs/web` 2.0.4 (`jsxImportSource: "@solidjs/web"`). npm dist-tags: `latest` = 2.0.4, `next` = 2.0.0-rc.23, `beta` = 1.10.0-beta.0. **2.0.4 is the stable release, not a beta.** MIT.
- Vite 8.4.0, `@solidjs/vite-plugin` 3.0.1, TypeScript 7.0.2, Node 26.13.1.
- Virtual list: `@tanstack/virtual-core` (the framework-agnostic core of TanStack Virtual) through a ~30-line Solid 2.0 adapter (`src/virtual.ts`). **`@tanstack/solid-virtual` 3.13.55 cannot run on Solid 2.0** (peer `solid-js ^1`; imports `createComputed` and `solid-js/store`, both removed in 2.0) — it is still listed in package.json from the first attempt but is not imported.
- i18n: `@solid-primitives/i18n` 3.0.1 (`flatten`, `translator`, `resolveTemplate`) with a plain two-language dictionary (`src/i18n.ts`).

## Build / run
- Build: `cd solid && npm run build`
- Run: `node ../harness/web/server.mjs dist <port>`
- `dist/`: html 0.40 kB (0.27 gz), css 8.13 kB (2.55 gz), js 96.81 kB (34.30 gz) = ~37 KB gz of code. Harness transfer for a cold start (code + issues.json 7.1 MB → 642 KB gz + avatars, 16 requests): **673 968 B**.
- Clean build through capped: 3 m 27 s wall; incremental (after touching `IssueList.tsx`/`styles.css`): 2 m 35 s wall. **Both are dominated by queueing in capped on a shared, loaded machine** (user+sys CPU < 2 s; vite itself reports 205–293 ms). Measured once each.

## LOC
`tokei src`: TypeScript 264, TSX 397, CSS 125 = **786 code lines** (blank/comment lines excluded; fixture and generated files not counted).

## Time to write
~9.5 min wall-clock from `.start` stamp (written when coding began, after the docs/API research and `npm install`) to the first passing Chromium session; the research of the Solid 2.0 API changes and the virtualizer dead end took the longest, then walking the session and fixing layout.

## How each requirement was met
- Virtualisation: TanStack virtual-core via own adapter, 64 px rows, overscan 6. 10 000 rows, PageUp/PageDown exactly 10.
- Search: plain, **no debounce** (AND over title/author/tag, pre-sorted arrays filtered per keystroke).
- i18n: dictionary + `@solid-primitives/i18n`, `Intl` for dates/numbers/collation, language switch re-lays out Japanese.
- Chart: hand-written SVG bars per ISO week for the 12 weeks to NOW, honouring filter + search.
- Dialog: native `<dialog>` `showModal()`; focus returns to Settings button.
- Animations: CSS transitions + WAAPI for retire/insert/tab panel; `prefers-reduced-motion` and the dialog's Reduce motion switch shorten movement to a fade (never snap).
- Theme: CSS custom properties, `data-theme`, instant switch.
- Accessibility: roles `listbox`/`option` with `aria-selected`, labels on controls; the harness' `a11y_rows` counted 61 option rows in Chromium's accessibility tree (visible window only — virtualised). Not checked with a real screen reader.

## §9 walk-through (`harness/web/walk.mjs`, screenshots in `walk/`, Firefox in `walk-ff/`)
- Search "render crash" under Inbox: **133** results, not the SPEC's 221 (verified from the fixture: all-status AND search gives 187; adding body or assignee changes nothing). SPEC discrepancy.
- Empty title → "Title is required", Save disabled: works.
- Save → record moves to top, Conversation tab: works.
- Japanese relayout: works (Cancel button widened so "キャンセル" does not wrap).
- Animated remove (Close issue; selection moves to next row) and insert (New issue): work, no animations left running at the end (Firefox leaves one finished `settings` animation object).

## Results (one repeat each, loaded shared machine)
- Chromium 159: FCP 284 ms, input ready 540 ms, idle CPU 0.25 – 1.1 % between runs (the SPEC wants 0 %; nothing animates, nothing polls — an idle probe on a fresh page gave 0.12 %, focused search field 0.36 % from the caret; run-to-run noise on this machine; cause of the higher values not found).
- Firefox 159: FCP 673 ms, input ready 1775 ms, idle 0.50 – 0.62 %.
- All session steps ran without page errors in both browsers.

## DECISIONs
- Own virtual adapter over virtual-core (solid-virtual cannot load on Solid 2.0).
- Plain-array signal, not a store, for the 10 000 records; pre-sorted per sort key then filtered.
- No search debounce.
- ArrowDown in the search field selects the first/next result and moves focus to the list; selecting a row opens it.
- The detail pane keeps the selected record when a filter hides it.
- Closing keeps the row during the retire animation (220 ms), then the selection moves to the neighbour.
- Instant theme switch (no transition).
- Chart week labels use the Monday date.
- Native `<select>` for sort, priority, assignee.
- The list scrolls to the top when the query/sort/folder changes.
- Relative dates use `created`; Save sets `updated` to NOW (2026-11-27T12:00:00Z).

## Hard / easy / not possible
- Easy: signals, `<For>`, CSS, native dialog; the app is small.
- Hard: Solid 2.0 API shifts (`createEffect(compute, apply)`, microtask-batched writes, `onSettled`, ARIA booleans as strings) and the missing ecosystem port of the virtual list.
- Could not do: use `@tanstack/solid-virtual` as is. Docs read of framework source: none needed.

## Unmet SPEC items
- Idle CPU is not exactly 0 % (0.25–1.1 % measured, Chromium baseline noise suspected).
- The "221" count in §9 is unreachable on the fixture (133).
- Tags-field error line leaves a small visual gap in the form (cosmetic).
