import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'detail_pane.dart';
import 'l10n/app_localizations.dart';
import 'list_pane.dart';
import 'model.dart';
import 'settings_dialog.dart';
import 'store.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final fixture = await loadFixture();
  runApp(InboxApp(store: InboxStore(fixture)));
}

// One theme definition per brightness; every colour in the app comes from it.
ThemeData buildTheme(Brightness b) {
  final scheme = ColorScheme.fromSeed(seedColor: const Color(0xFF3D5AFE), brightness: b);
  return ThemeData(
    colorScheme: scheme,
    useMaterial3: true,
    // Noto Sans CJK JP is on the machine; naming it makes the fallback explicit.
    fontFamilyFallback: const ['Noto Sans CJK JP'],
    visualDensity: VisualDensity.compact,
  );
}

class InboxApp extends StatelessWidget {
  const InboxApp({super.key, required this.store});
  final InboxStore store;

  @override
  Widget build(BuildContext context) {
    return StoreScope(
      store: store,
      child: ListenableBuilder(
        listenable: store,
        builder: (context, _) => MaterialApp(
          debugShowCheckedModeBanner: false,
          onGenerateTitle: (c) => AppLocalizations.of(c).appTitle,
          theme: buildTheme(Brightness.light),
          darkTheme: buildTheme(Brightness.dark),
          themeMode: store.themeMode,
          locale: store.locale,
          supportedLocales: AppLocalizations.supportedLocales,
          localizationsDelegates: [
            AppLocalizations.delegate,
            ...GlobalMaterialLocalizations.delegates,
          ],
          home: const InboxShell(),
        ),
      ),
    );
  }
}

/// The pinned layout of SPEC §2: 220 px sidebar, 56 px top bar, a 480 px list
/// and the detail pane taking the rest.
class InboxShell extends StatelessWidget {
  const InboxShell({super.key});

  @override
  Widget build(BuildContext context) {
    return const Scaffold(
      body: Column(
        children: [
          TopBar(),
          Expanded(
            child: Row(
              children: [
                SizedBox(width: 220, child: Sidebar()),
                SizedBox(width: 480, child: ListPane()),
                Expanded(child: DetailPane()),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class TopBar extends StatefulWidget {
  const TopBar({super.key});
  @override
  State<TopBar> createState() => _TopBarState();
}

class _TopBarState extends State<TopBar> {
  final _search = TextEditingController();
  final _node = FocusNode();

  @override
  void dispose() {
    _search.dispose();
    _node.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final store = StoreScope.of(context);
    final l = AppLocalizations.of(context);
    final scheme = Theme.of(context).colorScheme;
    return Container(
      height: 56,
      color: scheme.surfaceContainer,
      child: Stack(
        children: [
          Positioned(
            left: 20,
            top: 0,
            bottom: 0,
            child: Center(child: Text(l.appTitle, style: Theme.of(context).textTheme.titleLarge)),
          ),
          Positioned(
            left: 236,
            top: 12,
            width: 400,
            height: 32,
            child: Focus(
              onKeyEvent: (node, e) {
                if (e is! KeyUpEvent && e.logicalKey == LogicalKeyboardKey.escape) {
                  _search.clear();
                  store.setQuery('');
                  return KeyEventResult.handled;
                }
                if (e is! KeyUpEvent && e.logicalKey == LogicalKeyboardKey.arrowDown) {
                  store.moveSelection(1);
                  ListPane.focusNode.requestFocus();
                  return KeyEventResult.handled;
                }
                return KeyEventResult.ignored;
              },
              child: TextField(
                controller: _search,
                focusNode: _node,
                onChanged: store.setQuery,
                style: const TextStyle(fontSize: 14),
                decoration: InputDecoration(
                  isDense: true,
                  hintText: l.searchPlaceholder,
                  prefixIcon: const Icon(Icons.search, size: 18),
                  prefixIconConstraints: const BoxConstraints(minWidth: 36),
                  contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                  border: const OutlineInputBorder(borderRadius: BorderRadius.all(Radius.circular(16))),
                ),
              ),
            ),
          ),
          Positioned(
            left: 672,
            top: 12,
            width: 120,
            height: 32,
            child: DropdownButtonHideUnderline(
              child: DropdownButton<SortKey>(
                value: store.sort,
                isExpanded: true,
                isDense: true,
                borderRadius: BorderRadius.circular(8),
                style: TextStyle(fontSize: 14, color: scheme.onSurface),
                items: [
                  for (final s in SortKey.values)
                    DropdownMenuItem(
                      value: s,
                      child: Text(switch (s) {
                        SortKey.updated => l.sortUpdated,
                        SortKey.created => l.sortCreated,
                        SortKey.priority => l.sortPriority,
                        SortKey.title => l.sortTitle,
                      }),
                    ),
                ],
                onChanged: (s) => store.setSort(s!),
              ),
            ),
          ),
          Positioned(
            left: 818,
            top: 10,
            width: 140,
            height: 36,
            child: FilledButton.icon(
              onPressed: store.newIssue,
              icon: const Icon(Icons.add, size: 18),
              label: Text(l.newIssue),
            ),
          ),
          Positioned(
            left: 1218,
            top: 4,
            child: IconButton(
              tooltip: l.themeToggle,
              icon: const Icon(Icons.contrast),
              onPressed: () => store.toggleTheme(Theme.of(context).brightness),
            ),
          ),
        ],
      ),
    );
  }
}

class Sidebar extends StatelessWidget {
  const Sidebar({super.key});

  @override
  Widget build(BuildContext context) {
    final store = StoreScope.of(context);
    final l = AppLocalizations.of(context);
    final scheme = Theme.of(context).colorScheme;

    Widget row(String label, IconData icon, bool active, VoidCallback onTap) {
      return SizedBox(
        height: 40,
        child: ListTile(
          dense: true,
          selected: active,
          selectedTileColor: scheme.secondaryContainer,
          selectedColor: scheme.onSecondaryContainer,
          leading: Icon(icon, size: 20),
          horizontalTitleGap: 8,
          title: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis),
          onTap: onTap,
        ),
      );
    }

    return Material(
      color: scheme.surfaceContainerLow,
      child: Column(
        children: [
          Expanded(
            child: ListView(
              padding: const EdgeInsets.only(top: 16),
              children: [
                row(l.navInbox, Icons.inbox, store.nav == Nav.inbox, () => store.setNav(Nav.inbox)),
                row(l.navAssigned, Icons.person, store.nav == Nav.assigned, () => store.setNav(Nav.assigned)),
                row(l.navStarred, Icons.star, store.nav == Nav.starred, () => store.setNav(Nav.starred)),
                row(l.navClosed, Icons.check_circle_outline, store.nav == Nav.closed, () => store.setNav(Nav.closed)),
                SizedBox(
                  height: 40,
                  child: Padding(
                    padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
                    child: Semantics(
                      header: true,
                      child: Text(l.navLabels, style: Theme.of(context).textTheme.labelLarge),
                    ),
                  ),
                ),
                for (final t in store.tags)
                  row(t, Icons.label_outline, store.nav == Nav.tag && store.tag == t, () => store.setNav(Nav.tag, t)),
              ],
            ),
          ),
          SizedBox(
            height: 56,
            child: Align(
              alignment: Alignment.topCenter,
              child: SizedBox(
                height: 40,
                child: TextButton.icon(
                  onPressed: () => showSettings(context),
                  icon: const Icon(Icons.settings, size: 18),
                  label: Text(l.settings),
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
