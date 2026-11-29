#!/usr/bin/env python3
"""Draws the four JPEG photos the corpus attaches (needs Pillow; run once, output committed).

The standard library cannot encode JPEG, so generate.py reads these files
instead of drawing them. They are procedural landscapes, seeded, so the
script writes the same pictures again if they are ever lost.
"""
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

HERE = Path(__file__).resolve().parent
SKIES = [((92, 148, 214), (222, 236, 248)), ((40, 52, 110), (240, 150, 92)),
         ((120, 170, 200), (250, 250, 240)), ((30, 30, 60), (90, 120, 170))]


def photo(n, w=1600, h=1200):
    rng = random.Random(20261129 + n)
    top, bottom = SKIES[n % len(SKIES)]
    img = Image.new("RGB", (w, h))
    px = img.load()
    for y in range(h):
        t = y / h
        c = tuple(int(top[i] + (bottom[i] - top[i]) * t) for i in range(3))
        for x in range(w):
            px[x, y] = c
    d = ImageDraw.Draw(img)
    sx, sy = rng.randint(200, w - 200), rng.randint(120, 380)
    d.ellipse([sx - 70, sy - 70, sx + 70, sy + 70], fill=(255, 236, 180))
    for layer in range(4):
        base = h * (0.45 + 0.12 * layer)
        shade = 60 + 35 * layer
        colour = (shade // 2, shade, shade // 2 + 20 * (n % 2))
        pts = [(0, h)]
        phase = rng.random() * 6.28
        for x in range(0, w + 40, 40):
            y = base - 120 * math.sin(x / (180 + 60 * layer) + phase) * (1 - layer * 0.2) - rng.randint(0, 30)
            pts.append((x, y))
        pts.append((w, h))
        d.polygon(pts, fill=colour)
    img = img.filter(ImageFilter.GaussianBlur(1.2))
    noise = Image.effect_noise((w, h), 18).convert("RGB")
    return Image.blend(img, noise, 0.06)


if __name__ == "__main__":
    for n in range(4):
        photo(n).save(HERE / f"photo-{n + 1}.jpg", "JPEG", quality=84, optimize=True, progressive=False)
        print(HERE / f"photo-{n + 1}.jpg")
