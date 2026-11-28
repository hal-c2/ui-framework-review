import 'dart:io';

import 'package:flutter/services.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import 'l10n/app_localizations.dart';
import 'model.dart';
import 'store.dart';

const double kRowHeight = 64;
const Duration kListAnim = Duration(milliseconds: 200);

Color priorityColor(int p, Brightness b) {
  final dark = b == Brightness.dark;
  return switch (p) {
    0 => dark ? const Color(0xFFFF8A80) : const Color(0xFFB71C1C),
    1 => dark ? const Color(0xFFFFB74D) : const Color(0xFFA14A00),
    2 => dark ? const Color(0xFF90CAF9) : const Color(0xFF0D47A1),
    _ => dark ? const Color(0xFFB0BEC5) : const Color(0xFF455A64),
  };
}

String relativeTime(AppLocalizations l, DateTime t) {
  final d = kNow.difference(t);
  if (d.inDays >= 1) return l.daysAgo(d.inDays);
  if (d.inHours >= 1) return l.hoursAgo(d.inHours);
  return l.justNow;
}

class ListPane extends StatefulWidget {
  const ListPane({super.key});

  /// The list's focus node is shared so that the search field can hand focus
  /// to it on arrow-down.
  static final FocusNode focusNode = FocusNode(debugLabel: 'list');

  @override
  State<ListPane> createState() => _ListPaneState();
}

class _ListPaneState extends State<ListPane> implements ListAnimator {
  final _scroll = ScrollController();
  GlobalKey<AnimatedListState> _listKey = GlobalKey();
  int _epoch = -1;
  InboxStore? _store;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _store = StoreScope.read(context);
    _store!.animator = this;
  }

  @override
  void dispose() {
    _store?.animator = null;
    _scroll.dispose();
    super.dispose();
  }

  bool get _reduce => _store!.reduceMotion(context);

  @override
  void animateInsert(int index) {
    _listKey.currentState?.insertItem(index, duration: kListAnim);
    _revealIndex(index);
  }

  @override
  void animateRemove(int index, Issue issue) {
    final reduce = _reduce;
    _listKey.currentState?.removeItem(
      index,
      (context, animation) => _AnimatedRow(
        animation: animation,
        reduce: reduce,
        child: IssueRow(issue: issue, selected: false, position: index + 1, total: 0),
      ),
      duration: kListAnim,
    );
  }

  void _revealIndex(int index) {
    if (!_scroll.hasClients || index < 0) return;
    final top = index * kRowHeight;
    final pos = _scroll.position;
    if (top < pos.pixels) {
      _scroll.jumpTo(top);
    } else if (top + kRowHeight > pos.pixels + pos.viewportDimension) {
      _scroll.jumpTo(top + kRowHeight - pos.viewportDimension);
    }
  }

  KeyEventResult _onKey(FocusNode node, KeyEvent e) {
    if (e is KeyUpEvent) return KeyEventResult.ignored;
    final store = StoreScope.read(context);
    final k = e.logicalKey;
    final cur = store.selectedIndex;
    int? target;
    if (k == LogicalKeyboardKey.arrowDown) {
      target = cur < 0 ? 0 : cur + 1;
    } else if (k == LogicalKeyboardKey.arrowUp) {
      target = cur < 0 ? 0 : cur - 1;
    } else if (k == LogicalKeyboardKey.pageDown) {
      target = cur < 0 ? 9 : cur + 10; // exactly ten rows (SPEC §3)
    } else if (k == LogicalKeyboardKey.pageUp) {
      target = cur < 0 ? 0 : cur - 10;
    } else if (k == LogicalKeyboardKey.home) {
      target = 0;
    } else if (k == LogicalKeyboardKey.end) {
      target = store.view.length - 1;
    } else if (k == LogicalKeyboardKey.enter || k == LogicalKeyboardKey.numpadEnter) {
      store.openSelected();
      return KeyEventResult.handled;
    } else {
      return KeyEventResult.ignored;
    }
    store.select(target);
    _revealIndex(store.selectedIndex);
    return KeyEventResult.handled;
  }

  @override
  Widget build(BuildContext context) {
    final store = StoreScope.of(context);
    final l = AppLocalizations.of(context);
    final scheme = Theme.of(context).colorScheme;

    if (store.epoch != _epoch) {
      _epoch = store.epoch;
      _listKey = GlobalKey();
      final sel = store.selectedIndex;
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (!_scroll.hasClients) return;
        if (sel >= 0) {
          _scroll.jumpTo((sel * kRowHeight).clamp(0, _scroll.position.maxScrollExtent));
        } else {
          _scroll.jumpTo(0);
        }
      });
    }

    final sortName = switch (store.sort) {
      SortKey.updated => l.sortUpdated,
      SortKey.created => l.sortCreated,
      SortKey.priority => l.sortPriority,
      SortKey.title => l.sortTitle,
    };
    final total = store.view.length;

    return DecoratedBox(
      decoration: BoxDecoration(
        border: Border(
          left: BorderSide(color: scheme.outlineVariant),
          right: BorderSide(color: scheme.outlineVariant),
        ),
      ),
      child: Column(
        children: [
          SizedBox(
            height: 32,
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16),
              child: Row(
                children: [
                  Text(l.count(total), style: Theme.of(context).textTheme.labelLarge),
                  const Spacer(),
                  Text(sortName, style: Theme.of(context).textTheme.labelMedium?.copyWith(color: scheme.onSurfaceVariant)),
                ],
              ),
            ),
          ),
          Expanded(
            child: total == 0
                ? Center(child: Text(l.empty))
                : Focus(
                    focusNode: ListPane.focusNode,
                    onKeyEvent: _onKey,
                    // The list is announced as a list whose rows carry their
                    // position (SPEC §8).
                    child: Semantics(
                      container: true,
                      explicitChildNodes: true,
                      child: AnimatedList(
                        key: _listKey,
                        controller: _scroll,
                        initialItemCount: total,
                        itemBuilder: (context, index, animation) {
                          if (index >= store.view.length) return const SizedBox.shrink();
                          final issue = store.view[index];
                          return _AnimatedRow(
                            animation: animation,
                            reduce: _reduce,
                            child: IssueRow(
                              issue: issue,
                              selected: issue.id == store.selectedId,
                              position: index + 1,
                              total: store.view.length,
                            ),
                          );
                        },
                      ),
                    ),
                  ),
          ),
        ],
      ),
    );
  }
}

/// Insert and remove motion (SPEC §7): height and fade normally, fade only
/// with reduced motion. For a removal the animation runs 1 → 0.
class _AnimatedRow extends StatelessWidget {
  const _AnimatedRow({required this.animation, required this.reduce, required this.child});
  final Animation<double> animation;
  final bool reduce;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final faded = FadeTransition(opacity: animation, child: child);
    if (reduce) return faded;
    return SizeTransition(
      sizeFactor: CurvedAnimation(parent: animation, curve: Curves.easeOut),
      child: faded,
    );
  }
}

class IssueRow extends StatelessWidget {
  const IssueRow({super.key, required this.issue, required this.selected, required this.position, required this.total});
  final Issue issue;
  final bool selected;
  final int position;
  final int total;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    final scheme = theme.colorScheme;
    final store = StoreScope.read(context);
    final nf = NumberFormat.decimalPattern(l.localeName);
    final meta = '${issue.key} · ${issue.author} · ${relativeTime(l, issue.updated)}';
    final fixtureDir = store.fixture.dir;

    return Semantics(
      label: l.rowLabel(issue.title, nf.format(position), nf.format(total)),
      selected: selected,
      button: true,
      excludeSemantics: true,
      onTap: () => store.select(store.view.indexWhere((i) => i.id == issue.id), open: true),
      child: SizedBox(
        height: kRowHeight,
        child: Material(
          color: selected ? scheme.secondaryContainer : Colors.transparent,
          child: InkWell(
            canRequestFocus: false,
            onTap: () {
              ListPane.focusNode.requestFocus();
              final at = store.view.indexWhere((i) => i.id == issue.id);
              if (at >= 0) store.select(at, open: true);
            },
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 12),
              child: Row(
                children: [
                  ClipOval(
                    child: Image.file(
                      File('$fixtureDir/${issue.avatar}'),
                      width: 32,
                      height: 32,
                      cacheWidth: 64,
                      fit: BoxFit.cover,
                    ),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Column(
                      mainAxisAlignment: MainAxisAlignment.center,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Row(
                          children: [
                            Expanded(
                              child: Text(
                                issue.title,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: theme.textTheme.bodyMedium?.copyWith(fontWeight: FontWeight.w600),
                              ),
                            ),
                            const SizedBox(width: 8),
                            Container(
                              width: 10,
                              height: 10,
                              decoration: BoxDecoration(
                                color: priorityColor(issue.priority, theme.brightness),
                                shape: BoxShape.circle,
                              ),
                            ),
                            if (issue.starred) ...[
                              const SizedBox(width: 6),
                              Icon(Icons.star, size: 14, color: scheme.tertiary),
                            ],
                            const SizedBox(width: 8),
                            Icon(Icons.chat_bubble_outline, size: 12, color: scheme.onSurfaceVariant),
                            const SizedBox(width: 2),
                            Text(
                              '${issue.comments}',
                              style: theme.textTheme.labelSmall?.copyWith(color: scheme.onSurfaceVariant),
                            ),
                          ],
                        ),
                        const SizedBox(height: 4),
                        Row(
                          children: [
                            Expanded(
                              child: Text(
                                meta,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: theme.textTheme.labelSmall?.copyWith(color: scheme.onSurfaceVariant),
                              ),
                            ),
                            for (final t in issue.tags.take(3)) TagChip(t),
                          ],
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

class TagChip extends StatelessWidget {
  const TagChip(this.label, {super.key});
  final String label;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Container(
      margin: const EdgeInsets.only(left: 4),
      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 1),
      decoration: BoxDecoration(
        color: scheme.surfaceContainerHighest,
        borderRadius: BorderRadius.circular(8),
      ),
      child: Text(label, style: Theme.of(context).textTheme.labelSmall?.copyWith(color: scheme.onSurface)),
    );
  }
}
