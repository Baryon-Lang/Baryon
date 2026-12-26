"""Writes `images.fits` and `short.fits` with AstroPy 8.0.3's `fits.StreamingHDU`, the files that
`main.byn` must write byte for byte. Run it from its own directory: `python3 generate.py`."""

import os

import numpy as np
from astropy.io import fits


def header(axes, bitpix):
    """A header for an image of `axes`, `NAXIS1` first, stored as `bitpix`."""
    made = fits.Header()
    made["SIMPLE"] = (True, "made by hand")
    made["BITPIX"] = bitpix
    made["NAXIS"] = len(axes)
    for number, length in enumerate(axes):
        made[f"NAXIS{number + 1}"] = length
    return made


for name in ["images.fits", "short.fits"]:
    if os.path.exists(name):
        os.remove(name)

strips = header([3, 4], -32)
strips["OBJECT"] = "M31"
strips["HISTORY"] = "written in strips"
with fits.StreamingHDU("images.fits", strips) as hdu:
    for row in range(1, 5):
        hdu.write(np.array([row, row + 0.5, -row], dtype="f4"))
for bitpix, kind in [(8, "u1"), (16, "i2"), (32, "i4"), (64, "i8"), (-64, "f8")]:
    with fits.StreamingHDU("images.fits", header([2, 1, 2], bitpix)) as hdu:
        hdu.write(np.array([[[7, 100]]], dtype=kind))
        hdu.write(np.array([[1, 2]], dtype=kind))
fits.StreamingHDU("images.fits", header([], 8)).close()

extension = fits.Header()
extension["XTENSION"] = "IMAGE"
extension["BITPIX"] = 16
extension["NAXIS"] = 1
extension["NAXIS1"] = 3
extension["PCOUNT"] = 0
extension["GCOUNT"] = 1
with fits.StreamingHDU("short.fits", extension) as hdu:
    hdu.write(np.array([1, 2], dtype="i2"))
