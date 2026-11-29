# Slint (wasm) mail fills its window

Pictures for the change that lets the `slint-wasm` mail app grow and shrink with its
window, as the Ljós entry does (`proof/ljos-fill/`). Not published: `bin/site.py`
copies only `screenshots/<entry>/`. Taken off-screen in headless Chromium (Playwright, 1x). The canvas fills the page and the window follows the page's size (`slint/src/web.rs`).

- `<shot>-1024x700-<light|dark>.png`, `<shot>-1920x1200-<light|dark>.png`: the first
  conversation open (`inbox`), the Settings dialog (`settings`) and the reply composer
  (`composer`, icon-only toolbar at 1024).
- `inbox-1280x800-before-light.png`, `inbox-1280x800-after-light.png`: the measured size,
  before and after the change.

Every shot is pixel for pixel the same. At 1024 the Reply click lands at (632, 78), Slint's own Reply button (the toolbar starts 32 px into the message pane, as it did at 1280).

At 1280 x 800, each shot against the build before the change, taken with the same
steps. `IDENTICAL` is pixel for pixel; `NOISE max n` differs by at most n of 255
levels on any channel (up to 8 counts as noise):

| shot | 1280 x 800, before vs after |
|---|---|
| `composer-error-dark` | IDENTICAL |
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
