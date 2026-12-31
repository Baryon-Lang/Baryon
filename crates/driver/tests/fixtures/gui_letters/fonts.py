"""Draws the three small fonts of the test for letters that `gui` lacks, so that no other is carried
here.

Run from this folder with fontTools: `python3 fonts.py`. Each letter is one plain shape whose width
says which font drew it.
"""

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTCollection

BACK, SCENE = 0x80CC, 0x666F  # the two signs of the Japanese word for a background
BE = 0x431  # a Cyrillic letter


def square(pen: object, width: int) -> None:
    """Draws a square as high as a capital that leaves a tenth of `width` free on both sides."""
    left, right = width // 10, width - width // 10
    pen.moveTo((left, 0))
    for point in [(left, 700), (right, 700), (right, 0)]:
        pen.lineTo(point)
    pen.closePath()


def disc(pen: object, width: int) -> None:
    """Draws a disc `width` wide of cubic curves, which stands on the baseline."""
    half = width / 2
    bend = half * 0.5523
    pen.moveTo((0, half))
    pen.curveTo((0, half + bend), (half - bend, width), (half, width))
    pen.curveTo((half + bend, width), (width, half + bend), (width, half))
    pen.curveTo((width, half - bend), (half + bend, 0), (half, 0))
    pen.curveTo((half - bend, 0), (0, half - bend), (0, half))
    pen.closePath()


def font(characters: dict[int, int], weight: int, is_postscript: bool = False) -> object:
    """A font of 1,000 units with the letters `characters`, each with its width."""
    names = {code: f"uni{code:04X}" for code in characters}
    builder = FontBuilder(1000, isTTF=not is_postscript)
    builder.setupGlyphOrder([".notdef", *names.values()])
    builder.setupCharacterMap(names)
    widths = {".notdef": 500} | {names[code]: width for code, width in characters.items()}
    drawn = {}
    for name, width in widths.items():
        pen = T2CharStringPen(width, None) if is_postscript else TTGlyphPen(None)
        (disc if is_postscript else square)(pen, width)
        drawn[name] = pen.getCharString() if is_postscript else pen.glyph()
    if is_postscript:
        builder.setupCFF("BaryonLetters", {}, drawn, {})
    else:
        builder.setupGlyf(drawn)
    builder.setupHorizontalMetrics({name: (width, 0) for name, width in widths.items()})
    builder.setupHorizontalHeader(ascent=900, descent=-200)
    builder.setupNameTable({"familyName": "Baryon Letters", "styleName": "Regular"})
    builder.setupOS2(usWeightClass=weight, sFamilyClass=0x0800)
    builder.setupPost(keepGlyphNames=False)
    builder.font["head"].created = builder.font["head"].modified = 0
    builder.font.recalcTimestamp = False
    return builder.font


def main() -> None:
    """Writes the fonts."""
    font({BE: 1500, SCENE: 1000, BACK: 1000}, 400).save("signs.ttf")
    font({BE: 600}, 400, is_postscript=True).save("letters.otf")
    # Two in one file: a heavy one that has every letter too, and one with a letter of its own.
    both = TTCollection()
    both.fonts = [font({BE: 2000, SCENE: 2000, BACK: 2000}, 900), font({0x3042: 1200}, 400)]
    both.save("two.ttc")


if __name__ == "__main__":
    main()
