// The HTML body the framework's stock way (SPEC §4): flutter_widget_from_html natively, the browser's own
// DOM in a sandboxed iframe on the web.
export 'html_native.dart' if (dart.library.js_interop) 'html_web.dart';
