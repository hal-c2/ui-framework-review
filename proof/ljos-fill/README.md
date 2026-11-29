# Ljós mail fills its window

Pictures for the change that lets the Ljós mail app grow and shrink with its
window (SPEC §2). Not published: `bin/site.py` copies only
`screenshots/<entry>/`.

- `ljos-web-wasm-<size>-<light|dark>.png`: the wasm build at 1024 × 700,
  1280 × 800, 1920 × 1200 and 2560 × 1440, the first conversation open.
  At 1280 × 800 they are pixel-identical to the build before the change.
- `attach-1920x1200.png`, `composer-1024x700.png`, `composer-1920x1200.png`,
  `settings-1920x1200.png`: the attachment strip, the composer (icon-only
  toolbar at 1024) and the centred Settings dialog.
- `native-1024x700.png`, `native-1920x1200.png`: native `ljos run --size …`
  through the MCP inspector, off-screen (the 1920 one scaled to 1280 × 800).
