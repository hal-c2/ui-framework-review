// The reply composer (SPEC §5): To, Cc, Subject and the quoted body, checked as you type; each error
// is the field's own error text, so assistive technology reads it with the field.
import 'package:material_ui/material_ui.dart';

import '../l10n/strings.dart';
import '../mail/draft.dart';
import '../mail/store.dart';
import 'format.dart';
import 'message.dart' show paneTop;
import 'model.dart';
import 'theme.dart';

class Composer extends StatefulWidget {
  const Composer({super.key, required this.original});
  final Mail original;

  @override
  State<Composer> createState() => _ComposerState();
}

class _ComposerState extends State<Composer> {
  late final TextEditingController _to, _cc, _subject, _body;
  bool _saving = false;

  @override
  void initState() {
    super.initState();
    final m = widget.original;
    final model = Model.read(context);
    final s = lookupStrings(model.locale);
    final name = m.sender;
    final from = m.head.senderName.isEmpty ? m.head.senderAddr : '${m.head.senderName} <${m.head.senderAddr}>';
    _to = TextEditingController(text: from);
    _cc = TextEditingController();
    _subject = TextEditingController(text: replySubject(m.head.subject));
    final text = model.content(m).text;
    _body = TextEditingController(text: replyBody(s.wrote(longDate(m.date, model.locale.languageCode), name), text));
    for (final c in [_to, _cc, _subject, _body]) {
      c.addListener(_changed);
    }
  }

  void _changed() => setState(() {});

  @override
  void dispose() {
    for (final c in [_to, _cc, _subject, _body]) {
      c.dispose();
    }
    super.dispose();
  }

  String? _address(Strings s, FieldError? e) => switch (e) {
    null => null,
    Required() => s.errToRequired,
    NotAnAddress(:final entry) => s.errToInvalid(entry),
    TooLong() => null,
  };

  Future<void> _save() async {
    setState(() => _saving = true);
    await Model.read(context)
        .saveDraft(original: widget.original, to: _to.text, cc: _cc.text, subject: _subject.text, body: _body.text);
  }

  @override
  Widget build(BuildContext context) {
    final s = Strings.of(context);
    final p = Palette.of(context);
    final model = Model.of(context);
    final toError = _address(s, checkAddresses(_to.text, required: true));
    final ccError = _address(s, checkAddresses(_cc.text, required: false));
    final subjectError = checkLength(_subject.text, 200) != null ? s.errSubjectLong : null;
    final bodyError = checkLength(_body.text, 100000) != null ? s.errBodyLong : null;
    final ok = toError == null && ccError == null && subjectError == null && bodyError == null && !_saving;

    InputDecoration decoration(String label, String? error) => InputDecoration(
      isDense: true,
      prefixIcon: SizedBox(
        width: 72,
        child: Padding(
          padding: const EdgeInsets.only(left: 12),
          child: Align(
            alignment: Alignment.centerLeft,
            child: Text(label, style: textStyle(size: 13, color: p.muted)),
          ),
        ),
      ),
      prefixIconConstraints: const BoxConstraints(minWidth: 72, minHeight: 36),
      // The field is 36 px; its error, when there is one, is a line under it, above the next field.
      contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 9),
      errorText: error,
      errorStyle: textStyle(size: 12, color: p.error, height: 1.2),
      errorMaxLines: 1,
      border: OutlineInputBorder(
        borderRadius: BorderRadius.circular(6),
        borderSide: BorderSide(color: p.border),
      ),
      enabledBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(6),
        borderSide: BorderSide(color: p.border),
      ),
      focusedBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(6),
        borderSide: BorderSide(color: p.accent, width: 1.5),
      ),
    );
    final field = textStyle(size: 14, color: p.text, height: 1.3);
    Widget line(double top, String label, TextEditingController c, String? error) => Positioned(
      left: 20,
      right: 20,
      top: top,
      child: TextField(
        controller: c,
        style: field,
        maxLines: 1,
        decoration: decoration(label, error),
        onSubmitted: (_) {},
      ),
    );

    return FocusTraversalGroup(
      child: Stack(
        children: [
          // DECISION: Cc sits in the toolbar's band (y 60–96), which the composer hides; §2 pins To,
          // Subject and the body and leaves Cc unplaced.
          line(60 - paneTop, s.composeCc, _cc, ccError),
          line(112 - paneTop, s.composeTo, _to, toError),
          line(176 - paneTop, s.composeSubject, _subject, subjectError),
          Positioned(
            left: 20,
            right: 20,
            top: 228 - paneTop,
            bottom: 800 - 736,
            child: TextField(
              controller: _body,
              style: textStyle(size: 14, color: p.text, height: 1.45),
              expands: true,
              maxLines: null,
              keyboardType: TextInputType.multiline,
              textAlignVertical: TextAlignVertical.top,
              decoration: InputDecoration(
                labelText: s.composeBody,
                floatingLabelBehavior: FloatingLabelBehavior.never,
                labelStyle: const TextStyle(color: Colors.transparent),
                errorText: bodyError,
                errorStyle: textStyle(size: 12, color: p.error, height: 1.2),
                contentPadding: const EdgeInsets.all(12),
                border: OutlineInputBorder(
                  borderRadius: BorderRadius.circular(6),
                  borderSide: BorderSide(color: p.border),
                ),
                enabledBorder: OutlineInputBorder(
                  borderRadius: BorderRadius.circular(6),
                  borderSide: BorderSide(color: p.border),
                ),
                focusedBorder: OutlineInputBorder(
                  borderRadius: BorderRadius.circular(6),
                  borderSide: BorderSide(color: p.accent, width: 1.5),
                ),
              ),
            ),
          ),
          Positioned(
            right: 152,
            bottom: 12,
            width: 80,
            height: 40,
            child: OutlinedButton(
              onPressed: model.closeComposer,
              style: OutlinedButton.styleFrom(
                padding: EdgeInsets.zero,
                side: BorderSide(color: p.border),
              ),
              child: Text(s.discard, maxLines: 1, style: textStyle(size: 13, color: p.text)),
            ),
          ),
          Positioned(
            right: 20,
            bottom: 12,
            width: 128,
            height: 40,
            child: FilledButton(
              onPressed: ok ? _save : null,
              style: FilledButton.styleFrom(
                padding: EdgeInsets.zero,
                backgroundColor: p.accent,
                foregroundColor: p.onAccent,
                disabledBackgroundColor: p.border,
                disabledForegroundColor: p.muted,
              ),
              child: Text(s.saveDraft, maxLines: 1, style: textStyle(size: 13, weight: FontWeight.w600)),
            ),
          ),
        ],
      ),
    );
  }
}
