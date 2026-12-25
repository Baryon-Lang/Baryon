"""Writes what AstroPy prints for the programs of this directory, `sidereal.byn`,
`patterns.byn` and `spans.byn`: each is run as Python, with `astropy` for `astrobaryon`.

    python generate.py  # AstroPy 8.0.3, NumPy 2

The Earth orientation values are those of the IERS-A table that comes with AstroPy, as Baryon's.
"""

import contextlib
import io
import pathlib
import re
import warnings

from astropy.utils import iers

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.earth_orientation_table.set(iers.IERS_A.open(iers.IERS_A_FILE))
here = pathlib.Path(__file__).parent
for name in ("sidereal", "patterns", "spans"):
    text = (here / f"{name}.byn").read_text()
    text = text.replace("astrobaryon", "astropy").replace("error.message", "str(error)")
    text = re.sub(r"-> Raises\[.*\]:", ":", text)
    printed = io.StringIO()
    with contextlib.redirect_stdout(printed):
        exec(compile(text + "\nmain()\n", name, "exec"), {})
    (here / f"{name}.txt").write_text(printed.getvalue())
