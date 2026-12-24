"""Writes `tables.fits`, headers with lookup-table distortions and the tables, and `tables.txt`,
what AstroPy prints for `tables.byn`.

    python tables.py  # AstroPy 8.0.3, NumPy 2
"""

import __future__
import contextlib
import io
import pathlib
import re
import warnings

import numpy as np
from astropy.io import fits

warnings.simplefilter("ignore")
here = pathlib.Path(__file__).parent
random = np.random.default_rng(4218057)


def table(name, version, shape, cards):
    """An extension of random shifts of up to 0.4 pixels, with the cards of its place."""
    shifts = random.uniform(-0.4, 0.4, shape).astype(np.float32)
    header = fits.Header({"EXTVER": version, **cards})
    return fits.ImageHDU(shifts, header, name=name)


def system(version, kind, cards, records=()):
    """An image's header without its image."""
    made = fits.Header({
        "OBJECT": kind, "EXTVER": version, "WCSAXES": 2, "CTYPE1": "RA---TAN", "CTYPE2": "DEC--TAN",
        "CRPIX1": 60.0, "CRPIX2": 70.0, "CRVAL1": 150.1, "CRVAL2": 2.2,
        "CD1_1": -1.0e-5, "CD1_2": 2.0e-6, "CD2_1": 1.5e-6, "CD2_2": 1.1e-5,
    })
    made.update(cards)
    for name, record in records:
        made.append((name, record), end=True)
    return fits.ImageHDU(header=made, name="SCI")


def records(name, version, first=1, second=2):
    """The record cards of one table: its `EXTVER`, None for no card, and the axes it runs along."""
    axes = [(name, "NAXES: 2"), (name, f"AXIS.1: {first}"), (name, f"AXIS.2: {second}")]
    return ([] if version is None else [(name, f"EXTVER: {version}")]) + axes


BOTH = {"CPDIS1": "Lookup", "CPERR1": 0.01, "CPDIS2": "LOOKUP", "CPERR2": 0.4}
DETECTOR = {"D2IMDIS1": "Lookup", "D2IMERR1": 0.4, "D2IMDIS2": "Lookup", "D2IMERR2": 0.02}
SIP = {
    "CTYPE1": "RA---TAN-SIP", "CTYPE2": "DEC--TAN-SIP", "A_ORDER": 2, "B_ORDER": 2,
    "A_2_0": 1.0e-5, "A_1_1": -2.0e-5, "B_0_2": 3.0e-5, "B_1_1": 1.0e-5,
}
optics = records("DP1", 1) + records("DP2", 2)
detector = records("D2IM1", 2) + records("D2IM2", 3)
fits.HDUList([
    fits.PrimaryHDU(),
    system(1, "Hubble", {**SIP, **BOTH, **DETECTOR}, detector + optics),
    system(2, "optics", BOTH, optics),
    system(3, "turned", BOTH, records("DP1", 1, 2, 1) + records("DP2", 2, 2, 1)),
    system(4, "one", {"CPDIS2": "Lookup"}, records("DP2", None)),
    system(5, "detector", DETECTOR, detector),
    system(6, "older", {**BOTH, "AXISCORR": 1}, optics),
    system(7, "older along rows", {**BOTH, "AXISCORR": 2}, optics),
    system(8, "linear", {**BOTH, "CTYPE1": "", "CTYPE2": ""}, optics),
    system(9, "none", {}),
    table("D2IMARR", 1, 140, {"CRPIX1": 1.0, "CRVAL1": 1.0}),
    table("D2IMARR", 2, (5, 9), {"CDELT1": 16.0, "CDELT2": 32.0}),
    table("D2IMARR", 3, (3, 4), {"CRPIX1": 2.0, "CRVAL1": 40.0, "CDELT1": 32.0, "CDELT2": 64.0}),
    table("WCSDVARR", 1, (9, 5), {"CDELT1": 32.0, "CDELT2": 16.0}),
    table("WCSDVARR", 2, (4, 6), {
        "CRPIX1": 3.0, "CRPIX2": 1.0, "CRVAL1": 50.5, "CRVAL2": 1.0, "CDELT1": 25.0, "CDELT2": 40.0,
    }),
]).writeto(here / "tables.fits", overwrite=True)

text = (here / "tables.byn").read_text().replace("astrobaryon", "astropy")
text = text.replace("\nimport fits\n", "\nfrom astropy.io import fits\n")
text = re.sub(r"-> Raises\[.*\]:", ":", text)
printed = io.StringIO()
with contextlib.redirect_stdout(printed), contextlib.chdir(here):
    code = compile(text + "\nmain()\n", "tables.byn", "exec", __future__.annotations.compiler_flag)
    exec(code, {"Array": np.array})
(here / "tables.txt").write_text(printed.getvalue())
