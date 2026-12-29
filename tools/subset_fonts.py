"""Leaves out what Caruspex never shows from the fonts for codes and values.

    py -m pip install fonttools
    py tools/subset_fonts.py DIR      DIR holds the original JetBrains Mono files

JetBrains Mono comes with 1363 characters, box drawing and phonetics among
them, and with joined signs for source code ("->" drawn as one arrow). Kept are
Latin, Greek and Cyrillic letters, digits, punctuation, currencies, units,
arrows and mathematical signs. The joined signs are left out on purpose: raw
data is shown the way it was sent. Anything else falls back to a font of the
system, as in the other fonts here. Run it again only for a new version of the
font; the results are in resources/fonts.
"""

from __future__ import annotations

import os
import sys

from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "resources", "fonts")
NAMES = ("JetBrainsMono-Regular.ttf", "JetBrainsMono-Medium.ttf", "JetBrainsMono-Bold.ttf")
KEEP = (
    (0x0020, 0x017F),  # Latin
    (0x0192, 0x0192),
    (0x0218, 0x021B),  # Romanian
    (0x02C6, 0x02DD),
    (0x0370, 0x03FF),  # Greek
    (0x0400, 0x045F),  # Cyrillic
    (0x0490, 0x0491),
    (0x1E9E, 0x1E9E),
    (0x2010, 0x20BF),  # punctuation, superscripts, currencies
    (0x2100, 0x22FF),  # units, arrows, mathematics
    (0x25A0, 0x25FF),
    (0x2713, 0x2717),
    (0xFFFD, 0xFFFD),
)
JOINED = {"calt", "liga", "clig", "rlig", "dlig"}


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    wanted = {c for first, last in KEEP for c in range(first, last + 1)}
    for name in NAMES:
        path = os.path.join(sys.argv[1], name)
        before = os.path.getsize(path)
        font = TTFont(path, recalcTimestamp=False)
        options = subset.Options()
        options.name_IDs = ["*"]
        options.name_languages = ["*"]
        options.notdef_outline = True
        options.layout_features = [f for f in options.layout_features if f not in JOINED]
        subsetter = subset.Subsetter(options)
        subsetter.populate(unicodes=wanted)
        subsetter.subset(font)
        out = os.path.join(OUT, name)
        font.save(out)
        print(f"{name}: {before // 1024} KB, now {os.path.getsize(out) // 1024} KB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
