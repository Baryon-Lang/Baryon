"""Prints with AstroPy 8.0.3 what `shared.byn` prints with Baryon (roadmap 3.32.6).

    python3 -I shared.py > shared.txt
"""

import copy

import numpy as np
from astropy import units as u
from astropy.coordinates import SkyCoord
from astropy.wcs import WCS
from astropy.wcs.wcsapi import HighLevelWCSWrapper
from astropy.wcs.wcsapi.high_level_api import high_level_objects_to_values
from astropy.wcs.wcsapi.high_level_api import values_to_high_level_objects


def system(first: str, second: str, frame: str, crval: np.ndarray) -> WCS:
    w = WCS(naxis=2)
    w.wcs.ctype = [first, second]
    w.wcs.crpix = np.array([50.0, 60.0])
    w.wcs.cdelt = np.array([-0.01, 0.01])
    w.wcs.crval = crval.copy()
    if frame != "":
        w.wcs.radesys = frame
    return w


def main() -> None:
    star = SkyCoord(ra=10.5 * u.deg, dec=41.0 * u.deg)
    stars = SkyCoord(ra=np.array([10.5, 10.6, 10.7]) * u.deg, dec=np.array([41.0, 41.1, 41.2]) * u.deg)
    for w in [
        system("RA---TAN", "DEC--TAN", "", np.array([10.5, 41.1])),
        system("DEC--TAN", "RA---TAN", "FK5", np.array([41.1, 10.5])),
        system("GLON-CAR", "GLAT-CAR", "", np.array([121.0, -21.7])),
    ]:
        first, second = high_level_objects_to_values(star, low_level_wcs=w)
        print(f"{first:.9f} {second:.9f}")
        back = values_to_high_level_objects(first, second, low_level_wcs=w)
        print(len(back), f"{back[0].icrs.ra.deg:.9f}")
        lots, more = high_level_objects_to_values(stars, low_level_wcs=w)
        print(f"{lots[2]:.9f} {more[2]:.9f}")
        both = values_to_high_level_objects(lots, more, low_level_wcs=w)
        print(len(both[0]), f"{both[0].icrs.dec.deg[1]:.9f}")
        wrapped = HighLevelWCSWrapper(copy.deepcopy(w))
        x, y = wrapped.world_to_pixel(star)
        print(f"{float(x):.6f} {float(y):.6f}")
        print(f"{wrapped.pixel_to_world(49.0, 59.0).icrs.dec.deg:.9f}")
        print(wrapped.pixel_n_dim, wrapped.world_n_dim, wrapped.world_axis_physical_types)
        print(wrapped.low_level_wcs.wcs.ctype[0], wrapped.world_axis_units)
        print(wrapped)


main()
