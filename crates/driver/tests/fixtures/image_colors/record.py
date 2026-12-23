"""Writes `colors.txt`, the reference values of `crates/driver/tests/build/image_colors.rs`. Run it
here with mpmath 1.3 or later installed.

Every value is worked out again from the standards, to 40 digits: the matrices from the
chromaticities, HSV and HSL from Python's `colorsys` in exact fractions, and CIEDE2000 from the
formulas of Sharma, Wu and Dalal (2005) with angles in radians, where the library uses degrees.
Each line is a name, then the arguments, then `=` and the results.
"""

import colorsys
import random
from fractions import Fraction

from mpmath import atan2, cbrt, cos, exp, inverse, matrix, mp, mpf, pi, sin, sqrt

mp.dps = 40


def white(x, y):
    """The XYZ of a chromaticity, with Y = 1."""
    x, y = mpf(x), mpf(y)
    return matrix([x / y, 1, (1 - x - y) / y])


D65, D50 = white("0.3127", "0.3290"), white("0.3457", "0.3585")
_columns = [white("0.64", "0.33"), white("0.30", "0.60"), white("0.15", "0.06")]
_primaries = matrix(3, 3)
for _j, _column in enumerate(_columns):
    for _i in range(3):
        _primaries[_i, _j] = _column[_i]
_weights = inverse(_primaries) * D65
TO_XYZ = matrix(3, 3)
for _i in range(3):
    for _j in range(3):
        TO_XYZ[_i, _j] = _primaries[_i, _j] * _weights[_j]
CONE = matrix([[mpf(v) for v in row.split()] for row in
               ("0.8951 0.2664 -0.1614", "-0.7502 1.7135 0.0367", "0.0389 -0.0685 1.0296")])
_from, _to = CONE * D65, CONE * D50
TO_D50 = inverse(CONE) * mp.diag([_to[i] / _from[i] for i in range(3)]) * CONE


def linear(v):
    """The light of an sRGB number."""
    size = abs(v)
    light = size / mpf("12.92") if size <= mpf("0.04045") else (
        (size + mpf("0.055")) / mpf("1.055")) ** mpf("2.4")
    return light if v >= 0 else -light


def encoded(v):
    """The sRGB number of a light."""
    size = abs(v)
    value = size * mpf("12.92") if size <= mpf("0.0031308") else (
        mpf("1.055") * size ** (1 / mpf("2.4")) - mpf("0.055"))
    return value if v >= 0 else -value


def lab(xyz, against):
    """L*, a* and b*."""
    delta = mpf(6) / 29
    x, y, z = (cbrt(v / w) if v / w > delta**3 else v / w / (3 * delta**2) + mpf(4) / 29
               for v, w in zip(xyz, against))
    return 116 * y - 16, 500 * (x - y), 200 * (y - z)


def given_white(exact):
    """A white as a program gives it, to 16 digits. Lab's a* moves by 1e-14 with the last one."""
    return [mpf(float(v)) for v in exact]


def lch(light, a, b):
    """Lightness, chroma and hue."""
    hue = atan2(b, a) * 180 / pi if a or b else mpf(0)
    return light, sqrt(a * a + b * b), hue + 360 if hue < 0 else hue


def ciede2000(one, two):
    """The CIEDE2000 difference, in radians."""
    (l1, a1, b1), (l2, a2, b2) = one, two
    c = (sqrt(a1**2 + b1**2) + sqrt(a2**2 + b2**2)) / 2
    g = (1 - sqrt(c**7 / (c**7 + mpf(25) ** 7))) / 2
    a1, a2 = a1 * (1 + g), a2 * (1 + g)
    c1, c2 = sqrt(a1**2 + b1**2), sqrt(a2**2 + b2**2)
    h1 = atan2(b1, a1) % (2 * pi) if a1 or b1 else mpf(0)
    h2 = atan2(b2, a2) % (2 * pi) if a2 or b2 else mpf(0)
    if c1 * c2 == 0:
        dh, h = mpf(0), h1 + h2
    else:
        dh, h = h2 - h1, (h1 + h2) / 2
        if abs(dh) > pi:
            h = h + pi if h1 + h2 < 2 * pi else h - pi
            dh = dh - 2 * pi if dh > 0 else dh + 2 * pi
    l, c, turn = (l1 + l2) / 2, (c1 + c2) / 2, pi / 180
    t = (1 - mpf("0.17") * cos(h - 30 * turn) + mpf("0.24") * cos(2 * h)
         + mpf("0.32") * cos(3 * h + 6 * turn) - mpf("0.20") * cos(4 * h - 63 * turn))
    sl = 1 + mpf("0.015") * (l - 50) ** 2 / sqrt(20 + (l - 50) ** 2)
    sc, sh = 1 + mpf("0.045") * c, 1 + mpf("0.015") * c * t
    rt = -sin(60 * turn * exp(-(((h / turn - 275) / 25) ** 2))) * 2 * sqrt(
        c**7 / (c**7 + mpf(25) ** 7))
    dl, dc, dh = (l2 - l1) / sl, (c2 - c1) / sc, 2 * sqrt(c1 * c2) * sin(dh / 2) / sh
    return sqrt(dl**2 + dc**2 + dh**2 + rt * dc * dh)


def main():
    """Writes the file."""
    source = random.Random(4821)
    colors = [(a, b, c) for a in (0.0, 0.5, 1.0) for b in (0.0, 0.5, 1.0) for c in (0.0, 0.5, 1.0)]
    colors += [(0.0031308, 0.04045, 0.04046), (1e-9, 0.003, 0.0), (0.999999, 1.0, 0.999999)]
    colors += [tuple(source.random() for _ in range(3)) for _ in range(60)]
    wide = colors + [tuple(source.uniform(-0.5, 2.0) for _ in range(3)) for _ in range(20)]
    lines = []

    def line(name, given, results):
        given = " ".join(repr(float(v)) for v in given)
        lines.append(f"{name} {given} = " + " ".join(repr(float(v)) for v in results))

    for color in wide:
        exact = matrix([mpf(v) for v in color])
        line("linear", color, [linear(v) for v in exact])
        line("encoded", color, [encoded(v) for v in exact])
        xyz = TO_XYZ * exact
        line("xyz", color, xyz)
        line("rgb", color, inverse(TO_XYZ) * exact)
        line("d50", color, TO_D50 * exact)
        line("d65", color, inverse(TO_D50) * exact)
        line("lab65", color, lab(exact, given_white(D65)))
        line("lab50", color, lab(exact, given_white(D50)))
        line("lch", (color[0] * 100, color[1] * 200 - 100, color[2] * 200 - 100),
             lch(*(mpf(v) for v in (color[0] * 100, color[1] * 200 - 100, color[2] * 200 - 100))))
        around = (color[0] * 100, abs(color[1]) * 100, color[2] * 360)
        light, chroma, hue = (mpf(v) for v in around)
        line("polar", around, (light, chroma * cos(hue * pi / 180), chroma * sin(hue * pi / 180)))
    for color in colors:
        exact = [Fraction(v) for v in color]
        hue, saturation, value = colorsys.rgb_to_hsv(*exact)
        line("hsv", color, (360 * Fraction(hue), saturation, value))
        top, bottom = max(exact), min(exact)
        room = 1 - abs(top + bottom - 1)
        line("hsl", color, (360 * Fraction(hue), (top - bottom) / room if top > bottom else 0,
                            (top + bottom) / 2))
        inks = [(top - v) / top for v in exact] if top else [0, 0, 0]
        line("cmyk", color, (*inks, 1 - top))
    pairs = [((50.0, 0.0, 0.0), (50.0, 0.0, 0.0)), ((0.0, 0.0, 0.0), (100.0, 0.0, 0.0)),
             ((50.0, 0.0, 0.0), (50.0, 3.0, -4.0)), ((50.0, 20.0, 1.0), (60.0, 20.0, -1.0)),
             ((50.0, 2.5, 0.0), (50.0, -2.5, 0.1)), ((50.0, 2.5, 0.0), (50.0, -2.5, -0.1)),
             ((30.0, 5.0, -60.0), (35.0, -5.0, -70.0))]
    for _ in range(80):
        one = (source.uniform(0, 100), source.uniform(-90, 90), source.uniform(-90, 90))
        reach = source.choice((1, 10, 90))
        pairs.append((one, tuple(v + source.uniform(-reach, reach) for v in one)))
    for one, two in pairs:
        line("difference", one + two, [ciede2000([mpf(v) for v in one], [mpf(v) for v in two])])
    with open("colors.txt", "w") as out:
        print(*lines, sep="\n", file=out)


main()
