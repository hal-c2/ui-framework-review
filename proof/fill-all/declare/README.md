# Declare (DOM) mail fills its window

Pictures for the change that lets the `declare` mail app grow and shrink with its
window, as the Ljós entry does (`proof/ljos-fill/`). Not published: `bin/site.py`
copies only `screenshots/<entry>/`. Taken off-screen in headless Chromium (Playwright, 1x).

- `<shot>-1024x700-<light|dark>.png`, `<shot>-1920x1200-<light|dark>.png`: the first
  conversation open (`inbox`), the Settings dialog (`settings`) and the reply composer
  (`composer`, icon-only toolbar at 1024).
- `inbox-1280x800-before-light.png`, `inbox-1280x800-after-light.png`: the measured size,
  before and after the change.

The text noise is anti-aliasing in the sandboxed HTML frame.

At 1280 x 800, each shot against the build before the change, taken with the same
steps. `IDENTICAL` is pixel for pixel; `NOISE max n` differs by at most n of 255
levels on any channel (up to 8 counts as noise):

| shot | 1280 x 800, before vs after |
|---|---|
| `composer-dark` | NOISE max 1 |
| `composer-light` | NOISE max 1 |
| `inbox-dark` | NOISE max 3 |
| `inbox-light` | NOISE max 1 |
| `settings-dark` | IDENTICAL |
| `settings-light` | IDENTICAL |
