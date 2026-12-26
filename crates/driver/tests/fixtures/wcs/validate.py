"""Prints with AstroPy 8.0.3 what `validate.byn` prints with Baryon (roadmap 3.32.5).

    python3 -I validate.py > validate.txt
"""

import numpy as np
from astropy.io import fits
from astropy.wcs import validate


def cards(lines: list[str]) -> fits.Header:
    """The header of the cards `lines`, which Baryon's `Header` takes as they are."""
    return fits.Header([fits.Card.fromstring(line) for line in lines])


def main() -> None:
    hdus = fits.HDUList([fits.PrimaryHDU()])
    for name, lines in [
        ("PLAIN", [
            "CUNIT1  = 'deg'",
        ]),
        ("UNITS", [
            "CUNIT1  = 'DEGREES'",
            "CUNIT2  = 'degree'",
        ]),
        ("ARCSEC", [
            "CUNIT1  = 'arcsec'",
            "CUNIT2  = 'ARCSEC'",
        ]),
        ("SPACE", [
            "DATE-OBS= '2011-02-15 10:20:30'",
        ]),
        ("OLD", [
            "DATE-OBS= '15/02/98'",
        ]),
        ("BAD", [
            "DATE-OBS= 'yesterday'",
        ]),
        ("MANY", [
            "DATE-OBS= '2011-02-15'",
            "DATE-BEG= 'x'",
            "DATE-AVG= '2011-02-16'",
            "MJD-END =              55607.5",
        ]),
        ("APART", [
            "DATE-OBS= '2011-02-15'",
            "MJD-OBS =              55000.0",
        ]),
        ("SAME", [
            "DATE-OBS= '2011-02-15T10:20:30'",
            "MJD-OBS =           55607.4309",
        ]),
        ("ZERO", [
            "MJD-OBS =                  0.0",
            "MJDREF  =                  0.0",
        ]),
        ("COUNTED", [
            "MJDREFI =                50814",
            "MJDREFF =      0.0007428703703",
        ]),
        ("FROM", [
            "DATEREF = '2000-01-01'",
        ]),
        ("FRAME", [
            "RADECSYS= 'FK5'",
        ]),
        ("LETTER", [
            "CTYPE1A = 'RA---TAN'",
            "CTYPE2A = 'DEC--TAN'",
            "CUNIT1A = 'DEG'",
            "DATE-OBS= '2020-01-01'",
        ]),
        ("PAIR", [
            "CTYPE2  = 'DEC--SIN'",
        ]),
        ("ALONE", [
            "CTYPE2  = 'FREQ'",
        ]),
        ("GOES ON", [
            "DATE-OBS= '15/02/98'",
            "MJD-OBS =                 12.0",
            "DATE-END= '2011/02/15'",
        ]),
        ("EACH", [
            "MJDREF  =                 12.0",
            "DATEREF = '2000-01-01'",
            "DATE-BEG= '15/02/98'",
            "MJD-AVG =                 12.0",
            "DATE-AVG= '2011-02-15'",
        ]),
        ("KINDS", [
            "MJD-OBS = 'x' / the day",
            "DATE-BEG=                    5",
            "MJD-END =                    T",
        ]),
        ("OTHER", [
            "CTYPE1A = 'RA---TAN'",
            "CTYPE2A = 'DEC--SIN'",
        ]),
    ]:
        header = cards(["CTYPE1  = 'RA---TAN'"])
        if name != "PAIR" and name != "ALONE":
            header = cards(["CTYPE1  = 'RA---TAN'", "CTYPE2  = 'DEC--TAN'"])
        header.extend(cards(lines))
        hdus.append(fits.ImageHDU(np.zeros((4, 4)), header, name=name))
    report = validate(hdus)
    print(report)
    print(len(report), len(report[2]), len(report[14]), len(report[2][0]))
    print(report[2])
    print(report[7][0])


main()
