"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_hadec.rs`.

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains: `NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL
AVX512_SPR" python3 generate.py`. AstroPy reads Earth orientation from `astropy-iers-data`'s
`finals2000A.all`, the file the release's table is made from, with downloads off.

It picks places, times and positions with a fixed seed, writes a Baryon program that takes each
position into `HADec` with and without refraction and a distance, from there into every other
dated frame and back, makes positions from azimuth and altitude and from hour angle and
declination, one, many and many at a time each, and writes what AstroPy prints for the same
calls, every float as its shortest round-trip text, so the test checks each digit.
"""

import random
import warnings

import astropy.units as u
import numpy as np
from astropy.coordinates import CIRS, GCRS, ITRS, AltAz, EarthLocation, HADec, SkyCoord
from astropy.coordinates.erfa_astrom import ErfaAstromInterpolator, erfa_astrom
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(42187)
program = [
    '"""Written by generate.py: SkyCoord in HADec, compared with AstroPy 8.0.3."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import AltAz, CIRS, EarthLocation, GCRS, HADec, ITRS, SkyCoord",
    "from astrobaryon.coordinates.erfa_astrom import ErfaAstromInterpolator",
    "from astrobaryon.time import Time",
    "from astrobaryon.utils.iers import IERS_A, IERSRangeError",
    "",
    "",
    "def shown(values: Array[f64, 1]) -> str:",
    '    """Every value of `values`, on one line."""',
    "    return \" \".join([f\"{value}\" for value in values])",
    "",
    "",
    "def main() -> Raises[None, OSError | ValueError | IERSRangeError]:",
    "    table = IERS_A.open()",
]
expected = []


def run(line):
    """Adds one statement to the program."""
    program.append("    " + line)


def emit(what, *values):
    """Adds a `print` of `what` to the program and the numbers AstroPy gives for it."""
    program.append(f"    print({what})")
    flat = np.concatenate([np.ravel(value) for value in values])
    expected.append(" ".join(repr(float(value)) for value in flat))


def array(values):
    """A Baryon array display."""
    return "Array([" + ", ".join(repr(float(value)) for value in values) + "])"


AIR = {
    "pressure": 1013.25 * u.hPa,
    "temperature": 10.0 * u.deg_C,
    "relative_humidity": 0.5,
    "obswl": 0.55 * u.micron,
}
AIR_TEXT = (
    ", pressure=1013.25 * u.hPa, temperature=10.0 * u.deg_C, relative_humidity=0.5,"
    " obswl=0.55 * u.micron"
)
PLACES = [
    (-70.73, -29.257, 2400.0),
    (-155.4681, 19.8283, 4160.0),
    (17.8792, 28.7569, 2396.0),
    (-111.6, 31.96, 2096.0),
]


def site(name, index):
    """One of the four observatories, called `name` in the program."""
    lon, lat, height = PLACES[index % len(PLACES)]
    run(
        f"{name} = EarthLocation.from_geodetic({lon!r} * u.deg, {lat!r} * u.deg, "
        f"{height!r} * u.m)"
    )
    return EarthLocation.from_geodetic(lon * u.deg, lat * u.deg, height * u.m)


def moment(name):
    """A random UTC time from 2000 to 2026, called `name` in the program."""
    text = (Time("2000-01-01 00:00:00") + random.uniform(0.0, 9800.0) * u.day).iso
    run(f'{name} = Time("{text}")')
    return Time(text)


def sky(low=-90.0):
    """A random longitude and a latitude above `low`, degrees."""
    return random.uniform(0.0, 360.0), random.uniform(low, 90.0)


def far(index):
    """A distance for every other position, as AstroPy's keywords and the program's text."""
    if index % 2 == 0:
        return {}, ""
    distance = random.choice([1.0e-6, 1.0, 1000.0]) * random.uniform(1.0, 5.0)
    return {"distance": distance * u.pc}, f", distance={distance!r} * u.pc"


def angles(name, c):
    """Prints the hour angle and declination of `name`."""
    emit(f"{name}.ha.hour, {name}.dec.degree", c.ha.hour, c.dec.deg)


def round_trip(name, c, distance):
    """Prints `name` out of its frame, in ICRS and Galactic, and its distance if it has one."""
    emit(f"{name}.icrs.ra.degree, {name}.icrs.dec.degree", c.icrs.ra.deg, c.icrs.dec.deg)
    emit(f"{name}.galactic.l.degree, {name}.galactic.b.degree", c.galactic.l.deg, c.galactic.b.deg)
    if distance:
        emit(f"{name}.distance.value, {name}.icrs.distance.value", c.distance.pc, c.icrs.distance.pc)


# ICRS to HADec, back, and on to each of the other dated frames, HADec elsewhere included.
for index in range(16):
    place, other = site("place", index), site("other", index + 1)
    when, later = moment("when"), moment("later")
    air, air_text = (AIR, AIR_TEXT) if index % 4 >= 2 else ({}, "")
    ra, dec = sky()
    distance, distance_text = far(index)
    star = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, **distance)
    run(f"star = SkyCoord(ra={ra!r} * u.deg, dec={dec!r} * u.deg{distance_text})")
    frame = HADec(obstime=when, location=place, **air)
    run(f"frame = HADec(obstime=when, location=place, table=table{air_text})")
    seen = star.transform_to(frame)
    run("seen = star.transform_to(frame)")
    angles("seen", seen)
    round_trip("seen", seen, distance)
    emit("seen.ha.degree, seen.ha.radian", seen.ha.deg, seen.ha.rad)
    other_star = SkyCoord(ra=(ra + 3.0) * u.deg, dec=dec * 0.9 * u.deg).transform_to(frame)
    run(f"near = SkyCoord(ra={ra + 3.0!r} * u.deg, dec={dec * 0.9!r} * u.deg).transform_to(frame)")
    emit(
        "seen.separation(near).degree, seen.position_angle(near).degree",
        seen.separation(other_star).deg,
        seen.position_angle(other_star).deg,
    )
    run("above = seen.transform_to(AltAz(obstime=later, location=other, table=table))")
    horizon = seen.transform_to(AltAz(obstime=later, location=other))
    emit("above.az.degree, above.alt.degree", horizon.az.deg, horizon.alt.deg)
    run("again = above.transform_to(HADec(obstime=later, location=place, table=table))")
    angles("again", horizon.transform_to(HADec(obstime=later, location=place)))
    run("moved = seen.transform_to(HADec(obstime=later, location=other, table=table))")
    angles("moved", seen.transform_to(HADec(obstime=later, location=other)))
    run("gcrs = seen.transform_to(GCRS(obstime=later))")
    gcrs = seen.transform_to(GCRS(obstime=later))
    emit("gcrs.ra.degree, gcrs.dec.degree", gcrs.ra.deg, gcrs.dec.deg)
    run("from_gcrs = gcrs.transform_to(frame)")
    angles("from_gcrs", gcrs.transform_to(frame))
    for name, moment_there in (("when", when), ("later", later)):
        run(f"cirs = seen.transform_to(CIRS(obstime={name}, table=table))")
        cirs = seen.transform_to(CIRS(obstime=moment_there))
        emit("cirs.ra.degree, cirs.dec.degree", cirs.ra.deg, cirs.dec.deg)
        run("from_cirs = cirs.transform_to(frame)")
        angles("from_cirs", cirs.transform_to(frame))
        run(f"itrs = seen.transform_to(ITRS(obstime={name}, table=table))")
        itrs = seen.transform_to(ITRS(obstime=moment_there))
        run("x, y, z = itrs.unit_vector")
        unit = itrs.cartesian / itrs.cartesian.norm()
        if not distance:
            unit = itrs.cartesian
            emit("x, y, z", unit.x.value, unit.y.value, unit.z.value)
        run("from_itrs = itrs.transform_to(frame)")
        angles("from_itrs", itrs.transform_to(frame))
        run("met = itrs.transform_to(frame)")
        met = itrs.transform_to(frame)
        emit(
            "met.separation(near).degree, near.separation(met).degree",
            met.separation(other_star).deg,
            other_star.separation(met).deg,
        )
        run("on = met.icrs")
        on = itrs.transform_to(frame).icrs
        emit("on.ra.degree, on.dec.degree", on.ra.deg, on.dec.deg)

# Positions made in the two frames, one by one.
for index in range(12):
    place, when = site("place", index), moment("when")
    air, air_text = (AIR, AIR_TEXT) if index % 4 >= 2 else ({}, "")
    distance, distance_text = far(index)
    lon, lat = sky(5.0)
    horizon = AltAz(obstime=when, location=place, **air)
    mount = HADec(obstime=when, location=place, **air)
    run(f"horizon = AltAz(obstime=when, location=place, table=table{air_text})")
    run(f"mount = HADec(obstime=when, location=place, table=table{air_text})")
    made = SkyCoord(az=lon * u.deg, alt=lat * u.deg, frame=horizon, **distance)
    run(f"made = SkyCoord(az={lon!r} * u.deg, alt={lat!r} * u.deg, frame=horizon{distance_text})")
    emit("made.az.degree, made.alt.degree", made.az.deg, made.alt.deg)
    round_trip("made", made, distance)
    run("turned = made.transform_to(mount)")
    angles("turned", made.transform_to(mount))
    made = SkyCoord(lon * u.deg, lat * u.deg, frame=mount, **distance)
    run(f"made = SkyCoord({lon!r} * u.deg, {lat!r} * u.deg, frame=mount{distance_text})")
    angles("made", made)
    round_trip("made", made, distance)
    run("turned = made.transform_to(horizon)")
    turned = made.transform_to(horizon)
    emit("turned.az.degree, turned.alt.degree", turned.az.deg, turned.alt.deg)
    run("itrs = made.transform_to(ITRS(obstime=when, table=table)).icrs")
    itrs = made.transform_to(ITRS(obstime=when)).icrs
    emit("itrs.ra.degree, itrs.dec.degree", itrs.ra.deg, itrs.dec.deg)

# Many at once, at one time and at a time each.
COUNT = 6
for index in range(4):
    place, when = site("place", index), moment("when")
    air, air_text = (AIR, AIR_TEXT) if index >= 2 else ({}, "")
    points = [sky(5.0) for _ in range(COUNT)]
    lons, lats = np.array(points).T
    lengths = np.array([random.uniform(1.0, 900.0) for _ in range(COUNT)])
    distance = {"distance": lengths * u.pc} if index % 2 else {}
    distance_text = f", distance={array(lengths)} * u.pc" if index % 2 else ""
    given = f"{array(lons)} * u.deg, {array(lats)} * u.deg"
    named = "{}=" + f"{array(lons)} * u.deg, " + "{}=" + f"{array(lats)} * u.deg"
    hours = np.array([random.uniform(0.0, 9.0) for _ in range(COUNT)])
    day = float(int(when.jd))
    run(f"times = Time({array([day] * COUNT)}, {array(hours / 24.0)}, format=\"jd\")")
    times = Time(np.full(COUNT, day), hours / 24.0, format="jd")
    stars = SkyCoord(lons * u.deg, lats * u.deg, **distance)
    run(f"stars = SkyCoord({given}{distance_text})")
    for name, moments in (("when", when), ("times", times)):
        mount = HADec(obstime=moments, location=place, **air)
        horizon = AltAz(obstime=moments, location=place, **air)
        run(f"mount_{name} = HADec(obstime={name}, location=place, table=table{air_text})")
        run(f"horizon_{name} = AltAz(obstime={name}, location=place, table=table{air_text})")
        for made, text in (
            (stars.transform_to(mount), f"stars.transform_to(mount_{name})"),
            (
                SkyCoord(ha=lons * u.deg, dec=lats * u.deg, frame=mount, **distance),
                f"SkyCoord({named.format('ha', 'dec')}, frame=mount_{name}{distance_text})",
            ),
            (
                SkyCoord(lons * u.deg, lats * u.deg, frame=mount, **distance),
                f"SkyCoord({given}, frame=mount_{name}{distance_text})",
            ),
        ):
            run(f"many = {text}")
            emit("shown(many.ha.hour), shown(many.dec.degree)", made.ha.hour, made.dec.deg)
            emit("shown(many.icrs.ra.degree)", made.icrs.ra.deg)
            emit("shown(many.icrs.dec.degree)", made.icrs.dec.deg)
            run(f"up = many.transform_to(horizon_{name})")
            up = made.transform_to(horizon)
            emit("shown(up.az.degree), shown(up.alt.degree)", up.az.deg, up.alt.deg)
        # With the Earth's place and turning worked out every five minutes.
        coarse = f"mount_{name}, erfa_astrom=ErfaAstromInterpolator(300.0 * u.s)"
        run(f"soon = stars.transform_to({coarse})")
        run(f"over = soon.transform_to({coarse.replace('mount', 'horizon')})")
        with erfa_astrom.set(ErfaAstromInterpolator(300 * u.s)):
            near = stars.transform_to(mount)
            over = near.transform_to(horizon)
        emit("shown(soon.ha.hour), shown(soon.dec.degree)", near.ha.hour, near.dec.deg)
        emit("shown(over.az.degree), shown(over.alt.degree)", over.az.deg, over.alt.deg)
        # By way of ITRS, from which AstroPy hands the frame a vector.
        run(f"itrs_{name} = ITRS(obstime={name}, table=table)")
        run(f"back = stars.transform_to(itrs_{name}).transform_to(mount_{name})")
        back = stars.transform_to(ITRS(obstime=moments)).transform_to(mount)
        emit("shown(back.ha.hour), shown(back.dec.degree)", back.ha.hour, back.dec.deg)
        run(f"back = many.transform_to(itrs_{name}).transform_to(mount_{name})")
        back = made.transform_to(ITRS(obstime=moments)).transform_to(mount)
        emit("shown(back.ha.hour), shown(back.dec.degree)", back.ha.hour, back.dec.deg)
        emit("shown(back.icrs.ra.degree)", back.icrs.ra.deg)
        emit("shown(back.icrs.dec.degree)", back.icrs.dec.deg)
        made = SkyCoord(az=lons * u.deg, alt=lats * u.deg, frame=horizon, **distance)
        run(f"many = SkyCoord({named.format('az', 'alt')}, frame=horizon_{name}{distance_text})")
        emit("shown(many.icrs.ra.degree)", made.icrs.ra.deg)
        emit("shown(many.icrs.dec.degree)", made.icrs.dec.deg)

with open("main.byn", "w", encoding="utf-8") as out:
    out.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as out:
    out.write("\n".join(expected) + "\n")
