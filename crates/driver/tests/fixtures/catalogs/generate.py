"""Writes the catalog files the build tests in `../../build/catalogs.rs` look names up in.

Run it in this directory with AstroPy 8.0.2, NumPy 2.5.5 and PyArrow: `python3 generate.py`.
It writes one small catalog in each format the lookup reads, each with AstroPy, and prints the
positions AstroPy's `Angle` reads from the sexagesimal text, which the tests expect.
"""

import numpy as np
from astropy.coordinates import Angle
from astropy.io import fits
from astropy.table import Table

# Five bright stars: names, positions as text and as degrees, Hipparcos numbers, motions,
# parallaxes, a colour column whose name is not a Baryon name, and Bayer names.
names = ["Sirius", "Canopus", "Arcturus", "Vega", "Capella"]
hip = [32349, 30438, 69673, 91262, 24608]
ra_text = ["06 45 08.917", "06 23 57.110", "14 15 39.672", "18 36 56.336", "05 16 41.359"]
dec_text = ["-16 42 58.02", "-52 41 44.38", "+19 10 56.67", "+38 47 01.28", "+45 59 52.77"]
ra = [Angle(text, unit="hourangle").degree for text in ra_text]
dec = [Angle(text, unit="deg").degree for text in dec_text]
pm_ra = [-546.01, 19.93, -1093.39, 200.94, 75.52]
pm_dec = [-1223.07, 23.24, -2000.06, 286.23, -427.11]
plx = [379.21, 10.55, 88.83, 130.23, 76.20]
colour = [0.009, 0.164, 1.239, -0.001, 0.795]
bayer = ["alf CMa", "alf Car", "alf Boo", "alf Lyr", "alf Aur"]

table = Table(
    {
        "HIP": np.array(hip, dtype=np.int32),
        "Name": names,
        "Bayer": bayer,
        "RAdeg": ra,
        "DEdeg": dec,
        "pmRA": pm_ra,
        "pmDE": pm_dec,
        "Plx": plx,
        "B-V": colour,
    }
)
table.write("bright.csv", format="ascii.csv", overwrite=True)
table.write("bright.ecsv", format="ascii.ecsv", overwrite=True)
table.write("bright.parquet", format="parquet", overwrite=True)
table.write("bright.fits", format="fits", overwrite=True)

# Two tables after an image, for the HDU numbers of issue #1996: an empty primary HDU, an image,
# and the first two and the last two stars. `Table.read` reads HDU 2 when none is named.
hdus = [fits.PrimaryHDU(), fits.ImageHDU(np.zeros((2, 2)))]
hdus += [fits.table_to_hdu(table[["Name", "RAdeg", "DEdeg"]][part]) for part in ([0, 1], [3, 4])]
fits.HDUList(hdus).writeto("hdus.fits", overwrite=True)
fits.PrimaryHDU(np.zeros((2, 2))).writeto("image.fits", overwrite=True)
print(None, list(Table.read("hdus.fits")["Name"]))
for hdu in (2, 3, -1, -2):  # `Table.read` takes no number below 0 here, and `getdata` does
    print(hdu, list(fits.getdata("hdus.fits", ext=hdu)["Name"]))

# Text positions, tab-separated, and the epoch of each row in a column.
text = Table({"name": names, "ra": ra_text, "dec": dec_text, "epoch": [2000.0] * 5})
text.write("bright.tsv", format="ascii.tab", overwrite=True)

# Fixed-width text as the CDS writes it, with no header: the Hipparcos number in characters
# 0 to 5, the right ascension as text in 7 to 18, the declination in 20 to 31, and the names,
# separated by commas, from 33 on.
with open("bright.dat", "w") as out:
    for row in range(5):
        out.write(f"{hip[row]:6d} {ra_text[row]:12s} {dec_text[row]:12s} {names[row]},{bayer[row]}\n")
fixed = Table.read(
    "bright.dat",
    format="ascii.fixed_width_no_header",
    names=["HIP", "RA", "DE", "Names"],
    col_starts=[0, 7, 20, 33],
    col_ends=[5, 18, 31, 60],
)
assert list(fixed["HIP"]) == hip, fixed

for row in range(5):
    print(names[row], repr(ra[row]), repr(dec[row]))
