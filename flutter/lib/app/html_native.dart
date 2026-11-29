// The desktop's HTML body: flutter_widget_from_html_core turns the sanitised DOM into Flutter widgets,
// laid out as a sliver of the message's scroll view.
import 'package:flutter/material.dart' as legacy show Theme, ThemeData, ColorScheme;
import 'package:flutter_widget_from_html_core/flutter_widget_from_html_core.dart';
import 'package:material_ui/material_ui.dart';
import 'package:url_launcher/url_launcher.dart';

import 'theme.dart';

/// The desktop scrolls the HTML with the rest of the message.
const htmlScrollsItself = false;

final _px = RegExp(r'(width|height):(\d+)px');

/// The sanitised [html] on a white sheet, as a sliver.
Widget htmlBody(String html, {required String label}) => SliverToBoxAdapter(
  child: _Sheet(html: html, label: label),
);

class _Sheet extends StatelessWidget {
  const _Sheet({required this.html, required this.label});
  final String html, label;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return Semantics(
      label: label,
      container: true,
      child: Container(
        decoration: BoxDecoration(
          color: Colors.white,
          border: Border.all(color: p.sheetEdge),
          borderRadius: BorderRadius.circular(4),
        ),
        padding: const EdgeInsets.all(12),
        // fwfh colours links from the older Material theme; the sheet is always white, so links get the
        // light theme's accent there.
        child: legacy.Theme(
          data: legacy.ThemeData(
            colorScheme: legacy.ColorScheme.fromSeed(seedColor: Palette.light.accent)
                .copyWith(primary: Palette.light.accent),
          ),
          child: HtmlWidget(
            html,
            textStyle: textStyle(size: 14, color: const Color(0xFF1B1F24), height: 1.4),
            customWidgetBuilder: (element) {
              // The head's title is the document's name, not its text; fwfh would show it.
              if (element.localName == 'title') return const SizedBox.shrink();
              if (!element.classes.contains('blocked-image')) return null;
              final sizes = {
                for (final m in _px.allMatches(element.attributes['style'] ?? '')) m[1]!: double.parse(m[2]!),
              };
              final w = sizes['width'] ?? 24, h = sizes['height'] ?? 24;
              // The declared size, narrowed with its proportions where the column is narrower, as the loaded
              // image would be.
              return InlineCustomWidget(
                child: ConstrainedBox(
                  constraints: BoxConstraints(maxWidth: w),
                  child: AspectRatio(
                    aspectRatio: w / h,
                    child: DecoratedBox(
                      decoration: BoxDecoration(
                        color: const Color(0xFFF3F4F6),
                        border: Border.all(color: const Color(0xFFB8BEC6)),
                      ),
                    ),
                  ),
                ),
              );
            },
            onTapUrl: (url) => launchUrl(Uri.parse(url), mode: LaunchMode.externalApplication),
          ),
        ),
      ),
    );
  }
}
