# Flutter (skwasm) fills its window fills its window

Pictures for the change that lets the `flutter-web-skwasm` mail app grow and shrink with its
window, as the Ljós entry does (`proof/ljos-fill/`). Not published: `bin/site.py`
copies only `screenshots/<entry>/`. Taken off-screen in headless Chromium (Playwright, 1x) from the built site, `builds/flutter-web-skwasm/` with the store.

- `<shot>-1024x700-<light|dark>.png`, `<shot>-1920x1200-<light|dark>.png`: the first
  conversation open (`inbox`), the Settings dialog (`settings`) and the reply composer
  (`composer`, icon-only toolbar at 1024).
- `inbox-1280x800-before-light.png`, `inbox-1280x800-after-light.png`: the measured size,
  before and after the change.

The same Dart source as `flutter` and `flutter-web-canvaskit`: the root takes the window's size from `MediaQuery` (never below 924 x 480, an `OverflowBox` beyond that), the list is `(width - 800).clamp(360, 480)` and the panes are `Positioned` against it and the window's edges. Two differences are not the change. `composer-error` is the text caret, 3 x 19 px in the focused To field: it blinks. `survey` is the "i" of the subject drawn about half a pixel apart: a second run of the before build alone gave the after shot's "i" in dark and the before shot's in light, so skwasm places that glyph differently from run to run.

At 1280 x 800, each shot against the build before the change, taken with the same
steps. `IDENTICAL` is pixel for pixel; `NOISE max n` differs by at most n of 255
levels on any channel (up to 8 counts as noise):

| shot | 1280 x 800, before vs after |
|---|---|
| `composer-error-dark` | DIFF max 232, 36 px over 8 in (796, 121, 798, 139) |
| `composer-error-light` | DIFF max 225, 36 px over 8 in (796, 121, 798, 139) |
| `hostile-dark` | IDENTICAL |
| `hostile-light` | IDENTICAL |
| `inbox-dark` | IDENTICAL |
| `inbox-light` | IDENTICAL |
| `newsletter-dark` | IDENTICAL |
| `newsletter-images-dark` | IDENTICAL |
| `newsletter-images-light` | IDENTICAL |
| `newsletter-light` | IDENTICAL |
| `settings-ja-dark` | IDENTICAL |
| `settings-ja-light` | IDENTICAL |
| `survey-dark` | DIFF max 62, 37 px over 8 in (737, 112, 746, 126) |
| `survey-light` | DIFF max 87, 37 px over 8 in (738, 112, 746, 126) |
