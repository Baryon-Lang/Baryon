"""Writes `main.byn` and `expected.txt`, the program and output of the interpolated-frame test
in `../../build/sky_many.rs` (roadmap 4.2.4.6).

Run it in this directory with AstroPy 8.0.2 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains: `NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL
AVX512_SPR" python3 generate.py`. AstroPy reads Earth orientation from `astropy-iers-data`'s
`finals2000A.all`, the file the release's table is made from, with downloads off.

It picks 60 positions and 60 different times over five hours with a fixed seed, and writes a
program that moves them from ICRS into `GCRS`, `CIRS`, `ITRS` and `AltAz` with refraction, with
and without a distance (`ITRS` without), and from `AltAz` back to ICRS, each row at its own
time with frames interpolated at a resolution of 300 s, and AstroPy's results for the same
transforms under `erfa_astrom.set(ErfaAstromInterpolator(300 * u.s))`: each row's longitude
and latitude in degrees, and its distance in parsecs, as shortest round-trip text, followed by `pc`.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import random
import warnings

import astropy.units as u
import numpy as np
from astropy.coordinates import CIRS, GCRS, ICRS, ITRS, AltAz, EarthLocation, SkyCoord
from astropy.coordinates.erfa_astrom import ErfaAstromInterpolator, erfa_astrom
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(4246)

N = 60
lon = [random.uniform(0.0, 360.0) for _ in range(N)]
lat = [random.uniform(-90.0, 90.0) for _ in range(N)]
distance = [random.uniform(1.0, 5000.0) for _ in range(N)]
offsets = sorted(random.uniform(0.0, 5.0 / 24.0) for _ in range(N))
times = Time("2025-03-01 01:00:00") + np.array(offsets) * u.day
site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)


def literal(values):
    """`values` as a Baryon list display of floats, each as Python's `repr` writes it."""
    return "[" + ", ".join(repr(float(v)) for v in values) + "]"


def rows(coordinate, with_distance):
    """One line per row: longitude and latitude in degrees, and the distance in parsecs."""
    spherical = coordinate.spherical
    lons = spherical.lon.degree
    lats = spherical.lat.degree
    out = []
    for i in range(N):
        line = f"{float(lons[i])!r} {float(lats[i])!r}"
        if with_distance:
            line += f" {float(coordinate.distance.to_value(u.pc)[i])!r} pc"
        out.append(line)
    return out


frames = {
    "gcrs": GCRS(obstime=times),
    "cirs": CIRS(obstime=times),
    "itrs": ITRS(obstime=times),
    "altaz": AltAz(obstime=times, location=site, pressure=1013.25 * u.hPa,
                   temperature=10.0 * u.deg_C),
}
expected = []
with erfa_astrom.set(ErfaAstromInterpolator(300 * u.s)):
    for name, frame in frames.items():
        for with_distance in [False, True]:
            if name == "itrs" and with_distance:
                continue
            start = SkyCoord(ra=lon * u.deg, dec=lat * u.deg,
                             distance=distance * u.pc if with_distance else None)
            moved = start.transform_to(frame)
            expected.append(f"{name} {'distance' if with_distance else 'direction'}")
            expected += rows(moved, with_distance)
            if name == "altaz":
                expected.append(f"back {'distance' if with_distance else 'direction'}")
                expected += rows(moved.transform_to(ICRS()), with_distance)

program = f'''"""Written by generate.py: positions with a time each through frames interpolated at
300 s, compared with AstroPy 8.0.2's `ErfaAstromInterpolator`."""

from astrobaryon import units as u
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERS_A, IERSRangeError
from coordinates_angles import angle_to
from coordinates_dated import altaz_frame, cirs_frame, gcrs_frame
from coordinates_dated_interpolated import from_icrs_interpolated, to_icrs_interpolated
from coordinates_dated_many import HeldMany, held_many
from coordinates_lengths import LENGTH_PC
from coordinates_earth import EarthLocation
from coordinates_frames import CIRS_FRAME, ITRS_FRAME
from math import nan


def shown(name: str, h: HeldMany, with_distance: bool) -> None:
    """Prints `name`, then each row's longitude and latitude in degrees, as `SkyCoord` gives
    them, and its distance when it has one."""
    print(name)
    for i in range(h.lon.shape[0]):
        lon = angle_to(h.lon[i], "rad", "deg")
        lat = angle_to(h.lat[i], "rad", "deg")
        if with_distance:
            print(lon, lat, h.distance[i], "pc")
        else:
            print(lon, lat)


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    """Moves the positions through each frame and prints them."""
    table = IERS_A.open()
    when = Time("2025-03-01 01:00:00")
    site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)
    jd1 = Array({literal(times.jd1)})
    jd2 = Array({literal(times.jd2)})
    lon = Array({literal(lon)})
    lat = Array({literal(lat)})
    far = Array({literal(distance)})
    near = Array.zeros({N}) * nan
    resolution = 300.0 / 86400.0
    frames = [gcrs_frame(when), cirs_frame(when, table, CIRS_FRAME),
              cirs_frame(when, table, ITRS_FRAME),
              altaz_frame(when, site, table, 1013.25 * u.hPa, 10.0 * u.deg_C, None, None)]
    names = ["gcrs", "cirs", "itrs", "altaz"]
    for k in range(4):
        for with_distance in [False, True]:
            if k == 2 and with_distance:
                continue
            start = held_many(lon, lat, 0, near, LENGTH_PC)
            if with_distance:
                start = held_many(lon, lat, 0, far, LENGTH_PC)
            label = "distance" if with_distance else "direction"
            moved = from_icrs_interpolated(start, frames[k], jd1, jd2, table, resolution)
            shown(names[k] + " " + label, moved, with_distance)
            if k == 3:
                back = to_icrs_interpolated(moved, frames[k], jd1, jd2, table, resolution)
                shown("back " + label, back, with_distance)
'''
with open("main.byn", "w") as handle:
    handle.write(program)
with open("expected.txt", "w") as handle:
    handle.write("\n".join(expected) + "\n")
