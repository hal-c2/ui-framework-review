# Fonts for the web build

A Slint window on the web draws into a canvas and sees no system fonts, so `ui/web.slint`
embeds these two files into the wasm. The native build does not use them: it takes the
system's fonts through fontconfig.

| File | Family, weight | Glyphs from | Licence |
|---|---|---|---|
| `MailSans-Regular.ttf` | Mail Sans, 400 | Noto Sans CJK JP Regular (face 0 of `/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc`), `/usr/share/fonts/noto/NotoSansArabic-Regular.ttf`, Noto Emoji Regular | SIL OFL 1.1 |
| `MailSans-Bold.ttf` | Mail Sans, 700 | the Bold of the first two, the same Noto Emoji | SIL OFL 1.1 |

Noto Emoji is the monochrome outline face, taken from the `epaint_default_fonts` 0.37.0 crate
(`fonts/NotoEmoji-Regular.ttf`, OFL).

## Why one merged face

Slint on the web draws a `Text` in the one family it names and does not fall back to another
embedded face for a character that family lacks. A list such as
`"Noto Sans CJK JP, Noto Sans Arabic, Noto Emoji"` is not a list to Slint: it names no face, so
Latin comes from Slint's own default and Arabic and kanji draw as nothing. Naming Noto Sans CJK
JP alone draws Arabic and emoji as boxes. The mail mixes scripts within one line (an Arabic
name beside "Ada", "☕ Budget review"), so choosing a family per line cannot work either. So
every glyph the app draws is in one face.

The colour emoji face (Noto Color Emoji) is not used: harfbuzz's subsetter keeps no `CBDT`
bitmaps, so its subset has no glyphs.

## Making them

```sh
python3 tools/corpus-text.py corpus/small > chars-small.txt   # the non-ASCII text of a store
python3 tools/corpus-text.py $S/review3/corpus-large > chars-large.txt
IN="chars-small.txt chars-large.txt lang/ja/LC_MESSAGES/mail.po ui/*.slint src/*.rs"
WEB_FONTS=$S/compare/web-fonts NOTO_EMOJI=<NotoEmoji-Regular.ttf> node tools/fonts.mjs <work dir> $IN
PYTHONPATH=<fontTools 4.66> python3 tools/merge-fonts.py <work dir> fonts
```

- `fonts.mjs` cuts five subsets with harfbuzz (`subset-font`): Noto Sans CJK JP Regular and Bold
  get every character of the input that is not Arabic or emoji, plus ASCII, all kana, CJK
  punctuation and full-width forms; Noto Sans Arabic Regular and Bold get the Arabic; Noto
  Emoji gets the emoji.
- `merge-fonts.py` turns the CJK subset's CFF outlines into TrueType ones (cubic to quadratic,
  within 1/1000 em), merges the three per weight with fontTools, and names the result Mail Sans.
  The line metrics are the CJK face's (1.45 em): the merger would keep Arabic's taller ones
  (2.1 em), which spread every line apart.
  Where two faces map one character, the CJK face's glyph wins, so Latin and digits look as
  before.
- The input includes `src/*.rs` because the Japanese date formats (`11月16日`) are written there.

Each file is about 355 KB: 1 729 glyphs (734 characters from the CJK face, 48 Arabic, 8 emoji,
and the Arabic face's contextual forms).
