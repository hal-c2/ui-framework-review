"""python3 tools/merge-fonts.py <subset dir> <out dir>

Merges the subsets tools/fonts.mjs cut (Noto Sans CJK JP, Noto Sans Arabic, Noto Emoji) into one
face per weight, "Mail Sans" Regular and Bold. Slint on the web draws each Text in the one
family it names and falls back to no other, so a line that mixes scripts ("☕ Budget", an
Arabic name beside "Ada") needs every glyph in a single font. Needs fontTools (PYTHONPATH).

The CJK face is CFF; fontTools merges only faces of one outline kind, so it is turned into
TrueType outlines first (cubic curves to quadratic, within a 1/1000 em).
"""

import os
import sys

from fontTools.merge import Merger
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.scaleUpem import scale_upem

KEEP = {"cmap", "head", "hhea", "hmtx", "maxp", "name", "OS/2", "post", "glyf", "loca", "GSUB", "GPOS", "GDEF"}


def to_glyf(font):
    order = font.getGlyphOrder()
    gs = font.getGlyphSet()
    glyf = newTable("glyf")
    glyf.glyphOrder = order
    glyf.glyphs = {}
    for name in order:
        pen = TTGlyphPen(gs)
        gs[name].draw(Cu2QuPen(pen, font["head"].unitsPerEm / 1000, reverse_direction=True))
        glyf.glyphs[name] = pen.glyph()
    font["glyf"] = glyf
    font["loca"] = newTable("loca")
    del font["CFF "]
    maxp = font["maxp"]
    maxp.tableVersion = 0x00010000
    for k in ("maxZones", "maxTwilightPoints", "maxStorage", "maxFunctionDefs", "maxInstructionDefs",
              "maxStackElements", "maxSizeOfInstructions", "maxComponentElements"):
        setattr(maxp, k, 0)
    maxp.maxZones = 1
    font["head"].glyphDataFormat = 0
    post = font["post"]
    post.formatType = 2.0
    post.extraNames = []
    post.mapping = {}
    post.glyphOrder = order
    font.sfntVersion = "\0\1\0\0"


def prepare(path, upem, cff=False):
    font = TTFont(path)
    if cff:
        to_glyf(font)
    for tag in list(font.keys()):
        if tag not in KEEP and tag != "GlyphOrder":
            del font[tag]
    if font["head"].unitsPerEm != upem:
        scale_upem(font, upem)
    return font


def merge(paths, out, weight):
    work = []
    base = TTFont(paths[0])
    upem = base["head"].unitsPerEm
    for i, p in enumerate(paths):
        f = prepare(p, upem, cff="CFF " in TTFont(p))
        tmp = f"{out}.part{i}.ttf"
        f.save(tmp)
        work.append(tmp)
    merged = Merger().merge(work)
    for tmp in work:
        os.remove(tmp)
    # The merger keeps the tallest line metrics (Arabic's, 2.1 em); the line keeps the first
    # face's (the CJK face's, 1.45 em), so text sits as it did with that face alone.
    for tag, keys in (("hhea", ("ascent", "descent", "lineGap")),
                      ("OS/2", ("sTypoAscender", "sTypoDescender", "sTypoLineGap", "usWinAscent", "usWinDescent"))):
        for k in keys:
            setattr(merged[tag], k, getattr(base[tag], k))
    merged["OS/2"].fsSelection = (merged["OS/2"].fsSelection & ~0x80) | (base["OS/2"].fsSelection & 0x80)
    style = "Bold" if weight == 700 else "Regular"
    names = {1: "Mail Sans", 2: style, 4: f"Mail Sans {style}", 6: f"MailSans-{style}", 16: "Mail Sans", 17: style}
    table = merged["name"]
    table.names = [n for n in table.names if n.nameID not in names and n.nameID not in (3,)]
    for nid, s in names.items():
        table.setName(s, nid, 3, 1, 0x409)
    table.setName(f"MailSans-{style}", 3, 3, 1, 0x409)
    merged["OS/2"].usWeightClass = weight
    merged["OS/2"].fsSelection = (merged["OS/2"].fsSelection & ~0x61) | (0x20 if weight == 700 else 0x40)
    merged["head"].macStyle = 1 if weight == 700 else 0
    merged.save(out)
    print(f"{out}: {len(merged.getGlyphOrder())} glyphs, {os.path.getsize(out)} bytes")


src, dst = sys.argv[1], sys.argv[2]
emoji = os.path.join(src, "NotoEmoji-mail.ttf")
merge([os.path.join(src, "NotoSansJP-mail.ttf"), os.path.join(src, "NotoSansArabic-mail.ttf"), emoji],
      os.path.join(dst, "MailSans-Regular.ttf"), 400)
merge([os.path.join(src, "NotoSansJP-Bold-mail.ttf"), os.path.join(src, "NotoSansArabic-Bold-mail.ttf"), emoji],
      os.path.join(dst, "MailSans-Bold.ttf"), 700)
