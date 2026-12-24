"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_apparent.rs`.

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains: `NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL
AVX512_SPR" python3 generate.py`. AstroPy reads Earth orientation from `astropy-iers-data`'s
`finals2000A.all`, the file the release's table is made from, with downloads off.

It picks places, times and positions with a fixed seed, writes a Baryon program that takes each
position into `TETE` and `TEME`, from the Earth's centre and from a place, with and without a
distance, from there into every other dated frame and back, makes positions in the frames of a
time from their angles or their x, y and z, one, many and many at a time each, and writes what
AstroPy prints for the same calls, every float as its shortest round-trip text, so the test checks
each digit. Where the two take different steps the program compares its numbers with AstroPy's
itself, and prints whether they agree.
"""

import random
import warnings

import astropy.units as u
import numpy as np
from astropy.coordinates import (
    CIRS,
    GCRS,
    HCRS,
    ITRS,
    TEME,
    TETE,
    AltAz,
    EarthLocation,
    Galactocentric,
    HADec,
    PrecessedGeocentric,
    SkyCoord,
)
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(42188)
program = [
    '"""Written by generate.py: SkyCoord in TETE and TEME, compared with AstroPy 8.0.3."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import AltAz, CIRS, EarthLocation, Galactocentric, GCRS, HADec",
    "from astrobaryon.coordinates import HCRS, ITRS, PrecessedGeocentric, SkyCoord, TEME, TETE",
    "from astrobaryon.time import Time",
    "from astrobaryon.utils.iers import IERS_A, IERSRangeError",
    "",
    "",
    "def shown(values: Array[f64, 1]) -> str:",
    '    """Every value of `values`, on one line."""',
    "    return \" \".join([f\"{value}\" for value in values])",
    "",
    "",
    "def agree(got: Array[f64, 1], want: Array[f64, 1], bound: f64) -> bool:",
    '    """Whether every value of `got` is within `bound` of that of `want`."""',
    "    for i in range(want.shape[0]):",
    "        if abs(got[i] - want[i]) > bound:",
    "            return False",
    "    return got.shape[0] == want.shape[0]",
]
expected = []
parts_made = []


def begin():
    """Starts the next function of the program: one with every line would need more stack than a
    program has."""
    name = f"part_{len(parts_made)}"
    parts_made.append(name)
    program.extend([
        "",
        "",
        f"def {name}(table: IERS_A) -> Raises[None, OSError | ValueError | IERSRangeError]:",
    ])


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


def emit_near(parts, bound, *values):
    """Checks that the program's `parts` are within `bound` of the numbers AstroPy gives, where
    the two round differently on the way."""
    program.append(f"    print(agree(Array([{', '.join(parts)}]), {array(values)}, {bound!r}))")
    expected.append("True")


def pair(name, c, lon="ra", lat="dec", exact=True):
    """Prints the two angles of `name`, called `lon` and `lat` in its frame, or checks them to a
    microarcsecond."""
    parts = [f"{name}.{lon}.degree", f"{name}.{lat}.degree"]
    values = getattr(c, lon).deg, getattr(c, lat).deg
    if exact:
        emit(", ".join(parts), *values)
    else:
        emit_near(parts, 2.8e-10, *values)


def vector(name, c, distance, exact=True):
    """Prints the x, y and z of `name`, in parsecs, or its unit vector with no distance, or checks
    them to 5e-12 of its length."""
    unit = u.pc if distance else u.dimensionless_unscaled
    values = [part.to_value(unit) for part in (c.cartesian.x, c.cartesian.y, c.cartesian.z)]
    parts = [f"{name}.x.value", f"{name}.y.value", f"{name}.z.value"]
    if not distance:
        run(f"x, y, z = {name}.unit_vector")
        parts = ["x", "y", "z"]
    if exact:
        emit(", ".join(parts), *values)
    else:
        emit_near(parts, 5.0e-12 * float(np.linalg.norm(values)), *values)


def alike(source, frame, later):
    """Whether AstroPy's path from `source`, `TETE` or `TEME`, to `frame` and its path back round
    as the program's do. AstroPy goes on to the ITRS of the target's time and place before it
    leaves ITRS, and the program leaves the ITRS it is in."""
    moved = (GCRS, CIRS, HCRS, PrecessedGeocentric)
    if source == "seen":
        return not isinstance(frame, TEME), isinstance(frame, (GCRS, CIRS, HCRS, TETE, ITRS))
    apart = isinstance(frame, TETE) or (later and isinstance(frame, moved))
    return not apart, not apart and not isinstance(frame, (AltAz, HADec, PrecessedGeocentric))


# ICRS to TETE and TEME, back, on to each other dated frame, and from it back again.
for index in range(12):
    begin()
    place, other = site("place", index), site("other", index + 1)
    when, later = moment("when"), moment("later")
    ra, dec = sky()
    distance, distance_text = far(index)
    star = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, **distance)
    run(f"star = SkyCoord(ra={ra!r} * u.deg, dec={dec!r} * u.deg{distance_text})")
    placed, placed_text = ({"location": place}, ", location=place") if index % 4 >= 2 else ({}, "")
    true, mean = TETE(obstime=when, **placed), TEME(obstime=when)
    run(f"true = TETE(obstime=when{placed_text}, table=table)")
    run("mean = TEME(obstime=when, table=table)")
    seen, flown = star.transform_to(true), star.transform_to(mean)
    run("seen = star.transform_to(true)")
    run("flown = star.transform_to(mean)")
    pair("seen", seen)
    vector("flown", flown, distance)
    pair("seen.icrs", seen.icrs)
    pair("flown.icrs", flown.icrs)
    pair("seen.galactic", seen.galactic, "l", "b")
    if distance:
        emit("seen.distance.value, seen.icrs.distance.value", seen.distance.pc,
             seen.icrs.distance.pc)
    near = SkyCoord(ra=(ra + 3.0) * u.deg, dec=dec * 0.9 * u.deg).transform_to(true)
    run(f"near = SkyCoord(ra={ra + 3.0!r} * u.deg, dec={dec * 0.9!r} * u.deg).transform_to(true)")
    emit("seen.separation(near).degree", seen.separation(near).deg)
    for name, t in (("when", when), ("later", later)):
        for text, frame, lon, lat in (
            (f"GCRS(obstime={name})", GCRS(obstime=t), "ra", "dec"),
            (f"CIRS(obstime={name}, table=table)", CIRS(obstime=t), "ra", "dec"),
            (f"HCRS(obstime={name})", HCRS(obstime=t), "ra", "dec"),
            (f'PrecessedGeocentric(obstime={name}, equinox="J2010")',
             PrecessedGeocentric(obstime=t, equinox="J2010"), "ra", "dec"),
            (f"TETE(obstime={name}, table=table)", TETE(obstime=t), "ra", "dec"),
            (f"TETE(obstime={name}, location=other, table=table)",
             TETE(obstime=t, location=other), "ra", "dec"),
            (f"AltAz(obstime={name}, location=other, table=table)",
             AltAz(obstime=t, location=other), "az", "alt"),
            (f"HADec(obstime={name}, location=place, table=table)",
             HADec(obstime=t, location=place), "ha", "dec"),
            (f"ITRS(obstime={name}, table=table)", ITRS(obstime=t), "", ""),
            (f"TEME(obstime={name}, table=table)", TEME(obstime=t), "", ""),
        ):
            if isinstance(frame, HCRS) and not distance:
                continue  # a move of origin, which AstroPy refuses for a direction
            for source, c, back, back_frame in (
                ("seen", seen, "true", true), ("flown", flown, "mean", mean)
            ):
                run(f"there = {source}.transform_to({text})")
                there = c.transform_to(frame)
                out, home = alike(source, frame, name == "later")
                if lon:
                    pair("there", there, lon, lat, out)
                else:
                    vector("there", there, distance, out)
                run(f"again = there.transform_to({back})")
                again = there.transform_to(back_frame)
                if source == "seen":
                    pair("again", again, exact=home)
                else:
                    vector("again", again, distance, home)
# Positions made in the frames of a time, one by one: from angles, and from x, y and z.
for index in range(8):
    begin()
    place, when = site("place", index), moment("when")
    distance, distance_text = far(index)
    lon, lat = sky()
    here = {"location": place} if index % 4 >= 2 else {}
    here_text = ", location=place" if here else ""
    for text, frame in (
        ("GCRS(obstime=when)", GCRS(obstime=when)),
        ("CIRS(obstime=when, table=table)", CIRS(obstime=when)),
        (f"TETE(obstime=when{here_text}, table=table)", TETE(obstime=when, **here)),
    ):
        given = f"ra={lon!r} * u.deg, dec={lat!r} * u.deg"
        run(f"made = SkyCoord({given}, frame={text}{distance_text})")
        made = SkyCoord(ra=lon * u.deg, dec=lat * u.deg, frame=frame, **distance)
        pair("made", made)
        pair("made.icrs", made.icrs)
        run("up = made.transform_to(AltAz(obstime=when, location=place, table=table))")
        pair("up", made.transform_to(AltAz(obstime=when, location=place)), "az", "alt")
    spot = [random.uniform(-7000.0, 7000.0) for _ in range(3)]
    given = ", ".join(f"{axis}={part!r} * u.km" for axis, part in zip("xyz", spot))
    parts = dict(zip("xyz", spot * u.km))
    for text, frame in (
        ("TEME(obstime=when, table=table)", TEME(obstime=when)),
        ("ITRS(obstime=when, table=table)", ITRS(obstime=when)),
        ("Galactocentric()", Galactocentric()),
    ):
        run(f"made = SkyCoord({given}, frame={text})")
        made = SkyCoord(**parts, frame=frame)
        vector("made", made, True, False)
        pair("made.icrs", made.icrs, exact=False)
        if not isinstance(frame, Galactocentric):
            run("down = made.transform_to(ITRS(obstime=when, table=table)).earth_location")
            down = made.transform_to(ITRS(obstime=when)).earth_location
            emit_near(["down.lon.degree", "down.lat.degree"], 2.8e-10, down.lon.deg, down.lat.deg)
            emit_near(["down.height.value"], 1.0e-4, down.height.to_value(u.m))

# Many at once, at one time and at a time each.
COUNT = 6
for index in range(4):
    begin()
    place, when = site("place", index), moment("when")
    lons, lats = np.array([sky() for _ in range(COUNT)]).T
    lengths = np.array([random.uniform(1.0, 900.0) for _ in range(COUNT)])
    distance = {"distance": lengths * u.pc} if index % 2 else {}
    distance_text = f", distance={array(lengths)} * u.pc" if index % 2 else ""
    given = f"{array(lons)} * u.deg, {array(lats)} * u.deg"
    hours = np.array([random.uniform(0.0, 9.0) for _ in range(COUNT)])
    day = float(int(when.jd))
    run(f"times = Time({array([day] * COUNT)}, {array(hours / 24.0)}, format=\"jd\")")
    times = Time(np.full(COUNT, day), hours / 24.0, format="jd")
    stars = SkyCoord(lons * u.deg, lats * u.deg, **distance)
    run(f"stars = SkyCoord({given}{distance_text})")
    spots = np.array([[random.uniform(-7000.0, 7000.0) for _ in range(COUNT)] for _ in range(3)])
    parts = dict(zip("xyz", spots * u.km))
    parts_text = ", ".join(f"{axis}={array(row)} * u.km" for axis, row in zip("xyz", spots))
    here = {"location": place} if index >= 2 else {}
    here_text = ", location=place" if here else ""
    for name, moments in (("when", when), ("times", times)):
        true, mean = TETE(obstime=moments, **here), TEME(obstime=moments)
        run(f"true_{name} = TETE(obstime={name}{here_text}, table=table)")
        run(f"mean_{name} = TEME(obstime={name}, table=table)")
        horizon = AltAz(obstime=moments, location=place)
        run(f"horizon_{name} = AltAz(obstime={name}, location=place, table=table)")
        for made, text in (
            (stars.transform_to(true), f"stars.transform_to(true_{name})"),
            (
                SkyCoord(lons * u.deg, lats * u.deg, frame=true, **distance),
                f"SkyCoord({given}, frame=true_{name}{distance_text})",
            ),
            (
                SkyCoord(ra=lons * u.deg, dec=lats * u.deg, frame=GCRS(obstime=moments)),
                f"SkyCoord(ra={array(lons)} * u.deg, dec={array(lats)} * u.deg, "
                f"frame=GCRS(obstime={name}))",
            ),
        ):
            run(f"many = {text}")
            emit("shown(many.ra.degree), shown(many.dec.degree)", made.ra.deg, made.dec.deg)
            emit("shown(many.icrs.ra.degree)", made.icrs.ra.deg)
            emit("shown(many.icrs.dec.degree)", made.icrs.dec.deg)
            run(f"ups = many.transform_to(horizon_{name})")
            up = made.transform_to(horizon)
            emit("shown(ups.az.degree), shown(ups.alt.degree)", up.az.deg, up.alt.deg)
        run(f"many = stars.transform_to(mean_{name}).icrs")
        made = stars.transform_to(mean).icrs
        emit("shown(many.ra.degree), shown(many.dec.degree)", made.ra.deg, made.dec.deg)
        for made, text in (
            (SkyCoord(**parts, frame=mean), f"mean_{name}"),
            (SkyCoord(**parts, frame=ITRS(obstime=moments)), f"ITRS(obstime={name}, table=table)"),
        ):
            run(f"many = SkyCoord({parts_text}, frame={text})")
            run(f"ups = many.transform_to(true_{name})")
            up = made.transform_to(true)
            # The way from the Earth's centre to the place goes by way of the Solar System's, whose
            # distance rounds to a hundredth of a millimetre: some microarcseconds from here.
            for axis, values in (("ra", up.ra.deg), ("dec", up.dec.deg)):
                program.append(f"    print(agree(ups.{axis}.degree, {array(values)}, 2.8e-9))")
                expected.append("True")

program.extend([
    "",
    "",
    "def main() -> Raises[None, OSError | ValueError | IERSRangeError]:",
    "    table = IERS_A.open()",
])
for name in parts_made:
    run(f"{name}(table)")
with open("main.byn", "w", encoding="utf-8") as out:
    out.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as out:
    out.write("\n".join(expected) + "\n")
