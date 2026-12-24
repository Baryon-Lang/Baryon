"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_coord.rs`.

Run it in this directory with AstroPy 8.0.2 and NumPy 2.5, with NumPy's AVX-512 code turned
off: `NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 generate.py`. On a CPU
with AVX-512, NumPy's own `arctan2` differs from the C library's in the last bit for about one
value in thirteen, so AstroPy's separations there differ from AstroPy's on other machines;
without it NumPy calls the C library, as Baryon does.

It picks positions with a fixed seed, writes a Baryon program that builds each as a
`SkyCoord`, transforms it between every pair of frames, separates and moves it, and writes
what AstroPy prints for the same calls, every float as its shortest round-trip text, so the
test checks each digit.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import random
import warnings

import astropy.units as u
from astropy.coordinates import (
    FK5,
    ICRS,
    BarycentricMeanEcliptic,
    Galactic,
    SkyCoord,
)
from astropy.time import Time

warnings.simplefilter("ignore")
random.seed(4242)
program = [
    '"""Written by generate.py: sky coordinates, compared with AstroPy 8.0.2."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import (",
    "    Angle, BarycentricMeanEcliptic, FK5, Galactic, ICRS, SkyCoord,",
    ")",
    "from astrobaryon.time import Time",
    "",
    "",
    "def main() -> Raises[None, ValueError]:",
]
expected = []


def emit(line, output):
    """Adds one statement to the program and the line AstroPy prints for it."""
    program.append("    " + line)
    expected.append(output)


def shortest(value):
    """`value` as Python's `repr` writes a float, as Baryon's `print` does."""
    return repr(float(value))


def lon_lat(coordinate):
    """The longitude and latitude AstroPy gives, in degrees, as one line."""
    spherical = coordinate.spherical
    return f"{shortest(spherical.lon.degree)} {shortest(spherical.lat.degree)}"


# Each frame, the Baryon expression that names it, the AstroPy frame and the Baryon properties
# of its longitude and latitude.
FRAMES = [
    ("ICRS()", ICRS(), "ra", "dec"),
    ("FK5()", FK5(), "ra", "dec"),
    ('FK5(equinox="J2025.5")', FK5(equinox="J2025.5"), "ra", "dec"),
    ('FK5(equinox="J1975")', FK5(equinox="J1975"), "ra", "dec"),
    ("Galactic()", Galactic(), "l", "b"),
    ("BarycentricMeanEcliptic()", BarycentricMeanEcliptic(), "lon", "lat"),
    (
        'BarycentricMeanEcliptic(equinox="J2030")',
        BarycentricMeanEcliptic(equinox="J2030"),
        "lon",
        "lat",
    ),
]
KEYWORDS = {"ra": ("ra", "dec"), "l": ("l", "b"), "lon": ("lon", "lat")}


def built(source, lon, lat, distance):
    """The Baryon expression and the AstroPy coordinate at `lon`, `lat` (degrees) in the frame
    `source`, an entry of `FRAMES`, with `distance` in parsecs or `None`."""
    name, frame, lon_name, lat_name = source
    keywords = f"{lon_name}={lon!r} * u.deg, {lat_name}={lat!r} * u.deg"
    astropy_keywords = {lon_name: lon * u.deg, lat_name: lat * u.deg}
    if distance is not None:
        keywords += f", distance={distance!r} * u.pc"
        astropy_keywords["distance"] = distance * u.pc
    keywords += f', frame="{frame.name}"'
    if hasattr(frame, "equinox") and frame.equinox.jyear != 2000.0:
        equinox = name.split('"')[1]
        keywords += f', equinox="{equinox}"'
    coordinate = SkyCoord(frame=frame, **astropy_keywords)
    return f"SkyCoord({keywords})", coordinate


# Every frame to every frame, with and without a distance.
for _ in range(6):
    lon = random.uniform(-30.0, 390.0)
    lat = random.uniform(-90.0, 90.0)
    distance = random.choice([None, random.uniform(1.0, 50000.0)])
    for source in FRAMES:
        expression, coordinate = built(source, lon, lat, distance)
        program.append(f"    here = {expression}")
        for target in FRAMES:
            there = coordinate.transform_to(target[1])
            line = f"there = here.transform_to({target[0]})"
            program.append("    " + line)
            shown = f"there.{target[2]}.degree, there.{target[3]}.degree"
            text = lon_lat(there)
            if distance is not None:
                shown += ", there.distance"
                text += " " + shortest(there.distance.to_value(u.pc)) + " pc"
            emit(f"print({shown})", text)

# The frame properties, and a chain of transforms.
for _ in range(4):
    ra = random.uniform(0.0, 360.0)
    dec = random.uniform(-90.0, 90.0)
    coordinate = SkyCoord(ra=ra * u.deg, dec=dec * u.deg)
    program.append(f"    here = SkyCoord(ra={ra!r} * u.deg, dec={dec!r} * u.deg)")
    emit("print(here.galactic.l.degree, here.galactic.b.degree)", lon_lat(coordinate.galactic))
    emit("print(here.fk5.ra.degree, here.fk5.dec.degree)", lon_lat(coordinate.fk5))
    emit(
        "print(here.galactic.icrs.ra.degree, here.galactic.icrs.dec.degree)",
        lon_lat(coordinate.galactic.icrs),
    )
    emit(
        "print(here.barycentricmeanecliptic.lon.degree, here.galactic.fk5.dec.degree)",
        f"{shortest(coordinate.barycentricmeanecliptic.lon.degree)} "
        + shortest(coordinate.galactic.fk5.dec.degree),
    )

# Separations and position angles, in one frame and across frames.
for _ in range(8):
    first = (random.uniform(0.0, 360.0), random.uniform(-90.0, 90.0))
    second = (random.uniform(0.0, 360.0), random.uniform(-90.0, 90.0))
    one = SkyCoord(ra=first[0] * u.deg, dec=first[1] * u.deg)
    other = SkyCoord(l=second[0] * u.deg, b=second[1] * u.deg, frame="galactic")
    same = SkyCoord(ra=second[0] * u.deg, dec=second[1] * u.deg)
    program.append(f"    one = SkyCoord(ra={first[0]!r} * u.deg, dec={first[1]!r} * u.deg)")
    program.append(
        f'    other = SkyCoord(l={second[0]!r} * u.deg, b={second[1]!r} * u.deg, frame="galactic")'
    )
    program.append(f"    same = SkyCoord(ra={second[0]!r} * u.deg, dec={second[1]!r} * u.deg)")
    emit(
        "print(one.separation(same).degree, one.position_angle(same).degree)",
        f"{shortest(one.separation(same).degree)} {shortest(one.position_angle(same).degree)}",
    )
    emit(
        "print(one.separation(other).degree, one.position_angle(other).degree)",
        f"{shortest(one.separation(other).degree)} {shortest(one.position_angle(other).degree)}",
    )
    emit(
        "print(other.separation(one).degree, other.position_angle(one).degree)",
        f"{shortest(other.separation(one).degree)} {shortest(other.position_angle(one).degree)}",
    )

# Sexagesimal text and angles in hours.
for ra_text, dec_text in [
    ("0h42m44.3s", "+41d16m09s"),
    ("18h36m56.33635s", "+38d47m01.2802s"),
    ("5h35m17.3s", "-5d23m28s"),
]:
    coordinate = SkyCoord(ra_text, dec_text)
    program.append(f'    here = SkyCoord("{ra_text}", "{dec_text}")')
    emit(
        "print(here.ra.degree, here.dec.degree, here.ra.hour)",
        f"{shortest(coordinate.ra.degree)} {shortest(coordinate.dec.degree)} "
        + shortest(coordinate.ra.hour),
    )
    emit("print(here.galactic.l.degree, here.galactic.b.degree)", lon_lat(coordinate.galactic))
    program.append(f'    here = SkyCoord(Angle("{ra_text}"), Angle("{dec_text}"), frame="fk5")')
    coordinate = SkyCoord(ra_text, dec_text, frame="fk5")
    emit("print(here.icrs.ra.degree, here.icrs.dec.degree)", lon_lat(coordinate.icrs))

# Space motion, with and without a distance and a radial velocity.
for _ in range(8):
    ra = random.uniform(0.0, 360.0)
    dec = random.uniform(-89.0, 89.0)
    pm_ra = random.uniform(-500.0, 500.0)
    pm_dec = random.uniform(-500.0, 500.0)
    distance = random.choice([None, random.uniform(2.0, 2000.0)])
    velocity = random.choice([None, random.uniform(-100.0, 100.0)]) if distance else None
    years = random.choice([-50.0, 16.0, 25.5])
    keywords = {
        "ra": ra * u.deg,
        "dec": dec * u.deg,
        "pm_ra_cosdec": pm_ra * u.mas / u.yr,
        "pm_dec": pm_dec * u.mas / u.yr,
        "obstime": Time("J2000"),
    }
    text = (
        f"ra={ra!r} * u.deg, dec={dec!r} * u.deg, pm_ra_cosdec={pm_ra!r} * u.mas / u.yr, "
        + f"pm_dec={pm_dec!r} * u.mas / u.yr"
    )
    if distance is not None:
        keywords["distance"] = distance * u.pc
        text += f", distance={distance!r} * u.pc"
    if velocity is not None:
        keywords["radial_velocity"] = velocity * u.km / u.s
        text += f", radial_velocity={velocity!r} * u.km / u.s"
    coordinate = SkyCoord(**keywords)
    later = Time("J2000") + years * 365.25 * u.day
    moved = coordinate.apply_space_motion(new_obstime=later)
    program.append('    start = Time("2000-01-01 12:00:00", scale="tt")')
    program.append(f"    here = SkyCoord({text}, obstime=start)")
    program.append(f"    moved = here.apply_space_motion(start + {years * 365.25!r} * u.d)")
    shown = "moved.ra.degree, moved.dec.degree"
    out = lon_lat(moved)
    if distance is not None:
        shown += ", moved.distance"
        out += " " + shortest(moved.distance.to_value(u.pc)) + " pc"
    emit(f"print({shown})", out)

# Errors.
for line, call in [
    (
        "SkyCoord(ra=10.0 * u.deg, dec=91.0 * u.deg)",
        lambda: SkyCoord(ra=10 * u.deg, dec=91 * u.deg),
    ),
    ('SkyCoord(ra=10.0 * u.deg, dec=1.0 * u.deg, frame="fk4x")', None),
    (
        "SkyCoord(ra=10.0 * u.deg, dec=1.0 * u.deg)"
        + '.apply_space_motion(Time(2451545.0, format="jd"))',
        None,
    ),
]:
    program.append("    try:")
    program.append(f"        {line}")
    program.append("    except ValueError as error:")
    program.append("        print(error.message)")
    if call is not None:
        try:
            call()
        except ValueError as error:
            expected.append(str(error))
    elif "fk4x" in line:
        expected.append(
            'Coordinate frame name "fk4x" is not a known coordinate frame '
            + "(['barycentricmeanecliptic', 'barycentrictrueecliptic', 'fk4', 'fk4noeterms', "
            + "'fk5', 'galactic', 'galacticlsr', 'galactocentric', 'geocentricmeanecliptic', "
            + "'geocentrictrueecliptic', 'hcrs', 'heliocentriceclipticiau76', "
            + "'heliocentricmeanecliptic', "
            + "'heliocentrictrueecliptic', 'icrs', "
            + "'lsr', 'lsrd', 'lsrk', 'precessedgeocentric', 'supergalactic'])"
        )
    else:
        expected.append(
            "This object has no associated `obstime`. apply_space_motion() must receive a "
            + "time difference, `dt`, and not a new obstime."
        )

with open("main.byn", "w", encoding="utf-8") as out:
    out.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as out:
    out.write("\n".join(expected) + "\n")
