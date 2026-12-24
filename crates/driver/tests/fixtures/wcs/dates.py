"""Records in `dates.txt` what AstroPy reads as the date of an observation, writes as its cards and
gives as the corners of each system's image: `dates.byn` prints the same.

    python dates.py  # AstroPy 8.0.3
"""

import contextlib
import io
import math
import pathlib
import re
import warnings

import numpy as np
from astropy.io import fits
from astropy.wcs import WCS

warnings.simplefilter("ignore")
here = pathlib.Path(__file__).parent


class Headers(fits.Header):
    """A header that numbers its axes, as Baryon's `WCS` takes one without `NAXIS`."""

    def __init__(self):
        super().__init__()
        self["NAXIS"] = 2


text = (here / "dates.byn").read_text().split('"""', 2)[2]
text = text.replace("from astrobaryon.wcs import WCS", "").replace("import fits", "")
text = re.sub(r"\) -> Raises\[.*\]:", "):", text).replace("fits.Header()", "Headers()")
text = re.sub(r"\.copy\(\)", "", text).replace("fits.getheader(file)", "getheader(here / file)")
names = {
    "WCS": WCS, "Headers": Headers, "getheader": fits.getheader, "here": here,
}
printed = io.StringIO()
with contextlib.redirect_stdout(printed):
    exec(compile(text + "\nmain()\n", "dates", "exec"), names)
(here / "dates.txt").write_text(printed.getvalue())
