import 'package:material_ui/material_ui.dart';

import 'l10n/app_localizations.dart';
import 'store.dart';

/// A modal dialog through the Navigator: it dims the window, blocks input
/// behind it, closes on Escape, and Flutter restores focus to the button.
Future<void> showSettings(BuildContext context) {
  final store = StoreScope.read(context);
  final reduce = store.reduceMotion(context);
  return showGeneralDialog<void>(
    context: context,
    barrierDismissible: true,
    barrierLabel: AppLocalizations.of(context).close,
    barrierColor: Colors.black54,
    transitionDuration: const Duration(milliseconds: 150),
    pageBuilder: (context, _, _) => const SettingsDialog(),
    transitionBuilder: (context, animation, _, child) {
      final fade = FadeTransition(opacity: animation, child: child);
      if (reduce) return fade;
      return ScaleTransition(scale: Tween<double>(begin: 0.96, end: 1).animate(animation), child: fade);
    },
  );
}

class SettingsDialog extends StatelessWidget {
  const SettingsDialog({super.key});

  @override
  Widget build(BuildContext context) {
    final store = StoreScope.of(context);
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);

    Widget label(String s, double top) => Positioned(
          left: 24,
          top: top,
          height: 20,
          child: Text(s, style: theme.textTheme.labelLarge),
        );

    Widget radio<T>(T value, String text, double left, double top, double width) => Positioned(
          left: left,
          top: top,
          width: width,
          height: 48,
          child: Row(children: [Radio<T>(value: value), Flexible(child: Text(text))]),
        );

    return Dialog(
      child: SizedBox(
        width: 480,
        height: 360,
        child: Stack(
          children: [
            Positioned(left: 24, top: 16, height: 32, child: Text(l.settings, style: theme.textTheme.titleLarge)),
            label(l.language, 52),
            // The radio circles sit at x = 460 and 560 of the window (§2).
            RadioGroup<String>(
              groupValue: store.locale.languageCode,
              onChanged: (v) => store.setLocale(Locale(v!)),
              child: Stack(children: [
                radio('en', 'English', 36, 72, 100),
                radio('ja', '日本語', 136, 72, 110),
              ]),
            ),
            label(l.theme, 124),
            RadioGroup<ThemeMode>(
              groupValue: store.themeMode,
              onChanged: (v) => store.setThemeMode(v!),
              child: Stack(children: [
                radio(ThemeMode.light, l.light, 36, 144, 110),
                radio(ThemeMode.dark, l.dark, 156, 144, 110),
                radio(ThemeMode.system, l.system, 276, 144, 130),
              ]),
            ),
            Positioned(
              left: 46,
              top: 216,
              width: 380,
              height: 48,
              child: Row(children: [
                Checkbox(
                  value: store.reduceMotion(context),
                  onChanged: (v) => store.setReduceMotion(v!),
                ),
                Flexible(child: Text(l.reduce)),
              ]),
            ),
            Positioned(
              left: 380,
              top: 308,
              width: 80,
              height: 40,
              child: FilledButton(onPressed: () => Navigator.of(context).pop(), child: Text(l.close)),
            ),
          ],
        ),
      ),
    );
  }
}
