"""Writes `cells.txt`: each cell of `cells.byn` and the right ascension AstroPy's `Angle` reads
from it in degrees and in hour angles, in degrees, or `error`. Run `python3 cells.py` in this
directory. A plain number is read as one, as a catalog reads it.
"""

import re
import warnings

from astropy.coordinates import Angle


def read(cell: str, unit: str) -> str:
    """The degrees of `cell` in `unit`, or `error`."""
    try:
        value = float(cell)
    except ValueError:
        value = cell
    try:
        return repr(float(Angle(value, unit=unit).deg))
    except ValueError:
        return "error"


warnings.simplefilter("ignore")
with open("cells.byn") as program:
    listed = program.read().split("cells = [")[1].split("]")[0]
with open("cells.txt", "w") as out:
    for cell in re.findall(r'"([^"]*)"', listed):
        out.write(f"{cell} | {read(cell, 'deg')} | {read(cell, 'hourangle')}\n")
