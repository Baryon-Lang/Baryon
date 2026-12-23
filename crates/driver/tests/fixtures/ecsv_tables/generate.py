"""Write the ECSV files of this directory with AstroPy 8.0.3 and record what it reads from them.

Run as `python3 generate.py` in an environment with `astropy==8.0.3`. `README.md` says what each
file holds and which test reads it.
"""

import random
from pathlib import Path

import numpy as np
from astropy import units as u
from astropy.coordinates import AltAz, Angle, Distance, EarthLocation, SkyCoord
from astropy.table import MaskedColumn, QTable, Table
from astropy.time import Time
from astropy.utils.masked import Masked

HERE = Path(__file__).parent
ROWS = 24
LETTERS = ["a", "B", " ", '"', "'", "\n", "é", "#", ",", "0", ".", "ß", "-", ":", "{", "東"]

# Each field of the test's struct: its unit, and the unit its column has in the file.
CONVERSIONS = {
    "speed": (u.km / u.s, "pc / Myr"),
    "angle": (u.mas, "deg"),
    "hour": (u.deg, "hourangle"),
    "distance": (u.pc, "AU"),
    "wave": (u.um, "Angstrom"),
    "flux": (u.Jy, "erg / (Hz s cm2)"),
    "power": (u.erg / u.s, "solLum"),
    "mass": (u.solMass, "kg"),
    "time": (u.day, "yr"),
    "magnitude": (u.mag, "dex"),
    "ratio": (u.dimensionless_unscaled, "%"),
    "same": (u.K, "K"),
}

TIME_FORMATS = [
    "jd", "mjd", "iso", "isot", "unix", "unix_tai", "gps", "cxcsec", "decimalyear", "jyear",
    "byear", "jyear_str", "byear_str", "yday", "fits", "datetime",
]
SCALES = ["tai", "tcb", "tcg", "tdb", "tt", "utc"]


def number(rng: random.Random) -> float:
    """One float, often one of the values that are hard to write."""
    special = [0.0, -0.0, float("nan"), float("inf"), -float("inf"), 5e-324, 1e22, 0.1]
    if rng.random() < 0.4:
        return rng.choice(special)
    return rng.uniform(-1.0, 1.0) * 10.0 ** rng.randint(-30, 30)


def text(rng: random.Random) -> str:
    """One text of up to 6 characters that does not start with a `#`, which AstroPy loses."""
    letters = "".join(rng.choice(LETTERS) for _ in range(rng.randint(0, 6)))
    return f"h{letters}" if letters.strip().startswith("#") else letters


def every_type(rng: random.Random) -> Table:
    """A table with a column of every type a frame reads, some of them with missing values."""
    gaps = lambda: [rng.random() < 0.3 for _ in range(ROWS)]
    floats = lambda: np.array([number(rng) for _ in range(ROWS)])
    whole = lambda low, high, kind: np.array([rng.randint(low, high) for _ in range(ROWS)], kind)
    flags = lambda: np.array([rng.random() < 0.5 for _ in range(ROWS)])
    texts = lambda: np.array([text(rng) for _ in range(ROWS)], "U7")
    table = Table()
    table["name"] = texts()
    table["note"] = MaskedColumn(texts(), mask=gaps())
    table["double"] = floats()
    with np.errstate(over="ignore", under="ignore"):
        table["single"] = floats().astype("f4")
        faint = floats().astype("f4")
    table["whole"] = whole(-(2**63), 2**63 - 1, "i8")
    table["byte"] = whole(0, 255, "u1")
    table["count"] = MaskedColumn(whole(-9, 9, "i4"), mask=gaps())
    table["flag"] = flags()
    table["known"] = MaskedColumn(flags(), mask=gaps())
    table["gap"] = MaskedColumn(floats(), mask=gaps())
    table["B-V"] = floats() * u.mag
    table["speed"] = floats() * u.km / u.s
    table["faint"] = faint * u.mJy
    return table


def catalog() -> QTable:
    """A table with notes, descriptions, names that are not Baryon names and units whose names in
    `astrobaryon.units` differ, for `Table.info`."""
    table = QTable()
    table["name"] = ["Wolf 359", "61 Cyg A"]
    table["B-V"] = [2.0, 1.18] * u.mag
    table["B V"] = [2.0, 1.18]
    table["2mass id"] = MaskedColumn([5, 7], mask=[False, True])
    table["class"] = np.array([6, 5], "u1")
    table["flux (Jy)"] = np.array([1.5, 2.5], "f4") * u.mJy
    table["density"] = [1.0, 2.0] * u.Unit("erg / (Hz s cm2)")
    table["root"] = [1.0, 2.0] * u.Unit("m(1/2) / as")
    table["share"] = [25.0, 50.0] * u.percent
    table["power"] = [1.0, 2.0] * u.Unit("1e33 erg / s")
    table["glow"] = [1.0, 2.0] * u.Unit("msolLum")
    table["when"] = Time(["2024-01-01", "2025-01-02"], scale="tdb")
    table["name"].info.description = "Common name"
    table["density"].info.description = "Flux density,\nper hertz"
    table.meta["epoch"] = 2016.0
    table.meta["title"] = "Near stars: a sample"
    table.meta["telescope"] = {"name": "Gaia", "mirrors": [1.45, 0.5]}
    table.meta["comments"] = ["first", "second"]
    return table


def unitless() -> QTable:
    """Quantities whose unit is that of a plain number, which AstroPy names only in the header's
    `__serialized_columns__`, beside one with a unit and plain numbers."""
    table = QTable()
    table["ratio"] = [0.5, 2.0] * u.dimensionless_unscaled
    table["faint"] = np.array([0.25, 4.0], "f4") * u.dimensionless_unscaled
    table["gap"] = Masked([1.0, 3.0] * u.dimensionless_unscaled, mask=[True, False])
    table["share"] = [25.0, 50.0] * u.percent
    table["plain"] = [1.5, 2.5]
    return table


def times(rng: random.Random) -> Table:
    """A table with a column of times in each format `Time` of Baryon has, over the scales and the
    precisions, with 5 rows from 1973 to 2028."""
    table = Table()
    for at, name in enumerate(TIME_FORMATS):
        whole = np.array([float(rng.randint(2441700, 2462000)) for _ in range(5)])
        part = np.array([rng.uniform(-0.5, 0.5) for _ in range(5)])
        scale = "utc" if name == "unix" else SCALES[at % len(SCALES)]
        column = Time(whole, part, format="jd", scale=scale, precision=at % 10)
        table[f"t_{name}"] = column.copy(format=name)
    return table


def positions() -> Table:
    """A column of positions in each frame a Baryon `SkyCoord` has a name for, with the distances,
    motions and times of observation it holds."""
    lon = [10.684583333333332, 350.0, 0.0] * u.deg
    lat = [41.26916666666666, -89.5, 1e-7] * u.deg
    distance = [1.5, 1000.25, 3e6] * u.pc
    rate = u.mas / u.yr
    motion = {"pm_ra_cosdec": [1.0, -2.5, 0.0] * rate, "pm_dec": [7.0, 8.0, 1e-3] * rate}
    dates = Time(["2024-01-01", "2024-01-02 03:04:05.678", "2015-06-30"], scale="tdb")
    days = Time([60000.5, 60001.0, 60002.25], format="mjd", scale="utc")
    precise = Time("2020-02-02", scale="utc", precision=6)
    moving = {**motion, "radial_velocity": [5.0, 6.0, -7.5] * u.km / u.s}
    columns = {
        "icrs": {},
        "far": {"distance": distance},
        "fk5": {"frame": "fk5", "equinox": "J1975.5"},
        "besselian": {"frame": "fk5", "equinox": "B1950"},
        "fk4": {"frame": "fk4noeterms", "equinox": "B1975", "obstime": "J1980"},
        "galactic": {"frame": "galactic"},
        "supergalactic": {"frame": "supergalactic", "distance": distance},
        "ecliptic": {"frame": "barycentricmeanecliptic"},
        "true": {"frame": "barycentrictrueecliptic", "equinox": "J2010"},
        "hcrs": {"frame": "hcrs", "obstime": "J2015"},
        "earth": {"frame": "geocentrictrueecliptic", "equinox": "J2005", "obstime": precise},
        "moving": {**moving, "distance": distance, "obstime": "J2016"},
        "seen": {**motion, "obstime": dates},
        "days": {"obstime": days},
        "extra": {"equinox": "J2010"},
    }
    table = Table({"name": ["x", "y y", "z"]})
    for name, given in columns.items():
        table[name] = SkyCoord(lon, lat, **given)
    table["when"] = dates
    table["flux"] = [1.0, 2.0, 3.0] * u.Jy
    return table


def far_positions() -> tuple[Table, str]:
    """Positions with distances in kiloparsecs, one of them unknown, and velocities, and the
    distances in parsecs and the velocities as AstroPy reads them."""
    place = SkyCoord(
        [1.1, 2.2, 3.3] * u.deg, [4.4, 5.5, 6.6] * u.deg, frame="galactic",
        distance=Distance([0.1, np.nan, 812.7] * u.kpc), pm_l_cosb=[1.0, 2.0, 3.0] * u.deg / u.Myr,
        pm_b=[4.0, 5.0, 6.0] * u.deg / u.Myr, radial_velocity=[1.0, 2.0, 3.0] * u.pc / u.Myr,
    )
    held = [place.distance.to_value(u.pc), place.pm_b.value, place.radial_velocity.value]
    return Table({"place": place}), "".join(f"{float(one)!r}\n" for part in held for one in part)


def lost_positions() -> Table:
    """Positions that say more than Baryon's `SkyCoord`, or its file reader, holds."""
    place = SkyCoord([1.0, 2.0] * u.deg, [3.0, 4.0] * u.deg, distance=[5.0, 6.0] * u.pc)
    site = EarthLocation.from_geocentric(-5464487.8, -2492806.6, 2151240.2, unit=u.m)
    noon = Time("2024-01-01 12:00:00")
    table = Table()
    table["horizontal"] = place.transform_to(AltAz(obstime=noon, location=site))
    table["centred"] = place.galactocentric
    table["cartesian"] = SkyCoord(place, representation_type="cartesian")
    table["sited"] = SkyCoord(place.ra, place.dec, obstime=Time(noon, location=site))
    table["utc"] = SkyCoord(place.ra, place.dec, frame="fk5", equinox=Time("2000-01-01"))
    table["gap"] = SkyCoord([1.0, np.nan] * u.deg, [3.0, 4.0] * u.deg)
    table["ra"] = [1.0, 2.0] * u.deg
    return table


def main() -> None:
    """Write every file."""
    rng = random.Random(4262)
    table = every_type(rng)
    table.write(HERE / "types.ecsv", overwrite=True, delimiter=",")
    table.write(HERE / "types-written.ecsv", overwrite=True)
    table[:0].write(HERE / "empty.ecsv", overwrite=True)

    values = {name: [rng.uniform(-50.0, 50.0) for _ in range(5)] for name in CONVERSIONS}
    table = Table(values)
    lines = []
    for name, (field, stored) in CONVERSIONS.items():
        table[name].unit = u.Unit(stored)
        converted = (np.array(values[name]) * u.Unit(stored)).to_value(field)
        lines.append(f"{name} " + " ".join(repr(float(value)) for value in converted))
    table.write(HERE / "units.ecsv", overwrite=True)
    (HERE / "units-expected.txt").write_text("\n".join(lines) + "\n")

    parallax = MaskedColumn([1.5, 2.5, 3.5], mask=[False, True, False], unit=u.mas)
    Table({"parallax": parallax}).write(HERE / "gap.ecsv", overwrite=True)

    objects = QTable()
    objects["when"] = Time(["2024-01-01", "2025-01-02"], scale="tdb")
    objects["place"] = SkyCoord([1.0, 2.0] * u.deg, [3.0, 4.0] * u.deg, frame="fk5")
    objects["turn"] = Angle([90.0, 180.0] * u.deg)
    objects["flux"] = [1.5, 2.5] * u.Jy
    objects.write(HERE / "objects.ecsv", overwrite=True)
    masked = Table({"count": MaskedColumn([1, 2], mask=[False, True])})
    masked["count"].info.serialize_method["ecsv"] = "data_mask"
    masked.write(HERE / "mask.ecsv", overwrite=True)
    table = times(rng)
    table.write(HERE / "times.ecsv", overwrite=True)
    read = Table.read(HERE / "times.ecsv")
    lines = []
    for name in read.colnames:
        time = read[name]
        lines.append(f"{name} {time.scale} {time.precision}")
        lines += [f"{one!r} {two!r}" for one, two in zip(time.jd1.tolist(), time.jd2.tolist())]
    (HERE / "times-expected.txt").write_text("\n".join(lines) + "\n")

    dates = ["2024-01-01", "2025-01-02"]
    lost = Table()
    lost["missing"] = Time(dates, scale="tdb")
    lost["missing"][1] = np.ma.masked
    site = EarthLocation.from_geodetic(-155.5 * u.deg, 19.8 * u.deg, 4200.0 * u.m)
    lost["placed"] = Time(dates, scale="tdb", location=site)
    lost["plotted"] = Time(dates).copy(format="plot_date")
    lost["rotated"] = Time(dates, scale="ut1")
    lost["rotated"].delta_ut1_utc = [0.1, 0.2]
    lost["day"] = [60310.0, 60677.0]
    lost.write(HERE / "times-lost.ecsv", overwrite=True)
    catalog().write(HERE / "catalog.ecsv", overwrite=True)
    unitless().write(HERE / "unitless.ecsv", overwrite=True)
    positions().write(HERE / "positions.ecsv", overwrite=True)
    table, held = far_positions()
    table.write(HERE / "positions-far.ecsv", overwrite=True)
    (HERE / "positions-far-expected.txt").write_text(held)
    lost_positions().write(HERE / "positions-lost.ecsv", overwrite=True)


if __name__ == "__main__":
    main()
