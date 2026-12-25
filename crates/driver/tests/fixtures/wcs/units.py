"""Record what AstroPy 8.0.3 reads from headers whose axes are not in degrees, for the tests of
`astrobaryon.wcs` (roadmap 4.2.19.25).

Usage: python3 -I units.py

Run it with AstroPy 8.0.3 installed. It writes `units.fits`, one header-only HDU for each case of
`CASES`, whose cards replace or join those of a plain TAN system and whose name is in `OBJECT`,
and `units.txt`, which `units.byn` must print: for each case its name, `crval`, `cunit`, the
pixel scale matrix, the pixel scales, whether the axes are celestial, and the world coordinates
of the 0-based pixel (4.5, 3.25). Every number has 15 digits.
"""

import warnings
from pathlib import Path

import astropy
from astropy.io import fits
from astropy.wcs import WCS
from astropy.wcs.utils import proj_plane_pixel_scales

HERE = Path(__file__).parent
PLAIN = {"CTYPE1": "RA---TAN", "CTYPE2": "DEC--TAN", "CRPIX1": 5.5, "CRPIX2": 4.0,
         "CRVAL1": 1.2, "CRVAL2": 0.3, "CDELT1": -0.07, "CDELT2": 0.03}
CD = {"CD1_1": -0.07, "CD1_2": 0.01, "CD2_1": 0.02, "CD2_2": 0.03}


def both(unit):
    """The cards of two axes in `unit`."""
    return {"CUNIT1": unit, "CUNIT2": unit}


CASES = {
    **{unit: both(unit) for unit in [
        "deg", "DEGREES", "arcmin", "ARCMIN", "arcmins", "arcsec", "ARCSEC", "arcsecs", "mas",
        "rad", "radian", "RADIANS", "mrad", "urad",
    ]},
    "turn": {**both("turn"), "CRVAL1": 0.4, "CRVAL2": 0.1, "CDELT1": -0.001, "CDELT2": 0.002},
    "arcsec and deg": {"CUNIT1": "arcsec", "CUNIT2": "deg"},
    "arcsec alone": {"CUNIT1": "arcsec"},
    "arcsec with CD": {**both("arcsec"), **CD},
    "arcsec with one CD": {**both("arcsec"), "CD2_2": 0.03},
    "arcsec and arcmin with CROTA2": {"CUNIT1": "arcsec", "CUNIT2": "arcmin", "CROTA2": 30.0},
    "arcmin with the latitude first": {
        **both("arcmin"), "CTYPE1": "GLAT-CAR", "CTYPE2": "GLON-CAR",
    },
    "linear axes in arcsec": {**both("arcsec"), "CTYPE1": "X", "CTYPE2": "Y"},
}


def main():
    """Write `units.fits` and `units.txt`."""
    if astropy.__version__ != "8.0.3":
        raise SystemExit("run this with AstroPy 8.0.3")
    warnings.simplefilter("ignore")
    hdus = [fits.PrimaryHDU()]
    lines = []
    for name, cards in CASES.items():
        header = fits.Header()
        for keyword, value in {**PLAIN, **cards}.items():
            header[keyword] = value
        header["OBJECT"] = name
        hdus.append(fits.ImageHDU(header=header))
        w = WCS(hdus[-1].header)
        world = w.all_pix2world(4.5, 3.25, 0)
        lines.append(name)
        lines.append(" ".join([str(unit) for unit in w.wcs.cunit] + [str(w.has_celestial)]))
        for values in (w.wcs.crval, w.pixel_scale_matrix.ravel(), proj_plane_pixel_scales(w)):
            lines.append(" ".join(f"{value:.14e}" for value in values))
        lines.append(" ".join(f"{value:.12f}" for value in world))
    fits.HDUList(hdus).writeto(HERE / "units.fits", overwrite=True)
    (HERE / "units.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
