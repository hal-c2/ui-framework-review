// Mail (SPEC.md), in Flutter: the store loads, then the window shows the Inbox.
import 'package:flutter/semantics.dart';
import 'package:intl/date_symbol_data_local.dart';
import 'package:material_ui/material_ui.dart';

import 'app/model.dart';
import 'app/platform.dart' as platform;
import 'app/shell.dart';
import 'app/theme.dart';
import 'l10n/strings.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // The web build's accessibility tree is off until a screen reader asks; §8 wants it there.
  if (platform.isWeb) SemanticsBinding.instance.ensureSemantics();
  final model = AppModel();
  runApp(MailApp(model: model));
  await Future.wait([initializeDateFormatting(), platform.loadFonts()]);
  await model.load();
}

class MailApp extends StatelessWidget {
  const MailApp({super.key, required this.model});
  final AppModel model;

  @override
  Widget build(BuildContext context) => Model(
    model: model,
    child: ListenableBuilder(
      listenable: model,
      builder: (context, _) => MaterialApp(
        debugShowCheckedModeBanner: false,
        onGenerateTitle: (context) => Strings.of(context).appTitle,
        theme: themeFor(Brightness.light),
        darkTheme: themeFor(Brightness.dark),
        themeMode: model.themeMode,
        themeAnimationDuration: const Duration(milliseconds: 150),
        locale: model.locale,
        supportedLocales: Strings.supportedLocales,
        localizationsDelegates: const [Strings.delegate, ...GlobalMaterialLocalizations.delegates],
        home: model.store == null ? const _Loading() : const Shell(),
      ),
    ),
  );
}

class _Loading extends StatelessWidget {
  const _Loading();

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return Scaffold(
      backgroundColor: p.background,
      body: Center(child: Text(Strings.of(context).loading, style: textStyle(color: p.muted))),
    );
  }
}
