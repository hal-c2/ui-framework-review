import 'dart:io';
import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import 'l10n/app_localizations.dart';
import 'list_pane.dart';
import 'model.dart';
import 'store.dart';

class DetailPane extends StatefulWidget {
  const DetailPane({super.key});
  @override
  State<DetailPane> createState() => _DetailPaneState();
}

class _DetailPaneState extends State<DetailPane> with SingleTickerProviderStateMixin {
  late final TabController _tabs;
  InboxStore? _store;

  @override
  void initState() {
    super.initState();
    _tabs = TabController(length: 3, vsync: this, animationDuration: const Duration(milliseconds: 180));
    _tabs.addListener(() {
      if (_store != null && _tabs.index != _store!.tab) _store!.setTab(_tabs.index);
    });
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _store = StoreScope.read(context);
  }

  @override
  void dispose() {
    _tabs.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final store = StoreScope.of(context);
    final l = AppLocalizations.of(context);
    final scheme = Theme.of(context).colorScheme;
    if (_tabs.index != store.tab && !_tabs.indexIsChanging) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted && _tabs.index != store.tab) _tabs.animateTo(store.tab);
      });
    }
    final issue = store.opened;
    final reduce = store.reduceMotion(context);
    final panelKey = ValueKey('tab${store.tab}');

    return Column(
      children: [
        SizedBox(
          height: 44,
          child: Align(
            alignment: Alignment.centerLeft,
            child: SizedBox(
              width: 480,
              child: TabBar(
                controller: _tabs,
                tabs: [
                  Tab(height: 44, text: l.tabConversation),
                  Tab(height: 44, text: l.tabEdit),
                  Tab(height: 44, text: l.tabInsights),
                ],
              ),
            ),
          ),
        ),
        Divider(height: 1, color: scheme.outlineVariant),
        Expanded(
          child: AnimatedSwitcher(
            duration: const Duration(milliseconds: 180),
            transitionBuilder: (child, animation) {
              final fade = FadeTransition(opacity: animation, child: child);
              if (reduce || child.key != panelKey) return fade;
              return AnimatedBuilder(
                animation: animation,
                builder: (_, c) => Transform.translate(
                  offset: Offset(24.0 * store.tabDirection * (1 - animation.value), 0),
                  child: c,
                ),
                child: fade,
              );
            },
            child: KeyedSubtree(
              key: panelKey,
              child: issue == null
                  ? Center(child: Text(l.select))
                  : switch (store.tab) {
                      0 => ConversationPane(issue: issue),
                      1 => EditPane(key: ValueKey('edit${issue.id}'), issue: issue),
                      _ => const InsightsPane(),
                    },
            ),
          ),
        ),
      ],
    );
  }
}

class ConversationPane extends StatelessWidget {
  const ConversationPane({super.key, required this.issue});
  final Issue issue;

  @override
  Widget build(BuildContext context) {
    final store = StoreScope.of(context);
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    final scheme = theme.colorScheme;
    final date = DateFormat.yMMMd(l.localeName).format(issue.created);
    // Selecting another record fades the content in (120 ms).
    return AnimatedSwitcher(
      duration: const Duration(milliseconds: 120),
      child: Stack(
        key: ValueKey(issue.id),
        children: [
          SingleChildScrollView(
            padding: const EdgeInsets.fromLTRB(20, 16, 20, 24),
            child: SelectionArea(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Padding(
                    padding: const EdgeInsets.only(right: 150),
                    child: Text(
                      issue.title,
                      style: theme.textTheme.titleLarge?.copyWith(fontSize: 20, fontWeight: FontWeight.w600),
                    ),
                  ),
                  const SizedBox(height: 16),
                  Row(
                    children: [
                      ClipOval(
                        child: Image.file(
                          File('${store.fixture.dir}/${issue.avatar}'),
                          width: 48,
                          height: 48,
                          cacheWidth: 96,
                        ),
                      ),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(issue.author, style: theme.textTheme.titleSmall),
                            Text(
                              '$date · ${relativeTime(l, issue.created)}',
                              style: theme.textTheme.bodySmall?.copyWith(color: scheme.onSurfaceVariant),
                            ),
                          ],
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 12),
                  Wrap(
                    spacing: 8,
                    runSpacing: 6,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: [
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 2),
                        decoration: BoxDecoration(
                          color: issue.open ? scheme.primaryContainer : scheme.surfaceContainerHighest,
                          borderRadius: BorderRadius.circular(12),
                        ),
                        child: Text(
                          issue.open ? l.statusOpen : l.statusClosed,
                          style: theme.textTheme.labelMedium?.copyWith(
                            color: issue.open ? scheme.onPrimaryContainer : scheme.onSurface,
                          ),
                        ),
                      ),
                      Text(
                        '${l.assignedTo}: ${issue.assignee.isEmpty ? l.nobody : issue.assignee}',
                        style: theme.textTheme.bodySmall,
                      ),
                      for (final t in issue.tags) TagChip(t),
                    ],
                  ),
                  const SizedBox(height: 16),
                  ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 680),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        for (final p in issue.body.split('\n\n'))
                          Padding(
                            padding: const EdgeInsets.only(bottom: 12),
                            child: Text(p, style: theme.textTheme.bodyMedium?.copyWith(height: 1.4)),
                          ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
          Positioned(
            top: 12,
            right: 24,
            height: 40,
            child: FilledButton.tonal(
              onPressed: store.toggleClosed,
              child: Text(issue.open ? l.actionClose : l.actionReopen),
            ),
          ),
        ],
      ),
    );
  }
}

// --- Edit ----------------------------------------------------------------

class EditPane extends StatefulWidget {
  const EditPane({super.key, required this.issue});
  final Issue issue;
  @override
  State<EditPane> createState() => _EditPaneState();
}

class _EditPaneState extends State<EditPane> {
  late final TextEditingController _title = TextEditingController(text: widget.issue.title);
  late final TextEditingController _tags = TextEditingController(text: widget.issue.tags.join(' '));
  late final TextEditingController _body = TextEditingController(text: widget.issue.body);
  late int _priority = widget.issue.priority;
  late String _assignee = widget.issue.assignee;
  final _formKey = GlobalKey<FormState>();
  static final _tagRe = RegExp(r'^[a-z0-9-]+$');

  @override
  void initState() {
    super.initState();
    for (final c in [_title, _tags, _body]) {
      c.addListener(() => setState(() {}));
    }
  }

  @override
  void dispose() {
    _title.dispose();
    _tags.dispose();
    _body.dispose();
    super.dispose();
  }

  List<String> get _tagWords => _tags.text.split(RegExp(r'\s+')).where((w) => w.isNotEmpty).toList();

  String? _titleError(AppLocalizations l) {
    if (_title.text.trim().isEmpty) return l.errTitleRequired;
    if (_title.text.length > 120) return l.errTitleLong;
    return null;
  }

  String? _tagsError(AppLocalizations l) {
    final w = _tagWords;
    if (w.any((t) => !_tagRe.hasMatch(t))) return l.errTags;
    if (w.length > 6) return l.errTagsMany;
    return null;
  }

  String? _bodyError(AppLocalizations l) => _body.text.length > 10000 ? l.errBodyLong : null;

  @override
  Widget build(BuildContext context) {
    final store = StoreScope.read(context);
    final l = AppLocalizations.of(context);
    final tErr = _titleError(l), gErr = _tagsError(l), bErr = _bodyError(l);
    final valid = tErr == null && gErr == null && bErr == null;
    final len = _title.text.length;

    InputDecoration deco(String label, {String? counter}) => InputDecoration(
          labelText: label,
          isDense: true,
          counterText: counter,
          border: const OutlineInputBorder(),
          contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
        );

    // The pinned geometry of SPEC §2 is kept with a Stack of Positioned
    // fields; the pane starts at y = 100, so a field at y 140 sits at top 40.
    return Form(
      key: _formKey,
      autovalidateMode: AutovalidateMode.always,
      child: Stack(
        children: [
          Positioned(
            left: 20,
            top: 40,
            width: 540,
            height: 80,
            child: TextFormField(
              controller: _title,
              style: const TextStyle(fontSize: 14),
              decoration: deco(l.fieldTitle, counter: len > 100 ? '$len/120' : ''),
              validator: (_) => _titleError(l),
            ),
          ),
          Positioned(
            left: 20,
            top: 130,
            width: 540,
            height: 60,
            child: TextFormField(
              controller: _tags,
              style: const TextStyle(fontSize: 14),
              decoration: deco(l.fieldTags),
              validator: (_) => _tagsError(l),
            ),
          ),
          Positioned(
            left: 20,
            top: 200,
            width: 540,
            height: 320,
            child: TextFormField(
              controller: _body,
              style: const TextStyle(fontSize: 14),
              maxLines: null,
              expands: true,
              textAlignVertical: TextAlignVertical.top,
              decoration: deco(l.fieldBody).copyWith(alignLabelWithHint: true),
              validator: (_) => _bodyError(l),
            ),
          ),
          Positioned(
            left: 20,
            top: 540,
            width: 150,
            height: 40,
            child: InputDecorator(
              decoration: deco(l.fieldPriority),
              child: DropdownButtonHideUnderline(
                child: DropdownButton<int>(
                  value: _priority,
                  isDense: true,
                  isExpanded: true,
                  style: TextStyle(fontSize: 14, color: Theme.of(context).colorScheme.onSurface),
                  items: [
                    for (var p = 0; p < 4; p++)
                      DropdownMenuItem(
                        value: p,
                        child: Text([l.priority0, l.priority1, l.priority2, l.priority3][p]),
                      ),
                  ],
                  onChanged: (v) => setState(() => _priority = v!),
                ),
              ),
            ),
          ),
          Positioned(
            left: 180,
            top: 540,
            width: 150,
            height: 40,
            child: InputDecorator(
              decoration: deco(l.fieldAssignee),
              child: DropdownButtonHideUnderline(
                child: DropdownButton<String>(
                  value: _assignee,
                  isDense: true,
                  isExpanded: true,
                  style: TextStyle(fontSize: 14, color: Theme.of(context).colorScheme.onSurface),
                  items: [
                    DropdownMenuItem(value: '', child: Text(l.nobody)),
                    for (final p in store.people) DropdownMenuItem(value: p, child: Text(p, overflow: TextOverflow.ellipsis)),
                  ],
                  onChanged: (v) => setState(() => _assignee = v!),
                ),
              ),
            ),
          ),
          Positioned(
            left: 345,
            top: 540,
            width: 90,
            height: 40,
            child: OutlinedButton(
              onPressed: () => store.setTab(0),
              child: Text(l.cancel),
            ),
          ),
          Positioned(
            left: 450,
            top: 540,
            width: 92,
            height: 40,
            child: FilledButton(
              onPressed: valid
                  ? () => store.save(
                        widget.issue,
                        title: _title.text.trim(),
                        tags: _tagWords,
                        priority: _priority,
                        assignee: _assignee,
                        body: _body.text,
                      )
                  : null,
              child: Text(l.save),
            ),
          ),
        ],
      ),
    );
  }
}

// --- Insights --------------------------------------------------------------

class InsightsPane extends StatelessWidget {
  const InsightsPane({super.key});

  @override
  Widget build(BuildContext context) {
    final store = StoreScope.of(context);
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    final scheme = theme.colorScheme;
    final ins = store.insights;
    final nf = NumberFormat.decimalPattern(l.localeName);
    final fmt = DateFormat.Md(l.localeName);
    final labels = [for (final d in ins.weekStarts) fmt.format(d)];
    final names = [l.priority0, l.priority1, l.priority2, l.priority3];

    return Padding(
      padding: const EdgeInsets.all(20),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(l.chartTitle, style: theme.textTheme.titleMedium),
          const SizedBox(height: 8),
          SizedBox(
            height: 300,
            child: Semantics(
              label: '${l.chartTitle}: ${[
                for (var i = 0; i < 12; i++) '${labels[i]} ${ins.weeks[i]}'
              ].join(', ')}',
              child: ExcludeSemantics(
                child: CustomPaint(
                  size: Size.infinite,
                  painter: BarChartPainter(
                    values: ins.weeks,
                    labels: labels,
                    bar: scheme.primary,
                    text: scheme.onSurface,
                    muted: scheme.onSurfaceVariant,
                    line: scheme.outline,
                    numbers: nf,
                  ),
                ),
              ),
            ),
          ),
          const SizedBox(height: 16),
          Text('${l.byStatus}: ${l.statusOpen} ${nf.format(ins.open)} · ${l.statusClosed} ${nf.format(ins.closed)}'),
          const SizedBox(height: 4),
          Text('${l.byPriority}: ${[
            for (var p = 0; p < 4; p++) '${names[p]} ${nf.format(ins.byPriority[p])}'
          ].join(' · ')}'),
        ],
      ),
    );
  }
}

/// The chart is drawn with `CustomPainter` (no charting package).
class BarChartPainter extends CustomPainter {
  BarChartPainter({
    required this.values,
    required this.labels,
    required this.bar,
    required this.text,
    required this.muted,
    required this.line,
    required this.numbers,
  });
  final List<int> values;
  final List<String> labels;
  final Color bar, text, muted, line;
  final NumberFormat numbers;

  static int niceMax(int m) {
    if (m <= 1) return 1;
    final mag = math.pow(10, (math.log(m) / math.ln10).floor()).toInt();
    for (final f in const [1, 2, 5, 10]) {
      if (f * mag >= m) return f * mag;
    }
    return 10 * mag;
  }

  void _text(Canvas c, String s, Offset centerTop, Color color, double size) {
    final tp = TextPainter(
      text: TextSpan(text: s, style: TextStyle(color: color, fontSize: size, fontFamilyFallback: const ['Noto Sans CJK JP'])),
      textDirection: ui.TextDirection.ltr,
    )..layout();
    tp.paint(c, centerTop - Offset(tp.width / 2, 0));
  }

  @override
  void paint(Canvas canvas, Size size) {
    const top = 24.0, bottom = 24.0;
    final maxV = niceMax(values.fold(0, math.max));
    final h = size.height - top - bottom;
    final slot = size.width / values.length;
    final base = size.height - bottom;
    canvas.drawLine(Offset(0, base), Offset(size.width, base), Paint()..color = line);
    for (var i = 0; i < values.length; i++) {
      final bh = h * values[i] / maxV;
      final x = i * slot + slot * 0.2;
      canvas.drawRRect(
        RRect.fromRectAndCorners(Rect.fromLTWH(x, base - bh, slot * 0.6, bh),
            topLeft: const Radius.circular(3), topRight: const Radius.circular(3)),
        Paint()..color = bar,
      );
      _text(canvas, numbers.format(values[i]), Offset(i * slot + slot / 2, base - bh - 16), text, 12);
      _text(canvas, labels[i], Offset(i * slot + slot / 2, base + 6), muted, 11);
    }
  }

  @override
  bool shouldRepaint(BarChartPainter old) =>
      old.values != values || old.labels != labels || old.bar != bar || old.text != text;
}
