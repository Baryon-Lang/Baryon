"""Writes `whole.fits` and `extension.fits`, what AstroPy 8.0.3's `fits.StreamingHDU` makes of the
pieces that `main.byn` writes: `python3 generate.py`."""

from pathlib import Path

import numpy as np
from astropy.io import fits

HERE = Path(__file__).parent


def written(name, header, pieces):
    """Writes the `pieces` of one HDU with the header `header` to the end of the file `name`,
    given as text: AstroPy does not see that a `Path` is there already."""
    with fits.StreamingHDU(str(HERE / name), header) as hdu:
        for piece in pieces:
            hdu.write(piece)


def main():
    """Writes the two files anew."""
    for name in ("whole.fits", "extension.fits"):
        (HERE / name).unlink(missing_ok=True)
    header = fits.PrimaryHDU(np.zeros((0, 4), "f4")).header.copy()
    header["NAXIS2"] = 20
    header["OBJECT"] = "M31"
    written("whole.fits", header, [np.full((5, 4), part, "f4") for part in range(4)])
    numbers = np.arange(80).astype("f4")
    written("whole.fits", header, [numbers[:7], numbers[7:]])
    header = fits.ImageHDU(np.zeros((2, 3), "i2"), name="X").header
    written("extension.fits", header, [np.arange(6).astype("i2")])


if __name__ == "__main__":
    main()
