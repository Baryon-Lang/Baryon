"""Makes ascii.fits, wide.fits and back.fits with AstroPy 8.0.3, as made.byn makes them.

    python3 record.py

AstroPy fails on, or writes wrongly, what copied.fits holds: columns of the formats of a binary
table, a column of one with TNULL, and unsigned numbers, so that file has no recording.
"""

import numpy as np
from astropy.io import fits

columns = [
    fits.Column(name="target", format="A8", array=["M31", "M33", "verylongname"]),
    fits.Column(name="flux", format="F8.3", unit="Jy", array=[1.5, -0.25, 33.33333]),
    fits.Column(name="counts", format="I6", null=-2, disp="I6", array=[1, -2, 333]),
]
table = fits.TableHDU.from_columns(columns, name="catalog")
fits.HDUList([fits.PrimaryHDU(), table]).writeto("ascii.fits", overwrite=True)
numbers = np.array([1.5, -0.25, 1e10, np.nan, np.inf, 1.23456789012345678e-120])
wide = fits.TableHDU.from_columns([
    fits.Column(name="e", format="E15.7", array=numbers),
    fits.Column(name="d", format="D25.17", array=numbers),
    fits.Column(name="f", format="F20.2", start=45, array=numbers[:1]),
    fits.Column(name="t", format="A3", start=70, array=["a"]),
])
wide.writeto("wide.fits", overwrite=True)
columns[2] = fits.Column(name="counts", format="J", null=-2, disp="I6", array=[1, -2, 333])
back = fits.BinTableHDU.from_columns(columns, name="catalog")
back.writeto("back.fits", overwrite=True)
