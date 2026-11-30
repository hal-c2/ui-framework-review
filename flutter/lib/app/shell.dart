// The window (SPEC §2): the regions placed in one Stack, and the Tab order search, theme, folders,
// list, toolbar, message, attachments (§3). The window fills whatever size it is given: the sidebar
// keeps 220, the list keeps 480 and gives way first, to 360, below 1280 wide, and the message pane
// takes the rest; at 1280 × 800 every region sits at its pinned logical pixels.
import 'dart:math' as math;

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/strings.dart';
import 'composer.dart';
import 'format.dart';
import 'list.dart';
import 'message.dart';
import 'model.dart';
import 'settings.dart';
import 'theme.dart';

/// The smallest window the layout is drawn for; a smaller one clips it.
const minWindow = Size(924, 480);

/// The list's width in a window [width] wide.
double listWidth(double width) => (width - 800).clamp(360.0, 480.0);

class Shell extends StatefulWidget {
  const Shell({super.key});

  @override
  State<Shell> createState() => _ShellState();
}

class _ShellState extends State<Shell> {
  final _search = TextEditingController();
  final _searchFocus = FocusNode(debugLabel: 'search');
  final _listFocus = FocusNode(debugLabel: 'list');
  final _paneFocus = FocusNode(debugLabel: 'message');
  final _settingsFocus = FocusNode(debugLabel: 'settings');

  @override
  void dispose() {
    _search.dispose();
    for (final f in [_searchFocus, _listFocus, _paneFocus, _settingsFocus]) {
      f.dispose();
    }
    super.dispose();
  }

  KeyEventResult _searchKey(FocusNode node, KeyEvent event) {
    if (event is! KeyDownEvent) return KeyEventResult.ignored;
    final model = Model.read(context);
    if (event.logicalKey == LogicalKeyboardKey.arrowDown) {
      _listFocus.requestFocus();
      model.select(0);
      return KeyEventResult.handled;
    }
    if (event.logicalKey == LogicalKeyboardKey.escape) {
      _search.clear();
      model.search('');
      return KeyEventResult.handled;
    }
    return KeyEventResult.ignored;
  }

  @override
  Widget build(BuildContext context) {
    final model = Model.of(context);
    final s = Strings.of(context);
    final p = Palette.of(context);
    final theme = Theme.of(context);
    final locale = model.locale.languageCode;
    final dark = theme.brightness == Brightness.dark;
    final reduced = model.reduceMotionOf(context);
    final composing = model.pane == Pane.composer && model.open != null;
    Widget ordered(double order, Widget child) =>
        FocusTraversalOrder(order: NumericFocusOrder(order), child: FocusTraversalGroup(child: child));

    final pane = composing
        ? Composer(key: ValueKey('composer ${model.open!.id}'), original: model.open!.newest)
        : MessagePane(key: const ValueKey('message'), focusNode: _paneFocus, listFocus: _listFocus);

    final window = MediaQuery.sizeOf(context);
    final w = math.max(window.width, minWindow.width), h = math.max(window.height, minWindow.height);
    final lw = listWidth(w), paneX = 220 + lw;

    return Scaffold(
      backgroundColor: p.background,
      body: FocusTraversalGroup(
        policy: OrderedTraversalPolicy(),
        child: OverflowBox(
          alignment: Alignment.topLeft,
          minWidth: w,
          maxWidth: w,
          minHeight: h,
          maxHeight: h,
          child: Stack(
            children: [
              // The sidebar, full height.
              Positioned(
                left: 0,
                top: 0,
                width: 220,
                bottom: 0,
                child: ColoredBox(color: p.sidebar, child: const SizedBox.expand()),
              ),
              Positioned(
                left: 20,
                top: 0,
                width: 180,
                height: 56,
                child: Align(
                  alignment: Alignment.centerLeft,
                  child: Text(s.appTitle, style: textStyle(size: 18, weight: FontWeight.w700, color: p.text)),
                ),
              ),
              Positioned(left: 219, top: 0, width: 1, bottom: 0, child: ColoredBox(color: p.border)),
              Positioned(left: 220, right: 0, top: 55, height: 1, child: ColoredBox(color: p.border)),
              Positioned(left: paneX - 1, top: 56, width: 1, bottom: 0, child: ColoredBox(color: p.border)),
              // Search, x 236–636, y 12–44.
              Positioned(
                left: 236,
                top: 12,
                width: 400,
                height: 32,
                child: ordered(
                  1,
                  Focus(
                    onKeyEvent: _searchKey,
                    skipTraversal: true,
                    child: TextField(
                      controller: _search,
                      focusNode: _searchFocus,
                      onChanged: model.search,
                      style: textStyle(size: 14, color: p.text, height: 1.2),
                      decoration: InputDecoration(
                        hintText: s.searchPlaceholder,
                        hintStyle: textStyle(size: 14, color: p.muted, height: 1.2),
                        isDense: true,
                        filled: true,
                        fillColor: p.sidebar,
                        prefixIcon: Icon(Icons.search, size: 16, color: p.muted),
                        prefixIconConstraints: const BoxConstraints(minWidth: 36, minHeight: 32),
                        contentPadding: const EdgeInsets.symmetric(vertical: 8, horizontal: 8),
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(16), borderSide: BorderSide(color: p.border)),
                        enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(16), borderSide: BorderSide(color: p.border)),
                        focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(16), borderSide: BorderSide(color: p.accent, width: 1.5)),
                      ),
                    ),
                  ),
                ),
              ),
              // The theme toggle, centre 38 from the right edge, y 28: a moon in light, a sun in dark.
              Positioned(
                right: 38 - 20,
                top: 28 - 20,
                width: 40,
                height: 40,
                child: ordered(
                  2,
                  IconButton(
                    onPressed: () => model.toggleTheme(theme.brightness),
                    tooltip: dark ? s.themeToggleLight : s.themeToggleDark,
                    iconSize: 16,
                    icon: Icon(dark ? Icons.light_mode_outlined : Icons.dark_mode_outlined, color: p.text),
                  ),
                ),
              ),
              // Folders, 40 px rows from y 72.
              Positioned(
                left: 0,
                top: 72,
                width: 219,
                height: 160,
                child: ordered(
                  3,
                  Column(
                    children: [
                      for (final (f, icon, label) in [
                        ('Inbox', Icons.inbox_outlined, s.inbox),
                        ('Sent', Icons.send_outlined, s.sent),
                        ('Archive', Icons.archive_outlined, s.archive),
                        ('Drafts', Icons.edit_outlined, s.drafts),
                      ])
                        _Folder(
                          icon: icon,
                          label: label,
                          active: model.folder == f,
                          badge: f == 'Drafts' ? model.count(f) : model.unread(f),
                          locale: locale,
                          onTap: () => model.openFolder(f),
                        ),
                    ],
                  ),
                ),
              ),
              // Settings, centre 110, 36 above the bottom edge.
              Positioned(
                left: 12,
                bottom: 16,
                width: 196,
                height: 40,
                child: ordered(
                  8,
                  TextButton.icon(
                    focusNode: _settingsFocus,
                    onPressed: () => showSettings(context, _settingsFocus),
                    style: TextButton.styleFrom(foregroundColor: p.text, alignment: Alignment.center),
                    icon: Icon(Icons.settings_outlined, size: 16, color: p.text),
                    label: Text(s.settings, style: textStyle(size: 14, color: p.text)),
                  ),
                ),
              ),
              // List header, y 56–88.
              Positioned(
                left: 236,
                width: lw - 32,
                top: 56,
                height: 32,
                child: Row(
                  children: [
                    Expanded(
                      child: Text(
                        s.count(model.rows.length, number(model.rows.length, locale)),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: textStyle(size: 12, weight: FontWeight.w600, color: p.muted),
                      ),
                    ),
                    Text(model.searching ? s.orderRelevance : s.orderNewest, style: textStyle(size: 12, color: p.muted)),
                  ],
                ),
              ),
              Positioned(left: 220, width: lw - 1, top: 88, height: 1, child: ColoredBox(color: p.border.withValues(alpha: 0.6))),
              // The list, x 220–700 (220–580 in a narrow window) from y 88.
              Positioned(
                left: 220,
                width: lw - 1,
                top: 88,
                bottom: 0,
                child: ordered(4, ConversationList(focusNode: _listFocus)),
              ),
              // The pane, x 700 to the right edge from y 56: the toolbar while a message shows, the message or the
              // composer.
              Positioned(
                left: paneX,
                right: 0,
                top: 56,
                bottom: 0,
                child: ordered(
                  6,
                  AnimatedSwitcher(
                    duration: const Duration(milliseconds: 180),
                    layoutBuilder: (current, previous) => Stack(fit: StackFit.expand, children: [...previous, ?current]),
                    transitionBuilder: (child, animation) => _slideUp(child, animation, reduced),
                    child: pane,
                  ),
                ),
              ),
              if (!composing)
                Positioned(left: paneX, right: 0, top: 56, height: 44, child: ordered(5, const Toolbar())),
            ],
          ),
        ),
      ),
    );
  }
}

/// The composer comes in 24 px from below as it fades in, 180 ms, and leaves the same way; the message
/// view only fades. With reduced motion both only fade.
Widget _slideUp(Widget child, Animation<double> animation, bool reduced) {
  final curved = CurvedAnimation(parent: animation, curve: Curves.easeOut);
  final faded = FadeTransition(opacity: curved, child: child);
  if (reduced || child.key == const ValueKey('message')) return faded;
  return AnimatedBuilder(
    animation: curved,
    builder: (context, child) => Transform.translate(offset: Offset(0, 24 * (1 - curved.value)), child: child),
    child: faded,
  );
}

class _Folder extends StatelessWidget {
  const _Folder({required this.icon, required this.label, required this.active, required this.badge, required this.locale, required this.onTap});
  final IconData icon;
  final String label, locale;
  final bool active;
  final int badge;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return SizedBox(
      height: 40,
      child: Semantics(
        selected: active,
        button: true,
        label: badge > 0 ? '$label, ${number(badge, locale)}' : label,
        excludeSemantics: true,
        child: Material(
          color: active ? p.selection : Colors.transparent,
          child: InkWell(
            onTap: onTap,
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 20),
              child: Row(
                children: [
                  Icon(icon, size: 16, color: p.text),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Text(
                      label,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: textStyle(size: 14, weight: active ? FontWeight.w600 : null, color: p.text),
                    ),
                  ),
                  if (badge > 0) Text(number(badge, locale), style: textStyle(size: 12, weight: FontWeight.w600, color: p.muted)),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
