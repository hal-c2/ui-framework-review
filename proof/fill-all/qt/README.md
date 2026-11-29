# Qt Quick (C++) mail fills its window

Pictures for the change that lets the `qt` mail app grow and shrink with its
window, as the Ljós entry does (`proof/ljos-fill/`). Not published: `bin/site.py`
copies only `screenshots/<entry>/`. Taken off-screen in a headless sway sandbox (llvmpipe, 1x) with `harness/shots`.

- `<shot>-1024x700-<light|dark>.png`, `<shot>-1920x1200-<light|dark>.png`: the first
  conversation open (`inbox`), the Settings dialog (`settings`) and the reply composer
  (`composer`, icon-only toolbar at 1024).
- `inbox-1280x800-before-light.png`, `inbox-1280x800-after-light.png`: the measured size,
  before and after the change.

The small differences are llvmpipe's text anti-aliasing from run to run.

At 1280 x 800, each shot against the build before the change, taken with the same
steps. `IDENTICAL` is pixel for pixel; `NOISE max n` differs by at most n of 255
levels on any channel (up to 8 counts as noise):

| shot | 1280 x 800, before vs after |
|---|---|
| `composer-error-dark` | NOISE max 4 |
| `composer-error-light` | NOISE max 4 |
| `hostile-dark` | NOISE max 4 |
| `hostile-light` | NOISE max 5 |
| `inbox-dark` | NOISE max 4 |
| `inbox-light` | NOISE max 3 |
| `newsletter-dark` | NOISE max 4 |
| `newsletter-images-dark` | NOISE max 4 |
| `newsletter-images-light` | NOISE max 3 |
| `newsletter-light` | NOISE max 3 |
| `settings-ja-dark` | NOISE max 2 |
| `settings-ja-light` | NOISE max 3 |
| `survey-dark` | NOISE max 4 |
| `survey-light` | NOISE max 5 |
