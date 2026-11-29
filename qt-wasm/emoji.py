#!/usr/bin/env python3
"""python3 -I qt-wasm/emoji.py <NotoColorEmoji.ttf> <chars.txt> <out.ttf>

Noto Color Emoji cut down to the emoji chars.txt holds. Its glyphs are PNGs in CBDT/CBLC, which
the npm subsetter fonts.mjs uses drops, so this copies them itself: one strike, the kept glyphs
renumbered from 1, one index subtable of format 1 over them. ZWJ sequences (GSUB) and vertical
metrics are left out; the mail store has none of the first and a page lays text out across.
"""
import struct, sys

src, chars_path, out = sys.argv[1:4]
font = open(src, "rb").read()
tables = {}
for i in range(struct.unpack(">H", font[4:6])[0]):
    r = 12 + 16 * i
    _, off, length = struct.unpack(">III", font[r + 4:r + 16])
    tables[font[r:r + 4].decode()] = font[off:off + length]

# cmap: the format 12 subtable (Windows, full Unicode).
cmap = tables["cmap"]
glyph_of = {}
for i in range(struct.unpack(">H", cmap[2:4])[0]):
    plat, enc, off = struct.unpack(">HHI", cmap[4 + 8 * i:12 + 8 * i])
    if (plat, enc) == (3, 10) and struct.unpack(">H", cmap[off:off + 2])[0] == 12:
        for g in range(struct.unpack(">I", cmap[off + 12:off + 16])[0]):
            first, last, start = struct.unpack(">III", cmap[off + 16 + 12 * g:off + 28 + 12 * g])
            for cp in range(first, last + 1):
                glyph_of[cp] = start + cp - first
wanted = sorted({ord(c) for c in open(chars_path, encoding="utf-8").read()} & glyph_of.keys())
old = sorted({glyph_of[cp] for cp in wanted})
new_of = {g: i + 1 for i, g in enumerate(old)}  # 0 stays .notdef

# Advances: hmtx has numberOfHMetrics pairs, then the last advance repeats.
nhm = struct.unpack(">H", tables["hhea"][34:36])[0]
hmtx = tables["hmtx"]
def metric(g):
    if g < nhm:
        return struct.unpack(">Hh", hmtx[4 * g:4 * g + 4])
    adv = struct.unpack(">H", hmtx[4 * (nhm - 1):4 * nhm - 2])[0]
    return adv, struct.unpack(">h", hmtx[4 * nhm + 2 * (g - nhm):4 * nhm + 2 * (g - nhm) + 2])[0]

# The glyphs' bitmaps: CBLC's one strike, index subtables of format 1 into CBDT.
cblc, cbdt = tables["CBLC"], tables["CBDT"]
assert struct.unpack(">HHI", cblc[:8]) == (3, 0, 1), "one strike of CBLC 3.0 expected"
strike = cblc[8:56]
array_off, _, nsub = struct.unpack(">III", strike[:12])
bitmap = {}
for k in range(nsub):
    first, last, add = struct.unpack(">HHI", cblc[array_off + 8 * k:array_off + 8 * k + 8])
    at = array_off + add
    index_format, image_format, data_off = struct.unpack(">HHI", cblc[at:at + 8])
    assert (index_format, image_format) == (1, 17), (index_format, image_format)
    offs = struct.unpack(f">{last - first + 2}I", cblc[at + 8:at + 8 + 4 * (last - first + 2)])
    for g in range(first, last + 1):
        if g in new_of:
            bitmap[g] = cbdt[data_off + offs[g - first]:data_off + offs[g - first + 1]]

n = len(old) + 1
new_cbdt = bytearray(struct.pack(">HH", 3, 0))
data_start = len(new_cbdt)
offsets = [0]
for g in old:
    new_cbdt += bitmap[g]
    offsets.append(len(new_cbdt) - data_start)
subtable = struct.pack(">HHI", 1, 17, data_start) + struct.pack(f">{len(offsets)}I", *offsets)
array = struct.pack(">HHI", 1, n - 1, 8)  # one array entry, its subtable right after it
new_strike = (struct.pack(">III", 56, len(array) + len(subtable), 1) + strike[12:40]
              + struct.pack(">HH", 1, n - 1) + strike[44:48])
new_cblc = struct.pack(">HHI", 3, 0, 1) + new_strike + array + subtable

new_hmtx = b"".join(struct.pack(">Hh", *metric(g)) for g in [0] + old)
hhea = bytearray(tables["hhea"]); hhea[34:36] = struct.pack(">H", n)
maxp = struct.pack(">IH", 0x00005000, n)
groups = b"".join(struct.pack(">III", cp, cp, new_of[glyph_of[cp]]) for cp in wanted)
sub12 = struct.pack(">HHIII", 12, 0, 16 + len(groups), 0, len(wanted)) + groups
new_cmap = struct.pack(">HHHHI", 0, 1, 3, 10, 12) + sub12
post = struct.pack(">I", 0x00030000) + tables["post"][4:32]
head = bytearray(tables["head"]); head[8:12] = b"\0\0\0\0"

out_tables = {"CBDT": bytes(new_cbdt), "CBLC": new_cblc, "OS/2": tables["OS/2"], "cmap": new_cmap,
              "head": bytes(head), "hhea": bytes(hhea), "hmtx": new_hmtx, "maxp": maxp,
              "name": tables["name"], "post": post}

def checksum(data):
    data += b"\0" * (-len(data) % 4)
    return sum(struct.unpack(f">{len(data) // 4}I", data)) & 0xFFFFFFFF

tags = sorted(out_tables)
count = len(tags)
es = count.bit_length() - 1
header = struct.pack(">IHHHH", 0x00010000, count, 16 << es, es, count * 16 - (16 << es))
pos = 12 + 16 * count
records, body = b"", b""
for tag in tags:
    data = out_tables[tag]
    records += struct.pack(">4sIII", tag.encode(), checksum(data), pos + len(body), len(data))
    body += data + b"\0" * (-len(data) % 4)
whole = bytearray(header + records + body)
# checkSumAdjustment: 0xB1B0AFBA minus the whole font's sum, written into head.
for i, tag in enumerate(tags):
    if tag == "head":
        at = struct.unpack(">I", records[16 * i + 8:16 * i + 12])[0]
        whole[at + 8:at + 12] = struct.pack(">I", (0xB1B0AFBA - checksum(bytes(whole))) & 0xFFFFFFFF)
open(out, "wb").write(whole)
print(f"{out}: {len(wanted)} emoji, {len(whole)} bytes")
