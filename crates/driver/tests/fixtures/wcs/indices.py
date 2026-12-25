"""Writes `indices.txt`, what AstroPy prints for `indices.byn`.

    python indices.py  # AstroPy 8.0.3, NumPy 2
"""

import contextlib
import pathlib
import re
import warnings

from astropy.io import fits
from astropy.wcs import WCS
from numpy import array as Array

warnings.simplefilter("ignore")
here = pathlib.Path(__file__).parent
program = (here / "indices.byn").read_text()
program = "from __future__ import annotations\n" + program.split('"""', 2)[2]
program = program.replace("import fits\n", "")
program = program.replace("kind.copy()", "kind").replace("name.copy()", "name")
program = re.sub(r"from astrobaryon.*\n", "", program)
with contextlib.chdir(here), (here / "indices.txt").open("w") as out:
    with contextlib.redirect_stdout(out):
        exec(program + "\nmain()\n", {"fits": fits, "WCS": WCS, "Array": Array})
