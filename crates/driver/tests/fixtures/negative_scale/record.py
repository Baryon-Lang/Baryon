"""Writes `table.fits` and `image.fits`, whose stored zeros have a negative scale, and prints
what AstroPy reads from them."""

import numpy as np
from astropy.io import fits

stored = np.array([0, 3, -4], dtype=np.int16)

table = fits.BinTableHDU.from_columns(
    [
        fits.Column(name=name, format="I", array=stored)
        for name in ("plain", "moved")
    ]
)
table.header["TSCAL1"] = -2.0
table.header["TSCAL2"] = -2.0
table.header["TZERO2"] = 1.0
fits.HDUList([fits.PrimaryHDU(), table]).writeto("table.fits", overwrite=True)

image = fits.PrimaryHDU(stored)
image.header["BSCALE"] = -2.0
image.writeto("image.fits", overwrite=True, output_verify="ignore")

rows = fits.getdata("table.fits", 1)
print(rows["plain"], rows["moved"])
print(fits.getdata("image.fits"), fits.getdata("image.fits").dtype)
