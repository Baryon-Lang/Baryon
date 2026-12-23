"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_functions.rs`: AstroPy's functions of angles and points (roadmap 4.2.18.1).

Run it in this directory with AstroPy 8.0.3, NumPy 2.5 and SciPy, with Baryon's correctly rounded
functions in place of the C library's: `../rounded/README.md` gives the variables to set.

It picks points with a fixed seed, poles and equal points among them, and writes a Baryon program
that calls each function with numbers, quantities and positions, one and many, and what AstroPy
gives for the same calls, every float as its shortest round-trip text, so the test checks each
digit.
"""

import random
import warnings

import astropy.units as u
import numpy as np
from astropy.coordinates import (
    SkyCoord,
    angular_separation,
    cartesian_to_spherical,
    golden_spiral_grid,
    is_rotation_or_reflection,
    match_coordinates_3d,
    offset_by,
    position_angle,
    rotation_matrix,
    search_around_3d,
    spherical_to_cartesian,
)

warnings.simplefilter("ignore")
random.seed(4218)
program = [
    '"""Written by generate.py: AstroPy 8.0.3\'s functions of angles and points."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import (",
    "    SkyCoord, angular_separation, cartesian_to_spherical, get_constellation,",
    "    golden_spiral_grid, is_rotation_or_reflection, match_coordinates_3d, offset_by,",
    "    position_angle, rotation_matrix, search_around_3d, spherical_to_cartesian,",
    ")",
    "",
    "",
    "def shown(values: Array[f64, 1]) -> str:",
    '    """Every element of `values` with all its digits."""',
    '    return " ".join([f"{value}" for value in values])',
    "",
    "",
    "def main() -> Raises[None, ValueError | IndexError]:",
]
expected = []


def emit(line, output=None):
    """Adds one statement to the program and the line AstroPy prints for it."""
    program.append("    " + line)
    if output is not None:
        expected.append(output)


def shortest(*values):
    """`values` as Python's `repr` writes each float, as Baryon's `print` does."""
    return " ".join(repr(float(value)) for value in np.concatenate([np.ravel(v) for v in values]))


def array(values):
    """A Baryon array display."""
    return "Array([" + ", ".join(repr(float(value)) for value in values) + "])"


def places(count):
    """`count` longitudes and latitudes in degrees over the sphere."""
    lons = [random.uniform(0.0, 360.0) for _ in range(count)]
    lats = [np.degrees(np.arcsin(random.uniform(-1.0, 1.0))) for _ in range(count)]
    return lons, [float(lat) for lat in lats]


# One pair at a time: random, close, equal, antipodal and at the poles.
lons, lats = places(12)
pairs = [(lons[k], lats[k], lons[k + 6], lats[k + 6]) for k in range(6)]
pairs += [
    (lons[0], lats[0], lons[0] + 1e-9, lats[0] - 1e-9),
    (10.0, 20.0, 10.0, 20.0),
    (10.0, 20.0, 190.0, -20.0),
    (350.0, 90.0, 20.0, 30.0),
    (350.0, -90.0, 20.0, 90.0),
]
for a, b, c, d in pairs:
    ra, rb, rc, rd = (float(np.radians(value)) for value in (a, b, c, d))
    emit(
        f"print(angular_separation({ra!r}, {rb!r}, {rc!r}, {rd!r}))",
        shortest(angular_separation(ra, rb, rc, rd)),
    )
    emit(
        f"print(position_angle({ra!r}, {rb!r}, {rc!r}, {rd!r}).radian)",
        shortest(position_angle(ra, rb, rc, rd).radian),
    )
    given = f"{a!r} * u.deg, {b!r} * u.deg, {c!r} * u.deg, {d!r} * u.deg"
    q = (a * u.deg, b * u.deg, c * u.deg, d * u.deg)
    emit(
        f"print(angular_separation({given}).value)",
        shortest(angular_separation(*q).value),
    )
    emit(f"print(position_angle({given}).radian)", shortest(position_angle(*q).radian))
    emit(f"first = SkyCoord({a!r} * u.deg, {b!r} * u.deg)")
    emit(f"second = SkyCoord({c!r} * u.deg, {d!r} * u.deg)")
    # A position's longitude is below 360 degrees, where a quantity may be past it.
    first, second = SkyCoord(a * u.deg, b * u.deg), SkyCoord(c * u.deg, d * u.deg)
    p = (first.ra, first.dec, second.ra, second.dec)
    emit(
        "print(angular_separation(first.ra, first.dec, second.ra, second.dec).value)",
        shortest(angular_separation(*p).value),
    )
    emit(
        "print(position_angle(first.ra, first.dec, second.ra, second.dec).radian)",
        shortest(position_angle(*p).radian),
    )
    # A transformed position keeps its angles in radians here, as AstroPy's `data` does.
    g, h = first.galactic.data, second.galactic.data
    emit("one = first.galactic")
    emit("two = second.galactic")
    emit(
        "print(angular_separation(one.l, one.b, two.l, two.b).value)",
        shortest(angular_separation(g.lon, g.lat, h.lon, h.lat).value),
    )
    turn, far = random.uniform(-180.0, 360.0), random.uniform(0.0, 180.0)
    rt, rf = float(np.radians(turn)), float(np.radians(far))
    lon, lat = offset_by(ra, rb, rt, rf)
    emit(f"lon, lat = offset_by({ra!r}, {rb!r}, {rt!r}, {rf!r})")
    emit("print(lon.degree, lat.degree)", shortest(lon.degree, lat.degree))
    lon, lat = offset_by(a * u.deg, b * u.deg, turn * u.deg, far * u.deg)
    emit(
        f"lon, lat = offset_by({a!r} * u.deg, {b!r} * u.deg, {turn!r} * u.deg, {far!r} * u.deg)"
    )
    emit("print(lon.degree, lat.degree)", shortest(lon.degree, lat.degree))

# Another unit of the same kind is converted.
emit(
    "print(angular_separation(0.0 * u.deg, 0.0 * u.deg, 0.0 * u.arcmin, 30.0 * u.arcmin).value)",
    shortest(angular_separation(0 * u.deg, 0 * u.deg, 0 * u.deg, 0.5 * u.deg).value),
)

# Many at once, and one beside many.
lons, lats = places(16)
a, b, c, d = lons[:8], lats[:8], lons[8:], lats[8:]
b[3], d[5] = 90.0, -90.0
for name, scale, unit in (("a", a, u.deg), ("b", b, u.deg), ("c", c, u.deg), ("d", d, u.deg)):
    emit(f"{name} = {array(scale)}")
A, B, C, D = (np.array(values) for values in (a, b, c, d))
emit(
    "print(shown(angular_separation(a * u.deg, b * u.deg, c * u.deg, d * u.deg).value))",
    shortest(angular_separation(A * u.deg, B * u.deg, C * u.deg, D * u.deg).value),
)
emit(
    "print(shown(position_angle(a * u.deg, b * u.deg, c * u.deg, d * u.deg).radian))",
    shortest(position_angle(A * u.deg, B * u.deg, C * u.deg, D * u.deg).radian),
)
emit(
    "print(shown(angular_separation(5.0 * u.deg, 6.0 * u.deg, c * u.deg, d * u.deg).value))",
    shortest(angular_separation(5 * u.deg, 6 * u.deg, C * u.deg, D * u.deg).value),
)
emit(
    "print(shown(position_angle(5.0 * u.deg, 6.0 * u.deg, c * u.deg, d * u.deg).radian))",
    shortest(position_angle(5 * u.deg, 6 * u.deg, C * u.deg, D * u.deg).radian),
)
lon, lat = offset_by(A * u.deg, B * u.deg, C * u.deg, 30.0 * np.ones(8) * u.deg)
emit("far = Array.fill(8, 30.0)")
emit("lons, lats = offset_by(a * u.deg, b * u.deg, c * u.deg, far * u.deg)")
emit("print(shown(lons.degree), shown(lats.degree))", shortest(lon.degree, lat.degree))
lon, lat = offset_by(5 * u.deg, 6 * u.deg, C * u.deg, 30.0 * np.ones(8) * u.deg)
emit("lons, lats = offset_by(5.0 * u.deg, 6.0 * u.deg, c * u.deg, far * u.deg)")
emit("print(shown(lons.degree), shown(lats.degree))", shortest(lon.degree, lat.degree))
# The angles of many positions, as made and, turned, in radians, and of one beside many.
emit("firsts = SkyCoord(a * u.deg, b * u.deg)")
emit("seconds = SkyCoord(c * u.deg, d * u.deg)")
emit("star = SkyCoord(5.0 * u.deg, 6.0 * u.deg)")
emit("turned = seconds.galactic")
firsts, seconds = SkyCoord(A * u.deg, B * u.deg), SkyCoord(C * u.deg, D * u.deg)
star, turned = SkyCoord(5 * u.deg, 6 * u.deg), seconds.galactic.data
for near, one in (("firsts", firsts), ("star", star)):
    for far, two in (
        ("seconds.ra, seconds.dec", (seconds.ra, seconds.dec)),
        ("turned.l, turned.b", (turned.lon, turned.lat)),
    ):
        emit(
            f"print(shown(angular_separation({near}.ra, {near}.dec, {far}).value))",
            shortest(angular_separation(one.ra, one.dec, *two).value),
        )
        emit(
            f"print(shown(position_angle({near}.ra, {near}.dec, {far}).radian))",
            shortest(position_angle(one.ra, one.dec, *two).radian),
        )
    lon, lat = offset_by(one.ra, one.dec, C * u.deg, 30.0 * np.ones(8) * u.deg)
    longs = f"{near}_lon, {near}_lat"
    emit(f"{longs} = offset_by({near}.ra, {near}.dec, c * u.deg, far * u.deg)")
    emit(
        f"print(shown({near}_lon.degree), shown({near}_lat.degree))",
        shortest(lon.degree, lat.degree),
    )

# As radians.
for name, values in (("a", A), ("b", B), ("c", C), ("d", D)):
    values /= 100.0
    emit(f"{name} = {array(values)}")
emit("print(shown(angular_separation(a, b, c, d)))", shortest(angular_separation(A, B, C, D)))
emit(
    "print(shown(angular_separation(0.5, 0.6, c, d)))",
    shortest(angular_separation(0.5, 0.6, C, D)),
)
emit("print(shown(position_angle(a, b, c, d).radian))", shortest(position_angle(A, B, C, D).radian))
emit(
    "print(shown(position_angle(0.5, 0.6, c, d).radian))",
    shortest(position_angle(0.5, 0.6, C, D).radian),
)
lon, lat = offset_by(A, B, C, D)
emit("lons, lats = offset_by(a, b, c, d)")
emit("print(shown(lons.degree), shown(lats.degree))", shortest(lon.degree, lat.degree))
lon, lat = offset_by(0.5, 0.6, C, D)
emit("lons, lats = offset_by(0.5, 0.6, c, d)")
emit("print(shown(lons.degree), shown(lats.degree))", shortest(lon.degree, lat.degree))

# Points and angles.
points = [[random.uniform(-5.0, 5.0) for _ in range(3)] for _ in range(6)]
points += [[0.0, 0.0, 2.0], [0.0, 0.0, 0.0], [-1.0, 0.0, 0.0]]
for x, y, z in points:
    r, lat, lon = cartesian_to_spherical(x, y, z)
    emit(f"r, up, along = cartesian_to_spherical({x!r}, {y!r}, {z!r})")
    emit("print(r, up.radian, along.radian)", shortest(r.value, lat.radian, lon.radian))
    r, lat, lon = cartesian_to_spherical(x * u.pc, y * u.pc, z * u.pc)
    emit(f"far_off, up, along = cartesian_to_spherical({x!r} * u.pc, {y!r} * u.pc, {z!r} * u.pc)")
    emit("print(far_off.value, up.radian, along.radian)", shortest(r.value, lat.radian, lon.radian))
    # AstroPy refuses a negative distance and a latitude past a pole, so neither is asked.
    angles = (abs(x), y / 4.0, z)
    back = spherical_to_cartesian(*angles)
    emit(f"print(spherical_to_cartesian({angles[0]!r}, {angles[1]!r}, {angles[2]!r}))",
         "(" + ", ".join(shortest(value) for value in back) + ")")
    back = spherical_to_cartesian(angles[0] * u.pc, 10 * y * u.deg, 10 * z * u.deg)
    emit(
        f"x, y, z = spherical_to_cartesian({angles[0]!r} * u.pc, {10 * y!r} * u.deg, "
        f"{10 * z!r} * u.deg)"
    )
    emit("print(x.value, y.value, z.value)", shortest(*[value.value for value in back]))
X, Y, Z = np.array(points).T
emit(f"xs = {array(X)}")
emit(f"ys = {array(Y)}")
emit(f"zs = {array(Z)}")
r, lat, lon = cartesian_to_spherical(X, Y, Z)
emit("rs, lats2, lons2 = cartesian_to_spherical(xs, ys, zs)")
emit(
    "print(shown(rs), shown(lats2.radian), shown(lons2.radian))",
    shortest(r.value, lat.radian, lon.radian),
)
emit("fars, lats2, lons2 = cartesian_to_spherical(xs * u.pc, ys * u.pc, zs * u.pc)")
emit(
    "print(shown(fars.value), shown(lats2.radian), shown(lons2.radian))",
    shortest(r.value, lat.radian, lon.radian),
)
back = spherical_to_cartesian(np.abs(X), Y / 4, Z)
emit("px, py, pz = spherical_to_cartesian(abs(xs), ys / 4.0, zs)")
emit("print(shown(px), shown(py), shown(pz))", shortest(*back))
back = spherical_to_cartesian(np.abs(X) * u.pc, 10 * Y * u.deg, 10 * Z * u.deg)
emit(
    "qx, qy, qz = spherical_to_cartesian(abs(xs) * u.pc, 10.0 * ys * u.deg, 10.0 * zs * u.deg)"
)
emit(
    "print(shown(qx.value), shown(qy.value), shown(qz.value))",
    shortest(*[value.value for value in back]),
)

# Matrices.
for angle in (30.0, -200.0, 0.0, 77.7):
    for axis in ("x", "y", "z"):
        made = rotation_matrix(angle, axis)
        emit(f'print(shown(rotation_matrix({angle!r}, "{axis}").reshape(9)))', shortest(made))
    along = [random.uniform(-2.0, 2.0) for _ in range(3)]
    made = rotation_matrix(angle * u.deg, along)
    emit(f"turn = rotation_matrix({angle!r} * u.deg, {array(along)})")
    emit("print(shown(turn.reshape(9)))", shortest(made))
    emit("print(is_rotation_or_reflection(turn))", str(bool(is_rotation_or_reflection(made))))
    made[0, 1] += 1e-9
    emit("turn[0, 1] += 1e-9")
    emit("print(is_rotation_or_reflection(turn))", str(bool(is_rotation_or_reflection(made))))
    emit(
        "print(is_rotation_or_reflection(turn, atol=1e-6))",
        str(bool(is_rotation_or_reflection(made, atol=1e-6))),
    )

grid = golden_spiral_grid(20)
emit("grid = golden_spiral_grid(20)")
emit("print(shown(grid.lon.radian), shown(grid.lat.radian))", shortest(grid.lon.rad, grid.lat.rad))

# Constellations: one of each of two thousand directions, named by the grid itself.
grid = golden_spiral_grid(2000)
names = SkyCoord(grid.lon, grid.lat).get_constellation(short_name=True)
emit("grid = golden_spiral_grid(2000)")
emit("sky = SkyCoord(grid.lon, grid.lat)")
emit("names = sky.get_constellation(short_name=True)")
emit('print(" ".join([name.copy() for name in names]))', " ".join(names))
for k in range(0, 2000, 97):
    one = SkyCoord(grid.lon[k], grid.lat[k])
    emit(
        f"print(get_constellation(sky.each()[{k}]), "
        f"sky.each()[{k}].galactic.get_constellation(short_name=True))",
        f"{one.get_constellation()} {one.galactic.get_constellation(short_name=True)}",
    )

# Matching in space.
lons, lats = places(60)
far = [random.uniform(1.0, 50.0) for _ in range(60)]
for name, start, stop in (("near", 0, 20), ("catalog", 20, 60)):
    emit(
        f"{name} = SkyCoord({array(lons[start:stop])} * u.deg, {array(lats[start:stop])} * u.deg, "
        f"distance={array(far[start:stop])} * u.pc)"
    )
near, catalog = (
    SkyCoord(lons[s:t] * u.deg, lats[s:t] * u.deg, distance=far[s:t] * u.pc)
    for s, t in ((0, 20), (20, 60))
)
for frame in ("icrs", "galactic"):
    seen = near.transform_to(frame)
    emit(f'seen = near.transform_to("{frame}")')
    for nth in (1, 2, 5):
        index, apart, distance = match_coordinates_3d(seen, catalog, nth)
        emit(f"index, apart, distance = match_coordinates_3d(seen, catalog, {nth})")
        emit(
            "print(index, shown(apart.degree), shown(distance.value))",
            f"[{' '.join(f'{k:>2}' for k in index)}] {shortest(apart.degree, distance.value)}",
        )
    one, two, apart, distance = search_around_3d(seen, catalog, 12 * u.pc)
    emit("ones, twos, apart2, distance2 = search_around_3d(seen, catalog, 12.0 * u.pc)")
    emit(
        "print(len(ones), ones.sum(), twos.sum(), shown(apart2.degree), shown(distance2.value))",
        f"{len(one)} {one.sum()} {two.sum()} {shortest(apart.degree, distance.value)}",
    )

with open("main.byn", "w", encoding="utf-8") as file:
    file.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as file:
    file.write("\n".join(expected) + "\n")
