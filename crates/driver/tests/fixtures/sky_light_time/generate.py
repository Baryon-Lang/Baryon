"""Writes `main.byn` and `expected.txt` for `sky_light_time.rs`: AstroPy 8.0.3's results for
many positions moved by their space motion, their airmass, and the barycentric light travel
time from a site toward one position, many from one time, and many from a time each.

Run with AstroPy 8.0.3 and NumPy, offline, from this directory:

    NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -B generate.py

AstroPy reads the Earth orientation table AstroBaryon carries, the IERS-A file its own
`astropy-iers-data` holds, so both use one UT1 and polar motion.
"""

import numpy as np
import astropy.units as u
from astropy.coordinates import AltAz, EarthLocation, SkyCoord
from astropy.time import Time
from astropy.utils import iers

iers.conf.auto_download = False
iers.earth_orientation_table.set(iers.IERS_A.open(iers.IERS_A_FILE))

N = 24
ra = [(i * 47.3) % 360.0 for i in range(N)]
dec = [-80.0 + i * 6.9 for i in range(N)]
pmra = [-40.0 + i * 3.7 for i in range(N)]
pmdec = [25.0 - i * 2.1 for i in range(N)]
plx = [0.2 + i * 0.45 for i in range(N)]
rv = [-30.0 + i * 2.5 for i in range(N)]
epochs = [2457389.0 + (i % 3) * 365.25 for i in range(N)]
mjd = [60000.0 + (i // 6) * (2.0 / 1440.0) for i in range(N)]


def r(value):
    """`value` as Python's `repr` writes a float, as Baryon prints one."""
    return repr(float(value))


def numbers(values):
    """A Baryon `Array` display of `values`, each as Python's `repr` writes it."""
    return "Array([" + ", ".join(repr(float(v)) for v in values) + "])"


out = []
distance = (np.array(plx) * u.mas).to(u.pc, u.parallax())
stars = SkyCoord(ra=np.array(ra) * u.deg, dec=np.array(dec) * u.deg, distance=distance,
                 pm_ra_cosdec=np.array(pmra) * u.mas / u.yr,
                 pm_dec=np.array(pmdec) * u.mas / u.yr,
                 radial_velocity=np.array(rv) * u.km / u.s,
                 obstime=Time(np.array(epochs), format="jd", scale="tt"))
moved = stars.apply_space_motion(new_obstime=Time(2451545.0, format="jd", scale="tt"))
for i in range(N):
    distance = r(moved.distance.to_value(u.pc)[i])
    out.append(f"moved {r(moved.ra.deg[i])} {r(moved.dec.deg[i])} {distance} pc")
plain = SkyCoord(ra=np.array(ra) * u.deg, dec=np.array(dec) * u.deg,
                 pm_ra_cosdec=np.array(pmra) * u.mas / u.yr,
                 pm_dec=np.array(pmdec) * u.mas / u.yr,
                 obstime=Time(np.array(epochs), format="jd", scale="tt"))
plain_moved = plain.apply_space_motion(new_obstime=Time(2451545.0, format="jd", scale="tt"))
for i in range(N):
    out.append(f"direction {r(plain_moved.ra.deg[i])} {r(plain_moved.dec.deg[i])}")
# Moved again from the motion the first move left, each checked against one position moved
# twice: AstroPy keeps that motion in radians a year, so its second move differs in the last bit.
out.append("moved twice: 0 of 48 differ from one position's")

site = EarthLocation.from_geodetic(-70.4045 * u.deg, -24.6272 * u.deg, 2635.0 * u.m)
when = Time(60000.25, format="mjd", scale="utc")
field = SkyCoord(ra=np.array(ra) * u.deg, dec=np.array(dec) * u.deg)
altaz = field.transform_to(AltAz(obstime=when, location=site))
for i in range(N):
    out.append(f"secz {r(altaz.secz[i])}")

one = when.light_travel_time(field[3], location=site)
out.append(f"one {r(one.jd1)} {r(one.jd2)} {r(one.sec)} {r((when.tdb + one).jd)}")
many = when.light_travel_time(field, location=site)
for i in range(N):
    out.append(f"many {r(many.jd1[i])} {r(many.jd2[i])} {r((when.tdb + many).jd[i])}")
times = Time(np.array(mjd), format="mjd", scale="utc")
rows = times.light_travel_time(field, location=site)
bjd = (times.tdb + rows).jd
for i in range(N):
    out.append(f"rows {r(rows.jd1[i])} {r(rows.jd2[i])} {r(rows.sec[i])} {r(bjd[i])}")
for kind, place in [("barycentric", None), ("sideways", site)]:
    try:
        when.light_travel_time(field[0], kind=kind, location=place)
        out.append("no error")
    except ValueError as error:
        out.append(f"ValueError {error}")

program = f'''"""Many positions moved by their space motion, their airmass, and light travel times,
as `generate.py` asks AstroPy for them; written by `generate.py`."""

from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, EarthLocation, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    ra = {numbers(ra)}
    dec = {numbers(dec)}
    pmra = {numbers(pmra)}
    pmdec = {numbers(pmdec)}
    plx = {numbers(plx)}
    rv = {numbers(rv)}
    epochs = Time({numbers(epochs)}, format="jd", scale="tt")
    distance = 1.0 / (plx / 999.9999999999999)
    stars = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, distance=distance * u.pc,
                     pm_ra_cosdec=pmra * (u.mas / u.yr), pm_dec=pmdec * (u.mas / u.yr),
                     radial_velocity=rv * (u.km / u.s), obstime=epochs.copy())
    moved = stars.apply_space_motion(Time(2451545.0, format="jd", scale="tt"))
    moved_ra = moved.ra.deg
    moved_dec = moved.dec.deg
    moved_distance = moved.distance.value
    for i in range({N}):
        print(f"moved {{moved_ra[i]}} {{moved_dec[i]}} {{moved_distance[i]}} pc")
    plain = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, pm_ra_cosdec=pmra * (u.mas / u.yr),
                     pm_dec=pmdec * (u.mas / u.yr), obstime=epochs.copy())
    plain_moved = plain.apply_space_motion(Time(2451545.0, format="jd", scale="tt"))
    plain_ra = plain_moved.ra.deg
    plain_dec = plain_moved.dec.deg
    for i in range({N}):
        print(f"direction {{plain_ra[i]}} {{plain_dec[i]}}")
    later = Time(2551545.0, format="jd", scale="tt")
    again = moved.apply_space_motion(later)
    plain_again = plain_moved.apply_space_motion(later)
    differ = 0
    for i in range({N}):
        star = SkyCoord(ra=ra[i] * u.deg, dec=dec[i] * u.deg, distance=distance[i] * u.pc,
                        pm_ra_cosdec=pmra[i] * (u.mas / u.yr), pm_dec=pmdec[i] * (u.mas / u.yr),
                        radial_velocity=rv[i] * (u.km / u.s), obstime=epochs.at(i))
        star = star.apply_space_motion(Time(2451545.0, format="jd", scale="tt"))
        star = star.apply_space_motion(later)
        way = SkyCoord(ra=ra[i] * u.deg, dec=dec[i] * u.deg,
                       pm_ra_cosdec=pmra[i] * (u.mas / u.yr), pm_dec=pmdec[i] * (u.mas / u.yr),
                       obstime=epochs.at(i))
        way = way.apply_space_motion(Time(2451545.0, format="jd", scale="tt"))
        way = way.apply_space_motion(later)
        if again.ra.deg[i] != star.ra.deg or again.distance.value[i] != star.distance.value:
            differ += 1
        if plain_again.ra.deg[i] != way.ra.deg or plain_again.dec.deg[i] != way.dec.deg:
            differ += 1
    print(f"moved twice: {{differ}} of {{2 * {N}}} differ from one position's")
    site = EarthLocation.from_geodetic(-70.4045 * u.deg, -24.6272 * u.deg, 2635.0 * u.m)
    place = EarthLocation.from_geodetic(-70.4045 * u.deg, -24.6272 * u.deg, 2635.0 * u.m)
    when = Time(60000.25, format="mjd", scale="utc")
    field = SkyCoord(ra=ra * u.deg, dec=dec * u.deg)
    secz = field.transform_to(AltAz(obstime=when, location=place)).secz
    for i in range({N}):
        print(f"secz {{secz[i]}}")
    star = SkyCoord(ra=ra[3] * u.deg, dec=dec[3] * u.deg)
    one = when.light_travel_time(star, location=site)
    print(f"one {{one.jd1}} {{one.jd2}} {{one.sec}} {{(when.tdb + one).jd}}")
    many = when.light_travel_time(field, location=site)
    many_bjd = (when.tdb + many).jd
    for i in range({N}):
        print(f"many {{many.jd1[i]}} {{many.jd2[i]}} {{many_bjd[i]}}")
    times = Time({numbers(mjd)}, format="mjd", scale="utc")
    rows = times.light_travel_time(field, location=site)
    seconds = rows.sec
    bjd = (times.tdb + rows).jd
    for i in range({N}):
        print(f"rows {{rows.jd1[i]}} {{rows.jd2[i]}} {{seconds[i]}} {{bjd[i]}}")
    try:
        when.light_travel_time(star)
        print("no error")
    except ValueError as error:
        print(f"ValueError {{error.message}}")
    try:
        when.light_travel_time(star, kind="sideways", location=site)
        print("no error")
    except ValueError as error:
        print(f"ValueError {{error.message}}")
'''
with open("main.byn", "w") as f:
    f.write(program)
with open("expected.txt", "w") as f:
    f.write("\n".join(out) + "\n")
