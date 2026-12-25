"""Writes the ASCII tables `ascii.fits`, `ascii.fits.gz` and `damaged.fits`, and `ascii.txt`, what
AstroPy 8.0.3 reads in them: `python record_ascii.py`, in this folder."""

import gzip
import warnings

from astropy.io import fits

warnings.simplefilter("ignore")


def table(name, columns, rows, width):
    """The HDU of the ASCII table `name`: `columns` holds each one's cards, and `rows` its lines,
    `width` characters each."""
    header = fits.Header([("XTENSION", "TABLE"), ("BITPIX", 8), ("NAXIS", 2)])
    header["NAXIS1"], header["NAXIS2"] = width, len(rows)
    header["PCOUNT"], header["GCOUNT"], header["TFIELDS"] = 0, 1, len(columns)
    for number, column in enumerate(columns, 1):
        for key, value in column.items():
            header[f"{key}{number}"] = value
    header["EXTNAME"] = name
    data = "".join(row.ljust(width) for row in rows).encode()
    return header.tostring().encode() + data.ljust(-(-len(data) // 2880) * 2880)


STARS = table(
    "STARS",
    [
        {"TTYPE": "NAME", "TBCOL": 1, "TFORM": "A9"},
        {"TTYPE": "GRADE", "TBCOL": 10, "TFORM": "A1"},
        {"TTYPE": "RA", "TBCOL": 11, "TFORM": "F9.5", "TUNIT": "deg"},
        {"TTYPE": "DE", "TBCOL": 21, "TFORM": "F9.5", "TUNIT": "deg"},
        {"TTYPE": "N", "TBCOL": 31, "TFORM": "I4", "TNULL": "-99"},
        {"TTYPE": "HD", "TBCOL": 36, "TFORM": "I6"},
        {"TTYPE": "ID", "TBCOL": 43, "TFORM": "I12"},
        {"TTYPE": "FLUX", "TBCOL": 56, "TFORM": "E12.5", "TUNIT": "Jy", "TNULL": "N/A"},
        {"TTYPE": "MASS", "TBCOL": 69, "TFORM": "D20.12"},
        {"TTYPE": "TEMP", "TBCOL": 90, "TFORM": "I4", "TSCAL": 10.0, "TZERO": 5.0},
    ],
    [
        "Sirius   A101.28715 -16.71612   12  48915   1234567890  1.50000E+01  2.063000000000D+00   994",
        "Vega     B279.23473  38.78369  -99 172167  -9876543210        N/A   -2.135000000000D-01   960",
        "M31      C 10.68471  41.26875    0    224            1       +2.5E3              1.5      365",
        'x" \'y\'   D    .5       -0.25  999       0 99999999999          -1               7D2         4',
    ],
    95,
)
SHORT = table("SHORT", [{"TTYPE": "A", "TBCOL": 2, "TFORM": "I3"}], ["  1", "  2", " -3"], 5)
EMPTY = table("EMPTY", [{"TTYPE": "A", "TBCOL": 1, "TFORM": "F8.2"}], [], 8)
WRONG = table("WRONG", [{"TTYPE": "A", "TBCOL": 1, "TFORM": "I3"}], [" 1", "x2", "  "], 3)
OUTSIDE = table("OUTSIDE", [{"TTYPE": "A", "TBCOL": 2, "TFORM": "I3"}], [" 1"], 3)
FARTHEST = table("FARTHEST", [{"TTYPE": "A", "TBCOL": -(2**63), "TFORM": "I3"}], [" 1"], 3)

primary = fits.Header([("SIMPLE", True), ("BITPIX", 8), ("NAXIS", 0), ("EXTEND", True)])
start = primary.tostring().encode()
with open("ascii.fits", "wb") as file:
    file.write(start + STARS + SHORT + EMPTY)
with open("ascii.fits.gz", "wb") as file:
    file.write(gzip.compress(start + STARS + SHORT + EMPTY, mtime=0))
with open("damaged.fits", "wb") as file:
    file.write(start + WRONG + OUTSIDE + FARTHEST)

lines = []
for name in ["ascii.fits", "ascii.fits.gz"]:
    with fits.open(name) as file:
        stars = file[1].data
        for row in stars:
            texts = [str(row[key]) for key in ["NAME", "GRADE", "RA", "DE", "HD", "ID"]]
            lines.append(" ".join(texts))
            lines.append(" ".join(repr(float(row[key])) for key in ["FLUX", "MASS", "TEMP"]))
        lines.append(str(file[2].data["A"].tolist()))
        lines.append(str(len(file[3].data)))
with open("ascii.txt", "w") as file:
    file.write("\n".join(lines) + "\n")
