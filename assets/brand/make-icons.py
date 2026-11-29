"""Render an app icon set from the owner's logo image.

usage: python mkicons.py <repo-dir> <new-slug> <app-id> <logo.jpg> <x0> <y0> <x1> <y1> [preview.png]

The logo is cropped to the square (x0,y0,x1,y1) that holds the glyph and its dark tile colour, rounded
into an icon tile and written as:
  assets/brand/<slug>-logo-source.jpg   the original image
  assets/brand/<slug>-logo.png          512 px transparent logo
  assets/app-icon/<slug>.ico            16-256 px
  assets/app-icon/<slug>-1024.png
  assets/app-icon/hicolor/<n>x<n>/apps/<app-id>.png   n = 16 24 32 48 64 128 256 512
  assets/brand/make-icons.py            this script (provenance)
"""
import shutil
import sys
from pathlib import Path

from PIL import Image, ImageDraw

repo, slug, app_id, logo, x0, y0, x1, y1 = sys.argv[1:9]
preview = sys.argv[9] if len(sys.argv) > 9 else None
box = tuple(int(v) for v in (x0, y0, x1, y1))
R = Path(repo)
(R / "assets/brand").mkdir(parents=True, exist_ok=True)
(R / "assets/app-icon").mkdir(parents=True, exist_ok=True)
src = Image.open(logo).convert("RGB").crop(box)
side = src.width
S = 1024
big = src.resize((S, S), Image.LANCZOS).convert("RGBA")
mask = Image.new("L", (S * 2, S * 2), 0)
ImageDraw.Draw(mask).rounded_rectangle((0, 0, S * 2 - 1, S * 2 - 1), radius=int(S * 2 * 0.225), fill=255)
mask = mask.resize((S, S), Image.LANCZOS)
big.putalpha(mask)


def size(n):
    return big.resize((n, n), Image.LANCZOS)


shutil.copyfile(logo, R / f"assets/brand/{slug}-logo-source.jpg")
size(512).save(R / f"assets/brand/{slug}-logo.png", optimize=True)
big.save(R / f"assets/app-icon/{slug}-1024.png", optimize=True)
size(256).save(R / f"assets/app-icon/{slug}.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
for n in (16, 24, 32, 48, 64, 128, 256, 512):
    d = R / f"assets/app-icon/hicolor/{n}x{n}/apps"
    d.mkdir(parents=True, exist_ok=True)
    size(n).save(d / f"{app_id}.png", optimize=True)
if preview:
    bg = Image.new("RGBA", (560, 280), (245, 245, 245, 255))
    t = size(256)
    bg.paste(t, (12, 12), t)
    d2 = Image.new("RGBA", (256, 256), (40, 40, 48, 255))
    d2.paste(size(128), (64, 64), size(128))
    bg.paste(d2, (290, 12))
    bg.convert("RGB").save(preview)
print("ok", box)
