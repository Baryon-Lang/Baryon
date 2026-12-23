"""Record AstroPy 8.0.3's world coordinate systems for the tests of `astrobaryon.wcs` (roadmap
3.32.1).

Usage: python3 -I record.py

Run it with AstroPy 8.0.3 installed, whose `astropy.wcs` computes through wcslib. It writes
`wcs.txt` beside itself: 180 random two-axis systems, 20 for each of the TAN, SIN, ARC, ZEA,
STG, CAR, CEA, MER and AIT projections, on `RA`/`DEC`, `GLON`/`GLAT` or `ELON`/`ELAT` axes,
the latitude axis first in one case of five, with a `CD` matrix or `CDELT` and a rotating `PC`
matrix, a reference value anywhere on the sky (the longitude from -180 to 540), and `LONPOLE`
and `LATPOLE` given in some cases. Systems wcslib refuses are drawn again.

Per case: `wcs lng_type lat_type projection order`, then `crpix`, `crval`, the matrix (four
numbers, `cd` or `pc` by the first word) and `cdelt`, `lonpole latpole lambda` (NaN when not
given); then 40 pixels `x y`, 0-based, partly off any sensible image; their world coordinates
from `wcs_pix2world` with origin 0; and the world coordinates turned back to pixels by
`wcs_world2pix`; and `proj_plane_pixel_scales` and `proj_plane_pixel_area`. Every float is
written with `repr`.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import math
import warnings
from pathlib import Path

import astropy
import numpy as np
from astropy.wcs import WCS
from astropy.wcs.utils import proj_plane_pixel_area, proj_plane_pixel_scales

HERE = Path(__file__).parent
PROJECTIONS = ["TAN", "SIN", "ARC", "ZEA", "STG", "CAR", "CEA", "MER", "AIT"]
AXES = [("RA--", "DEC-"), ("GLON", "GLAT"), ("ELON", "ELAT")]


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def system(rng, projection):
    """A random system of `projection`, and its settings."""
    lng, lat = AXES[int(rng.integers(len(AXES)))]
    swapped = rng.random() < 0.2
    zenithal = projection in ("TAN", "SIN", "ARC", "ZEA", "STG")
    scale = rng.uniform(1e-4, 0.05) if zenithal else rng.uniform(0.05, 2.0)
    angle = rng.uniform(0.0, 360.0)
    flip = -1.0 if rng.random() < 0.7 else 1.0
    cdelt = [flip * scale, scale * rng.uniform(0.8, 1.25)]
    pc = [[math.cos(math.radians(angle)), -math.sin(math.radians(angle))],
          [math.sin(math.radians(angle)), math.cos(math.radians(angle))]]
    use_cd = rng.random() < 0.5
    w = WCS(naxis=2)
    types = [f"{lng}-{projection}", f"{lat}-{projection}"]
    order = "lng"
    if swapped:
        types = types[::-1]
        cdelt = cdelt[::-1]
        order = "lat"
    w.wcs.ctype = types
    crpix = [rng.uniform(-50, 300), rng.uniform(-50, 300)]
    lng_value = rng.uniform(-180.0, 540.0)
    lat_value = rng.uniform(-89.0, 89.0) if rng.random() < 0.9 else float(rng.choice([-90, 90]))
    crval = [lng_value, lat_value] if not swapped else [lat_value, lng_value]
    w.wcs.crpix = crpix
    w.wcs.crval = crval
    matrix = pc
    if use_cd:
        matrix = [[cdelt[0] * pc[0][0], cdelt[0] * pc[0][1]],
                  [cdelt[1] * pc[1][0], cdelt[1] * pc[1][1]]]
        w.wcs.cd = matrix
    else:
        w.wcs.cdelt = cdelt
        w.wcs.pc = pc
    lonpole = math.nan
    latpole = math.nan
    if rng.random() < 0.3:
        lonpole = float(rng.choice([0.0, 180.0, rng.uniform(-180, 180)]))
        w.wcs.lonpole = lonpole
    if rng.random() < 0.3:
        latpole = float(rng.uniform(-90, 90))
        w.wcs.latpole = latpole
    lam = math.nan
    if projection == "CEA" and rng.random() < 0.5:
        lam = float(rng.uniform(0.2, 1.0))
        w.wcs.set_pv([(2 if not swapped else 1, 1, lam)])
    w.wcs.set()
    head = (f"wcs {lng} {lat} {projection} {order} {'cd' if use_cd else 'pc'}")
    lines = [head, floats(crpix), floats(crval), floats(matrix), floats(cdelt),
             floats([lonpole, latpole, lam])]
    return w, lines


def case(rng, projection):
    """One case's lines."""
    while True:
        try:
            w, lines = system(rng, projection)
            break
        except Exception:
            continue
    spread = 400.0 if projection in ("TAN", "SIN", "ARC", "ZEA", "STG") else 200.0
    pixels = np.column_stack([rng.uniform(-spread, spread, 40) + w.wcs.crpix[0],
                              rng.uniform(-spread, spread, 40) + w.wcs.crpix[1]])
    world = w.wcs_pix2world(pixels, 0)
    back = w.wcs_world2pix(world, 0)
    scales = list(proj_plane_pixel_scales(w)) + [proj_plane_pixel_area(w)]
    return lines + [floats(pixels), floats(world), floats(back), floats(scales)]


def main():
    """Writes `wcs.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261219)
    lines = []
    for projection in PROJECTIONS:
        for _ in range(20):
            lines += case(rng, projection)
    (HERE / "wcs.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
