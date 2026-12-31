"""Writes the tables with complex columns that `build/table_complex.rs` reads and compares, with
AstroPy 8.0.3 (roadmap 4.2.6.33).

Usage: python3 -I generate.py <this directory>

`visibilities.*` has a name and two complex columns, `gaps.*` the same two with missing values, and
`scaled.fits` a column with `TSCAL` and `TZERO`. The number in a VOTable's name is its form:
`TABLEDATA`, `BINARY` and `BINARY2`.
"""

import sys
import warnings
from pathlib import Path

import numpy as np
from astropy.io import fits
from astropy.table import MaskedColumn, Table

warnings.simplefilter("ignore")
here = Path(sys.argv[1])


def write(table, name):
    """Writes `table` in every format under `name`."""
    table.write(here / f"{name}.fits", overwrite=True)
    table.write(here / f"{name}.ecsv", overwrite=True)
    table.write(here / f"{name}.ipac", format="ascii.ipac", overwrite=True)
    for number, form in enumerate(["tabledata", "binary", "binary2"], start=1):
        path = here / f"{name}{number}.vot"
        table.write(path, format="votable", tabledata_format=form, overwrite=True)


z = np.array([1 + 2j, 3 - 4.5j, complex(np.nan, 1e300), complex(-0.0, 2), 2j, 1e-7 - 0j])
w = np.array([1 + 2j, 0.1 - 0j, complex(np.inf, -np.inf), 1 / 3, 1e16, 1e7j], np.complex64)
write(Table({"name": ["a", "b", "c", "d", "e", "f"], "z": z, "w": w}), "visibilities")
gaps = {
    "z": MaskedColumn(z, mask=[0, 1, 0, 0, 0, 0]),
    "w": MaskedColumn(w, mask=[0, 0, 0, 1, 0, 0]),
}
write(Table(gaps), "gaps")
scaled = fits.BinTableHDU.from_columns([fits.Column(name="z", format="C", array=[1 + 2j, 3 - 4j])])
scaled.header["TSCAL1"] = 2.0
scaled.header["TZERO1"] = 10.0
scaled.writeto(here / "scaled.fits", overwrite=True)
