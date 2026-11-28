import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:inbox/main.dart';
import 'package:inbox/model.dart';
import 'package:inbox/store.dart';
import 'package:material_ui/material_ui.dart';

InboxStore makeStore() {
  final dir = Directory('data').absolute.path;
  final list = jsonDecode(File('$dir/issues.json').readAsStringSync()) as List;
  return InboxStore(Fixture(dir, [for (final j in list) Issue.fromJson(j as Map<String, dynamic>)]));
}

void main() {
  testWidgets('search, edit validation, save moves record to top', (t) async {
    t.view.physicalSize = const Size(1280, 800);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final store = makeStore();
    await t.pumpWidget(InboxApp(store: store));
    await t.pumpAndSettle();
    expect(find.text('7,017 issues'), findsOneWidget);

    await t.tapAt(const Offset(460, 120)); // row 0
    await t.pumpAndSettle();
    expect(store.opened, isNotNull);

    await t.tap(find.byType(TextField).first);
    await t.enterText(find.byType(TextField).first, 'render crash');
    await t.pumpAndSettle();
    expect(store.view.length, 133); // fixture's count, see NOTES.md

    await t.tapAt(const Offset(940, 78)); // Edit tab
    await t.pumpAndSettle();
    await t.enterText(find.widgetWithText(TextFormField, 'Title'), '');
    await t.pumpAndSettle();
    expect(find.text('Title is required'), findsOneWidget);
    expect(t.widget<FilledButton>(find.widgetWithText(FilledButton, 'Save')).onPressed, isNull);

    await t.enterText(find.widgetWithText(TextFormField, 'Title'), 'Renderer crashes when the window is resized');
    await t.pumpAndSettle();
    expect(find.text('Title is required'), findsNothing);
    await t.tap(find.widgetWithText(FilledButton, 'Save'));
    await t.pumpAndSettle();
    expect(store.tab, 0);
    expect(store.view.first.title, 'Renderer crashes when the window is resized');
  });

  testWidgets('settings: Japanese, close issue animates removal', (t) async {
    t.view.physicalSize = const Size(1280, 800);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final store = makeStore();
    await t.pumpWidget(InboxApp(store: store));
    await t.pumpAndSettle();
    await t.tapAt(const Offset(460, 120));
    await t.pumpAndSettle();
    final n = store.view.length;
    await t.tap(find.widgetWithText(FilledButton, 'Close issue')); // Close issue
    await t.pump(const Duration(milliseconds: 100));
    await t.pumpAndSettle();
    expect(store.view.length, n - 1);

    await t.tapAt(const Offset(110, 764)); // settings
    await t.pumpAndSettle();
    await t.tapAt(const Offset(560, 316)); // 日本語
    await t.pumpAndSettle();
    expect(store.locale.languageCode, 'ja');
    expect(find.textContaining('件'), findsWidgets);
    await t.tapAt(const Offset(820, 548)); // close
    await t.pumpAndSettle();
    expect(find.text('設定'), findsOneWidget);
  });
}
