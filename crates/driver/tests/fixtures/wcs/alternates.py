"""Prints with AstroPy 8.0.3 what `alternates.byn` prints with Baryon (roadmap 4.2.18.66), but for
the size of a new axis in the list of keywords, which AstroPy writes `None` and Baryon 0.

    python alternates.py > alternates.txt
"""

import warnings

from astropy.io import fits
import numpy as np
from astropy.wcs import WCS, find_all_wcs
from astropy.wcs.wcsapi.utils import wcs_info_str
from astropy.wcs.utils import add_stokes_axis_to_wcs

# Errors have Baryon's own words: this, and then the key.
WRONG_KEY = "the key of a system is a letter from 'A' to 'Z', or ' ' for the first, not "


def cards(header: fits.Header):
    """Prints the keywords of `header`."""
    for name in header.keys():
        print(name)


def print_wcs(w: WCS):
    """Prints the keywords of `w`, the size of an axis without one as 0."""
    lines = repr(w).split("\n")
    lines[-1] = lines[-1].replace("None", "0")
    print("\n".join(lines))


def show(w: WCS):
    """Prints every way `w` says what it is."""
    print(f"[{w.wcs.alt}] {w.wcs.name} {list(w.wcs.cname)} {w.world_axis_names} {w.world_axis_units}")
    for kind in w.world_axis_physical_types:
        print("None" if kind is None else kind)
    print(w)
    print(wcs_info_str(w))


def main():
    """Prints the systems of two headers, with and without a new axis, and three wrong keys."""
    h = fits.Header()
    h["NAXIS"] = 2
    h["NAXIS1"] = 100
    h["NAXIS2"] = 80
    h["CTYPE1"] = "RA---TAN"
    h["CTYPE2"] = "DEC--TAN"
    h["CRVAL1"] = 10.0
    h["CRVAL2"] = 20.0
    h["CRPIX1"] = 50.0
    h["CRPIX2"] = 40.0
    h["CDELT1"] = -0.01
    h["CDELT2"] = 0.01
    h["PC1_2"] = 0.5
    h["PC2_1"] = -0.5
    h["CNAME1"] = "right"
    h["WCSNAME"] = "sky"
    h["WCSNAMEA"] = "detector"
    h["CTYPE1A"] = "DETX"
    h["CTYPE2A"] = "DETY"
    h["CUNIT1A"] = "mm"
    h["CUNIT2A"] = "mm"
    h["CRPIX1A"] = 1.0
    h["CDELT1A"] = 0.015
    h["PC1_2A"] = 0.5
    h["CDELT2A"] = 0.015
    h["CTYPE1C"] = "GLON-CAR"
    h["CTYPE2C"] = "GLAT-CAR"
    h["CD1_1C"] = 0.1
    h["CD2_2C"] = 0.2
    h["EQUINOX"] = 1950.0
    plain = h.copy()
    h["NAXIS"] = 3
    h["NAXIS3"] = 4
    h["CTYPE3D"] = "VELO"
    h["CTYPE1D"] = "RA---SIN"
    h["CTYPE2D"] = "DEC--SIN"
    h["CUNIT3D"] = "km/s"
    h["CDELT3D"] = 2.0
    h["RESTFRQD"] = 1.4e9
    h["SPECSYSD"] = "LSRK"
    h["RADESYSD"] = "FK5"
    h["EQUINOXD"] = 2000.0
    h["PV2_1D"] = 0.0
    show(WCS(plain))
    show(WCS(h, key="D"))
    cards(WCS(h, key="D").to_header())
    print_wcs(add_stokes_axis_to_wcs(WCS(h, key="D"), 3))
    print([w.wcs.alt for w in find_all_wcs(h)])
    h = plain.copy()
    h["WCSNAMEE"] = "lone"
    for w in find_all_wcs(h):
        show(w)
        if w.wcs.alt != "E":
            cards(w.to_header())
            print("one", w.wcs_pix2world(np.zeros((1, w.wcs.naxis)) + 2.5, 0))
    a = WCS(h, key="A")
    print(a.wcs_pix2world(np.zeros((1, 2)) + 4.0, 1))
    cards(a.to_header(key=" "))
    cards(a.to_header(key="Z"))
    show(a)
    for index in [0, 1, 2]:
        s = add_stokes_axis_to_wcs(WCS(h), index)
        print_wcs(s)
        print(s.world_axis_names, s.world_axis_units)
        print(s.wcs_pix2world(np.zeros((1, 3)) + 2.5, 0))
        cards(s.to_header())
    print_wcs(add_stokes_axis_to_wcs(WCS(h, key="C"), 2))
    for bad in ["a", "AB", "Q"]:
        try:
            show(WCS(h, key=bad))
        except ValueError:
            print("ValueError", WRONG_KEY + repr(bad))
        except KeyError:
            print("KeyError", f"\"the header has no system '{bad}', no card such as CTYPE1{bad}\"")
    for bad in ["", "a", "1"]:
        try:
            cards(a.to_header(key=bad))
        except ValueError:
            print("ValueError", WRONG_KEY + repr(bad))
    print(len(find_all_wcs(fits.Header())))


warnings.simplefilter("ignore")
main()
