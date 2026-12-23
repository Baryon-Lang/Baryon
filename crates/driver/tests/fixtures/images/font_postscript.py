"""Draws `baryon-postscript.otf` and `baryon-divided.otf`, two small fonts of our own whose outlines
are programs for a pen, as `font.py` draws one with lists of points.

Run from this folder with fontTools: `python3 font_postscript.py`. The programs use every command
that draws. The second font holds the same glyphs, divided over two fonts within it as large Chinese
and Japanese ones are.
"""

from fontTools.cffLib import FDArrayIndex, FDSelect, FontDict, PrivateDict, SubrsIndex
from fontTools.fontBuilder import FontBuilder
from fontTools.misc.psCharStrings import T2CharString

CHARACTERS = {0x20: "space", 0x41: "A", 0x56: "V", 0x69: "i", 0x6C: "l", 0x6F: "o"}
WIDTHS = {".notdef": 500, "space": 250, "A": 600, "V": 600, "o": 500, "l": 250, "i": 250}
# A piece is called by its number less 107.
PROGRAMS = {
    ".notdef": [
        50, 0, "rmoveto", 700, 400, -700, "vlineto", -350, 50, "rmoveto", -106, "callsubr",
        "endchar",
    ],
    "space": [-250, "endchar"],
    # The first number is the width, less the usual one of 500.
    "A": [
        100, 0, "hmoveto", 250, 700, 100, 0, 250, -700, -100, 0, -200, 560, -200, -560, "rlineto",
        "endchar",
    ],
    "V": [
        100, 0, 700, "rmoveto", 100, 0, 200, -560, 0, 0, 100, 280, 100, 280, "rlinecurve", 100,
        "hlineto", -80, -230, -90, -240, -80, -230, -100, 0, "rcurveline", "endchar",
    ],
    "o": [
        250, -50, "rmoveto", 150, 100, 150, 150, 150, -100, 150, -150, -150, -100, -150, -150, -150,
        100, -150, 150, "hvcurveto", 100.5, "vmoveto", -100, -50, 50, 150, 150, 50, 50, 100, 100,
        50, -50, -150, -150, -50, -50, -100, "hvcurveto", "endchar",
    ],
    # Hints are passed over, with a mask of one byte after the last.
    "l": [
        -250, 0, 20, 680, 20, "hstemhm", 80, 90, "hintmask", b"\xe0", 80, 0, "rmoveto", -107,
        "callsubr", "endchar",
    ],
    # Curves level and upright, and the four ways to draw two curves that are nearly a line.
    "i": [
        -250, 80, 0, "rmoveto", 20, 10, 5, 30, 10, 10, 10, "hflex", 5, 200, -5, 200, 100,
        "vvcurveto", 2, -30, -30, -2, -30, "hhcurveto", 0, 130, "rmoveto", 0, 30, -5, 10, 5, 5, 0,
        5, 5, 10, -5, 30, 50, "flex", 30, 0, 10, -4, 5, 0, 5, 0, 10, 4, 30, "flex1", -90, "vlineto",
        -20, 2, -10, 3, -15, -15, -10, -3, -20, "hflex1", "endchar",
    ],
}
PIECES = [[700, 90, -700, "vlineto", "return"], [-107, "callgsubr", "return"]]
SHARED = [[300, 600, -300, "hlineto", "return"]]


def build(divided: bool, path: str) -> None:
    """Writes the font, `divided` over two within it or whole."""
    # The glyphs of a divided font have numbers, not names.
    called = {name: name for name in WIDTHS}
    if divided:
        called |= {name: f"cid{k:05}" for k, name in enumerate(WIDTHS) if k > 0}
    order = list(called.values())
    font = FontBuilder(1000, isTTF=False)
    font.setupGlyphOrder(order)
    font.setupCharacterMap({code: called[name] for code, name in CHARACTERS.items()})
    outlines = {called[name]: T2CharString(program=PROGRAMS[name]) for name in WIDTHS}
    font.setupCFF("BaryonTest", {}, outlines, {})
    top = font.font["CFF "].cff.topDictIndex[0]
    top.Private.defaultWidthX = top.Private.nominalWidthX = 500
    top.Private.Subrs = SubrsIndex()
    for piece in PIECES:
        top.Private.Subrs.append(T2CharString(program=piece))
    for piece in SHARED:
        top.GlobalSubrs.append(T2CharString(program=piece))
    if divided:
        divide(top, order)
    font.setupHorizontalMetrics({called[name]: (width, 0) for name, width in WIDTHS.items()})
    font.setupHorizontalHeader(ascent=900, descent=-200)
    font.setupNameTable({"familyName": "Baryon Test", "styleName": "Regular"})
    font.setupOS2()
    font.setupPost(keepGlyphNames=False)
    font.font["head"].created = font.font["head"].modified = 0
    font.font.recalcTimestamp = False
    font.save(path)


def divide(top: object, order: list) -> None:
    """Gives the first three glyphs of `top` to a font of its own without pieces, and the others to
    one with them."""
    whole = top.Private
    top.ROS = ("Adobe", "Identity", 0)
    top.CIDCount = len(order)
    top.FDArray = FDArrayIndex()
    for private in [PrivateDict(), whole]:
        inner = FontDict()
        inner.FontName = "BaryonTest"
        inner.Private = private
        top.FDArray.append(inner)
    top.FDSelect = FDSelect()
    top.FDSelect.format = 3
    top.FDSelect.gidArray = [1, 0, 0] + [1] * (len(order) - 3)
    top.CharStrings.fdArray, top.CharStrings.fdSelect = top.FDArray, top.FDSelect
    del top.Private


if __name__ == "__main__":
    build(False, "baryon-postscript.otf")
    build(True, "baryon-divided.otf")
