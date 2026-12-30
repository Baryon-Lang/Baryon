"""Writes `text.byn`, quantities with `precision=`, units as VOUnits and the kinds of units and
quantities, and `text.txt`, what AstroPy 8.0.3 prints for it: `python record_text.py`, in this
folder. The units that the two write differently on purpose are left out: Baryon keeps every digit of
a number in front of a unit, where AstroPy keeps eight, and quotes a name that VOUnits does not
have, where AstroPy raises an error, or writes `dB` as it is."""

import warnings

import astropy.units as u
from record_fits import UNITS

VALUES = """1.5 1.23456 -2.5 0.0 -0.0 3.3333333333333335e-10 123456789.0 99999999.99999999 1e8
0.0001 0.00009999999 -1e300 5e-324 nan inf -inf 1234567.0 2 0.045"""
DIFFERENT = ["u.earthMass", "u.dB", "u.cycle", "u.ST", "u.AB"]
UNITS_NAMED = [name for name in UNITS.replace("\n", "; ").split("; ") if name not in DIFFERENT]
KINDS = """u.J; u.km / u.s; 3.0 * u.km; u.m**-2; 0.62 * u.barn * u.Mpc; u.m**7; u.deg_C
2.0 * u.dimensionless_unscaled; u.Jy; Array([1.0, 2.0]) * u.K; u.J.physical_type"""

program = '''"""Units and quantities as text (roadmap 3.35.15), written by `record_text.py`."""

from astrobaryon import units as u
from math import inf, nan


def main() -> Raises[None, ValueError]:
    """Prints each text."""
'''
printed = ""
for value in VALUES.split():
    for digits in (0, 1, 3, 9):
        program += f"    print(({value} * u.km / u.s).to_string(precision={digits}))\n"
        printed += (float(value) * u.km / u.s).to_string(precision=digits) + "\n"
program += "    print((2.5 * u.one).to_string(precision=2))\n"
printed += (2.5 * u.one).to_string(precision=2) + "\n"
for name in UNITS_NAMED:
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            text = eval(name).to_string("vounit")
        except ValueError:
            continue
    program += f'    print(({name}).to_string("vounit"))\n'
    printed += text + "\n"
for kind in KINDS.replace("\n", "; ").split("; "):
    program += f"    print(repr(u.get_physical_type({kind})))\n"
    kind = kind.replace("Array(", "u.Quantity(")
    printed += repr(u.get_physical_type(eval(kind))) + "\n"
with open("text.byn", "w") as file:
    file.write(program)
with open("text.txt", "w") as file:
    file.write(printed)
