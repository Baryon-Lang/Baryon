"""Writes the fixture of `tests/build/fits_checksum.rs` (roadmap 4.2.5.5) with AstroPy 8.0.3.

- `images.fits` holds the image of each case, one HDU each from HDU 1 on, for the Baryon
  program to read and write again.
- `astropy_<case>.fits` is what `fits.writeto(..., checksum=True)` or
  `CompImageHDU.writeto(..., checksum=True)` writes for each case, its cards stamped with the
  time `STAMP`, which the test puts in Baryon's files before it compares them byte for byte.
- `bad_<what>.fits` are copies with one byte changed, or a stale `DATASUM` card, and
  `checks.txt` what AstroPy warns when it opens each file with `checksum=True`: `OK` for
  nothing, or its first warning.

Run with AstroPy 8.0.3 and NumPy: `python3 record.py`.
"""

import warnings

import numpy as np
from astropy.io import fits
from astropy.io.fits.hdu.base import _ValidHDU

STAMP = "2026-12-19T12:00:00"
_ValidHDU._get_timestamp = lambda self: STAMP

small = np.arange(6, dtype=np.int16).reshape(2, 3)
IMAGES = {
    "plain": small,
    "shifted": small.astype(np.uint16) * 1000,
    "empty": np.zeros((0,), np.float32),
    "cube": np.arange(60, dtype=np.float64).reshape(3, 4, 5) * 0.5 - 7.25,
    "blocks": (np.arange(10000, dtype=np.int64) * 7 % 256).astype(np.uint8).reshape(100, 100),
    "rice": np.arange(100, dtype=np.int32).reshape(10, 10) * 37 - 1000,
    "plio": (np.arange(600, dtype=np.int16).reshape(20, 30) // 7) % 5,
}


def header(*cards, blanks=0):
    """A header of `(keyword, value)` cards, `COMMENT` and `HISTORY` text, then blank cards."""
    made = fits.Header()
    for keyword, value in cards:
        if keyword == "COMMENT":
            made.add_comment(value)
        elif keyword == "HISTORY":
            made.add_history(value)
        else:
            made[keyword] = value
    for _ in range(blanks):
        made.add_blank()
    return made


M31 = ("OBJECT", "M31")
HEADERS = {
    "plain": None,
    "shifted": header(M31, ("COMMENT", "kept last"), blanks=2),
    "moved": header(("CHECKSUM", "x"), M31, blanks=5),
    "datasum": header(("DATASUM", "x"), M31, blanks=5),
    "both": header(("CHECKSUM", "y"), ("DATASUM", "x"), M31, ("HISTORY", "h"), blanks=6),
    "swapped": header(("DATASUM", "x"), M31, ("CHECKSUM", "y"), ("HISTORY", "h"), blanks=6),
    "empty": None,
    "cube": header(M31),
    "blocks": header(*[(f"KEY{index}", index) for index in range(40)]),
}
IMAGE_OF = {"moved": "plain", "datasum": "plain", "both": "plain", "swapped": "plain"}

primary = fits.PrimaryHDU()
hdus = [primary] + [fits.ImageHDU(image, name=name) for name, image in IMAGES.items()]
fits.HDUList(hdus).writeto("images.fits", overwrite=True)

for name, cards in HEADERS.items():
    image = IMAGES[IMAGE_OF.get(name, name)]
    fits.writeto(f"astropy_{name}.fits", image, cards, overwrite=True, checksum=True)
fits.CompImageHDU(IMAGES["rice"]).writeto("astropy_rice.fits", overwrite=True, checksum=True)
plio = fits.CompImageHDU(IMAGES["plio"], compression_type="PLIO_1", tile_shape=(5, 30))
plio.writeto("astropy_plio.fits", overwrite=True, checksum=True)


def changed(source, target, at, value):
    """Copies `source` to `target` with the byte at `at` set to `value`."""
    data = bytearray(open(source, "rb").read())
    data[at] = value
    open(target, "wb").write(bytes(data))


changed("astropy_plain.fits", "bad_data.fits", 2880 + 1, 9)
# A letter of the `CHECKSUM` card's comment: the header no longer sums, the data still does.
changed("astropy_plain.fits", "bad_header.fits", 6 * 80 + 40, ord("X"))
changed("astropy_rice.fits", "bad_compressed.fits", 2 * 2880 + 5, 1)
# A `DATASUM` card left from other data, with no `CHECKSUM` card.
fits.writeto("bad_datasum.fits", small, header(("DATASUM", "1")), overwrite=True)

with open("checks.txt", "w") as out:
    names = [f"astropy_{name}" for name in [*HEADERS, "rice", "plio"]]
    for name in [*names, "bad_data", "bad_header", "bad_compressed", "bad_datasum", "images"]:
        with warnings.catch_warnings(record=True) as caught:
            warnings.simplefilter("always")
            with fits.open(f"{name}.fits", checksum=True) as hdus:
                for hdu in hdus:
                    hdu.header
        messages = [str(warning.message).strip() for warning in caught]
        out.write(f"{name}\t{messages[0] if messages else 'OK'}\n")
