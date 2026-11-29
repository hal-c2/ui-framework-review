// The conversation list (SPEC §2 "The list row", §3): virtualised by ListView.builder, a fixed 72 px row,
// keyboard on the list, the archive animation.
import 'dart:ui' show SemanticsRole;

import 'package:flutter/services.dart';
import 'package:intl/intl.dart' show Bidi;
import 'package:material_ui/material_ui.dart';

import '../l10n/strings.dart';
import '../mail/store.dart';
import 'format.dart';
import 'model.dart';
import 'theme.dart';

const rowHeight = 72.0;

class ConversationList extends StatefulWidget {
  const ConversationList({super.key, required this.focusNode});
  final FocusNode focusNode;

  @override
  State<ConversationList> createState() => _ConversationListState();
}

class _ConversationListState extends State<ConversationList> with SingleTickerProviderStateMixin {
  final _scroll = ScrollController();
  late final AnimationController _leave = AnimationController(vsync: this, duration: const Duration(milliseconds: 200))
    ..addStatusListener((s) {
      if (s == AnimationStatus.completed) {
        Model.read(context).finishArchive();
        _leave.value = 0;
      }
    });
  String? _leaving;
  bool _reduced = false;

  @override
  void dispose() {
    _scroll.dispose();
    _leave.dispose();
    super.dispose();
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final model = Model.of(context);
    _reduced = model.reduceMotionOf(context);
    if (model.leaving != null && model.leaving != _leaving) {
      _leaving = model.leaving;
      _leave.forward(from: 0);
    } else if (model.leaving == null) {
      _leaving = null;
    }
  }

  /// Keeps row [i] in view, at once (a step each 33 ms has no time for a scroll animation).
  void _reveal(int i) {
    if (!_scroll.hasClients) return;
    final top = i * rowHeight;
    final view = _scroll.position.viewportDimension;
    final offset = _scroll.offset;
    if (top < offset) {
      _scroll.jumpTo(top);
    } else if (top + rowHeight > offset + view) {
      _scroll.jumpTo(top + rowHeight - view);
    }
  }

  KeyEventResult _key(FocusNode node, KeyEvent event) {
    if (event is! KeyDownEvent && event is! KeyRepeatEvent) return KeyEventResult.ignored;
    final model = Model.read(context);
    final n = model.rows.length;
    if (n == 0) return KeyEventResult.ignored;
    final i = model.indexOf(model.selected);
    int? to;
    switch (event.logicalKey) {
      case LogicalKeyboardKey.arrowDown:
        to = i + 1;
      case LogicalKeyboardKey.arrowUp:
        to = i < 0 ? 0 : i - 1;
      case LogicalKeyboardKey.pageDown:
        to = (i < 0 ? 0 : i) + 10;
      case LogicalKeyboardKey.pageUp:
        to = (i < 0 ? 0 : i) - 10;
      case LogicalKeyboardKey.home:
        to = 0;
      case LogicalKeyboardKey.end:
        to = n - 1;
      case LogicalKeyboardKey.enter || LogicalKeyboardKey.numpadEnter:
        if (i >= 0) model.openRow(i);
        return KeyEventResult.handled;
      case LogicalKeyboardKey.keyU:
        model.toggleUnread();
        return KeyEventResult.handled;
      case LogicalKeyboardKey.keyS:
        model.toggleStar();
        return KeyEventResult.handled;
      case LogicalKeyboardKey.keyE:
        model.archive();
        return KeyEventResult.handled;
      case LogicalKeyboardKey.keyR:
        model.reply();
        return KeyEventResult.handled;
      default:
        return KeyEventResult.ignored;
    }
    to = to.clamp(0, n - 1);
    model.select(to);
    _reveal(to);
    return KeyEventResult.handled;
  }

  @override
  Widget build(BuildContext context) {
    final model = Model.of(context);
    final s = Strings.of(context);
    final p = Palette.of(context);
    final rows = model.rows;
    final locale = model.locale.languageCode;
    final leavingAt = model.indexOf(model.leaving);
    if (model.store != null && rows.isEmpty) {
      return Focus(
        focusNode: widget.focusNode,
        child: Center(
          child: Text(s.empty, style: textStyle(color: p.muted)),
        ),
      );
    }
    return Focus(
      focusNode: widget.focusNode,
      onKeyEvent: _key,
      child: AnimatedBuilder(
        animation: _leave,
        builder: (context, _) {
          final t = Curves.easeOut.transform(_leave.value);
          return Semantics(
            role: SemanticsRole.list,
            explicitChildNodes: true,
            child: ListView.builder(
              controller: _scroll,
              itemCount: rows.length,
              itemExtentBuilder: (i, _) => i == leavingAt && !_reduced ? rowHeight * (1 - t) : rowHeight,
              itemBuilder: (context, i) {
                final row = ConversationRow(
                  row: rows[i],
                  index: i,
                  total: rows.length,
                  selected: rows[i].id == model.selected,
                  focused: widget.focusNode.hasFocus,
                  query: model.searching ? model.query : '',
                  locale: locale,
                  onTap: () {
                    widget.focusNode.requestFocus();
                    model.openRow(i);
                  },
                );
                if (i != leavingAt) return row;
                return ClipRect(
                  child: OverflowBox(
                    alignment: Alignment.topCenter,
                    minHeight: rowHeight,
                    maxHeight: rowHeight,
                    child: Opacity(opacity: 1 - _leave.value, child: row),
                  ),
                );
              },
            ),
          );
        },
      ),
    );
  }
}

/// One conversation, drawn as §2 says: the unread bar, the avatar, three lines of text.
class ConversationRow extends StatefulWidget {
  const ConversationRow({
    super.key,
    required this.row,
    required this.index,
    required this.total,
    required this.selected,
    required this.focused,
    required this.query,
    required this.locale,
    required this.onTap,
  });

  final Conversation row;
  final int index, total;
  final bool selected, focused;
  final String query, locale;
  final VoidCallback onTap;

  @override
  State<ConversationRow> createState() => _ConversationRowState();
}

class _ConversationRowState extends State<ConversationRow> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    final s = Strings.of(context);
    final row = widget.row;
    final m = row.newest;
    final unread = row.unread;
    final sender = m.sender;
    final subject = row.subject;
    final background = widget.selected ? p.selection : (_hover ? p.hover : Colors.transparent);
    final senderStyle = textStyle(
      size: 14,
      weight: unread ? FontWeight.w700 : FontWeight.w400,
      color: p.text,
      height: 1.3,
    );
    final label = [
      sender,
      subject,
      if (unread) s.unreadState,
      if (row.starred) s.starredState,
      if (row.attachment) s.attachmentState,
    ].join(', ');
    return Semantics(
      role: SemanticsRole.listItem,
      container: true,
      selected: widget.selected,
      button: true,
      label: label,
      onTap: widget.onTap,
      child: ExcludeSemantics(
        child: MouseRegion(
          onEnter: (_) => setState(() => _hover = true),
          onExit: (_) => setState(() => _hover = false),
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: widget.onTap,
            child: Container(
              height: rowHeight,
              decoration: BoxDecoration(
                color: background,
                border: widget.selected && widget.focused
                    ? Border.all(color: p.accent.withValues(alpha: 0.6))
                    : Border(bottom: BorderSide(color: p.border.withValues(alpha: 0.6))),
              ),
              child: Stack(
                children: [
                  if (unread) Positioned(left: 0, top: 0, bottom: 0, width: 3, child: ColoredBox(color: p.accent)),
                  Positioned(
                    left: 16,
                    top: 20,
                    width: 32,
                    height: 32,
                    child: Avatar(name: m.head.senderName, address: m.head.senderAddr),
                  ),
                  Positioned(
                    left: 60,
                    right: 16,
                    top: 9,
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        SizedBox(
                          height: 19,
                          child: Row(
                            children: [
                              // The sender takes what it needs and the count follows it; only a sender too
                              // long for the line is elided.
                              Expanded(
                                child: Row(
                                  children: [
                                    Flexible(
                                      child: Text.rich(
                                        highlighted(sender, widget.query, senderStyle, p.highlight),
                                        maxLines: 1,
                                        softWrap: false,
                                        overflow: TextOverflow.ellipsis,
                                      ),
                                    ),
                                    if (row.count > 1)
                                      Text(
                                        ' (${number(row.count, widget.locale)})',
                                        style: textStyle(color: p.muted, height: 1.3),
                                      ),
                                  ],
                                ),
                              ),
                              const SizedBox(width: 8),
                              Text(
                                rowDate(m.date, widget.locale),
                                style: textStyle(size: 12, color: p.muted, height: 1.3),
                              ),
                            ],
                          ),
                        ),
                        const SizedBox(height: 2),
                        SizedBox(
                          height: 19,
                          child: Row(
                            children: [
                              Expanded(
                                child: Text.rich(
                                  highlighted(
                                    subject,
                                    widget.query,
                                    textStyle(color: p.text, height: 1.3),
                                    p.highlight,
                                  ),
                                  maxLines: 1,
                                  softWrap: false,
                                  overflow: TextOverflow.ellipsis,
                                  textDirection: direction(subject),
                                ),
                              ),
                              if (row.attachment) ...[
                                const SizedBox(width: 6),
                                Icon(Icons.attach_file, size: 16, color: p.muted),
                              ],
                              if (row.starred) ...[
                                const SizedBox(width: 4),
                                Icon(Icons.star, size: 16, color: p.accent),
                              ],
                            ],
                          ),
                        ),
                        const SizedBox(height: 2),
                        Text(
                          m.snippet,
                          maxLines: 1,
                          softWrap: false,
                          overflow: TextOverflow.ellipsis,
                          textDirection: direction(m.snippet),
                          style: textStyle(size: 12, color: p.muted, height: 1.3),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Right to left when the text's first strong character is (Arabic subjects and snippets).
TextDirection direction(String text) => Bidi.startsWithRtl(text) ? TextDirection.rtl : TextDirection.ltr;

/// [text] with the parts a search for [query] matched on the highlight colour.
TextSpan highlighted(String text, String query, TextStyle style, Color highlight) {
  final ranges = query.isEmpty ? const <(int, int)>[] : marks(text, query);
  if (ranges.isEmpty) return TextSpan(text: text, style: style);
  final spans = <TextSpan>[];
  var at = 0;
  for (final (a, b) in ranges) {
    if (a > at) spans.add(TextSpan(text: text.substring(at, a)));
    spans.add(
      TextSpan(
        text: text.substring(a, b),
        style: TextStyle(backgroundColor: highlight),
      ),
    );
    at = b;
  }
  if (at < text.length) spans.add(TextSpan(text: text.substring(at)));
  return TextSpan(style: style, children: spans);
}

class Avatar extends StatelessWidget {
  const Avatar({super.key, required this.name, required this.address});
  final String name, address;

  @override
  Widget build(BuildContext context) => Container(
    width: 32,
    height: 32,
    alignment: Alignment.center,
    decoration: BoxDecoration(color: avatarColor(address), shape: BoxShape.circle),
    child: Text(
      initials(name, address),
      style: textStyle(size: 12, weight: FontWeight.w600, color: Colors.white, height: 1),
    ),
  );
}
