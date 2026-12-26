"""Writes `hdus.fits`, a file of every kind of HDU, for `tests/build/fits_edges.rs`, which finds
its HDUs counted from the end of the file as AstroPy 8.0.3 counts them; and two files with an
image that has an axis of length 0, before another image and after a primary HDU with no axes;
and `no_axes_with_pcount.fits`, whose HDU 1 has no axes, and so no data, but a `PCOUNT` of 3.
Run it in this directory with AstroPy: `python3 record.py`."""

import io
from pathlib import Path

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

# AstroPy writes no such header, so its bytes are put before those of an image and a table.
cards = ["XTENSION= 'IMAGE   '", "BITPIX  =                    8", "NAXIS   =                    0"]
cards += ["PCOUNT  =                    3", "GCOUNT  =                    1", "END"]
rest = fits.HDUList(
    [
        fits.PrimaryHDU(),
        fits.ImageHDU(np.array([1, 2, 3, 4], dtype=np.uint8)),
        fits.BinTableHDU.from_columns([fits.Column("a", "J", array=[5, 6])]),
    ]
)
written = io.BytesIO()
rest.writeto(written)
whole = written.getvalue()
header = "".join(card.ljust(80) for card in cards).ljust(2880).encode()
Path("no_axes_with_pcount.fits").write_bytes(whole[:2880] + header + whole[2880:])
assert fits.getdata("no_axes_with_pcount.fits", 2).tolist() == [1, 2, 3, 4]
assert fits.getdata("no_axes_with_pcount.fits", 3)["a"].tolist() == [5, 6]
fits.info("no_axes_with_pcount.fits")
