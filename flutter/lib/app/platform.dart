// What differs between the desktop build and the web builds: where the store comes from, where drafts
// and saved attachments go, how remote images and the HTML body are shown (SPEC §1, §4).
export 'platform_io.dart' if (dart.library.js_interop) 'platform_web.dart';
