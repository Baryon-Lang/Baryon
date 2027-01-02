"""The lines of `main.byn` in Python, with AstroPy 8.0.3: writes `expected.txt`."""

import os
import tempfile

import numpy as np
from astropy.io import fits


def write(path):
    """Writes a file of a primary HDU, the two versions of an image and a table, each
    with a name."""
    photons = np.array([(0.5, 7), (1.25, 9)], dtype=[("TIME", "f8"), ("PI", "i4")])
    science = fits.ImageHDU(np.array([[1.5, 2.5], [3.5, 4.5]]), name="sci")
    science.header["EXPTIME"] = 30.0
    table = fits.BinTableHDU(photons, name="EVENTS")
    second = fits.ImageHDU(-science.data, name="sci", ver=2)
    fits.HDUList([fits.PrimaryHDU(), second, science, table]).writeto(path, overwrite=True)


def show(path):
    """Prints what `getdata`, `getheader` and `getval` give for names."""
    print(fits.getdata(path, "SCI").sum())
    events = fits.getdata(path, "events")
    print(events["TIME"].sum(), events["PI"].max())
    print(fits.getheader(path, extname="EVENTS")["NAXIS2"])
    print(fits.getval(path, "EXPTIME", "sci"))
    data, header = fits.getdata(path, "sci", header=True)
    print(data[1, 1], header["EXTNAME"])
    print(len(fits.getheader(path, "PRIMARY")) > 3)


os.chdir(tempfile.mkdtemp())
for name in ["named.fits", "named.fits.gz"]:
    write(name)
    show(name)
for name in ["ERR", "GTI"]:
    try:
        fits.getdata("named.fits", name)
    except KeyError as missing:
        print(missing)
