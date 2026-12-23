"""Writes `hdus.fits`, a file of every kind of HDU, for `tests/build/fits_edges.rs`, which finds
its HDUs counted from the end of the file as AstroPy 8.0.3 counts them; and two files with an
image that has an axis of length 0, before another image and after a primary HDU with no axes.
Run it in this directory with AstroPy: `python3 record.py`."""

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

empty = np.zeros((0, 3))
fits.HDUList([fits.PrimaryHDU(empty), fits.ImageHDU(np.ones((2, 2)))]).writeto(
    "empty_then_image.fits", overwrite=True
)
fits.HDUList([fits.PrimaryHDU(), fits.ImageHDU(empty)]).writeto(
    "no_axes_then_empty.fits", overwrite=True
)
assert fits.getdata("empty_then_image.fits").shape == (0, 3)
assert fits.getdata("no_axes_then_empty.fits").shape == (0, 3)
