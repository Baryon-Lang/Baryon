"""What `main.byn` prints, from AstroPy 8.0.3: `python astropy_lines.py > expected.txt`.

Each line here is the line of the same place in `main.byn`, written the same way.
"""

from math import inf, nan

import numpy as np
from astropy import units as u


def show(*values):
    """Prints `values` with one space between them, each as Baryon prints it."""
    print(*[np.array2string(v) if type(v) is np.ndarray else v for v in values])


Array = np.array



def one_number():
    """Two lengths, in the unit of the first, at tolerances on either side of their distance."""
    a = 1.0 * u.km
    show(u.isclose(a, 1000.0 * u.m), u.allclose(a, 1000.0 * u.m))
    show(u.isclose(a, 1000.02 * u.m), u.isclose(a, 1000.005 * u.m))
    show(u.isclose(a, 1000.02 * u.m, rtol=1e-4), u.isclose(a, 1010.0 * u.m, atol=10.0 * u.m))
    show(u.isclose(a, 1010.0 * u.m, atol=9.0 * u.m), u.isclose(a, 1010.0 * u.m, 0.0, 1100.0 * u.cm))
    show(u.isclose(b=1000.0 * u.m, a=a, rtol=0.0), u.allclose(b=1001.0 * u.m, a=a))
    show(u.isclose(a, 1010.0 * u.m, rtol=1.0 * u.percent))
    show(u.isclose(a, (1.0 * u.km).to(u.m)), u.isclose(a.to(u.m), 1.0 * u.km))


def many():
    """Arrays of lengths and tables of them, each with another array and with one number."""
    a = Array([1.0, 2.0, 3.0, 4.0]) * u.pc
    b = Array([3.26156378, 6.6, 9.78469133, 13.1]) * u.lyr
    show(u.isclose(a, b), u.allclose(a, b), u.allclose(a, b, rtol=0.05))
    show(u.isclose(a, b, atol=0.1 * u.lyr), u.allclose(a, b, atol=0.1 * u.lyr))
    show(u.isclose(a, 3.0 * u.pc), u.allclose(a, 3.0 * u.pc), u.allclose(a, 3.0 * u.pc, 0, 2 * u.pc))
    table = Array([[1.0, 2.0], [3.0, 4.0]]) * u.arcmin
    other = Array([[60.0, 120.0], [180.0, 241.0]]) * u.arcsec
    show(u.isclose(table, other), u.allclose(table, other), u.allclose(table, other, 1e-2))
    show(u.isclose(table, 60.0 * u.arcsec), u.allclose(table, 2.5 * u.arcmin, atol=2 * u.arcmin))
    show(a, b)


def without_units():
    """Plain numbers, ratios, and numbers beside ratios."""
    show(u.isclose(1.0, 1.0 + 1e-6), u.isclose(1.0, 1.0001), u.allclose(1.0, 1.0001, 1e-3))
    show(u.isclose(Array([1.0, 2.0]), Array([1.0, 2.1])), u.allclose(Array([1.0, 1.0]), 1.0))
    show(u.isclose(50.0 * u.percent, 0.5), u.isclose(0.5, 50.0 * u.percent))
    show(u.allclose(1.0 * u.km / u.m, 1000.0), u.isclose(1.0 * u.km / u.m, 1010.0, atol=10.0))


def special_values():
    """Infinities and NaN, and a zero with no tolerance of its own."""
    a = Array([nan, inf, -inf, inf, 0.0, nan]) * u.Jy
    b = Array([nan, inf, inf, 1.0, 1e-30, 0.0]) * u.mJy
    show(u.isclose(a, b), u.isclose(a, b, equal_nan=True))
    show(u.isclose(a, b, atol=1e-9 * u.Jy))
    show(u.isclose(nan * u.K, nan * u.K), u.isclose(nan * u.K, nan * u.K, equal_nan=True))
    show(u.allclose(Array([nan, 1.0]) * u.K, Array([nan, 1.0]) * u.K, equal_nan=True))


def main():
    """Prints every section."""
    one_number()
    many()
    without_units()
    special_values()


main()
