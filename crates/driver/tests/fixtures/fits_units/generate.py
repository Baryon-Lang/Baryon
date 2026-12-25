"""Write the FITS files of this directory with AstroPy 8.0.3.

Run as `python3 generate.py` in an environment with `astropy==8.0.3`. `README.md` says what each
file holds and which test reads it.
"""

import gzip
import importlib.util
import warnings
from pathlib import Path

import numpy as np
from astropy import units as u
from astropy.coordinates import SkyCoord
from astropy.io import fits
from astropy.table import MaskedColumn, QTable, Table
from astropy.time import Time, TimeDelta

HERE = Path(__file__).parent

# The unit of each column of `units.fits`: some that FITS has, some it writes another way.
UNITS = {
    "speed": "km / s", "motion": "mas / yr", "flux": "erg / (Angstrom s cm2)", "wave": "micron",
    "pressure": "bar", "volume": "l", "angle": "uas", "warm": "deg_C", "part": "%", "ratio": "",
    "count": "ct / s", "mass": "solMass / yr", "root": "Jy(1/2) / Hz(1/2)", "far": "Mpc",
    "energy": "MeV", "force": "dyn", "tone": "Ms", "bright": "mag / arcsec2",
}


def write_several() -> None:
    """Writes a file with an image and two tables, each HDU with a name but the first, and the same
    file gzipped."""
    stars = QTable({"id": np.arange(3), "wide": [1.0, 2.0, 3.0] * u.arcmin})
    far = QTable({"id": np.arange(10, 12), "wide": [0.5, 0.25] * u.deg})
    hdus = [fits.PrimaryHDU(), fits.ImageHDU(np.zeros((2, 3), "f4"), name="FLUX")]
    hdus += [fits.table_to_hdu(stars), fits.table_to_hdu(far)]
    hdus[2].name = "STARS"
    hdus[3].name = "GALAXIES"
    fits.HDUList(hdus).writeto(HERE / "several.fits", overwrite=True)
    whole = (HERE / "several.fits").read_bytes()
    (HERE / "several.fits.gz").write_bytes(gzip.compress(whole, mtime=0))


def write_counted() -> None:
    """Writes tables of times that count from a date in their headers, as telescopes write them, and
    prints the times: AstroPy's sum of the date and the intervals, since its `Table.read` overlooks
    `MJDREFI`, `TIMEOFFS` and `TIMEZERO`."""
    seconds = np.array([63072000.5, 473385602.123456, 750000000.000001])
    days = np.array([1.25, 1000.123456789, 3000.0])
    leap = np.array([0.0, 86400.5, 86402.0])
    tables = {
        "CHANDRA": ("TIME", seconds, "s", {"TIMESYS": "TT", "MJDREF": 50814.0, "TIMEZERO": 0.0}),
        "NICER": ("TIME", seconds, "s", {
            "TIMESYS": "TT", "MJDREFI": 56658, "MJDREFF": 7.775925925925930e-04, "TIMEZERO": -1.0,
        }),
        "BARY": ("TIME", days, "d", {
            "TIMESYS": "TDB", "MJDREFI": 57000, "TIMEUNIT": "d", "TIMEOFFS": 0.5, "TIMEZERO": 99.0,
        }),
        "GTI": ("START", leap, "s", {"DATEREF": "2016-12-31T00:00:00"}),
        "PARTS": ("TIME", seconds, "s", {
            "TIMESYS": "TT", "MJDREF": 50814.0, "TIMEZERI": 100, "TIMEZERF": 0.5, "TCRVL1": 0.0,
            "TCDLT1": 1.0,
        }),
        "SCALED": ("TIME", seconds, "s", {
            "TIMESYS": "TT", "MJDREF": 50814.0, "TCRVL1": 5.0, "TCDLT1": 2.0, "TCRPX1": 1.0,
        }),
        "GPS": ("TIME", seconds, "s", {"TIMESYS": "GPS", "MJDREF": 44244.0}),
        "MILLI": ("TIME", seconds, "ms", {"TIMESYS": "TT", "MJDREF": 50814.0}),
    }
    hdus = [fits.PrimaryHDU()]
    for name, (column, values, unit, cards) in tables.items():
        made = fits.Column(column, "D", unit=unit, array=values)
        hdus.append(fits.BinTableHDU.from_columns([made], name=name))
        hdus[-1].header.update(cards)
    fits.HDUList(hdus).writeto(HERE / "counted.fits", overwrite=True)

    after = TimeDelta(seconds, format="sec")
    nicer = Time(56658, 7.775925925925930e-04, format="mjd", scale="tt")
    dates = [
        Time(50814.0, format="mjd", scale="tt") + after,
        nicer + TimeDelta(-1.0, format="sec") + after,
        Time(57000, format="mjd", scale="tdb") + TimeDelta(0.5, format="jd") + TimeDelta(days),
        Time(50814.0, format="mjd", scale="tt") + TimeDelta(100.5, format="sec") + after,
        Time("2016-12-31T00:00:00", format="fits") + TimeDelta(leap, format="sec"),
    ]
    for times in dates:
        print(times.scale, times.format)
        for one in times:
            print(one.iso, repr(float(one.jd1)), repr(float(one.jd2)))


def write_far() -> None:
    """Writes tables whose times count from a date in their headers to a day that no date can name, in
    the second row or for the header's own date, and one with NaN for a missing time."""
    tables = {
        "UTC": ([1.0, 1e17], {"MJDREF": 50814.0}),
        "TT": ([1.0, -1e17], {"TIMESYS": "TT", "MJDREF": 50814.0}),
        # A day that has a date but no leap seconds, which ERFA has from 4800 BC on.
        "EARLY": ([1.0, (-68560.0 - 2450814.5) * 86400.0], {"MJDREF": 50814.0}),
        "START": ([1.0, 2.0], {"MJDREF": 1e17}),
        "ADDED": ([1.0, 2.0], {"MJDREF": 50814.0, "TIMEZERO": 1e17}),
        "MISSING": ([1.0, np.nan], {"MJDREF": 50814.0}),
    }
    hdus = [fits.PrimaryHDU()]
    for name, (values, cards) in tables.items():
        column = fits.Column(name="TIME", format="D", array=np.array(values), unit="s")
        hdu = fits.BinTableHDU.from_columns([column], name=name)
        hdu.header.update(cards)
        hdus.append(hdu)
    fits.HDUList(hdus).writeto(HERE / "far.fits", overwrite=True)


def write_times() -> None:
    """Writes the tables with columns of times, and prints what AstroPy reads from them."""
    rng = np.random.default_rng(7)
    times = Table()
    times["id"] = np.arange(5)
    for scale in ["tai", "tcb", "tcg", "tdb", "tt", "ut1", "utc"]:
        days = 2451545 + rng.integers(-9000, 9000, 5)
        times[scale] = Time(days, rng.random(5), format="jd", scale=scale)
    times["flux"] = np.arange(5, dtype="f4")
    times["flux"].unit = u.Jy
    times["leap"] = Time(["2016-12-31T23:59:60.5"] * 5, scale="utc", precision=6)
    times.write(HERE / "times.fits", overwrite=True)

    # What AstroPy reads and does not write: dates in one number or as text, and scales and places
    # named in other ways; and times that need more than their column says.
    days = np.array([51544.5, 58849.123456789, 60000.0])
    texts = np.array(["2020-01-01T01:02:03.4567", "1999-12-31", "+02024-02-29T12:00:00"])
    gaps = np.array([51544.5, np.nan, 60000.0])
    columns = {
        "mjd": ("D", days, {"TCTYP": "TDB", "TRPOS": "BARYCENTER"}),
        "own": ("D", days, {"TCTYP": "TIME", "TUNIT": "d"}),
        "unit": ("D", days, {"TCUNI": "d"}),
        "old": ("D", days, {"TCTYP": "IAT"}),
        "iso": ("24A", texts, {"TCTYP": "UTC"}),
        "gap": ("D", gaps, {"TCTYP": "TT"}),
        "empty": ("24A", np.array(["2020-01-01", "", "2020-01-01"]), {"TCTYP": "TT"}),
        "site": ("D", days, {"TCTYP": "TT", "TRPOS": "TOPOCENTER"}),
        "gps": ("D", days, {"TCTYP": "GPS"}),
        "seconds": ("D", days, {"TCTYP": "TT", "TUNIT": "s"}),
        "sky": ("D", days, {"TCTYP": "RA---TAN", "TCUNI": "deg"}),
    }
    made = [fits.Column(name, form, array=values) for name, (form, values, _) in columns.items()]
    table = fits.BinTableHDU.from_columns(made)
    for number, (_, _, cards) in enumerate(columns.values(), 1):
        for key, value in cards.items():
            table.header[f"{key}{number}"] = value
    table.header["TIMESYS"] = "TCG"
    table.header["OBSGEO-X"] = 1.0
    table.header["OBSGEO-Y"] = 2.0
    table.header["OBSGEO-Z"] = 6371000.0
    table.writeto(HERE / "dates.fits", overwrite=True)
    table.header["MJDREF"] = 50814.0
    table.writeto(HERE / "elapsed.fits", overwrite=True)

    dates = QTable.read(HERE / "dates.fits", astropy_native=True)
    for name in ["mjd", "own", "unit", "old", "iso"]:
        time = dates[name]
        print(name, time.scale, time.format, time.precision)
        for one in time:
            print(repr(float(one.jd1)), repr(float(one.jd2)))


def write_positions() -> None:
    """Writes the positions of `../ecsv_tables` as FITS tables: those a `SkyCoord` holds, those it
    does not, and distances and velocities in other units, with one column of 32-bit floats and one
    of scaled whole numbers, which AstroPy reads but does not write."""
    spec = importlib.util.spec_from_file_location("ecsv", HERE.parent / "ecsv_tables/generate.py")
    ecsv = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(ecsv)
    ecsv.positions().write(HERE / "positions.fits", overwrite=True)
    ecsv.lost_positions().write(HERE / "positions-lost.fits", overwrite=True)

    far, _ = ecsv.far_positions()
    far.write(HERE / "positions-far.fits", overwrite=True)
    with fits.open(HERE / "positions-far.fits") as file:
        columns = []
        for column in file[1].columns:
            values = file[1].data[column.name]
            form = "D"
            if column.name == "place.l":
                form = "E"
            elif column.name == "place.pm_l_cosb":
                form = "I"
                values = ((values - 1.0) / 0.5).astype("i2")
            columns.append(fits.Column(column.name, form, array=values, unit=column.unit))
        table = fits.BinTableHDU.from_columns(columns)
        number = table.columns.names.index("place.pm_l_cosb") + 1
        table.header[f"TSCAL{number}"] = 0.5
        table.header[f"TZERO{number}"] = 1.0
        for line in file[1].header["COMMENT"]:
            table.header["COMMENT"] = line
        table.writeto(HERE / "positions-far.fits", overwrite=True)
    place = Table.read(HERE / "positions-far.fits")["place"]
    parts = [place.l.deg, place.pm_l_cosb.value, place.distance.to_value(u.pc)]
    parts += [place.pm_b.value, place.radial_velocity.value]
    lines = [f"{float(one)!r}\n" for part in parts for one in part]
    (HERE / "positions-far-expected.txt").write_text("".join(lines))


def main() -> None:
    """Writes every file."""
    units = Table()
    for at, (name, unit) in enumerate(UNITS.items()):
        kind = "f4" if name == "flux" else "f8"
        units[name] = np.array([at + 0.1, -at / 3.0, np.nan], dtype=kind)
        units[name].unit = u.Unit(unit)
    units.write(HERE / "units.fits", overwrite=True)

    stars = Table()
    stars["name"] = np.array(["Vega", "", "it's"])
    stars["plx"] = np.array([130.23, np.nan, 1.5])
    stars["plx"].unit = u.mas
    stars["rate"] = MaskedColumn(np.array([3, 4, 5], dtype="i4"), mask=[False, True, False])
    stars["rate"].unit = u.ct / u.min
    stars["seen"] = MaskedColumn(np.array([7, 8, 9], dtype="i2"), mask=[True, False, False])
    stars["id"] = np.array([2**63 + 1, 0, 5], dtype="u8")
    stars["B-V"] = np.array([0.0, 0.5, 1.0], dtype="f4")
    stars["good"] = np.array([True, False, True])
    stars["pair"] = np.array([[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]])
    stars["day"] = np.array([1.0, 2.0, 3.0])
    stars["tag"] = np.array(["x", "y", "z"])
    stars.meta["OBSERVER"] = "O'Neil"
    stars.meta["EXPTIME"] = 3.5
    stars.meta["LONG"] = "a note that does not fit in one card of eighty characters, " * 2 + "end"
    stars.meta["comments"] = ["one", "two"]
    stars.write(HERE / "stars.fits", overwrite=True)
    with fits.open(HERE / "stars.fits") as file:
        # What AstroPy does not write but archives do: units that are not units, and one of texts.
        file[1].header.set("TUNIT9", "BJD - 2457000, days", after="TFORM9")
        file[1].header.set("TUNIT10", "m", after="TFORM10")
        file.writeto(HERE / "stars.fits", overwrite=True)

    parts = QTable()
    parts["far"] = [1.0, 2.0] * u.km
    parts["far"].info.description = "how far"
    parts["place"] = SkyCoord([1, 2] * u.deg, [3, 4] * u.deg, frame="fk5")
    parts["when"] = Time([51544.5, 51545.5], format="mjd", scale="tdb")
    parts.write(HERE / "parts.fits", overwrite=True)

    write_times()
    write_counted()
    write_far()
    write_positions()
    write_several()

    fits.PrimaryHDU(np.zeros((2, 2))).writeto(HERE / "image.fits", overwrite=True)


if __name__ == "__main__":
    warnings.simplefilter("ignore")
    main()
