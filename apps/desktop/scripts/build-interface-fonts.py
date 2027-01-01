# /// script
# dependencies = ["fonttools"]
# ///
"""Writes the four interface faces that the résumé fonts do not hold.

Run from the repository root:
uv run apps/desktop/scripts/build-interface-fonts.py

The web app loads Inter and Plus Jakarta Sans as variable fonts. Windows gets
static faces: Inter Medium, beside the résumé's own Inter files, and Plus
Jakarta Sans Bold for the wordmark. All are cut to Latin.

The web sets its titles tighter than the font does, and GPUI has no letter
spacing. So the titles have two faces of their own, "Lanjut Title", which are
Plus Jakarta Sans with that spacing in the width of each letter.
"""

import io
import re
import urllib.request
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

OUT = Path(__file__).resolve().parent.parent / "crates/app/assets/fonts"
FACES = {
    "Inter-Medium": ("Inter", 500, "Medium", "Inter", 0),
    "PlusJakartaSans-Bold": ("Plus Jakarta Sans", 700, "Bold", "Plus Jakarta Sans", 0),
    "LanjutTitle-Bold": ("Plus Jakarta Sans", 700, "Bold", "Lanjut Title", -0.02),
    "LanjutTitle-ExtraBold": ("Plus Jakarta Sans", 800, "ExtraBold", "Lanjut Title", -0.03),
}
LATIN = [*range(0x20, 0x180), *range(0x2010, 0x2040), 0x20AC, 0x2122, 0x2190, 0x2192, 0x2212]


def download(family: str, weight: int) -> bytes:
    query = f"family={family.replace(' ', '+')}:wght@{weight}"
    css = urllib.request.urlopen(f"https://fonts.googleapis.com/css2?{query}").read()
    url = re.search(rb"url\((https://[^)]+\.ttf)\)", css).group(1).decode()
    return urllib.request.urlopen(url).read()


def set_names(font: TTFont, family: str, style: str) -> None:
    names = font["name"]
    names.names = [n for n in names.names if n.nameID in (0, 5, 13, 14)]
    file_name = f"{family.replace(' ', '')}-{style}"
    linked = family if style == "Bold" else f"{family} {style}"
    values = {1: linked, 2: "Bold" if style == "Bold" else "Regular", 3: file_name,
              4: f"{family} {style}", 6: file_name, 16: family, 17: style}
    for name_id, value in values.items():
        names.setName(value, name_id, 3, 1, 0x409)


def set_spacing(font: TTFont, em: float) -> None:
    by = round(em * font["head"].unitsPerEm)
    widths = font["hmtx"].metrics
    for glyph, (advance, bearing) in widths.items():
        # A mark over a letter has no width of its own.
        if advance > 0:
            widths[glyph] = (advance + by, bearing)


OUT.mkdir(parents=True, exist_ok=True)
for name, (family, weight, style, own_name, spacing) in FACES.items():
    font = TTFont(io.BytesIO(download(family, weight)))
    cutter = subset.Subsetter(subset.Options(layout_features=["kern", "mark", "mkmk", "ccmp", "calt"]))
    cutter.populate(unicodes=LATIN)
    cutter.subset(font)
    set_names(font, own_name, style)
    set_spacing(font, spacing)
    font["OS/2"].usWeightClass = weight
    font.save(OUT / f"{name}.ttf")
    print(name, (OUT / f"{name}.ttf").stat().st_size, "bytes")
