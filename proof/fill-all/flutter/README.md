# Flutter (Linux) fills its window fills its window

Pictures for the change that lets the `flutter` mail app grow and shrink with its
window, as the Ljós entry does (`proof/ljos-fill/`). Not published: `bin/site.py`
copies only `screenshots/<entry>/`. Taken off-screen in a headless sway sandbox (llvmpipe, 1x) with `harness/shots`.

- `<shot>-1024x700-<light|dark>.png`, `<shot>-1920x1200-<light|dark>.png`: the first
  conversation open (`inbox`), the Settings dialog (`settings`) and the reply composer
  (`composer`, icon-only toolbar at 1024).
- `inbox-1280x800-before-light.png`, `inbox-1280x800-after-light.png`: the measured size,
  before and after the change.

The root takes the window's size from `MediaQuery` (never below 924 x 480, an `OverflowBox` beyond that; the GTK runner sets the same minimum), the list is `(width - 800).clamp(360, 480)` and the panes are `Positioned` against it and the window's edges. The one `composer-error-dark` difference is the text caret, 3 x 19 px in the focused To field: it blinks. The 1024 x 700 pictures are from the third run: in two of the four launches at that size (one theme each), sway's resize, sent as the window first maps, did not reach Flutter's view, which kept laying out at its 1280 x 800 startup size, so the harness's clicks missed. The 1920 x 1200 runs and the third 1024 run took the resize.

At 1280 x 800, each shot against the build before the change, taken with the same
steps. `IDENTICAL` is pixel for pixel; `NOISE max n` differs by at most n of 255
levels on any channel (up to 8 counts as noise):

| shot | 1280 x 800, before vs after |
|---|---|
| `composer-error-dark` | DIFF max 232, 36 px over 8 in (796, 121, 798, 139) |
| `composer-error-light` | IDENTICAL |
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
| `survey-dark` | IDENTICAL |
| `survey-light` | IDENTICAL |
