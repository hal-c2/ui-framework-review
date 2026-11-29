// Every colour comes from here (SPEC §6): one palette per theme, as a Material theme and its extension.
import 'package:material_ui/material_ui.dart';

/// The families every text style names, so no glyph needs a system lookup (the web canvas sees no system
/// fonts; natively fontconfig would find the same Noto files).
const fontFamily = 'Noto Sans';
const fontFallback = ['Noto Sans CJK JP', 'Noto Sans Arabic', 'Noto Color Emoji'];

@immutable
class Palette extends ThemeExtension<Palette> {
  const Palette({
    required this.background,
    required this.sidebar,
    required this.text,
    required this.muted,
    required this.accent,
    required this.onAccent,
    required this.selection,
    required this.hover,
    required this.highlight,
    required this.border,
    required this.error,
    required this.sheetEdge,
    required this.quote,
  });

  final Color background, sidebar, text, muted, accent, onAccent, selection, hover, highlight, border, error;
  final Color sheetEdge, quote;

  static const light = Palette(
    background: Color(0xFFFFFFFF),
    sidebar: Color(0xFFF4F5F7),
    text: Color(0xFF1B1F24),
    muted: Color(0xFF5A6370),
    accent: Color(0xFF1F5FC4),
    onAccent: Color(0xFFFFFFFF),
    selection: Color(0xFFD9E5FA),
    hover: Color(0xFFEEF1F5),
    highlight: Color(0xFFFFEE99),
    border: Color(0xFFDDE1E6),
    error: Color(0xFFB3261E),
    sheetEdge: Color(0xFFDDE1E6),
    quote: Color(0xFFB8C0CA),
  );

  static const dark = Palette(
    background: Color(0xFF17191D),
    sidebar: Color(0xFF1E2126),
    text: Color(0xFFE6E8EB),
    muted: Color(0xFFA0A8B2),
    accent: Color(0xFF8AB4FF),
    onAccent: Color(0xFF0B1B36),
    selection: Color(0xFF29395A),
    hover: Color(0xFF23272D),
    highlight: Color(0xFF7A5600),
    border: Color(0xFF30353C),
    error: Color(0xFFFF8A80),
    sheetEdge: Color(0xFF5A626D),
    quote: Color(0xFF59616C),
  );

  static Palette of(BuildContext context) => Theme.of(context).extension<Palette>()!;

  @override
  Palette copyWith() => this;

  @override
  Palette lerp(Palette? other, double t) {
    if (other == null) return this;
    Color l(Color a, Color b) => Color.lerp(a, b, t)!;
    return Palette(
      background: l(background, other.background),
      sidebar: l(sidebar, other.sidebar),
      text: l(text, other.text),
      muted: l(muted, other.muted),
      accent: l(accent, other.accent),
      onAccent: l(onAccent, other.onAccent),
      selection: l(selection, other.selection),
      hover: l(hover, other.hover),
      highlight: l(highlight, other.highlight),
      border: l(border, other.border),
      error: l(error, other.error),
      sheetEdge: l(sheetEdge, other.sheetEdge),
      quote: l(quote, other.quote),
    );
  }
}

ThemeData themeFor(Brightness brightness) {
  final p = brightness == Brightness.light ? Palette.light : Palette.dark;
  final scheme = ColorScheme.fromSeed(seedColor: p.accent, brightness: brightness).copyWith(
    primary: p.accent,
    onPrimary: p.onAccent,
    surface: p.background,
    onSurface: p.text,
    onSurfaceVariant: p.muted,
    outline: p.border,
    outlineVariant: p.border,
    error: p.error,
  );
  final base = ThemeData(
    brightness: brightness,
    colorScheme: scheme,
    fontFamily: fontFamily,
    fontFamilyFallback: fontFallback,
    scaffoldBackgroundColor: p.background,
    dividerColor: p.border,
    hoverColor: p.hover,
    visualDensity: VisualDensity.standard,
    materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
    extensions: [p],
  );
  return base.copyWith(
    textTheme: base.textTheme.apply(
      fontFamily: fontFamily,
      fontFamilyFallback: fontFallback,
      bodyColor: p.text,
      displayColor: p.text,
    ),
    tooltipTheme: const TooltipThemeData(waitDuration: Duration(milliseconds: 600)),
  );
}

/// A text style with the families named, for text drawn outside the theme's text styles.
TextStyle textStyle({double size = 14, FontWeight? weight, Color? color, double? height}) => TextStyle(
  fontFamily: fontFamily,
  fontFamilyFallback: fontFallback,
  fontSize: size,
  fontWeight: weight,
  color: color,
  height: height,
);
