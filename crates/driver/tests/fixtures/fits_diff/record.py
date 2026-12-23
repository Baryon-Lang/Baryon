"""Records `first.fits`, and `second.fits` and `third.fits`, which differ from it in every way
`fits.FITSDiff` tells apart, and `reports.txt`, AstroPy 8.0.3's reports of them with
the options `compare.byn` gives.

Run it in this directory: `python3 record.py`, with NumPy 2.5.5. The `uint8` image of the second
file is nowhere below that of the first, as AstroPy takes the difference in their own type, where
5 - 200 wraps around to 61. AstroPy is copyright (c) 2011-2026, The Astropy Developers, under the
BSD 3-clause license (`THIRD-PARTY-NOTICES.md`).
"""

import numpy as np
from astropy.io import fits

column = fits.Column


def cards(hdu, given):
    """Sets the cards `given` in the header of `hdu`."""
    for card in given:
        hdu.header.append(card, end=True)
    return hdu


def files():
    """The HDUs of the two files."""
    image = np.arange(24, dtype=np.float32).reshape(2, 3, 4) / 7
    other = image.copy()
    other[0, 1, 2] = 1e10
    other[1, 2, 3] = np.nan
    other[0, 0, 1] *= 1.00001
    first = cards(fits.PrimaryHDU(image), [
        ("OBJECT", "M 31 core", "the target"), ("EXPTIME", 30.0, "seconds"), ("GAIN", 2),
        ("FLAT", True), ("OBSERVER", "me"), ("PHASE", 1.5 - 2j), ("HISTORY", "bias"),
        ("HISTORY", "flat"), ("HIERARCH ESO TEL ALT", 45.5), ("DATE-OBS", "2026-12-24"),
        ("ZERO", 1), ("NOTE", "it's " + "long " * 20),
    ])
    second = cards(fits.PrimaryHDU(other), [
        ("OBJECT", "M 31 centre", "a target"), ("EXPTIME", 30.0001, "seconds"), ("GAIN", 2.0),
        ("FLAT", 0), ("FILTER", "r"), ("PHASE", 1.5 + 2j), ("HISTORY", "dark"),
        ("HIERARCH ESO TEL ALT", "45.5"), ("DATE-OBS", "2026-12-25"), ("ZERO", 1.0),
        ("NOTE", "it's " + "long " * 21), ("", "a blank keyword"),
    ])
    yield first, second

    counts = np.array([[5, 200, 7], [0, 0, 255]], np.uint8)
    changed = np.array([[200, 201, 7], [0, 1, 255]], np.uint8)
    yield fits.ImageHDU(counts, name="COUNTS"), fits.ImageHDU(changed, name="COUNTS")

    yield (
        fits.ImageHDU(np.array([1, 2**63 + 1, 9], np.uint64), name="BIG"),
        fits.ImageHDU(np.array([1, 2**63 + 2, 9], np.uint64), name="BIG", ver=2),
    )
    yield tuple(fits.ImageHDU(np.zeros((rows, 3)), name="SHAPE") for rows in (2, 3))

    lengths = np.array([np.arange(2.0), np.arange(3.0), np.arange(1.0)], dtype=object)
    lengthened = np.array([np.arange(2.0), np.array([0, 5.0, 2]), np.arange(1.0)], dtype=object)
    pairs = np.arange(12, dtype=np.int16).reshape(3, 4)
    swapped = pairs.copy()
    swapped[1] = 9
    yield (
        fits.BinTableHDU.from_columns([
            column("name", "10A", array=["NGC 224", "NGC 598", "M 81"]),
            column("flux", "E", unit="Jy", disp="F8.3", array=[1.5, np.nan, 2.25]),
            column("Counts", "J", null=-1, array=[1, 2, 3]),
            column("seen", "L", array=[True, False, True]),
            column("wave", "C", array=[1 + 2j, 0.5j, 3]),
            column("grid", "4I", dim="(2,2)", array=pairs),
            column("track", "PD", array=lengths),
            column("bits", "3X", array=np.array([[1, 0, 1]] * 3, bool)),
            column("pixel", "I", bzero=32768, array=np.array([0, 40000, 65535], np.uint16)),
            column("only", "D", array=[1, 2, 3]),
        ], name="STARS"),
        fits.BinTableHDU.from_columns([
            column("name", "10A", array=["NGC 224", "NGC 5981", "M 82"]),
            column("flux", "E", unit="mJy", array=[1.50001, 2.0, 2.25]),
            column("COUNTS", "J", null=-9, array=[1, 2, 4]),
            column("seen", "L", array=[True, True, True]),
            column("wave", "C", array=[1 + 2j, 0.5j, 3 - 1j]),
            column("grid", "4I", dim="(2,2)", array=swapped),
            column("track", "PD", array=lengthened),
            column("bits", "3X", array=np.array([[1, 0, 1], [1, 1, 1], [1, 0, 1]], bool)),
            column("pixel", "I", bzero=32768, array=np.array([0, 40001, 65535], np.uint16)),
            column("only", "E", array=[1, 2, 3]),
        ], name="STARS"),
    )
    text = [("count", "I6", [1, 22, 333]), ("size", "F8.2", [1.5, 2.25, -3]), ("tag", "A4", "abc")]
    late = [("count", "I6", [1, 23, 333]), ("size", "F8.2", [1.5, 2.25, -4]), ("tag", "A4", "abd")]
    yield tuple(
        fits.TableHDU.from_columns(
            [column(name, form, array=np.array(list(cells)), ascii=True) for name, form, cells in t],
            name="TEXT",
        )
        for t in (text, late)
    )
    yield (
        fits.BinTableHDU.from_columns([column("a", "J", array=[1, 2])], name="ROWS"),
        fits.BinTableHDU.from_columns([column("a", "J", array=[1, 2, 3])], name="ROWS"),
    )


pairs = list(files())
fits.HDUList([a for a, _ in pairs]).writeto("first.fits", overwrite=True)
fits.HDUList([b for _, b in pairs][:-1]).writeto("second.fits", overwrite=True)
fits.HDUList([b for _, b in pairs]).writeto("third.fits", overwrite=True)
OPTIONS = [
    ("second.fits", {}),
    ("third.fits", dict(numdiffs=2, rtol=1e-3)),
    ("third.fits", dict(numdiffs=50, atol=0.5, ignore_blank_cards=False)),
    ("third.fits", dict(
        ignore_hdus=["big", "S*"], ignore_keywords=["date-obs", "NAXIS?", "*T*"],
        ignore_comments=["OBJECT"], ignore_fields=["size"],
    )),
    ("third.fits", dict(
        ignore_keywords=["*"], ignore_comments=["*"], ignore_fields=["*"], numdiffs=0,
    )),
    ("first.fits", {}),
]
with open("reports.txt", "w") as out:
    for name, options in OPTIONS:
        found = fits.FITSDiff("first.fits", name, **options)
        print(found.identical, len(found.diff_hdus), file=out)
        out.write(found.report())
