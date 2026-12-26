"""Writes the FITS files of random groups that the test reads, `groups.fits`, `followed.fits` and
`scaled.fits`, and `main.txt`, what AstroPy 8.0.3 gives for each line that `main.byn` prints.

Run it with a Python that has AstroPy 8.0.3: `python3 generate.py`. `scaled.fits` is written byte by
byte: AstroPy writes scaled groups of whole numbers in the wrong byte order.
"""

from pathlib import Path

import numpy as np
from astropy.io import fits

HERE = Path(__file__).parent


def written(name, hdus):
    """Writes the HDUs `hdus` as the file `name`."""
    fits.HDUList(hdus).writeto(HERE / name, overwrite=True)


def scaled():
    """Writes `scaled.fits`: two groups of two `i16` parameters and a 2 by 3 image, scaled."""
    cards = [
        "SIMPLE  =                    T", "BITPIX  =                   16",
        "NAXIS   =                    3", "NAXIS1  =                    0",
        "NAXIS2  =                    3", "NAXIS3  =                    2",
        "GROUPS  =                    T", "GCOUNT  =                    2",
        "PCOUNT  =                    2", "BSCALE  =                 0.25",
        "BZERO   =                  0.0", "PTYPE1  = 'UU      '", "PSCAL1  =                  0.5",
        "PZERO1  =                 10.0", "PTYPE2  = 'WW      '", "END",
    ]
    header = "".join(card.ljust(80) for card in cards).ljust(2880)
    rows = np.array([[4, 7, 0, 1, 2, 3, 4, 5], [6, 8, 6, 7, 8, 9, 10, 11]], ">i2")
    (HERE / "scaled.fits").write_bytes(header.encode() + rows.tobytes().ljust(2880, b"\0"))


def main():
    """Writes the four files."""
    images = np.arange(100.0).reshape(10, 2, 5)
    first = np.arange(10.0)
    pars = [first + 0.125, first * 0.25, np.full(10, 0.5)]
    data = fits.GroupData(images, bitpix=-32, parnames=["abc", "xyz", "xyz"], pardata=pars)
    written("groups.fits", [fits.GroupsHDU(data)])
    written("followed.fits", [fits.GroupsHDU(data), fits.ImageHDU(np.arange(6.0).reshape(2, 3))])
    scaled()
    lines = []
    with fits.open(HERE / "groups.fits") as hdul:
        groups = hdul[0].data
        lines += [groups.parnames, len(groups), groups.par("XYZ").astype("f8")]
        lines += [groups.par(0).astype("f8"), groups.data.shape, groups.data[1, 0].astype("f8")]
        one = groups[-1]
        lines += [float(one.par("abc")), float(one.par("xyz")), one.data.astype("f8")]
        lines += [repr(hdul[0].header)]
    with fits.open(HERE / "scaled.fits") as hdul:
        groups = hdul[0].data
        lines += [groups.par("uu"), groups.par("ww").astype("f8")]
        lines += [groups.data[1], groups[1].data[0]]
    text = "\n".join(str(line) for line in lines)
    (HERE / "main.txt").write_text(text + "\n")


if __name__ == "__main__":
    main()
