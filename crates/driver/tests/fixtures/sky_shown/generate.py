"""Writes what AstroPy prints for the programs of this directory, `values.byn`, `positions.byn`
and `arithmetic.byn`: each is run as Python, with `astropy` for `astrobaryon` and NumPy's arrays for
Baryon's.

    python generate.py  # AstroPy 8.0.3, NumPy 2

The Earth orientation values are those of the IERS-A table that comes with AstroPy, as Baryon's.
"""

import contextlib
import io
import pathlib
import re
import warnings

import numpy as np
from astropy.utils import iers

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.earth_orientation_table.set(iers.IERS_A.open(iers.IERS_A_FILE))
here = pathlib.Path(__file__).parent
for name in ("values", "positions", "arithmetic"):
    text = (here / f"{name}.byn").read_text()
    text = text.replace("astrobaryon", "astropy").replace("Array.linspace", "np.linspace")
    text = re.sub(r"\bArray\(\[", "np.array([", text)
    text = re.sub(r"-> Raises\[.*\]:", ":", text)
    printed = io.StringIO()
    with contextlib.redirect_stdout(printed):
        exec(compile(text + "\nmain()\n", name, "exec"), {"np": np})
    (here / f"{name}.txt").write_text(printed.getvalue())
