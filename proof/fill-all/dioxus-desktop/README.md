# Dioxus desktop mail fills its window

Pictures for the change that lets the `dioxus-desktop` mail app grow and shrink with its
window, as the Ljós entry does (`proof/ljos-fill/`). Not published: `bin/site.py`
copies only `screenshots/<entry>/`. Taken off-screen in a headless sway sandbox (llvmpipe, 1x) with `harness/shots`.

- `<shot>-1024x700-<light|dark>.png`, `<shot>-1920x1200-<light|dark>.png`: the first
  conversation open (`inbox`), the Settings dialog (`settings`) and the reply composer
  (`composer`, icon-only toolbar at 1024).
- `composer-cc-1024x700-<light|dark>.png`: the composer with Cc shown at 1024: under
  1140 Cc takes its own full-width row above Discard and Save, and the message ends above it.
- `inbox-1280x800-before-light.png`, `inbox-1280x800-after-light.png`: the measured size,
  before and after the change.

The desktop build is the web app in a WebView (wry), so it fills by the same stylesheet as `dioxus` (`dioxus/assets/mail.css`): `--lw` clamps the list between 360 and 480 by the window's width, and the panes and the composer are placed against the right and bottom edges. Every 1280 shot is pixel for pixel the same.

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
