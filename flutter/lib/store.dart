import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'model.dart';

enum SortKey { updated, created, priority, title }

enum Nav { inbox, assigned, starred, closed, tag }

/// The list widget registers itself here so that the store can ask for the
/// two animated changes (SPEC §5) without rebuilding the whole list.
abstract interface class ListAnimator {
  void animateInsert(int index);
  void animateRemove(int index, Issue issue);
}

class Insights {
  Insights(this.weeks, this.weekStarts, this.open, this.closed, this.byPriority);
  final List<int> weeks;
  final List<DateTime> weekStarts;
  final int open;
  final int closed;
  final List<int> byPriority;
}

/// App state: a `ChangeNotifier`, as the Flutter state-management docs
/// recommend for an app of this size, shared through [StoreScope].
class InboxStore extends ChangeNotifier {
  InboxStore(this.fixture) : all = fixture.issues {
    _sorted = _sort(all);
    _refilter();
  }

  final Fixture fixture;
  final List<Issue> all;
  late List<Issue> _sorted;
  List<Issue> view = [];
  final Map<int, int> _index = {};

  Nav nav = Nav.inbox;
  String? tag;
  String query = '';
  SortKey sort = SortKey.updated;
  int? selectedId;
  int? openedId;
  int tab = 0;
  int tabDirection = 1;

  ThemeMode themeMode = ThemeMode.system;
  Locale locale = const Locale('en');
  bool? reduceMotionSetting; // null: follow the system

  /// Bumped whenever the list is replaced rather than animated.
  int epoch = 0;
  ListAnimator? animator;
  Timer? _debounce;

  late final List<String> people = ({
    for (final i in all) i.author,
    for (final i in all) if (i.assignee.isNotEmpty) i.assignee,
  }.toList()..sort());
  late final List<String> tags = ({for (final i in all) ...i.tags}.toList()..sort());

  Issue? get opened => openedId == null ? null : _byId(openedId!);
  int get selectedIndex => selectedId == null ? -1 : (_index[selectedId] ?? -1);
  Issue? _byId(int id) => id >= 1 && id <= all.length ? all[id - 1] : null;

  bool reduceMotion(BuildContext context) =>
      reduceMotionSetting ?? MediaQuery.disableAnimationsOf(context);

  List<Issue> _sort(List<Issue> src) {
    final l = List<Issue>.of(src);
    int byUpdated(Issue a, Issue b) {
      final c = b.updated.compareTo(a.updated);
      return c != 0 ? c : b.id.compareTo(a.id);
    }

    switch (sort) {
      case SortKey.updated:
        l.sort(byUpdated);
      case SortKey.created:
        l.sort((a, b) {
          final c = b.created.compareTo(a.created);
          return c != 0 ? c : b.id.compareTo(a.id);
        });
      case SortKey.priority:
        l.sort((a, b) {
          final c = a.priority.compareTo(b.priority);
          return c != 0 ? c : byUpdated(a, b);
        });
      case SortKey.title:
        // Dart has no locale-aware collator in its core libraries; a
        // case-folded code-unit comparison is what a team would ship.
        l.sort((a, b) {
          final c = a.titleKey.compareTo(b.titleKey);
          return c != 0 ? c : a.id.compareTo(b.id);
        });
    }
    return l;
  }

  bool _matchesNav(Issue i) => switch (nav) {
        Nav.inbox => i.open,
        Nav.assigned => i.open && i.assignee == kMe,
        Nav.starred => i.starred,
        Nav.closed => !i.open,
        Nav.tag => i.open && i.tags.contains(tag),
      };

  void _refilter() {
    final words = query.toLowerCase().split(RegExp(r'\s+')).where((w) => w.isNotEmpty).toList();
    final out = <Issue>[];
    for (final i in _sorted) {
      if (!_matchesNav(i)) continue;
      var ok = true;
      for (final w in words) {
        if (!i.haystack.contains(w)) {
          ok = false;
          break;
        }
      }
      if (ok) out.add(i);
    }
    view = out;
    _index
      ..clear()
      ..addEntries([for (var k = 0; k < out.length; k++) MapEntry(out[k].id, k)]);
    _insights = null;
  }

  /// The view changed as a whole: the list is rebuilt (no animation).
  void _replaceView({bool resort = false}) {
    if (resort) _sorted = _sort(all);
    _refilter();
    epoch++;
    notifyListeners();
  }

  // --- sidebar, search, sort -------------------------------------------

  void setNav(Nav n, [String? t]) {
    nav = n;
    tag = t;
    _replaceView();
  }

  void setQuery(String q) {
    query = q;
    _replaceView();
  }

  void setSort(SortKey s) {
    sort = s;
    _replaceView(resort: true);
  }

  // --- selection ---------------------------------------------------------

  void select(int index, {bool open = false}) {
    if (view.isEmpty) return;
    index = index.clamp(0, view.length - 1);
    selectedId = view[index].id;
    if (open) openedId = selectedId;
    notifyListeners();
  }

  void openSelected() {
    if (selectedId == null) return;
    openedId = selectedId;
    notifyListeners();
  }

  void moveSelection(int delta) {
    final cur = selectedIndex;
    select(cur < 0 ? (delta > 0 ? 0 : view.length - 1) : cur + delta);
  }

  // --- detail ------------------------------------------------------------

  void setTab(int t) {
    if (t == tab) return;
    tabDirection = t > tab ? 1 : -1;
    tab = t;
    notifyListeners();
  }

  void toggleClosed() {
    final i = opened;
    if (i == null) return;
    i.status = i.open ? 'closed' : 'open';
    final at = _index[i.id];
    if (at != null && !_matchesNav(i)) {
      // The row leaves this view: animated removal, selection to the next row.
      view.removeAt(at);
      _index.remove(i.id);
      for (var k = at; k < view.length; k++) {
        _index[view[k].id] = k;
      }
      _insights = null;
      animator?.animateRemove(at, i);
      if (view.isNotEmpty) {
        final next = view[at.clamp(0, view.length - 1)];
        selectedId = next.id;
        openedId = next.id;
      }
      notifyListeners();
    } else {
      _replaceView();
    }
  }

  void save(Issue i, {required String title, required List<String> tags, required int priority, required String assignee, required String body}) {
    i
      ..title = title
      ..tags = tags
      ..priority = priority
      ..assignee = assignee
      ..body = body
      ..updated = kNow
      ..reindex();
    tab = 0;
    tabDirection = -1;
    _replaceView(resort: true);
  }

  void newIssue() {
    final id = all.length + 1;
    final i = Issue(
      id: id,
      title: 'Untitled issue',
      author: kMe,
      assignee: '',
      avatar: 'avatars/00.png',
      status: 'open',
      priority: 2,
      tags: [],
      starred: false,
      comments: 0,
      created: kNow,
      updated: kNow,
      body: '',
    );
    all.add(i);
    _sorted = _sort(all);
    // A new issue must be visible: drop a search or filter that would hide it.
    final hidden = query.trim().isNotEmpty || !_matchesNav(i);
    if (hidden) {
      query = '';
      nav = Nav.inbox;
      tag = null;
      selectedId = openedId = id;
      tab = 1;
      tabDirection = 1;
      _replaceView();
      return;
    }
    _refilter();
    selectedId = openedId = id;
    tab = 1;
    tabDirection = 1;
    animator?.animateInsert(_index[id] ?? 0);
    notifyListeners();
  }

  // --- settings ------------------------------------------------------------

  void setThemeMode(ThemeMode m) {
    themeMode = m;
    notifyListeners();
  }

  void toggleTheme(Brightness current) {
    themeMode = current == Brightness.dark ? ThemeMode.light : ThemeMode.dark;
    notifyListeners();
  }

  void setLocale(Locale l) {
    locale = l;
    notifyListeners();
  }

  void setReduceMotion(bool v) {
    reduceMotionSetting = v;
    notifyListeners();
  }

  // --- insights ------------------------------------------------------------

  Insights? _insights;

  Insights get insights => _insights ??= _computeInsights();

  Insights _computeInsights() {
    // ISO weeks start on Monday; the last bucket is the week holding NOW.
    final monday = DateTime.utc(kNow.year, kNow.month, kNow.day).subtract(Duration(days: kNow.weekday - 1));
    final starts = [for (var w = 11; w >= 0; w--) monday.subtract(Duration(days: 7 * w))];
    final counts = List.filled(12, 0);
    var open = 0, closed = 0;
    final pr = List.filled(4, 0);
    for (final i in view) {
      final days = monday.difference(DateTime.utc(i.created.year, i.created.month, i.created.day)).inDays;
      final weeksBack = days <= 0 ? 0 : (days + 6) ~/ 7;
      if (weeksBack < 12) counts[11 - weeksBack]++;
      if (i.open) {
        open++;
      } else {
        closed++;
      }
      pr[i.priority]++;
    }
    return Insights(counts, starts, open, closed, pr);
  }

  @override
  void dispose() {
    _debounce?.cancel();
    super.dispose();
  }
}

class StoreScope extends InheritedNotifier<InboxStore> {
  const StoreScope({super.key, required InboxStore store, required super.child}) : super(notifier: store);

  static InboxStore of(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<StoreScope>()!.notifier!;

  /// For widgets that only call methods, not rebuild on change.
  static InboxStore read(BuildContext context) =>
      (context.getElementForInheritedWidgetOfExactType<StoreScope>()!.widget as StoreScope).notifier!;
}
