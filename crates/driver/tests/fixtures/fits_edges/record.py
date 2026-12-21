"""Writes `hdus.fits`, a file of every kind of HDU, for `tests/build/fits_edges.rs`, which finds
its HDUs counted from the end of the file as AstroPy 8.0.3 counts them. Run it in this
directory with AstroPy: `python3 record.py`."""

import numpy as np
from astropy.io import fits

fits.HDUList(
    [
        fits.PrimaryHDU(),
        fits.ImageHDU(np.array([10, 11], dtype=np.int16)),
        fits.BinTableHDU.from_columns([fits.Column("a", "J", array=[5, 6])]),
        fits.CompImageHDU(np.arange(6, dtype=np.int16).reshape(2, 3)),
        fits.ImageHDU(np.array([20, 21], dtype=np.int16)),
    ]
).writeto("hdus.fits", overwrite=True)
assert fits.getdata("hdus.fits", -1).tolist() == [20, 21]
assert fits.getdata("hdus.fits", -2).tolist() == [[0, 1, 2], [3, 4, 5]]
assert fits.getdata("hdus.fits", -3)["a"].tolist() == [5, 6]
assert len(fits.getheader("hdus.fits", -5)) == 4
