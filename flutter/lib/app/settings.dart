// The settings dialog (SPEC §6): 480 × 360, centred, modal; Language, Theme, Reduce motion, Close.
// Coordinates are the dialog's own (its origin is (400, 220)).
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/strings.dart';
import 'attachments.dart' show scaleFade;
import 'model.dart';
import 'theme.dart';

/// Opens the dialog; focus goes back to [returnTo] once it closes.
Future<void> showSettings(BuildContext context, FocusNode returnTo) async {
  final model = Model.read(context);
  final reduced = model.reduceMotionOf(context);
  await showGeneralDialog(
    context: context,
    barrierDismissible: false,
    barrierLabel: Strings.of(context).settings,
    barrierColor: Colors.black45,
    transitionDuration: const Duration(milliseconds: 150),
    transitionBuilder: (context, animation, _, child) => scaleFade(animation, reduced, child),
    pageBuilder: (context, _, _) => const _Settings(),
  );
  returnTo.requestFocus();
}

class _Settings extends StatelessWidget {
  const _Settings();

  @override
  Widget build(BuildContext context) {
    final model = Model.of(context);
    final s = Strings.of(context);
    final p = Palette.of(context);
    final reduce = model.reduceMotionOf(context);
    final heading = textStyle(size: 13, weight: FontWeight.w600, color: p.muted);
    Widget choice<T>(double left, double top, T value, T group, String label, ValueChanged<T> onChanged, {bool autofocus = false}) =>
        Positioned(
          left: left,
          top: top - 20,
          width: 96,
          height: 40,
          child: _Choice(
            label: label,
            selected: value == group,
            autofocus: autofocus,
            onTap: () => onChanged(value),
          ),
        );
    return Center(
      child: CallbackShortcuts(
        bindings: {const SingleActivator(LogicalKeyboardKey.escape): () => Navigator.of(context).pop()},
        child: FocusScope(
          autofocus: true,
          child: Semantics(
            scopesRoute: true,
            namesRoute: true,
            explicitChildNodes: true,
            label: s.settings,
            child: Material(
              color: p.background,
              elevation: 8,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10), side: BorderSide(color: p.border)),
              child: SizedBox(
                width: 480,
                height: 360,
                child: Stack(
                  children: [
                    Positioned(left: 24, top: 18, child: Text(s.settings, style: textStyle(size: 18, weight: FontWeight.w600, color: p.text))),
                    Positioned(left: 24, top: 56, child: Text(s.language, style: heading)),
                    Semantics(
                      container: true,
                      label: s.language,
                      child: Stack(
                        children: [
                          choice(12, 96, const Locale('en'), model.locale, 'English', model.setLocale, autofocus: model.locale.languageCode == 'en'),
                          choice(112, 96, const Locale('ja'), model.locale, '日本語', model.setLocale, autofocus: model.locale.languageCode == 'ja'),
                        ],
                      ),
                    ),
                    Positioned(left: 24, top: 128, child: Text(s.theme, style: heading)),
                    Semantics(
                      container: true,
                      label: s.theme,
                      child: Stack(
                        children: [
                          choice(12, 168, ThemeMode.light, model.themeMode, s.light, model.setTheme),
                          choice(112, 168, ThemeMode.dark, model.themeMode, s.dark, model.setTheme),
                          choice(212, 168, ThemeMode.system, model.themeMode, s.system, model.setTheme),
                        ],
                      ),
                    ),
                    Positioned(
                      left: 12,
                      top: 220,
                      height: 40,
                      width: 240,
                      child: Semantics(
                        checked: reduce,
                        label: s.reduce,
                        excludeSemantics: true,
                        onTap: () => model.reduceMotion = !reduce,
                        child: InkWell(
                          borderRadius: BorderRadius.circular(6),
                          onTap: () => model.reduceMotion = !reduce,
                          child: Row(
                            children: [
                              Checkbox(value: reduce, onChanged: (v) => model.reduceMotion = v ?? false),
                              Flexible(child: Text(s.reduce, maxLines: 1, overflow: TextOverflow.ellipsis, style: textStyle(color: p.text))),
                            ],
                          ),
                        ),
                      ),
                    ),
                    Positioned(
                      left: 372,
                      top: 308,
                      width: 96,
                      height: 40,
                      child: FilledButton(
                        onPressed: () => Navigator.of(context).pop(),
                        style: FilledButton.styleFrom(padding: EdgeInsets.zero, backgroundColor: p.accent, foregroundColor: p.onAccent),
                        child: Text(s.close, style: textStyle(size: 13, weight: FontWeight.w600)),
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// A radio choice: the dot and its label, one target.
class _Choice extends StatelessWidget {
  const _Choice({required this.label, required this.selected, required this.onTap, this.autofocus = false});
  final String label;
  final bool selected, autofocus;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return Semantics(
      inMutuallyExclusiveGroup: true,
      checked: selected,
      label: label,
      excludeSemantics: true,
      onTap: onTap,
      child: InkWell(
        autofocus: autofocus,
        borderRadius: BorderRadius.circular(6),
        onTap: onTap,
        child: Row(
          children: [
            const SizedBox(width: 8),
            Icon(selected ? Icons.radio_button_checked : Icons.radio_button_unchecked, size: 20, color: selected ? p.accent : p.muted),
            const SizedBox(width: 6),
            Flexible(child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis, style: textStyle(color: p.text))),
          ],
        ),
      ),
    );
  }
}
