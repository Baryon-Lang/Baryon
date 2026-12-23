"""Writes the FITS files the build tests in `../../build/fits_tables_write.rs` expect Baryon to
write, byte for byte, and checks what AstroPy reads back from each.

Run it in this directory with AstroPy 8.0.3 and NumPy 2: `python3 generate.py`. Where AstroPy
writes a column correctly, the file is AstroPy's own `Table.write`. Where it does not, for an
`i8`, a missing `bool` and a missing whole number whose `TNULL` AstroPy cuts or lets collide
with a value, the file is built with `fits.Column` as the FITS standard stores those columns,
which is what Baryon writes; `README.md` says which file is which.
"""

import warnings

import numpy as np
from astropy.io import fits
from astropy.table import MaskedColumn, Table

warnings.simplefilter("ignore")


def same(path, expected):
    """Checks that AstroPy reads `path` back as the columns `expected`, a dict of lists in
    which `None` is a missing value. `Table.read` masks a NaN and an empty text, so those may
    read masked."""
    read = Table.read(path)
    for name, values in expected.items():
        column = read[name]
        for row, value in enumerate(values):
            masked = np.ma.is_masked(column[row])
            if value is None:
                assert masked, (path, name, row)
            elif value == "" or (isinstance(value, (float, np.floating)) and np.isnan(value)):
                assert masked or np.isnan(column[row]), (path, name, row)
            else:
                assert not masked and column[row] == value, (path, name, row, column[row])


# Every type with no missing value, each at its extremes, as AstroPy's `Table.write` writes it.
types = Table()
types["F64"] = np.array([1.5, -0.0, np.inf, 1e-308, np.nan])
types["F32"] = np.array([1.5, -0.0, -np.inf, 3.4e38, np.nan], dtype=np.float32)
types["I16"] = np.array([0, -32768, 32767, 1, -1], dtype=np.int16)
types["I32"] = np.array([0, -2147483648, 2147483647, 1, -1], dtype=np.int32)
types["I64"] = np.array([0, -(2**63), 2**63 - 1, 1, -1], dtype=np.int64)
types["U8"] = np.array([0, 255, 1, 2, 3], dtype=np.uint8)
types["U16"] = np.array([0, 65535, 1, 32768, 32767], dtype=np.uint16)
types["U32"] = np.array([0, 2**32 - 1, 1, 2**31, 2**31 - 1], dtype=np.uint32)
types["U64"] = np.array([0, 2**64 - 1, 1, 2**63, 2**63 - 1], dtype=np.uint64)
types["FLAG"] = [True, False, True, True, False]
types["NAME"] = ["Sirius", "", "Vega", "a b", "it's"]
types.write("types.fits", overwrite=True)
same("types.fits", {name: list(types[name]) for name in types.colnames})

# Missing values AstroPy writes as Baryon does: NaN in a float column, empty text, and
# `TNULL = 999999` in 32- and 64-bit columns that hold no 999999.
missing = Table()
missing["F64"] = MaskedColumn([1.5, 0.0, 2.5], mask=[False, True, False])
missing["F32"] = MaskedColumn(
    np.array([1.5, 0.0, 2.5], dtype=np.float32), mask=[False, True, False]
)
missing["I32"] = MaskedColumn(np.array([7, 0, -7], dtype=np.int32), mask=[False, True, False])
missing["I64"] = MaskedColumn(np.array([0, 5, 6], dtype=np.int64), mask=[True, False, False])
missing["NAME"] = MaskedColumn(["Deneb", "", "Altair"], mask=[False, True, False])
missing.write("missing.fits", overwrite=True)
same(
    "missing.fits",
    {
        "F64": [1.5, None, 2.5],
        "F32": [1.5, None, 2.5],
        "I32": [7, None, -7],
        "I64": [None, 5, 6],
        "NAME": ["Deneb", None, "Altair"],
    },
)

# The columns AstroPy writes so that they do not read back, as the FITS standard stores them.
departures = fits.BinTableHDU.from_columns(
    [
        fits.Column(name="I8", format="B", bzero=-128, array=np.array([1, -2, 127, -128])),
        fits.Column(name="SEEN", format="L", array=[True, False, False, True]),
        fits.Column(
            name="I16", format="I", null=-32768, array=np.array([5, -32768, 999, 0], np.int16)
        ),
        fits.Column(name="U8", format="B", null=0, array=np.array([1, 0, 255, 7], np.uint8)),
        fits.Column(
            name="TAKEN",
            format="J",
            null=-2147483648,
            array=np.array([999999, -2147483648, 3, 4], np.int32),
        ),
    ]
)
fits.HDUList([fits.PrimaryHDU(), departures]).writeto("departures.fits", overwrite=True)
# `fits.Column` writes no null logical, so the second row's `SEEN` is made the byte 0 after:
# the data starts at byte 5,760, after two header blocks, and a row is 9 bytes with `SEEN` at 1.
with open("departures.fits", "r+b") as file:
    file.seek(5760 + 9 + 1)
    file.write(b"\0")
same(
    "departures.fits",
    {
        "I8": [1, -2, 127, -128],
        "I16": [5, None, 999, 0],
        "U8": [1, None, 255, 7],
        "TAKEN": [999999, None, 3, 4],
    },
)
with fits.open("departures.fits", logical_as_bytes=True) as hdus:
    assert list(hdus[1].data["SEEN"]) == [b"T", b"", b"F", b"T"]

# A small or unsigned type that may be missing. AstroPy compares a column's `TNULL` with the
# value `TZERO` shifted, so it finds no missing value in a shifted column: each is stored in the
# next wider signed type, unshifted, but for the `u64`, which has none, and whose missing value
# AstroPy reads as a number.
shifted = fits.BinTableHDU.from_columns(
    [
        fits.Column(
            name="I8", format="I", null=-32768, array=np.array([1, -32768, -128], np.int16)
        ),
        fits.Column(
            name="U16", format="J", null=999999, array=np.array([50000, 999999, 0], np.int32)
        ),
        fits.Column(
            name="U32",
            format="K",
            null=-(2**63),
            array=np.array([2**32 - 1, -(2**63), 999999], np.int64),
        ),
        fits.Column(
            name="U64",
            format="K",
            null=1000000,
            bzero=2**63,
            array=np.array([2**64 - 1, 2**63 + 1000000, 999999], np.uint64),
        ),
    ]
)
fits.HDUList([fits.PrimaryHDU(), shifted]).writeto("shifted.fits", overwrite=True)
same(
    "shifted.fits",
    {
        "I8": [1, None, -128],
        "U16": [50000, None, 0],
        "U32": [2**32 - 1, None, 999999],
        "U64": [2**64 - 1, 2**63 + 1000000, 999999],
    },
)

# A table with no rows.
empty = Table()
empty["ID"] = np.zeros(0, dtype=np.int32)
empty.write("empty.fits", overwrite=True)
