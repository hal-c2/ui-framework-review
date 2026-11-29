{{flutter_js}}
{{flutter_build_config}}

// Everything comes from this server: the renderer is built with --no-web-resources-cdn, the app
// loads its own Noto subsets (web/fonts/), and a glyph none of them has is looked up here (and
// 404s) instead of on Google's font CDN.
_flutter.loader.load({
  config: { fontFallbackBaseUrl: "font-fallback/" },
});
