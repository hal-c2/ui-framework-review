# Inbox in Flutter desktop (Linux)

Flutter 3.50.1 / Dart 3.14.0 (BSD-3-Clause), Material 3 (`material_ui`), flutter_localizations, intl. No other packages.

## Build / run
- Env: `Flutter's `bin/` on PATH`, analytics off.
- Build: `flutter build linux --release`
- Run: `GDK_BACKEND=wayland GDK_SCALE=1 build/linux/x64/release/bundle/inbox` (the fixture is `data/`, copied there by `bin/data.sh`).
- Binary: `build/linux/x64/release/bundle/inbox` (23 KB launcher, 18.9 KB stripped) + `lib/libapp.so` 6.3 MB + `libflutter_linux_gtk.so` 17.4 MB (engine, ~24 MB total).
- GTK backend that ran: **Wayland** (headless sway sandbox), Impeller on OpenGLES.
- Tests: `flutter test` (2 widget tests, pass).

## Numbers (machine was loaded; capped queue wait included in earlier runs)
- Clean release build: first build was queue-polluted; not re-measured clean.
- Incremental release build (after code edits): 1m46s wall, 26 s user.
- LOC (tokei, generated `app_localizations*` and fixture excluded): Dart 1598 code (1786 lines, 7 files incl. tests), C++ 73 (runner, window size), YAML 25.
- Time to write: ~18 min by `.flutter-start` stamp (start stamp may have been reset; treat as lower bound).
- Idle CPU: 0 ticks over 10 s. Idle RSS of the process I sampled: 9.5 MB (possibly not the app process; unverified).

## Means
- Virtualisation: `AnimatedList` (initialItemCount, lazy builder), new GlobalKey per data epoch; animated insert/remove only for the small cases, rebuild otherwise.
- Search: TextField + 150 ms `Timer` debounce in the ChangeNotifier store; parsing in `Isolate.run`.
- i18n: ARB + gen-l10n (ICU plurals), `intl` DateFormat/NumberFormat per locale; en, ja.
- Chart: `CustomPainter` (no fl_chart).
- Dialog: `showGeneralDialog` with a scale/fade transition; edit form uses `Form`/`TextFormField` validators.
- Animation: implicit widgets + AnimatedList; theme: `ThemeData`/`ThemeMode`, light/dark; a11y: `Semantics` on rows/chart.
- State: ChangeNotifier + InheritedNotifier (what the docs recommend for small apps).
- Flutter source was **not** read.

## Hard / easy
- Easy: list, forms, theming, l10n tooling, widget tests.
- Hard: new `material_ui` split (deprecated/ambiguous `GlobalMaterialLocalizations`), Wayland/HiDPI under sandbox env, driving pointer input headlessly.

## Bugs found by the widget tests (not by screenshots)
- Sidebar `ListTile` inside `ColoredBox` hid selected colour (asserts in debug) -> `Material`.
- `ja` locale warned about missing Cupertino delegate -> use `GlobalMaterialLocalizations.delegates`.

## DECISIONs
- ChangeNotifier over Riverpod/Bloc. CustomPainter over fl_chart. `GDK_SCALE=1` forced (user env has 2).
- Verify via widget tests, since sandbox pointer injection (`swaymsg seat cursor`) did not reach the app.

## Unmet / not verified
- The §9 session was walked in widget tests (search 133 results, edit validation, save-to-top, Japanese switch, animated close-removal), **not** with real pointer input in the sandbox.
- AT-SPI tree and CJK glyph rendering were not checked in the sandbox.
- Clean build time not re-measured; no chart/motion timing measured.

## Drawbacks
- ~24 MB engine shared libs; GTK dependence; `material_ui` split churns APIs; no sudo, no missing system packages hit.
