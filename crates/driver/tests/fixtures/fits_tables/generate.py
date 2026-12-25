"""Writes the FITS binary tables the build tests in `../../build/fits_tables.rs` read.

Run it in this directory with AstroPy 8.0.2 and NumPy 2.5.5: `python3 generate.py`. Every
file is written by `astropy.io.fits`, so the tests check Baryon against AstroPy's own bytes;
`README.md` says what each file holds and what AstroPy reads from it.
"""

import numpy as np
from astropy.io import fits
from astropy.table import MaskedColumn, Table


def table(columns, name):
    """A binary table HDU named `name` holding `columns`."""
    return fits.BinTableHDU.from_columns(columns, name=name)


def write(path, *hdus):
    """Writes an empty primary HDU, then `hdus`, to `path`."""
    fits.HDUList([fits.PrimaryHDU(), *hdus]).writeto(path, overwrite=True)


# A small star catalog: text names, positions, a magnitude with a NaN, a Hipparcos number with
# a missing value marked by `TNULL`, and a flag.
write(
    "catalog.fits",
    table(
        [
            fits.Column(name="NAME", format="12A", array=["Sirius", "Canopus", "", "Vega"]),
            fits.Column(
                name="RA",
                format="D",
                unit="deg",
                array=[101.28715533, 95.98795783, 213.9153003, 279.23473479],
            ),
            fits.Column(
                name="DEC",
                format="D",
                unit="deg",
                array=[-16.71611586, -52.69566138, 19.18240916, 38.78368896],
            ),
            fits.Column(name="VMAG", format="E", array=[-1.46, -0.74, np.nan, 0.03]),
            fits.Column(name="HIP", format="J", null=-1, array=[32349, 30438, -1, 91262]),
            fits.Column(name="SEEN", format="L", array=[True, False, True, True]),
        ],
        "CATALOG",
    ),
)

# One column of every fixed-size type code, three rows each, the unsigned and signed-byte
# columns stored with AstroPy's `TZERO`.
write(
    "types.fits",
    table(
        [
            fits.Column(name="L", format="L", array=[True, False, True]),
            fits.Column(name="X", format="X", array=np.array([[1], [0], [1]], dtype=bool)),
            fits.Column(name="B", format="B", array=np.array([0, 200, 255], dtype=np.uint8)),
            fits.Column(name="I", format="I", array=np.array([-32768, 0, 32767], dtype=np.int16)),
            fits.Column(
                name="J", format="J", array=np.array([-2147483648, 7, 2147483647], dtype=np.int32)
            ),
            fits.Column(
                name="K",
                format="K",
                array=np.array([-9223372036854775808, -5, 9223372036854775807], dtype=np.int64),
            ),
            fits.Column(name="A", format="5A", array=["abc", "", "hello"]),
            fits.Column(name="E", format="E", array=np.array([1.5, -0.25, 3.0e38], dtype=np.float32)),
            fits.Column(name="D", format="D", array=[1.0e-300, -2.5, 6.02214076e23]),
            fits.Column(name="U2", format="I", bzero=32768, array=np.array([0, 40000, 65535], dtype=np.uint16)),
            fits.Column(
                name="U4",
                format="J",
                bzero=2147483648,
                array=np.array([0, 3000000000, 4294967295], dtype=np.uint32),
            ),
            fits.Column(
                name="U8",
                format="K",
                bzero=9223372036854775808,
                array=np.array([0, 10000000000000000000, 18446744073709551615], dtype=np.uint64),
            ),
            fits.Column(name="S1", format="B", bzero=-128, array=np.array([-128, -1, 127], dtype=np.int8)),
        ],
        "TYPES",
    ),
)

# Scaled columns: whole numbers stored with `TSCAL` and `TZERO`, which read as floats, and one
# whose missing value is marked by `TNULL`.
scaled = table(
    [
        fits.Column(name="TEMP", format="I", array=np.array([0, 150, -75], dtype=np.int16)),
        fits.Column(name="COUNT", format="I", null=-99, array=np.array([5, -99, 12], dtype=np.int16)),
        fits.Column(name="FLUX", format="E", array=np.array([0.0, 1.0, 5.0], dtype=np.float32)),
    ],
    "SCALED",
)
# AstroPy scales a column's values when it writes them, so the stored numbers are written
# first and the scaling cards added after, which leaves the stored numbers as they are.
scaled.header.insert("TFORM1", ("TSCAL1", 0.01), after=True)
scaled.header.insert("TSCAL1", ("TZERO1", 100.0), after=True)
scaled.header.insert("TFORM3", ("TSCAL3", 2.0), after=True)
scaled.header.insert("TSCAL3", ("TZERO3", 1.0), after=True)
write("scaled.fits", scaled)

# Columns a frame does not read: a vector of three floats per row, a complex number, a
# variable-length array, an array of strings, and a bit field of 12 bits.
write(
    "refused.fits",
    table(
        [
            fits.Column(name="ID", format="J", array=[1, 2]),
            fits.Column(name="VEC", format="3E", array=[[1, 2, 3], [4, 5, 6]]),
            fits.Column(name="Z", format="C", array=[1 + 2j, 3 - 4j]),
            fits.Column(name="VLA", format="PJ()", array=np.array([[1, 2], [3]], dtype=object)),
            fits.Column(name="WORDS", format="6A", dim="(3,2)", array=[["ab", "cd"], ["ef", "gh"]]),
            fits.Column(name="BITS", format="12X", array=np.zeros((2, 12), dtype=bool)),
        ],
        "REFUSED",
    ),
)

# A primary image, then an image extension, then two tables: `getdata` reads the table it is
# pointed at, and an image where a table is wanted is an error.
fits.HDUList(
    [
        fits.PrimaryHDU(np.arange(6, dtype=np.int16).reshape(2, 3)),
        fits.ImageHDU(np.zeros((2, 2), dtype=np.float32), name="SCI"),
        table([fits.Column(name="ID", format="J", array=[1, 2, 3])], "FIRST"),
        table([fits.Column(name="ID", format="J", array=[10, 20])], "SECOND"),
    ]
).writeto("several.fits", overwrite=True)

# Rows of 4,012 bytes, a hundred of them, so the reader's 256 KiB chunks end inside the table.
rows = 100
write(
    "wide.fits",
    table(
        [
            fits.Column(name="PAD", format="4000A", array=[f"row {row}" for row in range(rows)]),
            fits.Column(name="VALUE", format="D", array=[row * 0.5 for row in range(rows)]),
            fits.Column(name="ID", format="J", array=[row * 1000 - 7 for row in range(rows)]),
        ],
        "WIDE",
    ),
)

# A table with no rows.
write("empty.fits", table([fits.Column(name="ID", format="J", array=[])], "EMPTY"))

# Unsigned columns with a missing value, as `Table.write` marks one: by a `TNULL` that is the
# value, 999999 or as much of it as the type holds, though the column is stored shifted.
unsigned = Table()
for name, kind, values in [
    ("U2", np.uint16, [65535, 0, 0, 16960]),
    ("U4", np.uint32, [4294967295, 0, 0, 999998]),
    ("U8", np.uint64, [18446744073709551615, 0, 0, 999998]),
]:
    unsigned[name] = MaskedColumn(np.array(values, kind), mask=[False, True, False, False])
unsigned.write("unsigned.fits", overwrite=True)
for name in unsigned.colnames:
    assert Table.read("unsigned.fits")[name].tolist() == unsigned[name].tolist()
