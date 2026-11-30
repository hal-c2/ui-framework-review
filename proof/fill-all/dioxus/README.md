# Dioxus (web) mail fills its window

Pictures for the change that lets the `dioxus` mail app grow and shrink with its
window, as the Ljós entry does (`proof/ljos-fill/`). Not published: `bin/site.py`
copies only `screenshots/<entry>/`. Taken off-screen in headless Chromium (Playwright, 1x) from the built site, `builds/dioxus/` with the store.

- `<shot>-1024x700-<light|dark>.png`, `<shot>-1920x1200-<light|dark>.png`: the first
  conversation open (`inbox`), the Settings dialog (`settings`) and the reply composer
  (`composer`, icon-only toolbar at 1024).
- `composer-cc-1024x700-<light|dark>.png`: the composer with Cc shown at 1024: under
  1140 Cc takes its own full-width row above Discard and Save, and the message ends above it.
- `inbox-1280x800-before-light.png`, `inbox-1280x800-after-light.png`: the measured size,
  before and after the change.

The window is CSS: `--lw` clamps the list between 360 and 480 by the viewport's width, the panes and the composer are placed against the right and bottom edges, and the list's virtual window measures its own height. leptos, sycamore and yew share this stylesheet (`dioxus/assets/mail.css`). In the 1024 newsletter the email's own two-column HTML wraps its narrow column one letter to a line; that is the message's markup in a 404-wide pane, not the layout. The few NOISE shots differ by one or two levels in anti-aliased text, nothing moved.

At 1280 x 800, each shot against the build before the change, taken with the same
steps. `IDENTICAL` is pixel for pixel; `NOISE max n` differs by at most n of 255
levels on any channel (up to 8 counts as noise):

| shot | 1280 x 800, before vs after |
|---|---|
| `composer-error-dark` | NOISE max 2 |
| `composer-error-light` | NOISE max 2 |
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
