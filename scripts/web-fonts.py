#!/usr/bin/env python3
"""Cut the fonts of the browser gallery down to the characters it uses.

Usage: web-fonts.py NOTO DEJAVU
NOTO is an unpacked @fontsource/noto-sans-sc 5.3.0 from npm and DEJAVU an
unpacked dejavu-fonts-ttf-2.37 from the DejaVu releases on GitHub. Their
licenses sit beside the fonts as LICENSE-*.txt. Run it again after adding
text with new characters; until then the browser draws those with a font of
its own, except in formatted text such as chat answers, which leaves them out.
Needs fontTools and brotli.
"""
import sys
from pathlib import Path

from fontTools.merge import Merger
from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "apps/gallery-web/fonts"
SOURCES = [
    ROOT / "crates/quirekit-ui/src", ROOT / "apps/gallery/src",
    ROOT / "crates/quirekit-chat/src", ROOT / "apps/chat/src", ROOT / "apps/chat/assets", ROOT / "crates/quirekit-prose/samples",
]
LATIN = set(range(0x20, 0x7F)) | set(range(0xA0, 0x100)) | set(range(0x2010, 0x2027)) | {0x2030, 0x20AC, 0x2122}
WEIGHTS = {400: "Regular", 500: "Medium", 600: "SemiBold"}


def used():
    text = "".join(path.read_text() for source in SOURCES for path in source.rglob("*") if path.suffix in (".rs", ".md"))
    return LATIN | {ord(letter) for letter in text if letter > "\x7f"}


def cut(font, characters):
    options = Options()
    options.hinting = False
    options.layout_features = ["kern", "liga", "mark", "mkmk", "ccmp", "locl"]
    options.name_IDs = [0, 1, 2, 4, 5, 6, 13, 14]
    subsetter = Subsetter(options)
    subsetter.populate(unicodes=characters)
    subsetter.subset(font)


def name(font, families, style):
    """Say who the font is. GPUI finds a face by any of its family names."""
    table = font["name"]
    table.names = [record for record in table.names if record.nameID in (0, 13, 14)]
    full = f"{families[0]} {style}"
    for at, text in ((1, families[0]), (2, "Regular"), (4, full), (6, full.replace(" ", ""))):
        table.setName(text, at, 3, 1, 0x409)
    for language, family in zip((0x809, 0xC09), families[1:]):
        table.setName(family, 1, 3, 1, language)


def main(noto, dejavu):
    characters = used()
    OUT.mkdir(parents=True, exist_ok=True)
    for weight, style in WEIGHTS.items():
        files = [noto / f"files/noto-sans-sc-{part}-{weight}-normal.woff2" for part in ("latin", "chinese-simplified")]
        covered, parts = set(), []
        for file in files:
            font = TTFont(file)
            font.flavor = None
            wanted = (characters & set(font.getBestCmap())) - covered
            covered |= wanted
            cut(font, wanted)
            parts.append(OUT / f".{len(parts)}.ttf")
            font.save(parts[-1])
        font = Merger().merge([str(part) for part in parts])
        for part in parts:
            part.unlink()
        # "Noto Sans" is on GPUI's own list of fonts to fall back to, so every
        # family the page lacks, the system font included, ends up here.
        name(font, ["Noto Sans SC", "Noto Sans"], style)
        font["OS/2"].usWeightClass = weight
        font.save(OUT / f"NotoSansSC-{style}.ttf")
        if weight == 400:
            missing = "".join(map(chr, sorted(characters - covered)))
            print(len(covered), "characters; not in Noto Sans SC:", missing)
    font = TTFont(dejavu / "ttf/DejaVuSansMono.ttf")
    cut(font, characters & set(font.getBestCmap()))
    name(font, ["DejaVu Sans Mono"], "Book")
    font.save(OUT / "DejaVuSansMono.ttf")
    for file in sorted(OUT.glob("*.ttf")):
        print(file.name, file.stat().st_size)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(*map(Path, sys.argv[1:]))
