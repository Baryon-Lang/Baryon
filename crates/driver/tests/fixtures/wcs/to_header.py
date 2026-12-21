"""Writes the fixture of `headers_write_as_astropy_writes_them` in `tests/build/wcs.rs`
(roadmap 3.32.1): `WCS.to_header`.

`to_header.fits` holds one header a system from HDU 1 on, each with no data: every projection
built, `PCi_j`, `CDi_j` and `CROTA2` matrices, longitude axes second, Galactic and ecliptic
axes, `RADESYS` and `EQUINOX` given, defaulted or both, `LONPOLE` and `LATPOLE` given, linear
axes, and SIP distortions. `to_header.txt` holds what AstroPy 8.0.3's `WCS(header).to_header()`
writes for each, and for a system with SIP `to_header(relax=True)` after it: one card a line,
its keyword and its value, a number to 12 significant digits, since AstroPy writes values to
14 and Baryon writes them whole, then a line `-` after each header. The comments are not
compared: Baryon writes its own words (the chief designer, card 203).

Run with AstroPy 8.0.3: `python3 to_header.py`.
"""

import warnings

from astropy.io import fits
from astropy.wcs import WCS

warnings.simplefilter("ignore")


def system(cards):
    """A header holding `cards`, `(keyword, value)` pairs."""
    header = fits.Header()
    for keyword, value in cards:
        header[keyword] = value
    return header


def celestial(lon, lat, crval, **more):
    """The cards of a celestial system with axis types `lon` and `lat`, reference value
    `crval`, a reference pixel and steps, and the cards `more`."""
    cards = [("CTYPE1", lon), ("CTYPE2", lat), ("CRPIX1", 50.5), ("CRPIX2", 40.25),
             ("CDELT1", -0.0002777), ("CDELT2", 0.0002777), ("CRVAL1", crval[0]),
             ("CRVAL2", crval[1])]
    return cards + list(more.items())


SIP = [("A_ORDER", 2), ("B_ORDER", 2), ("A_2_0", 1.0e-5), ("A_1_1", -3.0e-6),
       ("B_0_2", 2.0e-6), ("AP_ORDER", 2), ("BP_ORDER", 2), ("AP_2_0", -1.0e-5),
       ("BP_0_2", -2.0e-6)]
SYSTEMS = []
for code in ["TAN", "SIN", "ARC", "ZEA", "STG", "CAR", "CEA", "MER", "AIT"]:
    SYSTEMS.append(celestial(f"RA---{code}", f"DEC--{code}", (150.1, 2.2)))
    SYSTEMS.append(celestial(f"GLON-{code}", f"GLAT-{code}", (1.0 / 3.0, -30.5)))
SYSTEMS += [
    celestial("RA---TAN", "DEC--TAN", (10.0, -89.5), PC1_1=0.9, PC1_2=0.1, PC2_1=-0.1,
              PC2_2=0.9),
    celestial("RA---TAN", "DEC--TAN", (359.9, 45.0), CROTA2=12.5),
    celestial("DEC--STG", "RA---STG", (60.0, 10.0), EQUINOX=1950.0),
    celestial("ELON-ZEA", "ELAT-ZEA", (10.0, 60.0), EQUINOX=1950.0),
    celestial("ELON-CAR", "ELAT-CAR", (-20.0, 15.0)),
    celestial("RA---CAR", "DEC--CAR", (10.0, 30.0), RADESYS="FK5"),
    celestial("RA---CAR", "DEC--CAR", (10.0, 30.0), RADESYS="FK4"),
    celestial("RA---TAN", "DEC--TAN", (10.0, 30.0), RADESYS="FK5", EQUINOX=1990.0),
    celestial("RA---TAN", "DEC--TAN", (10.0, 30.0), EQUINOX=2000.0),
    celestial("RA---TAN", "DEC--TAN", (10.0, 30.0), RADESYS="ICRS"),
    celestial("RA---AIT", "DEC--AIT", (-150.0, -10.0), LONPOLE=170.0),
    celestial("RA---CAR", "DEC--CAR", (10.0, 30.0), LONPOLE=0.0, LATPOLE=-60.0),
    celestial("RA---CEA", "DEC--CEA", (25.0, 5.0), PV2_1=0.5),
    celestial("GLON-TAN", "GLAT-TAN", (0.0, 90.0), EQUINOX=2000.0),
    celestial("RA---TAN", "DEC--TAN", (10.0, 30.0), CUNIT1="deg", CUNIT2="deg"),
    [("CTYPE1", "RA---TAN"), ("CTYPE2", "DEC--TAN"), ("CRVAL1", 10.0), ("CRVAL2", -30.0),
     ("CD1_1", -1.0e-3), ("CD1_2", 1.0e-5), ("CD2_2", 1.0e-3), ("CRPIX1", 50.0),
     ("CRPIX2", 60.0)],
    [("CRPIX1", 3.0), ("CRPIX2", 4.0), ("CDELT1", 2.5), ("CDELT2", 0.5), ("CRVAL1", 100.0),
     ("CRVAL2", -7.0)],
    [("CTYPE1", "WAVE"), ("CTYPE2", "TIME"), ("CUNIT1", "m"), ("CUNIT2", "s"),
     ("CDELT1", 1.0e-9), ("CRVAL1", 5.0e-7), ("PC1_2", 0.25)],
    [],
    celestial("RA---TAN-SIP", "DEC--TAN-SIP", (10.0, -30.0)) + SIP,
    celestial("RA---TAN-SIP", "DEC--TAN-SIP", (200.0, 60.0)) + SIP[:5],
]


def shown(value):
    """`value` as the fixture writes it: a number to 12 significant digits, text as it is."""
    if isinstance(value, str):
        return value
    return f"{float(value):.12g}"


def main():
    hdus = [fits.PrimaryHDU()]
    lines = []
    for cards in SYSTEMS:
        header = system(cards)
        hdus.append(fits.ImageHDU(header=header))
        w = WCS(header)
        written = [w.to_header()]
        if w.sip is not None:
            written.append(w.to_header(relax=True))
        for each in written:
            for card in each.cards:
                lines.append(f"{card.keyword} {shown(card.value)}")
            lines.append("-")
    fits.HDUList(hdus).writeto("to_header.fits", overwrite=True)
    with open("to_header.txt", "w") as file:
        file.write("\n".join(lines) + "\n")


main()
