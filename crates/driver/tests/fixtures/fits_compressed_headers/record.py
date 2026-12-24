"""Writes images.fits, compressed images with AstroPy 8.0.3, and what AstroPy says of them:
headers.txt, every card of each HDU's header; info.txt, what `fits.info` prints, for the images
and for the tables that store them; and updated.txt, the headers after the changes `change` makes
in update mode.

Run it in this directory with `python3 record.py`. The gzip tiles of images.fits hold the time of
writing, so its bytes change from run to run, and the text files do not.
"""

import shutil
import warnings
from pathlib import Path

import numpy as np
from astropy.io import fits


def header():
    """A header with a card of each kind: named, longer than a card, and commentary."""
    cards = fits.Header()
    cards["OBJECT"] = ("M31", "the target")
    cards["EXPTIME"] = 30.5
    cards["COMMENT"] = "one"
    cards["HISTORY"] = "two"
    cards["CRVAL1"] = 1.5
    cards["LONGTEXT"] = "abc " * 40
    return cards


def images():
    """Compressed images as `CompImageHDU` writes them."""
    whole = np.arange(54, dtype="i2").reshape(6, 9)
    real = (np.arange(40, dtype="f4") ** 1.5).reshape(5, 8)
    yield fits.CompImageHDU(whole)
    yield fits.CompImageHDU(real, header(), name="SCI")
    yield fits.CompImageHDU(whole.astype("u2"), header())
    yield fits.CompImageHDU(np.arange(24, dtype="i4").reshape(2, 3, 4), compression_type="GZIP_2")
    yield fits.CompImageHDU(real, fits.PrimaryHDU(real).header)


def tables(stored):
    """The first three tables of the open file `stored` as other programs write them."""
    copies = (fits.BinTableHDU(stored[k].data, stored[k].header.copy()) for k in (1, 2, 3))
    plain, named, shifted = copies
    plain.header["ZBLANK"] = -7
    for keyword in ("ZTENSION", "ZPCOUNT", "ZGCOUNT"):
        plain.header.remove(keyword, ignore_missing=True)
    named.header["ZEXTEND"] = True
    named.header["ZBLOCKED"] = True
    named.header["ZHECKSUM"] = "abcdefghijklmnop"
    named.header["ZDATASUM"] = "123"
    named.header["EXTNAME"] = "COMPRESSED_IMAGE"
    shifted.header["BLOCKED"] = True
    shifted.header["BLANK"] = 12
    shifted.header["TDISP1"] = "I5"
    return [plain, named, shifted]


def told(path):
    """Every card of every header of the file `path`, a line each."""
    lines = []
    with fits.open(path) as hdul:
        for number, hdu in enumerate(hdul):
            lines.append(f"HDU {number} {hdu.name} {hdu.ver}")
            cards = hdu.header.tostring(endcard=False, padding=False)
            lines += [cards[at : at + 80].rstrip() for at in range(0, len(cards), 80)]
    return "\n".join(lines) + "\n"


def change(path):
    """The changes the test makes too. HDUs 6 and 8 stay as they are: AstroPy moves their
    `BLANK` and `BLOCKED`."""
    with fits.open(path, mode="update") as hdul:
        for number in (1, 2, 3, 4, 5, 7):
            hdul[number].header["OBJECT"] = f"new {number}"
            hdul[number].header["OBSERVER"] = "me"
            hdul[number].header.remove("EXPTIME", ignore_missing=True)


def main():
    """Writes every file."""
    warnings.simplefilter("ignore")
    fits.HDUList([fits.PrimaryHDU(), *images()]).writeto("first.fits", overwrite=True)
    with fits.open("first.fits", disable_image_compression=True) as stored:
        made = [fits.PrimaryHDU(), *images(), *tables(stored)]
        fits.HDUList(made).writeto("images.fits", overwrite=True)
    Path("first.fits").unlink()
    Path("headers.txt").write_text(told("images.fits"))
    with open("info.txt", "w") as out:
        fits.info("images.fits", out)
        with fits.open("images.fits", disable_image_compression=True) as hdul:
            hdul.info(out)
    shutil.copy("images.fits", "changed.fits")
    change("changed.fits")
    Path("updated.txt").write_text(told("changed.fits"))
    Path("changed.fits").unlink()


main()
