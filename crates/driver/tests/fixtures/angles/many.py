"""Writes `many.byn` and `many.txt`: angles held many at once, `Angle`, `Longitude` and
`Latitude` over arrays, read back in degrees, hours and radians, each element as AstroPy 8.0.3
gives it. Run with AstroPy's Python: `python many.py`."""

import numpy as np
import astropy.units as u
from astropy.coordinates import Angle, Latitude, Longitude

rng = np.random.default_rng(20261214)
count = 200
values = np.concatenate([rng.uniform(-1000.0, 1000.0, count - 4), [0.0, -0.0, 360.0, np.nan]])
latitudes = rng.uniform(-90.0, 90.0, count)
units = {"deg": u.deg, "hourangle": u.hourangle, "rad": u.rad}
program = [
    '"""Written by many.py: angles held many at once, compared with AstroPy 8.0.3."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import Angle, Latitude, Longitude",
    "from math import nan",
    "",
    "",
    "def show(values: Array[f64, 1]):",
    '    """Prints each element on its own line."""',
    "    for value in values:",
    "        print(value)",
    "",
    "",
    "def main() -> Raises[None, ValueError]:",
    "    values = Array([",
    *(f"        {float(v)!r}," for v in values),
    "    ])",
    "    latitudes = Array([",
    *(f"        {float(v)!r}," for v in latitudes),
    "    ])",
]
expected = []


def emit(code, numbers):
    program.append(f"    {code}")
    expected.extend(repr(float(v)) for v in numbers)


for name, unit in units.items():
    angle = Angle(values, unit)
    program.append(f'    angle = Angle(values, "{name}")')
    emit("show(angle.degree)", angle.degree)
    emit("show(angle.hour)", angle.hour)
    emit("show(angle.radian)", angle.radian)
    longitude = Longitude(values, unit, wrap_angle=Angle(180.0, "deg"))
    program.append(f'    longitude = Longitude(values, "{name}", Angle(180.0, "deg"))')
    emit("show(longitude.value)", longitude.value)
    emit("show(longitude.radian)", longitude.radian)
    latitude = Latitude(latitudes * u.deg.to(unit), unit)
    program.append(f'    latitude = Latitude(latitudes * {u.deg.to(unit)!r}, "{name}")')
    emit("show(latitude.degree)", latitude.degree)
longitude = Longitude(values * u.hourangle)
program.append("    longitude = Longitude(values * u.hourangle)")
emit("show(longitude.value)", longitude.value)
emit("show(longitude.degree)", longitude.degree)
with open("many.byn", "w") as file:
    file.write("\n".join(program) + "\n")
with open("many.txt", "w") as file:
    file.write("\n".join(expected) + "\n")
