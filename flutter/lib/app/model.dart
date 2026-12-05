// The app's state, one ChangeNotifier the widgets listen to: the open folder, the query and its rows,
// the selection, the open conversation, the composer and the settings (SPEC §3–§6).
import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../mail/draft.dart';
import '../mail/parse.dart';
import '../mail/store.dart';
import '../mail/text.dart';
import 'platform.dart' as platform;

enum Pane { message, composer }

class AppModel extends ChangeNotifier {
  Store? store;
  String folder = 'Inbox';
  String query = '';
  List<Conversation> rows = const [];

  /// The selected conversation (the selection follows it, not its index).
  String? selected;

  /// The open conversation, shown in the pane.
  Conversation? open;
  Pane pane = Pane.message;
  bool plain = false;

  /// Messages whose remote images the reader loaded, and the images' data (web) or URLs (desktop).
  final loaded = <Mail>{};
  final remote = <String, String>{};

  /// Earlier messages of the open conversation the reader expanded.
  final expanded = <Mail>{};

  /// The conversation leaving the list (Archive), until its animation ends.
  String? leaving;

  Locale locale = const Locale('en');
  ThemeMode themeMode = ThemeMode.light;
  bool? _reduceMotion;
  bool reduceMotionOf(BuildContext context) => _reduceMotion ?? MediaQuery.disableAnimationsOf(context);
  set reduceMotion(bool value) {
    _reduceMotion = value;
    notifyListeners();
  }

  final _content = Expando<Content>();
  StreamSubscription<void>? _attachments, _bodies;

  /// Reads the store, shows its list, then reads the bodies for search: with the platform's [open] and
  /// [index] unless a test gives its own.
  Future<void> load({
    Future<Store> Function() open = platform.loadStore,
    Future<void> Function(Store) index = platform.indexStore,
  }) async {
    store = await open();
    // A row's paperclip shows once the bodies read after the first frame find its attachment.
    _attachments = store!.attachmentsFound.listen((_) => notifyListeners());
    // Natively a snippet whose body is not read yet is empty until the body comes.
    _bodies = store!.bodiesRead.listen((_) => notifyListeners());
    _refresh();
    // The list is up before the bodies are read for search; a query typed meanwhile answers once they are.
    await WidgetsBinding.instance.endOfFrame;
    await index(store!);
    _refresh();
  }

  bool get searching => words(query).isNotEmpty;

  void _refresh() {
    final s = store;
    if (s == null || (searching && !s.indexed)) return;
    rows = searching ? s.search(folder, query) : s.conversations(folder);
    notifyListeners();
  }

  int indexOf(String? id) => id == null ? -1 : rows.indexWhere((r) => r.id == id);

  void openFolder(String f) {
    if (f == folder) return;
    folder = f;
    _refresh();
  }

  void search(String q) {
    if (q == query) return;
    query = q;
    _refresh();
  }

  /// Moves the selection to row [index] without opening it.
  void select(int index) {
    if (rows.isEmpty) return;
    selected = rows[index.clamp(0, rows.length - 1)].id;
    notifyListeners();
  }

  /// Opens a row: its messages are read, the newest is expanded and the composer closes.
  void openRow(int index) {
    if (index < 0 || index >= rows.length) return;
    final row = rows[index];
    selected = row.id;
    open = row;
    pane = Pane.message;
    plain = false;
    expanded.clear();
    for (final m in row.here) {
      m.flags.add('seen');
    }
    notifyListeners();
  }

  /// Every message of a conversation, oldest first.
  List<Mail> thread(Conversation row) => store!.thread(row.id);

  Content content(Mail m) => _content[m] ??= Content.parse(platform.messageBytes(m.source));

  void toggleExpanded(Mail m) {
    if (!expanded.remove(m)) expanded.add(m);
    notifyListeners();
  }

  void togglePlain(bool value) {
    plain = value;
    notifyListeners();
  }

  Future<void> loadImages(Mail m, Iterable<String> urls) async {
    for (final u in urls) {
      if (remote.containsKey(u)) continue;
      final to = await platform.remoteImage(u);
      if (to != null) remote[u] = to;
    }
    loaded.add(m);
    notifyListeners();
  }

  Conversation? _row(String? id) => id == null ? null : rows.where((r) => r.id == id).firstOrNull;

  void toggleStar([String? id]) {
    final row = _row(id ?? selected);
    if (row == null) return;
    final on = !row.starred;
    for (final m in row.here) {
      on ? m.flags.add('flagged') : m.flags.remove('flagged');
    }
    notifyListeners();
  }

  void toggleUnread([String? id]) {
    final row = _row(id ?? selected);
    if (row == null) return;
    final unread = !row.unread;
    for (final m in row.here) {
      unread ? m.flags.remove('seen') : m.flags.add('seen');
    }
    notifyListeners();
  }

  /// Archive starts the row's leaving animation and moves the selection to the next row; [finishArchive]
  /// moves the messages once the row is gone.
  void archive([String? id]) {
    final row = _row(id ?? selected);
    if (row == null || leaving != null) return;
    if (!row.here.any((m) => m.folder == 'Inbox')) return;
    final i = indexOf(row.id);
    leaving = row.id;
    final next = i + 1 < rows.length ? i + 1 : i - 1;
    if (next >= 0 && next != i) {
      openRow(next);
    } else {
      selected = null;
      open = null;
    }
    notifyListeners();
  }

  void finishArchive() {
    final id = leaving;
    if (id == null) return;
    for (final m in store!.thread(id)) {
      if (m.folder == 'Inbox') m.folder = 'Archive';
    }
    leaving = null;
    if (open?.id == id) open = null;
    _refresh();
    if (open != null) open = _row(open!.id) ?? open;
  }

  void reply() {
    if (open == null) return;
    pane = Pane.composer;
    notifyListeners();
  }

  void closeComposer() {
    pane = Pane.message;
    notifyListeners();
  }

  /// Writes the draft and adds it to Drafts.
  Future<void> saveDraft({
    required Mail original,
    required String to,
    required String cc,
    required String subject,
    required String body,
  }) async {
    final s = store!;
    final eml = renderDraft(original: content(original).message, to: to, cc: cc, subject: subject, body: body);
    var next = 1;
    for (final m in s.mails) {
      if (m.file.startsWith('Drafts/')) {
        final n = int.tryParse(m.file.substring(7, 12)) ?? 0;
        if (n >= next) next = n + 1;
      }
    }
    final (file, source) = await platform.saveDraft(eml, next);
    final bytes = platform.messageBytes(source);
    s.add('Drafts', file, source, parseHead(bytes), const ['seen'], body: parseBody(bytes));
    pane = Pane.message;
    _refresh();
  }

  int unread(String f) => store?.unread(f) ?? 0;
  int count(String f) => store?.count(f) ?? 0;

  void setLocale(Locale l) {
    locale = l;
    notifyListeners();
  }

  void setTheme(ThemeMode mode) {
    themeMode = mode;
    notifyListeners();
  }

  void toggleTheme(Brightness current) => setTheme(current == Brightness.dark ? ThemeMode.light : ThemeMode.dark);

  @override
  void dispose() {
    _attachments?.cancel();
    _bodies?.cancel();
    super.dispose();
  }
}

/// The model to every widget below the app.
class Model extends InheritedNotifier<AppModel> {
  const Model({super.key, required AppModel model, required super.child}) : super(notifier: model);

  static AppModel of(BuildContext context) => context.dependOnInheritedWidgetOfExactType<Model>()!.notifier!;
  static AppModel read(BuildContext context) => context.getInheritedWidgetOfExactType<Model>()!.notifier!;
}
