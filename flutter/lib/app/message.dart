// The message pane (SPEC §2, §4): toolbar, header, remote-images bar, body, attachment strip. Its
// regions are placed against the pane's edges; at 1280 × 800 they sit at their pinned pixels, which
// here are the window's less the pane's origin (700, 56).
import 'package:flutter/gestures.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:url_launcher/url_launcher.dart';

import '../l10n/strings.dart';
import '../mail/parse.dart';
import '../mail/sanitize.dart';
import '../mail/store.dart';
import 'attachments.dart';
import 'format.dart';
import 'html_view.dart';
import 'list.dart' show direction;
import 'model.dart';
import 'theme.dart';

const paneTop = 56.0;

class Toolbar extends StatelessWidget {
  const Toolbar({super.key});

  @override
  Widget build(BuildContext context) {
    final model = Model.of(context);
    final s = Strings.of(context);
    final p = Palette.of(context);
    final row = model.open;
    final on = row != null && model.pane == Pane.message;
    final newest = row?.newest;
    final hasHtml = newest != null && newest.body.html;
    Widget button(double centre, IconData icon, String label, VoidCallback action) => Positioned(
      left: centre - 20,
      top: 2,
      width: 40,
      height: 40,
      child: IconButton(
        onPressed: on ? action : null,
        tooltip: label,
        iconSize: 16,
        icon: Icon(icon, semanticLabel: label),
      ),
    );
    final starred = row?.starred ?? false;
    // Centres from the pane's left edge (752, 840, 912 and 984 in the window). Below 1140 wide the pane is
    // under 560, and they pack 40 apart, clear of the HTML/Plain toggle.
    final at = MediaQuery.sizeOf(context).width < 1140 ? const [36.0, 76.0, 116.0, 156.0] : const [52.0, 140.0, 212.0, 284.0];
    return FocusTraversalGroup(
      child: Stack(
        children: [
          button(at[0], Icons.reply, s.reply, model.reply),
          button(at[1], Icons.archive_outlined, s.archive, model.archive),
          button(at[2], starred ? Icons.star : Icons.star_border, starred ? s.unstar : s.star, model.toggleStar),
          button(at[3], Icons.mark_email_unread_outlined, s.unread, model.toggleUnread),
          Positioned(
            right: 20,
            top: 6,
            width: 128,
            height: 32,
            child: Semantics(
              container: true,
              child: Row(
                children: [
                  for (final (i, label) in [(false, s.viewHtml), (true, s.viewPlain)].indexed)
                    Expanded(
                      child: _Segment(
                        label: label.$2,
                        selected: model.plain == label.$1,
                        first: i == 0,
                        onTap: on && hasHtml ? () => model.togglePlain(label.$1) : null,
                        color: p,
                      ),
                    ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _Segment extends StatelessWidget {
  const _Segment({
    required this.label,
    required this.selected,
    required this.first,
    required this.onTap,
    required this.color,
  });
  final String label;
  final bool selected, first;
  final VoidCallback? onTap;
  final Palette color;

  @override
  Widget build(BuildContext context) {
    final p = color;
    final enabled = onTap != null;
    final radius = first
        ? const BorderRadius.horizontal(left: Radius.circular(6))
        : const BorderRadius.horizontal(right: Radius.circular(6));
    return Semantics(
      button: true,
      selected: selected,
      enabled: enabled,
      child: Material(
        color: selected && enabled ? p.selection : Colors.transparent,
        shape: RoundedRectangleBorder(
          borderRadius: radius,
          side: BorderSide(color: p.border),
        ),
        child: InkWell(
          borderRadius: radius,
          onTap: onTap,
          // テキスト is about as wide as the segment; it shrinks a little rather than spill over the edge.
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 4),
            child: Center(
              child: FittedBox(
                fit: BoxFit.scaleDown,
                child: Text(
                  label,
                  maxLines: 1,
                  style: textStyle(
                    size: 13,
                    color: enabled ? p.text : p.muted.withValues(alpha: 0.6),
                    weight: selected ? FontWeight.w600 : null,
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// The open conversation, or "Select a conversation".
class MessagePane extends StatelessWidget {
  const MessagePane({super.key, required this.focusNode, required this.listFocus});
  final FocusNode focusNode, listFocus;

  @override
  Widget build(BuildContext context) {
    final model = Model.of(context);
    final s = Strings.of(context);
    final p = Palette.of(context);
    final row = model.open;
    if (row == null) {
      return Padding(
        padding: const EdgeInsets.only(top: 100 - paneTop),
        child: Center(
          child: Text(s.select, style: textStyle(color: p.muted)),
        ),
      );
    }
    // Opening fades the message in, 120 ms, with or without reduced motion (SPEC §7); the old one is
    // anchored at the top so nothing moves while they cross.
    return AnimatedSwitcher(
      duration: const Duration(milliseconds: 120),
      layoutBuilder: (current, previous) => Stack(fit: StackFit.expand, children: [...previous, ?current]),
      child: _Conversation(key: ValueKey(row.id), row: row, focusNode: focusNode, listFocus: listFocus),
    );
  }
}

class _Conversation extends StatefulWidget {
  const _Conversation({super.key, required this.row, required this.focusNode, required this.listFocus});
  final Conversation row;
  final FocusNode focusNode, listFocus;

  @override
  State<_Conversation> createState() => _ConversationState();
}

class _ConversationState extends State<_Conversation> {
  final _scroll = ScrollController();
  final _sanitized = <(Mail, bool), Sanitized>{};

  @override
  void dispose() {
    _scroll.dispose();
    super.dispose();
  }

  Sanitized _html(AppModel model, Mail m, Content c) {
    final loaded = model.loaded.contains(m);
    return _sanitized[(m, loaded)] ??= sanitize(
      c.html!,
      image: (src) {
        final lower = src.toLowerCase();
        if (lower.startsWith('cid:')) return c.cidUri(src);
        if (isRemote(src)) return loaded ? model.remote[src] : null;
        return src;
      },
    );
  }

  @override
  Widget build(BuildContext context) {
    final model = Model.of(context);
    final s = Strings.of(context);
    final p = Palette.of(context);
    final locale = model.locale.languageCode;
    final thread = model.thread(widget.row);
    final newest = widget.row.newest;
    final content = model.content(newest);
    final html = content.html != null && !model.plain ? _html(model, newest, content) : null;
    final blocked = html != null && html.remote.isNotEmpty && !model.loaded.contains(newest);
    final attachments = content.attachments;
    final earlier = [
      for (final m in thread)
        if (m != newest) m,
    ];
    final bodyTop = (blocked ? 232.0 : 196.0) - paneTop;
    final bodyBottom = attachments.isEmpty ? 0.0 : 96.0;

    final earlierSlivers = [
      for (final m in earlier)
        SliverToBoxAdapter(
          child: _Earlier(mail: m, expanded: model.expanded.contains(m)),
        ),
      if (earlier.isNotEmpty) const SliverToBoxAdapter(child: SizedBox(height: 8)),
    ];
    final label = '${s.viewHtml}: ${widget.row.subject}';
    final Widget body;
    if (html != null && htmlScrollsItself) {
      body = Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (earlier.isNotEmpty)
            ConstrainedBox(
              constraints: const BoxConstraints(maxHeight: 36.0 * 4 + 8),
              child: CustomScrollView(slivers: earlierSlivers),
            ),
          Expanded(child: htmlBody(html.html, label: label)),
        ],
      );
    } else {
      body = Scrollbar(
        controller: _scroll,
        child: CustomScrollView(
          controller: _scroll,
          slivers: [
            ...earlierSlivers,
            if (html != null) htmlBody(html.html, label: label) else PlainText(text: content.text),
            const SliverToBoxAdapter(child: SizedBox(height: 16)),
          ],
        ),
      );
    }

    return Focus(
      focusNode: widget.focusNode,
      onKeyEvent: (node, event) {
        if (event is KeyDownEvent && event.logicalKey == LogicalKeyboardKey.escape) {
          widget.listFocus.requestFocus();
          return KeyEventResult.handled;
        }
        return KeyEventResult.ignored;
      },
      child: Stack(
        children: [
          Positioned(
            left: 20,
            right: 20,
            top: 100 - paneTop,
            height: 96,
            child: _Header(mail: newest, content: content, locale: locale),
          ),
          if (blocked)
            Positioned(
              left: 0,
              right: 0,
              top: 196 - paneTop,
              height: 36,
              child: Container(
                color: p.sidebar,
                padding: const EdgeInsets.only(left: 20, right: 20),
                child: Row(
                  children: [
                    Icon(Icons.image_not_supported_outlined, size: 16, color: p.muted),
                    const SizedBox(width: 8),
                    Expanded(
                      child: Text(
                        s.remoteBlocked,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: textStyle(size: 13, color: p.text),
                      ),
                    ),
                    SizedBox(
                      width: 120,
                      height: 30,
                      child: TextButton(
                        style: TextButton.styleFrom(
                          padding: EdgeInsets.zero,
                          minimumSize: const Size(120, 30),
                          tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                        ),
                        onPressed: () => model.loadImages(newest, html.remote),
                        child: Text(
                          s.remoteLoad,
                          maxLines: 1,
                          style: textStyle(size: 13, weight: FontWeight.w600, color: p.accent),
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            ),
          Positioned(left: 20, right: 20, top: bodyTop, bottom: bodyBottom, child: body),
          if (attachments.isNotEmpty)
            Positioned(
              left: 0,
              right: 0,
              bottom: 0,
              height: 96,
              child: AttachmentStrip(attachments: attachments, locale: locale),
            ),
        ],
      ),
    );
  }
}

class _Header extends StatelessWidget {
  const _Header({required this.mail, required this.content, required this.locale});
  final Mail mail;
  final Content content;
  final String locale;

  @override
  Widget build(BuildContext context) {
    final s = Strings.of(context);
    final p = Palette.of(context);
    final from = mail.head.senderName.isEmpty
        ? mail.head.senderAddr
        : '${mail.head.senderName} <${mail.head.senderAddr}>';
    final line = textStyle(size: 13, color: p.muted, height: 1.35);
    Widget people(String label, List<String> names) => _People(label: label, names: names, style: line, more: s.more);
    String name(m) => (m.personalName ?? '').isEmpty ? m.email as String : m.personalName as String;
    // Top-anchored: the subject wraps onto a second line at most, the lines below follow it.
    return ClipRect(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const SizedBox(height: 6),
          Text(
            mail.head.subject,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            textDirection: direction(mail.head.subject),
            style: textStyle(size: 20, weight: FontWeight.w600, color: p.text, height: 1.25),
          ),
          const SizedBox(height: 4),
          Row(
            children: [
              Expanded(
                child: Text(
                  from,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: textStyle(size: 13, color: p.text, height: 1.35),
                ),
              ),
              const SizedBox(width: 12),
              Text(longDate(mail.date, locale), style: line),
            ],
          ),
          if (content.to.isNotEmpty) people(s.headerTo, [for (final a in content.to) name(a)]),
          if (content.cc.isNotEmpty) people(s.headerCc, [for (final a in content.cc) name(a)]),
        ],
      ),
    );
  }
}

/// "To: a, b, c": on one line; past it, as many names as fit and "+ n more".
class _People extends StatelessWidget {
  const _People({required this.label, required this.names, required this.style, required this.more});
  final String label;
  final List<String> names;
  final TextStyle style;
  final String Function(String) more;

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, box) {
      final dir = Directionality.of(context);
      bool fits(String t) {
        final tp = TextPainter(
          text: TextSpan(text: t, style: style),
          textDirection: dir,
          maxLines: 1,
        )..layout(maxWidth: box.maxWidth);
        final over = tp.didExceedMaxLines;
        tp.dispose();
        return !over;
      }

      var text = '$label: ${names.join(', ')}';
      if (!fits(text)) {
        for (var k = names.length - 1; k >= 1; k--) {
          final t = '$label: ${names.take(k).join(', ')} ${more('${names.length - k}')}';
          text = t;
          if (fits(t)) break;
        }
      }
      return Text(text, maxLines: 1, overflow: TextOverflow.ellipsis, style: style);
    },
  );
}

/// An earlier message of the thread: one 36 px line, and its text once clicked.
class _Earlier extends StatelessWidget {
  const _Earlier({required this.mail, required this.expanded});
  final Mail mail;
  final bool expanded;

  @override
  Widget build(BuildContext context) {
    final model = Model.of(context);
    final p = Palette.of(context);
    final locale = model.locale.languageCode;
    final reduced = model.reduceMotionOf(context);
    final head = Semantics(
      button: true,
      expanded: expanded,
      child: InkWell(
        onTap: () => model.toggleExpanded(mail),
        child: SizedBox(
          height: 36,
          child: Row(
            children: [
              Text(
                mail.sender,
                style: textStyle(size: 13, weight: FontWeight.w600, color: p.text),
              ),
              Text('  ·  ${rowDate(mail.date, locale)}  ·  ', style: textStyle(size: 13, color: p.muted)),
              Expanded(
                child: Text(
                  mail.snippet,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: textStyle(size: 13, color: p.muted),
                ),
              ),
            ],
          ),
        ),
      ),
    );
    final Widget more = expanded
        ? Padding(
            key: const ValueKey(true),
            padding: const EdgeInsets.only(bottom: 12),
            child: PlainLines(text: model.content(mail).text),
          )
        : const SizedBox(key: ValueKey(false), width: double.infinity);
    // Expanding grows the height to fit, 180 ms ease-out; with reduced motion the text fades in instead.
    final body = reduced
        ? AnimatedSwitcher(duration: const Duration(milliseconds: 180), child: more)
        : AnimatedSize(
            duration: const Duration(milliseconds: 180),
            curve: Curves.easeOut,
            alignment: Alignment.topLeft,
            child: more,
          );
    return DecoratedBox(
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: p.border)),
      ),
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [head, body]),
    );
  }
}

final _link = RegExp(r'''(https?://[^\s<>"')\]]+|mailto:[^\s<>"')\]]+)''');

/// The body text as a sliver of lines: 14 px, 1.45, quoted lines muted with a bar per level, links
/// clickable, each paragraph in its own direction.
class PlainText extends StatelessWidget {
  const PlainText({super.key, required this.text});
  final String text;

  @override
  Widget build(BuildContext context) {
    final lines = text.split('\n');
    return SliverList.builder(
      itemCount: lines.length,
      itemBuilder: (context, i) => PlainLine(line: lines[i]),
    );
  }
}

/// The same lines in a column, for an expanded earlier message.
class PlainLines extends StatelessWidget {
  const PlainLines({super.key, required this.text});
  final String text;

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: [for (final l in text.split('\n')) PlainLine(line: l)],
  );
}

class PlainLine extends StatelessWidget {
  const PlainLine({super.key, required this.line});
  final String line;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    var level = 0;
    var rest = line;
    while (rest.startsWith('>')) {
      level++;
      rest = rest.substring(1);
      if (rest.startsWith(' ')) rest = rest.substring(1);
    }
    final style = textStyle(size: 14, color: level > 0 ? p.muted : p.text, height: 1.45);
    final spans = <InlineSpan>[];
    var at = 0;
    for (final m in _link.allMatches(rest)) {
      if (m.start > at) spans.add(TextSpan(text: rest.substring(at, m.start)));
      final url = m[0]!;
      spans.add(
        TextSpan(
          text: url,
          style: TextStyle(color: p.accent, decoration: TextDecoration.underline),
          recognizer: TapGestureRecognizer()
            ..onTap = () => launchUrl(Uri.parse(url), mode: LaunchMode.externalApplication),
          mouseCursor: SystemMouseCursors.click,
        ),
      );
      at = m.end;
    }
    if (at < rest.length) spans.add(TextSpan(text: rest.substring(at)));
    final text = Text.rich(
      TextSpan(style: style, children: spans),
      textDirection: direction(rest),
    );
    if (level == 0) return SizedBox(width: double.infinity, child: rest.isEmpty ? Text(' ', style: style) : text);
    return IntrinsicHeight(
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          for (var k = 0; k < level; k++) Container(width: 2, margin: const EdgeInsets.only(right: 8), color: p.quote),
          Expanded(child: text),
        ],
      ),
    );
  }
}
