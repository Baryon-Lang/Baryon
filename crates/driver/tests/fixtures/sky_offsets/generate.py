"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_offsets.rs`: AstroPy's `SkyOffsetFrame` and the `SkyCoord` methods that use it
(roadmap 4.2.18.3).

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with Baryon's correctly rounded
functions in place of the C library's: `../rounded/README.md` gives the variables to set.

It takes origins in eight frames, some with a distance, and stars near and far from them, some
with a distance, one at a time and as arrays, into the offset frame and out again. AstroPy forgets
the equinox, time and place of the origin's frame unless the star already carries them, so the
stars of those origins start in the origin's own frame. Every float is written as its shortest
round-trip text, so the test checks each digit.
"""

import random
import warnings

import astropy.units as u
import numpy as np
from astropy.coordinates import FK5, GCRS, AltAz, EarthLocation, SkyCoord, SkyOffsetFrame
from astropy.time import Time
from astropy.utils import iers

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.earth_orientation_table.set(iers.IERS_A.open(iers.IERS_A_FILE))
random.seed(42183)

program = [
    '"""Written by generate.py: AstroPy 8.0.3\'s offsets from a position."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import AltAz, EarthLocation, FK5, GCRS, SkyCoord, SkyOffsetFrame",
    "from astrobaryon.time import Time",
    "from astrobaryon.utils.iers import IERSRangeError",
    "",
    "",
    "def shown(values: Array[f64, 1]) -> str:",
    '    """Every element of `values` with all its digits."""',
    '    return " ".join([f"{value}" for value in values])',
    "",
    "",
    "def place(c: SkyCoord, distance: bool):",
    '    """Prints the ICRS and galactic angles of `c`, and its ICRS distance when `distance`."""',
    "    print(c.icrs.ra.degree, c.icrs.dec.degree, c.galactic.l.degree, c.galactic.b.degree)",
    "    if distance:",
    "        print(c.icrs.distance.value)",
    "",
    "",
    "def places(c: SkyCoord[Array[f64, 1]]):",
    '    """Prints the ICRS and galactic angles of every position of `c`."""',
    "    print(shown(c.icrs.ra.degree), shown(c.icrs.dec.degree))",
    "    print(shown(c.galactic.l.degree), shown(c.galactic.b.degree))",
    "",
    "",
    "def main() -> Raises[None, OSError | ValueError | IERSRangeError | IndexError]:",
]
expected = []


def emit(line, *values):
    """Adds one statement to the program and the numbers AstroPy prints for it, if any."""
    program.append("    " + line)
    if values:
        flat = np.concatenate([np.ravel(value) for value in values])
        expected.append(" ".join(repr(float(value)) for value in flat))


def array(values):
    """A Baryon array display."""
    return "Array([" + ", ".join(repr(float(value)) for value in values) + "])"


def place(name, c, distance):
    """The lines `place` prints."""
    i, g = c.icrs, c.galactic
    emit(f"place({name}, {distance})", i.ra.deg, i.dec.deg, g.l.deg, g.b.deg)
    if distance:
        expected.append(repr(float(i.distance.value)))


def places(name, c):
    """The lines `places` prints."""
    i, g = c.icrs, c.galactic
    emit(f"places({name})", i.ra.deg, i.dec.deg)
    expected.append(" ".join(repr(float(v)) for v in np.concatenate([g.l.deg, g.b.deg])))


when = Time("2025-03-01 03:00:00")
site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)
emit('when = Time("2025-03-01 03:00:00")')
emit("site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)")

frames = {
    "icrs": (lambda c: c.icrs, ".icrs"),
    "galactic": (lambda c: c.galactic, ".galactic"),
    "fk5": (lambda c: c.fk5, ".fk5"),
    "fk4": (lambda c: c.fk4, ".fk4"),
    "ecliptic": (lambda c: c.barycentricmeanecliptic, ".barycentricmeanecliptic"),
    "fk5now": (lambda c: c.transform_to(FK5(equinox="J2025")),
               '.transform_to(FK5(equinox="J2025"))'),
    "gcrs": (lambda c: c.transform_to(GCRS(obstime=when)), ".transform_to(GCRS(obstime=when))"),
    "altaz": (lambda c: c.transform_to(AltAz(obstime=when, location=site)),
              ".transform_to(AltAz(obstime=when, location=site))"),
}
forgotten = ("fk5now", "gcrs", "altaz")


def star(name, ra, dec, distance):
    """A position in ICRS, in the program under `name` and in AstroPy."""
    if distance is None:
        emit(f"{name} = SkyCoord(ra={ra!r} * u.deg, dec={dec!r} * u.deg)")
        return SkyCoord(ra=ra * u.deg, dec=dec * u.deg)
    emit(f"{name} = SkyCoord(ra={ra!r} * u.deg, dec={dec!r} * u.deg, distance={distance!r} * u.pc)")
    return SkyCoord(ra=ra * u.deg, dec=dec * u.deg, distance=distance * u.pc)


for index, (kind, (into, text)) in enumerate(frames.items()):
    for far in (False, True):
        tag = f"{kind}{int(far)}"
        ra, dec = random.uniform(0.0, 360.0), random.uniform(-80.0, 80.0)
        origin = star(f"{tag}_at", ra, dec, 40.0 if far else None)
        emit(f"{tag}_origin = {tag}_at{text}")
        origin = into(origin)
        rotation = random.uniform(-180.0, 180.0) if far else None
        if rotation is None:
            emit(f"{tag}_frame = {tag}_origin.skyoffset_frame()")
            frame = origin.skyoffset_frame()
        else:
            emit(f"{tag}_frame = SkyOffsetFrame(origin={tag}_origin, rotation={rotation!r} * u.deg)")
            frame = SkyOffsetFrame(origin=origin, rotation=rotation * u.deg)
        emit(f"print({tag}_frame.name)")
        expected.append(frame.name)
        stars = []
        for k, reach in enumerate((0.01, 2.0, 60.0)):
            name = f"{tag}_star{k}"
            sra = (ra + random.uniform(-reach, reach)) % 360.0
            sdec = min(max(dec + random.uniform(-reach, reach), -89.0), 89.0)
            stars.append((sra, sdec, random.uniform(5.0, 900.0)))
            c = star(name, sra, sdec, stars[-1][2] if far else None)
            if kind in forgotten:
                emit(f"{name} = {name}{text}")
                c = into(c)
            seen = c.transform_to(frame)
            emit(f"{name}_seen = {name}.transform_to({tag}_frame)")
            emit(f"print({name}_seen.lon.degree, {name}_seen.lat.degree)", seen.lon.deg, seen.lat.deg)
            place(f"{name}_seen", seen, far)
            back = into(seen)
            emit(f"{name}_back = {name}_seen{text}")
            place(f"{name}_back", back, far)
            emit(
                f"print({tag}_origin.separation({name}_seen).degree, "
                f"{name}_seen.separation({tag}_origin).degree)",
                origin.separation(seen).deg,
                seen.separation(origin).deg,
            )
            if kind not in forgotten:
                emit(
                    f"print({name}_seen.position_angle({name}).radian, "
                    f"{name}_seen.separation({name}_seen).degree)",
                    seen.position_angle(c).rad,
                    seen.separation(seen).deg,
                )
            same = into(c)
            lon, lat = origin.spherical_offsets_to(same)
            emit(f"{name}_lon, {name}_lat = {tag}_origin.spherical_offsets_to({name}{text})")
            emit(f"print({name}_lon.degree, {name}_lat.degree)", lon.deg, lat.deg)
        # Positions made in the offset frame, and by the methods.
        for k in range(2):
            name = f"{tag}_made{k}"
            dlon, dlat = random.uniform(-3.0, 3.0), random.uniform(-3.0, 3.0)
            turn, reach = random.uniform(0.0, 360.0), random.uniform(0.0, 4.0)
            if kind not in forgotten:
                emit(f"{name} = SkyCoord({dlon!r} * u.deg, {dlat!r} * u.deg, frame={tag}_frame)")
                made = SkyCoord(dlon * u.deg, dlat * u.deg, frame=frame)
                emit(f"print({name}.lon.degree, {name}.lat.degree)", made.lon.deg, made.lat.deg)
                place(name, made, False)
            by = origin.spherical_offsets_by(dlon * u.deg, dlat * u.deg)
            emit(f"{name}_by = {tag}_origin.spherical_offsets_by({dlon!r} * u.deg, {dlat!r} * u.deg)")
            place(f"{name}_by", by, False)
            along = origin.directional_offset_by(turn * u.deg, reach * u.deg)
            emit(
                f"{name}_along = {tag}_origin.directional_offset_by({turn!r} * u.deg, "
                f"{reach!r} * u.deg)"
            )
            place(f"{name}_along", along, False)
        # Many at once.
        columns = [np.array(column) for column in zip(*stars, strict=True)]
        many = SkyCoord(ra=columns[0] * u.deg, dec=columns[1] * u.deg)
        given = f"ra={array(columns[0])} * u.deg, dec={array(columns[1])} * u.deg"
        if far:
            many = SkyCoord(ra=columns[0] * u.deg, dec=columns[1] * u.deg, distance=columns[2] * u.pc)
            given += f", distance={array(columns[2])} * u.pc"
        many = into(many)
        emit(f"{tag}_many = SkyCoord({given}){text}")
        seen = many.transform_to(frame)
        emit(f"{tag}_seen = {tag}_many.transform_to({tag}_frame)")
        emit(f"print(shown({tag}_seen.lon.degree), shown({tag}_seen.lat.degree))", seen.lon.deg, seen.lat.deg)
        places(f"{tag}_seen", seen)
        if kind not in forgotten:
            apart = many.separation(seen).deg
            emit(f"print(shown({tag}_many.separation({tag}_seen).degree))", apart)
            apart = seen.separation(seen).deg
            emit(f"print(shown({tag}_seen.separation({tag}_seen).degree))", apart)
            turned = seen.position_angle(origin).rad
            emit(f"print(shown({tag}_seen.position_angle({tag}_origin).radian))", turned)
            apart = seen[1].separation(many).deg
            emit(f"print(shown({tag}_seen[1].separation({tag}_many).degree))", apart)
        lon, lat = origin.spherical_offsets_to(many)
        emit(f"{tag}_lon, {tag}_lat = {tag}_origin.spherical_offsets_to({tag}_many)")
        emit(f"print(shown({tag}_lon.degree), shown({tag}_lat.degree))", lon.deg, lat.deg)
        turns = np.array([random.uniform(0.0, 360.0) for _ in range(3)])
        steps = np.array([random.uniform(-3.0, 3.0) for _ in range(3)])
        emit(f"{tag}_turns = {array(turns)}")
        emit(f"{tag}_steps = {array(steps)}")
        given = f"({tag}_turns * u.deg, {tag}_steps * u.deg)"
        emit(f"{tag}_a = {tag}_origin.directional_offset_by{given}")
        places(f"{tag}_a", origin.directional_offset_by(turns * u.deg, steps * u.deg))
        emit(f"{tag}_b = {tag}_many.directional_offset_by{given}")
        places(f"{tag}_b", many.directional_offset_by(turns * u.deg, steps * u.deg))
        emit(f"{tag}_c = {tag}_origin.spherical_offsets_by{given}")
        places(f"{tag}_c", origin.spherical_offsets_by(turns * u.deg, steps * u.deg))
        if kind not in forgotten:
            made = SkyCoord(turns * u.deg, steps * u.deg, frame=frame)
            emit(f"{tag}_d = SkyCoord({tag}_turns * u.deg, {tag}_steps * u.deg, frame={tag}_frame)")
            emit(f"print(shown({tag}_d.lon.degree), shown({tag}_d.lat.degree))", made.lon.deg, made.lat.deg)
            places(f"{tag}_d", made)

# From one offset frame to another, of one kind and of two.
a, b = SkyCoord(30.0 * u.deg, 40.0 * u.deg), SkyCoord(35.0 * u.deg, 41.0 * u.deg)
emit("a = SkyCoord(30.0 * u.deg, 40.0 * u.deg)")
emit("b = SkyCoord(35.0 * u.deg, 41.0 * u.deg)")
between = SkyCoord(1.0 * u.deg, 2.0 * u.deg, frame=a.skyoffset_frame())
emit("between = SkyCoord(1.0 * u.deg, 2.0 * u.deg, frame=a.skyoffset_frame())")
for text, frame in (
    ("a.skyoffset_frame()", a.skyoffset_frame()),
    ("b.skyoffset_frame(rotation=10.0 * u.deg)", b.skyoffset_frame(rotation=10.0 * u.deg)),
    ("b.galactic.skyoffset_frame()", b.galactic.skyoffset_frame()),
):
    seen = between.transform_to(frame)
    emit(
        f"print(between.transform_to({text}).lon.degree, between.transform_to({text}).lat.degree)",
        seen.lon.deg,
        seen.lat.deg,
    )
index, angle, _ = b.match_to_catalog_sky(
    SkyCoord([1.0, 5.0] * u.deg, [2.0, 1.0] * u.deg, frame=a.skyoffset_frame())
)
emit("catalog = SkyCoord(")
emit("    Array([1.0, 5.0]) * u.deg, Array([2.0, 1.0]) * u.deg, frame=a.skyoffset_frame(),")
emit(")")
emit("index, angle, length = b.match_to_catalog_sky(catalog)")
emit("print(index, angle.degree)")
expected.append(f"{int(index)} {float(angle.deg[0])!r}")

# A position with a distance from one offset frame into another, for every pair of origins'
# frames, one and many. AstroPy hands the equinox of the first to the second (see the page), so
# FK4 is not paired with the frames at J2000.
kinds = ("icrs", "galactic", "fk5", "fk4", "ecliptic")
for first in kinds:
    for second in kinds:
        if "fk4" in (first, second) and {first, second} & {"fk5", "ecliptic"}:
            continue
        tag = f"{first}_{second}"
        ra, dec = random.uniform(0.0, 360.0), random.uniform(-70.0, 70.0)
        far = [
            (ra + random.uniform(-20.0, 20.0)) % 360.0, dec + random.uniform(-15.0, 15.0),
            random.uniform(5.0, 900.0),
        ]
        near = [(ra + 1.0) % 360.0, dec - 1.0]
        c = star(f"{tag}_star", *far)
        start = star(f"{tag}_from", ra, dec, None)
        end = star(f"{tag}_to", *near, None)
        one = frames[first][0](start).skyoffset_frame()
        two = frames[second][0](end).skyoffset_frame()
        emit(f"{tag}_one = {tag}_from{frames[first][1]}.skyoffset_frame()")
        emit(f"{tag}_two = {tag}_to{frames[second][1]}.skyoffset_frame()")
        seen = c.transform_to(one).transform_to(two)
        emit(f"{tag}_seen = {tag}_star.transform_to({tag}_one).transform_to({tag}_two)")
        emit(f"print({tag}_seen.lon.degree, {tag}_seen.lat.degree)", seen.lon.deg, seen.lat.deg)
        many = SkyCoord([c.ra, start.ra], [c.dec, start.dec], distance=[c.distance, c.distance])
        emit(
            f"{tag}_many = SkyCoord(ra={array(many.ra.deg)} * u.deg, "
            f"dec={array(many.dec.deg)} * u.deg, distance={array(many.distance.pc)} * u.pc)"
        )
        seen = many.transform_to(one).transform_to(two)
        emit(f"{tag}_both = {tag}_many.transform_to({tag}_one).transform_to({tag}_two)")
        emit(
            f"print(shown({tag}_both.lon.degree), shown({tag}_both.lat.degree))",
            seen.lon.deg,
            seen.lat.deg,
        )

# Offsets from the poles, where the way is counted from the pole's own longitude.
poles = np.array([90.0, -90.0] * 60)
at = np.array([random.uniform(0.0, 360.0) for _ in poles])
turns = np.array([random.uniform(0.0, 360.0) for _ in poles])
steps = np.array([random.uniform(0.0, 5.0) for _ in poles])
emit(f"poles = SkyCoord(ra={array(at)} * u.deg, dec={array(poles)} * u.deg)")
emit(f"turns = {array(turns)}")
emit(f"steps = {array(steps)}")
seen = SkyCoord(at * u.deg, poles * u.deg).directional_offset_by(turns * u.deg, steps * u.deg)
emit("turned = poles.directional_offset_by(turns * u.deg, steps * u.deg)")
places("turned", seen)

with open("main.byn", "w", encoding="utf-8") as file:
    file.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as file:
    file.write("\n".join(expected) + "\n")
