"""Draws `baryon-test.ttf`, a small font of our own for the tests, so that no other is carried here.

Run from this folder with fontTools: `python3 font.py`. Its ten glyphs hold each way that a TrueType
file has of storing an outline: lines, curves, a contour with no point on the curve, and glyphs made
of others that are moved, scaled, turned or joined at a point. It has a rule of each kind for simple
scripts too: pairs that move closer, letters that join, and marks that sit on letters.
"""

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import newTable
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0
from fontTools.ttLib.tables._g_l_y_f import Glyph, GlyphComponent

ORDER = [".notdef", "space", "A", "V", "o", "l", "i", "ring", "Aring", "face"]
WIDTHS = {
    ".notdef": 500, "space": 250, "A": 600, "V": 600, "o": 500, "l": 250, "i": 250, "ring": 0,
    "Aring": 600, "face": 1000,
}
CHARACTERS = {
    0x20: "space", 0x41: "A", 0x56: "V", 0x69: "i", 0x6C: "l", 0x6F: "o", 0xC5: "Aring",
    0x30A: "ring", 0x1F600: "face",
    # A run of characters whose glyphs do not follow one another.
    0xE000: "o", 0xE001: "l", 0xE002: "o", 0xE003: "A", 0xE004: "V", 0xE005: "i",
}

RULES = """
languagesystem DFLT dflt;
languagesystem latn dflt;

feature ccmp { sub Aring by A ring; } ccmp;
feature liga { sub o o by face; } liga;

# An l between two others becomes an i, and then nothing else happens to it.
lookup other { sub l by i; } other;
feature calt { sub l l' lookup other l; } calt;

feature kern {
    pos A V -80;
    pos [A V] [o face] -40;
    pos V' [i l]' -10 A;
} kern;

markClass ring <anchor -300 720> @above;
feature mark {
    pos base A <anchor 300 700> mark @above;
    pos base [o V] <anchor 250 560> mark @above;
} mark;
feature mkmk { pos mark ring <anchor -300 840> mark @above; } mkmk;
"""


def drawn(lines: list, curves: list = ()) -> Glyph:
    """The glyph with the polygons `lines`, and `curves` that have only points off the curve."""
    pen = TTGlyphPen(None)
    for points in lines:
        pen.moveTo(points[0])
        for point in points[1:]:
            pen.lineTo(point)
        pen.closePath()
    for points in curves:
        pen.qCurveTo(*points, None)
        pen.closePath()
    return pen.glyph()


def made_of(*parts: tuple) -> Glyph:
    """The glyph made of `parts`: a name, two numbers, the flags, and what turns or scales it."""
    glyph = Glyph()
    glyph.numberOfContours = -1
    glyph.components = []
    for name, first, second, flags, matrix in parts:
        part = GlyphComponent()
        part.glyphName, part.flags = name, flags
        if flags & 2:
            part.x, part.y = first, second
        else:
            part.firstPt, part.secondPt = first, second
        if matrix:
            part.transform = matrix
        glyph.components.append(part)
    return glyph


def box(left: int, low: int, right: int, high: int) -> list:
    """A rectangle's corners, clockwise as a TrueType font has the outside of a letter."""
    return [(left, low), (left, high), (right, high), (right, low)]


def round_box(left: int, low: int, right: int, high: int, clockwise: bool) -> list:
    """The points off the curve of a rounded shape in a rectangle."""
    corners = box(left, low, right, high)
    return corners if clockwise else corners[::-1]


def main() -> None:
    """Writes the font."""
    glyphs = {
        ".notdef": drawn([box(50, 0, 450, 700), box(100, 50, 400, 650)[::-1]]),
        "space": Glyph(),
        "A": drawn([
            [(0, 0), (250, 700), (350, 700), (600, 0), (500, 0), (300, 560), (100, 0)],
            box(180, 200, 420, 280),
        ]),
        "V": drawn([
            [(0, 700), (100, 700), (300, 140), (500, 700), (600, 700), (350, 0), (250, 0)],
        ]),
        "o": drawn([], [round_box(0, -50, 500, 550, True), round_box(100, 50, 400, 450, False)]),
        "l": drawn([box(80, 0, 170, 700)]),
        # The dot is an "l" lying on its side, and shorter.
        "i": made_of(
            ("l", 0, 0, 2 | 64, [[1.0, 0.0], [0.0, 0.71875]]),
            ("l", 170, 550, 2 | 128, [[0.0, 1.0], [-0.140625, 0.0]]),
        ),
        "ring": drawn(
            [], [round_box(-350, 720, -250, 820, True), round_box(-325, 745, -275, 795, False)]
        ),
        # Point 0 of the ring goes onto point 1 of the A.
        "Aring": made_of(("A", 0, 0, 2 | 512, None), ("ring", 1, 0, 0, None)),
        # The mouth is an "l" of half the size, and its distance is made half too.
        "face": made_of(
            ("o", 250, 100, 2, None),
            ("l", 875, 500, 2 | 8 | 2048, [[0.5, 0.0], [0.0, 0.5]]),
        ),
    }
    font = FontBuilder(1000, isTTF=True)
    font.setupGlyphOrder(ORDER)
    font.setupCharacterMap(CHARACTERS)
    font.setupGlyf(glyphs)
    left = {name: getattr(font.font["glyf"][name], "xMin", 0) for name in ORDER}
    left["V"] = 20  # not where its points are, so the outline moves
    font.setupHorizontalMetrics({name: (WIDTHS[name], left[name]) for name in ORDER})
    font.setupHorizontalHeader(ascent=900, descent=-200, lineGap=90)
    font.setupNameTable({"familyName": "Baryon Test", "styleName": "Regular"})
    font.setupOS2(sTypoAscender=800, sTypoDescender=-200, sTypoLineGap=100)
    font.setupPost(keepGlyphNames=False)
    font.addOpenTypeFeatures(RULES)
    pairs = KernTable_format_0()
    pairs.coverage, pairs.kernTable = 1, {("A", "V"): -70, ("V", "A"): -60, ("o", "o"): 5}
    font.font["kern"] = newTable("kern")
    font.font["kern"].version, font.font["kern"].kernTables = 0, [pairs]
    font.font["head"].created = font.font["head"].modified = 0
    font.font.recalcTimestamp = False
    font.save("baryon-test.ttf")


if __name__ == "__main__":
    main()
