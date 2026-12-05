// The attachment strip (SPEC §4): 160 × 72 cards from x 712, 8 px apart, a sideways scroll when they do
// not fit; an image card opens the preview overlay, any other offers Open and Save.
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/strings.dart';
import '../mail/parse.dart';
import 'format.dart';
import 'model.dart';
import 'platform.dart' as platform;
import 'theme.dart';

class AttachmentStrip extends StatefulWidget {
  const AttachmentStrip({super.key, required this.attachments, required this.locale});
  final List<Attachment> attachments;
  final String locale;

  @override
  State<AttachmentStrip> createState() => _AttachmentStripState();
}

class _AttachmentStripState extends State<AttachmentStrip> {
  final _scroll = ScrollController();

  @override
  void dispose() {
    _scroll.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return DecoratedBox(
      decoration: BoxDecoration(color: p.sidebar, border: Border(top: BorderSide(color: p.border))),
      child: Scrollbar(
        controller: _scroll,
        child: ListView.separated(
          controller: _scroll,
          scrollDirection: Axis.horizontal,
          padding: const EdgeInsets.fromLTRB(12, 12, 12, 12),
          itemCount: widget.attachments.length,
          separatorBuilder: (_, _) => const SizedBox(width: 8),
          itemBuilder: (context, i) => SizedBox(
            width: 160,
            height: 72,
            child: _Card(attachment: widget.attachments[i], locale: widget.locale),
          ),
        ),
      ),
    );
  }
}

IconData _icon(Attachment a) => switch ((a.type.top.name, a.type.sub.name)) {
  (_, 'applicationPdf') => Icons.picture_as_pdf_outlined,
  ('image', _) => Icons.image_outlined,
  ('text', _) => Icons.description_outlined,
  ('audio', _) => Icons.audio_file_outlined,
  ('video', _) => Icons.video_file_outlined,
  (_, final s) when s.contains('zip') => Icons.folder_zip_outlined,
  _ => Icons.insert_drive_file_outlined,
};

/// The type as a short label (`JPEG`, `PDF`, `ICS`), so that the type and the size fit the card's
/// 88 px line whole: only the name may elide (SPEC §4). The full media type is in the semantics label.
String typeLabel(Attachment a) {
  final sub = a.type.text.split('/').last.split(';').first.trim().toUpperCase();
  final dot = a.name.lastIndexOf('.');
  final ext = dot < 0 ? '' : a.name.substring(dot + 1).toUpperCase();
  return switch (sub) {
    'PLAIN' => 'TXT',
    'CALENDAR' => 'ICS',
    _ when sub.length <= 4 => sub,
    _ when ext.isNotEmpty && ext.length <= 4 => ext,
    _ => 'FILE',
  };
}

class _Card extends StatelessWidget {
  const _Card({required this.attachment, required this.locale});
  final Attachment attachment;
  final String locale;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    final s = Strings.of(context);
    final a = attachment;
    // Image previews decode their parts here, and quoted-printable parts decode to measure their size; any
    // other part is decoded when Open or Save asks.
    final kind = '${typeLabel(a)} · ${size(a.size, locale)}';
    final preview = a.isImage
        ? ClipRRect(
            borderRadius: BorderRadius.circular(4),
            child: Image.memory(
              a.bytes,
              width: 48,
              height: 48,
              fit: BoxFit.cover,
              cacheWidth: (48 * MediaQuery.devicePixelRatioOf(context)).round(),
              gaplessPlayback: true,
              errorBuilder: (_, _, _) => Icon(Icons.broken_image_outlined, size: 32, color: p.muted),
            ),
          )
        : Icon(_icon(a), size: 32, color: p.muted);
    final name = MiddleElided(text: a.name, style: textStyle(size: 13, weight: FontWeight.w600, color: p.text, height: 1.2));
    final card = Material(
      color: p.background,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6), side: BorderSide(color: p.border)),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: a.isImage ? () => showPreview(context, a) : null,
        child: Padding(
          padding: const EdgeInsets.all(8),
          child: Row(
            children: [
              SizedBox(width: 48, height: 48, child: Center(child: preview)),
              const SizedBox(width: 8),
              Expanded(
                child: Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    name,
                    const SizedBox(height: 2),
                    Text(kind, maxLines: 1, softWrap: false, style: textStyle(size: 11, color: p.muted, height: 1.2)),
                    if (!a.isImage)
                      Row(
                        children: [
                          _Small(label: s.open, onTap: () => platform.openAttachment(a.name, a.type.text, a.bytes)),
                          const SizedBox(width: 4),
                          _Small(label: s.save, onTap: () => platform.saveAttachment(a.name, a.bytes)),
                        ],
                      ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
    return Semantics(
      label: '${a.name}, ${a.type.text}, ${size(a.size, locale)}',
      button: a.isImage,
      child: card,
    );
  }
}

class _Small extends StatelessWidget {
  const _Small({required this.label, required this.onTap});
  final String label;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return SizedBox(
      height: 20,
      child: TextButton(
        style: TextButton.styleFrom(
          padding: const EdgeInsets.symmetric(horizontal: 6),
          minimumSize: const Size(0, 20),
          tapTargetSize: MaterialTapTargetSize.shrinkWrap,
          visualDensity: VisualDensity.compact,
        ),
        onPressed: onTap,
        child: Text(label, style: textStyle(size: 11, weight: FontWeight.w600, color: p.accent)),
      ),
    );
  }
}

/// A file name on one line, elided in the middle (`site-surv…-03.jpg`) only when it does not fit.
class MiddleElided extends StatelessWidget {
  const MiddleElided({super.key, required this.text, required this.style});
  final String text;
  final TextStyle style;

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, box) {
      final dir = Directionality.of(context);
      final scale = MediaQuery.textScalerOf(context);
      bool fits(String t) {
        final tp = TextPainter(text: TextSpan(text: t, style: style), textDirection: dir, maxLines: 1, textScaler: scale)
          ..layout();
        final ok = tp.width <= box.maxWidth;
        tp.dispose();
        return ok;
      }

      var shown = text;
      if (!fits(text)) {
        final chars = text.runes.toList();
        // The longest head + … + tail that fits, the tail keeping the extension.
        var lo = 0, hi = chars.length;
        while (lo < hi) {
          final mid = (lo + hi + 1) ~/ 2;
          final head = mid - mid ~/ 2, tail = mid ~/ 2;
          final t = '${String.fromCharCodes(chars.take(head))}…${String.fromCharCodes(chars.skip(chars.length - tail))}';
          if (fits(t)) {
            lo = mid;
          } else {
            hi = mid - 1;
          }
        }
        final head = lo - lo ~/ 2, tail = lo ~/ 2;
        shown = '${String.fromCharCodes(chars.take(head))}…${String.fromCharCodes(chars.skip(chars.length - tail))}';
      }
      return Text(shown, maxLines: 1, softWrap: false, overflow: TextOverflow.clip, style: style);
    },
  );
}

/// The image fit in 80 % of the window over a scrim; Escape or a click closes it. A dialog to assistive
/// technology. The scrim fades and the image scales 0.96 → 1 as it fades in, 150 ms; reduced motion only fades.
Future<void> showPreview(BuildContext context, Attachment a) {
  final reduced = Model.read(context).reduceMotionOf(context);
  final label = Strings.of(context).preview;
  return showGeneralDialog(
    context: context,
    barrierDismissible: true,
    barrierLabel: label,
    barrierColor: Colors.black54,
    transitionDuration: const Duration(milliseconds: 150),
    transitionBuilder: (context, animation, _, child) => scaleFade(animation, reduced, child),
    pageBuilder: (context, _, _) {
      final size = MediaQuery.sizeOf(context);
      return Semantics(
        scopesRoute: true,
        namesRoute: true,
        explicitChildNodes: true,
        label: '$label: ${a.name}',
        child: CallbackShortcuts(
          bindings: {const SingleActivator(LogicalKeyboardKey.escape): () => Navigator.of(context).pop()},
          child: Focus(
            autofocus: true,
            child: GestureDetector(
              behavior: HitTestBehavior.opaque,
              onTap: () => Navigator.of(context).pop(),
              child: Center(
                child: ConstrainedBox(
                  constraints: BoxConstraints(maxWidth: size.width * 0.8, maxHeight: size.height * 0.8),
                  child: Image.memory(a.bytes, fit: BoxFit.contain, semanticLabel: a.name),
                ),
              ),
            ),
          ),
        ),
      );
    },
  );
}

/// The dialog and preview transition (SPEC §7).
Widget scaleFade(Animation<double> animation, bool reduced, Widget child) {
  final curved = CurvedAnimation(parent: animation, curve: Curves.easeOut);
  final faded = FadeTransition(opacity: curved, child: child);
  if (reduced) return faded;
  return ScaleTransition(scale: Tween(begin: 0.96, end: 1.0).animate(curved), child: faded);
}
