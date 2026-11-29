# Fonts for the web build

A Slint window on the web draws into a canvas and sees no system fonts, so `ui/web.slint`
embeds these four files into the wasm. The native build does not use them: it takes the
system's fonts through fontconfig.

| File | From | Licence |
|---|---|---|
| `NotoSansJP-mail.ttf` | Noto Sans CJK JP Regular, face 0 of `/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc` | SIL OFL 1.1 |
| `NotoSansJP-Bold-mail.ttf` | the same face of `NotoSansCJK-Bold.ttc` | SIL OFL 1.1 |
| `NotoSansArabic-mail.ttf` | `/usr/share/fonts/noto/NotoSansArabic-Regular.ttf` | SIL OFL 1.1 |
| `NotoSansArabic-Bold-mail.ttf` | `/usr/share/fonts/noto/NotoSansArabic-Bold.ttf` | SIL OFL 1.1 |

Each is a subset. The input text is every non-ASCII character in the corpus's headers,
text parts and file names, plus the Japanese catalogue and the `.slint` files. The CJK files
also keep all kana, CJK punctuation and full-width forms. The CJK files are about 270 KB
each and the Arabic ones about 25 KB.

```sh
python3 tools/corpus-text.py corpus/small > chars.txt   # the non-ASCII text of the corpus
IN="chars.txt lang/ja/LC_MESSAGES/mail.po ui/main.slint ui/parts.slint ui/theme.slint"
W=$S/compare/web-fonts
node $W/make.mjs fonts/NotoSansJP-mail.ttf $IN
CJK_TTC=/usr/share/fonts/noto-cjk/NotoSansCJK-Bold.ttc node $W/make.mjs fonts/NotoSansJP-Bold-mail.ttf $IN
WEB_FONTS=$W node tools/arabic-font.mjs fonts $IN
```

`corpus-text.py` reads each `.eml` with Python's `email` package and prints the characters
above U+007F. Text outside these subsets, emoji included, draws as missing glyphs on the web.
