"""Records `columns.fits` and `picked.fits`, which `made.byn` must write byte for byte, and `made.txt`,
what it prints of them, with AstroPy 8.0.3 and NumPy 2.5.5; and `arrays.txt`, the numbers of each
column as `hdu.data["flux"]` gives them, NaN where the table says that one is missing, which
`arrays.byn` prints.

Run it in this directory: `python3 record.py`. AstroPy is copyright (c) 2011-2026, The Astropy
Developers, under the BSD 3-clause license (`THIRD-PARTY-NOTICES.md`).
"""

from contextlib import redirect_stdout

import numpy as np
from astropy.io import fits

column = fits.Column
numbers = np.array([0.0, 1.5, -2.25])

every = [
    column("target", "8A", array=["M31", "M33 ", "a longer name"]),
    column(name="flux", format="E", unit="Jy", disp="F8.3", array=numbers),
    column("count", "J", null=-1, array=[2.7, -1.0, 2147483647.0]),
    column("whole", "K", array=[1, -2, 9223372036854775807]),
    column("byte", "B", array=np.array([0, 7, 255], np.uint8)),
    column("signed", "B", bzero=-128, array=np.array([-128, 0, 127], np.int8)),
    column("pixel", "I", bzero=32768, array=np.array([0, 40000, 65535], np.uint16)),
    column("large", "J", bzero=2147483648, array=np.array([0, 1, 4294967295], np.uint32)),
    column("seen", "L", array=[True, False, True]),
    column("set", "J", array=np.array([True, False, True])),
    column("lit", "L", array=np.array([0.0, 2.0, 0.5])),
    column("few", "D", array=[7.0]),
    column("fewer", "I", bzero=32768, array=[9]),
    column("none", "3A"),
    column("unseen", "L"),
]
rows = np.arange(12, dtype=np.float32).reshape(2, 6)
cells = [
    column("vector", "6E", unit="km / s", array=rows),
    column("grid", "6I", dim="(3,2)", array=rows.astype(np.int64)),
    column("wave", "C", array=np.array([1 + 2j, -0.5j], np.complex64)),
    column("phase", "2M", array=np.array([[1, 2j], [3, 4 + 1j]])),
]
header = fits.Header([("OBSERVER", "me", "who"), ("TTYPE1", "other")])

hdus = fits.HDUList([
    fits.PrimaryHDU(),
    fits.BinTableHDU.from_columns(every, header, name="every", ver=2),
    fits.BinTableHDU.from_columns(fits.ColDefs(cells), name="CELLS"),
    fits.BinTableHDU.from_columns([]),
])
hdus.writeto("columns.fits", overwrite=True)

with fits.open("columns.fits") as made, open("made.txt", "w") as shown, redirect_stdout(shown):
    columns = made["EVERY"].columns
    print(columns.names)
    print(columns.formats)
    print(columns.units)
    made["CELLS"].columns.info()
    print(made["EVERY"].header.copy(strip=True).tostring(sep="\n", padding=False))
    print(len(made["EVERY"].header))
    picked = [columns["pixel"], columns["TARGET"], made["CELLS"].columns["grid"]]
    more = column("more", "D", array=[0.5, 1.5, 2.5])
    fits.BinTableHDU.from_columns([*picked, more]).writeto("picked.fits", overwrite=True)


def numbers_of(path, ext):
    """Prints the columns of numbers of the table `ext` of `path`, a line for each."""
    with fits.open(path) as opened:
        table = opened[ext]
        for column in table.columns:
            if column.format[-1] not in "BIJKED":
                continue
            stored = np.array(table.data[column.name], np.float64)
            if column.null is not None:
                stored[np.array(table.data[column.name]) == column.null] = np.nan
            rows = stored.reshape(len(table.data), -1)
            print(column.name, *rows.shape, *[repr(float(value)) for value in rows.ravel()])


with open("arrays.txt", "w") as shown, redirect_stdout(shown):
    numbers_of("columns.fits", 1)
    numbers_of("columns.fits", 2)
    numbers_of("../fits_tables/scaled.fits", 1)
    numbers_of("../fits_tables/refused.fits", 1)
