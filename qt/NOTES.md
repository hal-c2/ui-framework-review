# Inbox in Qt 6 (Qt Quick + Quick Controls) — implementation notes

## Facts

- **Framework:** Qt **6.12.0** (the local install; the brief says 6.11, so this is one minor newer. No other Qt installed). Qt Quick, Qt Quick Controls 2 (Basic style), Qt Linguist tools.
- **Language / toolchain:** QML + C++20, GCC 16.2.1, CMake + Ninja, `qt_add_qml_module` (qmlcachegen/qmlsc AOT on).
- **Licence:** Qt is LGPLv3 / GPLv3 / commercial (these modules are LGPL-able when dynamically linked). App: none set.
- **Directory:** `qt/` (`data/` is the fixture, copied there by `bin/data.sh`).
- **Build:** `cd qt && cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release && cmake --build build`
- **Run:** `qt/build/inbox` (data from `INBOX_DATA`, argv[1], `<appdir>/data` or `<appdir>/../data`). `QT_QPA_PLATFORM=wayland` for native Wayland; `INBOX_REDUCE_MOTION=1` starts with reduced motion.
- **Binary:** `build/inbox` 1 690 056 bytes (unstripped, dynamically linked to the system Qt); **1 066 520 bytes stripped** (`build/inbox.stripped`). Translations and QML are embedded in the binary. The size does not include the Qt shared libraries.
- **Build times** (through capped, load average 40–50, other lanes building, sccache/ccache state unknown — read as rough):
  - clean configure + full build in a fresh directory (`build-clean`, 58 steps): **33 s** wall, including capped's wait;
  - incremental, one QML file touched: **8 s**; one C++ file touched: **6 s**.
  - Earlier builds in this session took 2 min 21 s (first, cold) and up to 3 min 30 s when queued behind other lanes; the capped queue dominates those numbers.
- **LOC (cloc):** QML 758 code (15 files), C++ 370 + headers 188 (6 files), Qt Linguist `.ts` 770 (generated and filled by `scripts/translate.py`), Python 47, CMake 20, shell 11. Hand-written app code: **1 316** lines of QML + C++.
- **Time to write:** ~35 min wall from `start.epoch` to this file (including the walk and fixes; the code was written from SPEC.md in one pass, then debugged at run time). Not a person's time.
- **Backend:** native **Wayland** (xdg-shell). Verified: window 1280×800, floating, takes keyboard focus at start (sway reports `focused`). My own click-through used the same binary on **XWayland (xcb)** with `xdotool`, because the sandbox has no pointer injector for Wayland; the bench's virtual pointer drives the Wayland build.

## How each requirement is met

| Need | Means |
|---|---|
| Model | C++ `IssueModel : QAbstractListModel` (14 roles) behind `IssueFilterModel : QSortFilterProxyModel`; filter (view + tag + search), sort with `QCollatorSortKey` cached per row, chart and stats computed in C++. A C++ singleton `Inbox` (`QML_SINGLETON`) holds selection, tab, language, theme. |
| Virtualised list | `ListView` over the proxy model, fixed 64 px rows; delegates only for the visible window (AT-SPI shows ~15 row items for 7 017). `reuseItems` is **off**: with it on, stale delegates were left drawn over the new ones after a filter change. |
| Search / debounce | `TextField.onTextChanged` → C++ `setSearch` → `beginFilterChange/endFilterChange`; AND of lowercase words over a precomputed lowercase haystack (title, author, tags). **No debounce.** |
| i18n | `qsTr` with `%n` plural forms; `inbox_en.ts` / `inbox_ja.ts` made with `lupdate`, compiled with `lrelease` (`qt_add_translations`); on switch `installTranslator`, `QLocale::setDefault`, collator reset, `engine->retranslate()`. Japanese glyphs come from the system CJK font through fontconfig (no tofu in the sandbox). |
| Chart | `Rectangle` bars and `Text` labels in `Repeater`s — **not** Qt Charts (it needs QtWidgets/QApplication, and its theming is separate). 12 ISO weeks ending at NOW for the current view and search; "nice" y max computed in C++. |
| Dialog | Quick Controls `Dialog` (modal), with `enter`/`exit` transitions (opacity + scale 0.96→1, 150 ms), `Overlay.modal` scrim with a fading `Behavior`. Focus returns to the Settings button on close (Popup restores the previous active focus item). |
| Animation | `Behavior` (selection, tab slide + fade in `Panel.qml`, theme-independent colours), `ListView` `add`/`remove`/`displaced` transitions (on only for close and new issue; off for search/sort/filter so 9 000 removals do not animate), dialog `Transition`s. Reduced motion → fades only, no movement (`ListView.onRemove` + `delayRemove` fade for the removed row). |
| Theme | `Theme` QML singleton filled from `Inbox.dark`; Light / Dark / System. System follows `QStyleHints::colorScheme`. The Basic style's palette is set from the same colours. |
| Accessibility | Quick's built-in AT-SPI bridge. **Checked in the sandbox** (`QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1`, `org.a11y.Status` enabled): app `inbox`, a `frame` "Inbox", a `list` named "Issues" with `list item`s named by title (visible window only), 3 `page tab`s, sort `combo box`, headings, 22 sidebar `list item`s (views and tags). The dialog role and focus return were **not** walked over AT-SPI (see below). |

## Session (SPEC §9) — walked once with xdotool on XWayland

| Step | Result |
|---|---|
| 1–2 settle, row 0 click | works: detail pane fills |
| 3 PageDown ×200 @33 ms | works: list scrolls ~2 000 rows (selection follows) |
| 6 search "render crash" | works, but **133** results, not 221 (see DECISION) |
| 8–9 Down, Return, Edit tab | works: first result opens, form fills |
| 10 Ctrl+A, BackSpace | works: "Title is required", Save disabled |
| 11–12 typing, Ctrl+End + typing | works |
| 13 Save | works: row updated and (updated = NOW) on top, detail pane refreshed, back on Conversation |
| 14 theme toggle | works: whole window re-coloured, instant |
| 15 Settings → 日本語 → Close | works: dialog in/out, whole UI re-laid out in Japanese |
| 16 Close issue | works: row animates out, next row selected, count 133 → 132 |
| 17 New issue | works: row inserted with animation at top, Edit tab opened, "Untitled issue" |
| 18 idle 10 s | **0 clock ticks** of CPU over 10 s (native Wayland), RSS 315 MB with 10 000 records |

Bugs found and fixed during the walk: stale delegates drawn over new ones after filtering (`reuseItems`); the saved record not refreshing in the detail pane (a binding that read `Inbox.revision` into an unused local did not re-evaluate; the revision is now an argument of `issue()`/`chart()`/`stats()`); the settings dialog had Basic's own title bar that pushed its content 40 px down and put Close outside the box, off the pinned click point; "English" elided; a new issue had no key; the tag chips overlapped the comment count.

## DECISIONs

- DECISION: SPEC §9 says 221 results for "render crash" under Inbox; the pinned fixture (hash verified) gives **133** with the §-search rule (every word in title, author or tag, open issues). I implemented the rule text, as the egui lane did.
- DECISION: no search debounce; the filter runs per key in C++ over precomputed lowercase strings.
- DECISION: the reduced-motion default comes from env `INBOX_REDUCE_MOTION` (Qt has no portable system query), default off; the dialog checkbox changes it live. The "follows the system" part of the SPEC is **not** met.
- DECISION: the theme change is instant, no cross-fade.
- DECISION: current row and open record are separate: arrows/PageUp/PageDown move the current row, Return or a click opens it; Down in the search field steps to the first result and focuses the list.
- DECISION: New issue clears the search and switches to Inbox so the new row is visible, then inserts it with the animation.
- DECISION: tag rows are 26 px so all 18 tags fit above Settings.
- DECISION: the chart is built from Rectangles, not Qt Charts (QtWidgets dependency).
- DECISION: `lupdate` cannot parse `pragma ComponentBehavior: Bound`; `scripts/translate.py` strips it from temporary copies and fills the Japanese table and English plural forms.
- DECISION: the selectable description is a `TextEdit` in RichText with `line-height:140%` (TextEdit has no `lineHeight`).
- DECISION: the Qt version is 6.12.0, not 6.11 (what is installed).

## Easy / hard

- **Easy:** `QAbstractListModel` + `QSortFilterProxyModel` with `ListView` virtualisation; 0 % idle for free (the scene graph renders on demand); `qsTr`/`.ts`/`lrelease` and live `retranslate()`; the Dialog with enter/exit transitions and scrim; AT-SPI roles and names without any code.
- **Hard:** exact pixel pinning with Controls (Basic style padding, the Dialog's header, `Popup` anchoring); QML errors appear only at run time (`qmllint` through `all_qmllint` found several); binding dependencies that silently drop (the unused-local trick); `ListView` transitions are all-or-nothing per model change, so they need an app-level gate; `reuseItems` + transitions left stale delegates; no system reduce-motion query; `lupdate` vs. newer QML syntax; Qt Charts needs QtWidgets.

## Unmet SPEC requirements

- "221 results": the fixture and the stated rule give 133 (DECISION).
- Reduced motion does not follow the system (env var and checkbox only).
- Theme change has no cross-fade.
- The dialog's AT-SPI role and focus return after Close were not verified over AT-SPI (focus return relies on Popup's restore behaviour, seen working visually only through keyboard focus in the xcb run: not rechecked).
- The wheel pixels per notch and the 10 s idle with a focused text field blinking cursor were not measured separately (idle was measured after startup with the list focused).
- Tag chips in a row with three tags are hard-clipped, not elided, before the comment count.
