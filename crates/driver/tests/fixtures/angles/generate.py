"""Writes `main.byn` and `expected.txt`, and `many.byn` and `many_expected.txt`, the programs
and outputs of the build tests in `../../build/angles.rs`.

Run it in this directory with AstroPy 8.0.2 and NumPy 2.5.5: `python3 generate.py`. It picks
angles and places with a fixed seed, writes a Baryon program that reads, writes, wraps and
converts each with `coordinates`, and writes what AstroPy prints for the same calls, every
float as its shortest round-trip text, so the test checks each digit.
"""

import random

import astropy.units as u
from astropy.coordinates import Angle, EarthLocation, Latitude, Longitude

random.seed(4241)
program = [
    '"""Written by generate.py: angles and places, compared with AstroPy 8.0.2."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import Angle, EarthLocation, Latitude, Longitude",
    "",
    "",
    "def main() -> Raises[None, ValueError | KeyError]:",
]
expected = []


def emit(line, output):
    """Adds one statement to the program and the line AstroPy prints for it."""
    program.append("    " + line)
    expected.append(output)


def shortest(value):
    """`value` as Python's `repr` writes a float, as Baryon's `print` does."""
    return repr(float(value))


# Text read as AstroPy reads it, then written back in each style.
texts = ["10d41m05.25s", "0h42m44.35s", "-0d30m00s", "12h", "1.5h", "359d59m59.9999s"]
texts += ["-23d26m21.448s", "5h35m17.3s", "-5d23m28s", "23h59m59.99999s"]
for text in texts:
    angle = Angle(text)
    program.append(f'    angle = Angle("{text}")')
    emit(
        "print(angle.value, angle.unit, angle.degree, angle.hour, angle.radian)",
        " ".join(
            [
                shortest(angle.value),
                str(angle.unit),
                shortest(angle.degree),
                shortest(angle.hour),
                shortest(angle.radian),
            ]
        ),
    )
    styles = [
        ("", {}),
        ('sep=":"', {"sep": ":"}),
        ('unit="hourangle"', {"unit": u.hourangle}),
        ('unit="deg", sep=":", pad=True', {"unit": u.deg, "sep": ":", "pad": True}),
        ("precision=1", {"precision": 1}),
        ("precision=6, alwayssign=True", {"precision": 6, "alwayssign": True}),
        ("decimal=True", {"decimal": True}),
        ("fields=2", {"fields": 2}),
        ("fields=1", {"fields": 1}),
        ('unit="rad"', {"unit": u.rad}),
        ('sep="dms"', {"sep": "dms"}),
    ]
    for keywords, values in styles:
        emit(f"print(angle.to_string({keywords}))", angle.to_string(**values))

# Text with its unit given, and text AstroPy refuses.
for text, unit in [("1:02:03", "hourangle"), ("-0 30 00", "deg"), ("+41 16 08.6", "deg")]:
    angle = Angle(text, unit=unit)
    program.append(f'    angle = Angle("{text}", "{unit}")')
    emit("print(angle.value, angle.to_string())", f"{shortest(angle.value)} {angle.to_string()}")
for text, unit in [("1:02:03", ""), ("10 61 00", "deg"), ("25:00:00", "hourangle")]:
    try:
        Angle(text, unit=unit or None)
        raise AssertionError(text)
    except Exception as error:
        message = str(error)
    program.append("    try:")
    program.append(f'        Angle("{text}", "{unit}")')
    program.append("    except ValueError as error:")
    program.append("        print(error.message)")
    expected.append(message)

# Wrapping, at random angles and wrap angles.
for _ in range(12):
    value = random.uniform(-1000.0, 1000.0)
    wrap = random.choice([0.0, 90.0, 180.0, 360.0])
    wrapped = Angle(value, u.deg).wrap_at(wrap * u.deg)
    longitude = Longitude(value * u.deg)
    program.append(f"    wrapped = Angle({value!r} * u.deg).wrap_at({wrap!r} * u.deg)")
    program.append(f"    longitude = Longitude({value!r} * u.deg)")
    emit(
        "print(wrapped.degree, longitude.degree)",
        f"{shortest(wrapped.degree)} {shortest(longitude.degree)}",
    )

# Places: geodetic to geocentric and back, on each ellipsoid.
for _ in range(9):
    lon = random.uniform(-540.0, 540.0)
    lat = random.uniform(-90.0, 90.0)
    height = random.uniform(-500.0, 9000.0)
    ellipsoid = random.choice(["WGS84", "GRS80", "WGS72"])
    back = random.choice(["WGS84", "GRS80", "WGS72"])
    place = EarthLocation.from_geodetic(lon, lat, height, ellipsoid)
    geodetic = place.to_geodetic(back)
    program.append(
        f'    place = EarthLocation.from_geodetic({lon!r}, {lat!r}, {height!r}, "{ellipsoid}")'
    )
    emit(
        "print(place.x.value, place.y.value, place.z.value)",
        " ".join(shortest(value.value) for value in (place.x, place.y, place.z)),
    )
    program.append(f'    geodetic = place.to_geodetic("{back}")')
    emit(
        "print(geodetic.lon.degree, geodetic.lat.degree, geodetic.height.value)",
        " ".join(
            shortest(value)
            for value in (geodetic.lon.degree, geodetic.lat.degree, geodetic.height.value)
        ),
    )

# Angles from quantities in each unit and from a number with its unit's name, and latitudes.
for value, unit in [(2.5, "hourangle"), (-1.25, "rad"), (100.125, "deg")]:
    angle = Angle(value, unit=unit)
    program.append(f"    angle = Angle({value!r} * u.{unit})")
    emit(
        "print(angle.value, angle.unit, angle.deg, angle.hourangle, angle.rad, angle.to_string())",
        " ".join(
            [
                shortest(angle.value),
                str(angle.unit),
                shortest(angle.deg),
                shortest(angle.hourangle),
                shortest(angle.rad),
                angle.to_string(),
            ]
        ),
    )
    program.append(f'    angle = Angle({value!r}, "{unit}")')
    emit("print(angle.value, angle.unit)", f"{shortest(angle.value)} {angle.unit}")
for value in [-90.0, 45.5, 90.0]:
    latitude = Latitude(value * u.deg)
    program.append(f"    latitude = Latitude({value!r} * u.deg)")
    emit(
        "print(latitude.degree, latitude.radian, latitude.to_string())",
        f"{shortest(latitude.degree)} {shortest(latitude.radian)} {latitude.to_string()}",
    )
for text in ["91d", "-1.6"]:
    unit = "rad" if text == "-1.6" else ""
    try:
        Latitude(text, unit=unit or None)
        raise AssertionError(text)
    except ValueError as error:
        message = str(error)
    program.append("    try:")
    program.append(f'        Latitude("{text}", "{unit}")')
    program.append("    except ValueError as error:")
    program.append("        print(error.message)")
    expected.append(message)

# A place from quantities and from angles, read back through its properties.
place = EarthLocation.from_geodetic(-70.7 * u.deg, -30.25 * u.deg, 2722.0 * u.m)
program.append(
    "    place = EarthLocation.from_geodetic(-70.7 * u.deg, -30.25 * u.deg, 2722.0 * u.m)"
)
emit(
    "print(place.x, place.lon.degree, place.lat.degree, place.height, place.ellipsoid)",
    f"{place.x} {shortest(place.lon.degree)} {shortest(place.lat.degree)} {place.height} "
    + str(place.ellipsoid),
)
place = EarthLocation.from_geodetic(
    Angle("-70 44 12.096", u.deg), Angle("-30 14 26.700", u.deg), 2722.0 * u.m, "GRS80"
)
program.append(
    '    place = EarthLocation.from_geodetic(Angle("-70 44 12.096", "deg"), '
    + 'Angle("-30 14 26.700", "deg"), 2722.0 * u.m, "GRS80")'
)
emit(
    "print(place.y.value, place.lat.degree, place.ellipsoid)",
    f"{shortest(place.y.value)} {shortest(place.lat.degree)} {place.ellipsoid}",
)
place = EarthLocation(1.0e6 * u.m, 2.0e6 * u.m, 6.0e6 * u.m)
program.append("    place = EarthLocation(1.0e6 * u.m, 2.0e6 * u.m, 6.0e6 * u.m)")
emit(
    "print(place.lon.degree, place.lat.degree, place.height.value)",
    " ".join(shortest(v) for v in (place.lon.degree, place.lat.degree, place.height.value)),
)

# The built-in sites, each from its published coordinates through AstroPy.
sites = [
    ("Cerro Tololo", "-70 48 23.49", "-30 10 10.78", 2241.4),
    ("gemini_south", "-70 44 12.096", "-30 14 26.700", 2722.0),
    ("Gemini-N", "-155 28 08.616", "19 49 25.7016", 4213.0),
    ("subaru", "-155 28 34", "19 49 32", 4139.0),
    ("KPNO", "-111 35 59.6", "31 57 50.50", 2123.2),
    ("Apache Point Observatory", "-105 49 13", "32 46 49", 2788.0),
    ("vlt", "-70 24 18.27", "-24 37 39.44", 2635.43),
    ("La Palma", "-17 53 33", "28 45 25", 2396.0),
    ("SOAR", "-70 44 01.11", "-30 14 16.41", 2748.0),
    ("lsst", "-70 44 57.90", "-30 14 40.68", 2647.0),
]
for name, lon, lat, height in sites:
    place = EarthLocation.from_geodetic(Angle(lon, u.deg), Angle(lat, u.deg), height * u.m)
    program.append(f'    site = EarthLocation.of_site("{name}")')
    emit(
        "print(site.x.value, site.y.value, site.z.value)",
        " ".join(shortest(value.value) for value in (place.x, place.y, place.z)),
    )
program.append("    try:")
program.append('        EarthLocation.from_geodetic(0.0, 91.0)')
program.append("    except ValueError as error:")
program.append("        print(error.message)")
try:
    EarthLocation.from_geodetic(0.0, 91.0)
except ValueError as error:
    expected.append(str(error))

with open("main.byn", "w", encoding="utf-8") as out:
    out.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as out:
    out.write("\n".join(expected) + "\n")

# Places as arrays: geodetic to geocentric and back, in one call each, on WGS84, through the
# engine's array forms, which a program reaches by copying `coordinates_earth` and the files
# it imports into its package, as `many.byn` does.
many = [
    '"""Written by generate.py: places as arrays, compared with AstroPy 8.0.2."""',
    "",
    "from coordinates_earth import earth_geocentric_many, earth_geodetic_many",
    "",
    "",
    "def main() -> Raises[None, ValueError]:",
]
lons = [random.uniform(-540.0, 540.0) for _ in range(30)]
lats = [random.uniform(-90.0, 90.0) for _ in range(30)]
heights = [random.uniform(-500.0, 9000.0) for _ in range(30)]
places = EarthLocation.from_geodetic(lons, lats, heights)
back = places.to_geodetic()
many.append(f"    lons = Array({lons!r})")
many.append(f"    lats = Array({lats!r})")
many.append(f"    heights = Array({heights!r})")
many.append('    xyz = earth_geocentric_many(lons, lats, heights, "WGS84")')
many.append('    geodetics = earth_geodetic_many(xyz[0], xyz[1], xyz[2], "WGS84")')
many.append("    for at in range(len(lons)):")
many.append(
    "        print(xyz[0][at], xyz[1][at], xyz[2][at], geodetics[0][at], geodetics[1][at], "
    + "geodetics[2][at])"
)
many_expected = [
    " ".join(
        shortest(float(value))
        for value in (
            places.x.value[at],
            places.y.value[at],
            places.z.value[at],
            back.lon.degree[at],
            back.lat.degree[at],
            back.height.value[at],
        )
    )
    for at in range(30)
]
with open("many.byn", "w", encoding="utf-8") as out:
    out.write("\n".join(many) + "\n")
with open("many_expected.txt", "w", encoding="utf-8") as out:
    out.write("\n".join(many_expected) + "\n")
