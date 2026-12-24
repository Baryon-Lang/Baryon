"""Writes what AstroPy prints for each program of this directory, the lines of its guide's pages on
coordinates and time: each is run as Python, with `astropy` for `astrobaryon`.

    python generate.py  # AstroPy 8.0.3, NumPy 2

The Earth orientation values are those of the IERS-A table that comes with AstroPy, as Baryon's.
"""

import __future__
import contextlib
import io
import pathlib
import re
import warnings

import numpy as np
from astropy import log, units
from astropy.time import ScaleValueError
from astropy.utils import iers

warnings.simplefilter("ignore")
log.disabled = True
iers.conf.auto_download = False
iers.earth_orientation_table.set(iers.IERS_A.open(iers.IERS_A_FILE))
here = pathlib.Path(__file__).parent
for path in sorted(here.glob("*.byn")):
    text = path.read_text().replace("astrobaryon", "astropy")
    text = text.replace("\nimport fits\n", "\nfrom astropy.io import fits\n")
    # Python's `math` takes no angle; NumPy's functions of the same names do.
    text = text.replace("\nfrom math import cos, sin, tan\n", "\nfrom numpy import cos, sin, tan\n")
    # AstroPy raises errors of its own for a wrong unit, `ValueError`s among them but not all.
    text = text.replace("except ValueError", "except (ValueError, TypeError, *errors)")
    text = re.sub(r"-> Raises\[.*\]:", ":", text)
    names = {"Array": np.array, "f64": float, "errors": (units.UnitsError, ScaleValueError)}
    printed = io.StringIO()
    # The names of Baryon's types mean nothing to Python: annotations are not run.
    with contextlib.redirect_stdout(printed):
        code = compile(text + "\nmain()\n", path.name, "exec", __future__.annotations.compiler_flag)
        exec(code, names)
    path.with_suffix(".txt").write_text(printed.getvalue())
