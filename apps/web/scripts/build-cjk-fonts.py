# /// script
# dependencies = ["fonttools"]
# ///
"""Builds the Chinese résumé fonts: Noto Sans SC and Noto Serif SC.

Run from apps/web: uv run scripts/build-cjk-fonts.py [--check]

Each family is downloaded from google/fonts as one variable font, set to a
static Regular (400) and Bold (700), and cut to the common Chinese characters:
every character of GB 2312, the ASCII range, Chinese punctuation, full-width
forms, and every character of the Chinese copy and the Chinese samples. A
whole face is about 17 MB; a cut face is about 2 MB. Neither family's name
is a Reserved Font Name, so a cut copy may keep it (see FONTS.md).

--check reports the sizes and writes nothing.
"""

import io
import sys
import urllib.request
from functools import cache
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

WEB = Path(__file__).resolve().parent.parent
REPO = WEB.parent.parent
FONTS = WEB / "public/fonts"
SOURCE = "https://raw.githubusercontent.com/google/fonts/main/ofl"

# File prefix: path of the variable font in google/fonts.
FAMILIES = {
    "NotoSansSC": "notosanssc/NotoSansSC%5Bwght%5D.ttf",
    "NotoSerifSC": "notoserifsc/NotoSerifSC%5Bwght%5D.ttf",
}

# File suffix: weight.
STYLES = {"Regular": 400, "Bold": 700}


def gb2312():
    codepoints = set()
    for high in range(0xA1, 0xF8):
        for low in range(0xA1, 0xFF):
            try:
                codepoints.add(ord(bytes([high, low]).decode("gb2312")))
            except UnicodeDecodeError:
                pass
    return codepoints


def copy_characters():
    texts = [REPO / "packages/i18n/messages/zh.json"]
    texts += sorted((REPO / "packages/resume/src").rglob("*-zh.ts"))
    texts += sorted((REPO / "packages/resume/src").glob("seed-zh.ts"))
    codepoints = set()
    for path in texts:
        if path.exists():
            codepoints.update(ord(char) for char in path.read_text("utf-8"))
    return {point for point in codepoints if point >= 0x2E80}


def characters():
    return (
        gb2312()
        | copy_characters()
        | set(range(0x20, 0x7F))
        | set(range(0x2010, 0x2028))
        | set(range(0x3000, 0x3040))
        | set(range(0xFF00, 0xFFF0))
    )


@cache
def download(path):
    with urllib.request.urlopen(f"{SOURCE}/{path}") as response:
        return response.read()


def build(path, weight, keep):
    font = TTFont(io.BytesIO(download(path)))
    static = instancer.instantiateVariableFont(
        font, {"wght": weight}, updateFontNames=True
    )
    options = subset.Options()
    options.layout_features = ["*"]
    options.name_IDs = ["*"]
    options.notdef_outline = True
    cutter = subset.Subsetter(options)
    cutter.populate(unicodes=keep)
    cutter.subset(static)
    out = io.BytesIO()
    static.save(out)
    return out.getvalue()


def main():
    check = "--check" in sys.argv[1:]
    keep = characters()
    print(f"{len(keep)} characters")
    for prefix, path in FAMILIES.items():
        for suffix, weight in STYLES.items():
            data = build(path, weight, keep)
            target = FONTS / f"{prefix}-{suffix}.ttf"
            print(f"{target.name}: {len(data) / 1e6:.2f} MB")
            if not check:
                target.write_bytes(data)


if __name__ == "__main__":
    main()
