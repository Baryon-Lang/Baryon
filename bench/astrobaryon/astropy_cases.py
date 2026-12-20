"""The AstroPy side of the AstroBaryon benchmark: each case `main.byn` has, on the same inputs,
written as an AstroPy user writes it, on NumPy arrays where AstroPy takes them.

`run.py` imports this file and calls `CASES[name](n, path)`, which returns the case's own time
in seconds, taken with `time.perf_counter` around the work alone, and its checksum as text,
formatted as `main.byn` prints it.
"""

import math
import time

import erfa
import numpy as np
import astropy.units as u
from astropy.coordinates import AltAz, Angle, EarthLocation, SkyCoord
from astropy.io import fits
from astropy.table import Table
from astropy.time import Time
from astropy.timeseries import BoxLeastSquares
from astropy.utils import iers

# No downloads: the Earth orientation values come from the tables AstroPy carries.
iers.conf.auto_download = False


def angle_texts(n):
    """The right ascensions `main.byn`'s `angle_text` writes, as one list."""
    texts = []
    for i in range(n):
        hours = i % 24
        minutes = (i // 24) % 60
        seconds = ((i * 7) % 6000) / 100.0
        texts.append(f"{hours:02d}h{minutes:02d}m{seconds:05.2f}s")
    return texts


def angle_parse(n, path):
    """`Angle` of the whole list of texts, AstroPy's parser on each."""
    texts = angle_texts(n)
    start = time.perf_counter()
    degrees = Angle(texts).degree
    elapsed = time.perf_counter() - start
    return elapsed, f"{float(np.sum(degrees)):.6f}"


def angle_format(n, path):
    """`Angle.to_string(precision=2)` of one array of `n` declinations."""
    values = -89.5 + 179.0 * ((np.arange(n) + 0.5) / n)
    angles = Angle(values, "deg")
    start = time.perf_counter()
    texts = angles.to_string(precision=2)
    elapsed = time.perf_counter() - start
    return elapsed, str(sum(len(text) for text in texts))


def earth(n, path):
    """`EarthLocation.from_geodetic` of arrays of `n` places, then `to_geodetic`."""
    i = np.arange(n)
    lon = -180.0 + 360.0 * ((i + 0.5) / n)
    lat = -89.0 + 178.0 * (((i * 7919) % n) + 0.5) / n
    height = (i % 5000).astype(np.float64)
    start = time.perf_counter()
    place = EarthLocation.from_geodetic(lon, lat, height)
    geodetic = place.to_geodetic()
    elapsed = time.perf_counter() - start
    total = float(np.sum(place.z.value / 1.0e6 + geodetic.height.value))
    return elapsed, f"{total:.6f}"


def fits_read(n, path):
    """`fits.getdata` of the table, then the three columns `main.byn`'s frame holds, as arrays
    in the machine's byte order, as the frame holds them. `getdata` maps the file into memory
    and reads nothing; the copies are where the reading happens."""
    start = time.perf_counter()
    data = fits.getdata(path)
    ra = np.array(data["ra"], dtype=np.float64)
    dec = np.array(data["dec"], dtype=np.float64)
    mag = np.array(data["mag"], dtype=np.float32)
    elapsed = time.perf_counter() - start
    return elapsed, f"{float(ra.sum()) + float(len(mag)):.3f}"


def catalog_lookup(n, path):
    """The offline lookup an AstroPy user writes: `Table.read` of the catalog, a dictionary
    from name to row, then the same 1000 names."""
    start = time.perf_counter()
    table = Table.read(path, format="ascii.csv")
    rows = {name.upper().replace(" ", ""): row for row, name in enumerate(table["name"])}
    ra = table["ra"]
    total = 0.0
    for k in range(1000):
        total += float(ra[rows[f"STAR{(k * 7919) % n}"]])
    elapsed = time.perf_counter() - start
    return elapsed, f"{total:.6f}"


def positions(n):
    """The `n` ICRS directions `main.byn`'s `positions` builds, as one `SkyCoord`."""
    i = np.arange(n)
    ra = 360.0 * ((i + 0.5) / n)
    dec = -90.0 + 180.0 * (((i * 7919) % n) + 0.5) / n
    return SkyCoord(ra=ra * u.deg, dec=dec * u.deg, frame="icrs")


def icrs_galactic(n, path):
    """`SkyCoord.galactic` of one array of `n` directions."""
    icrs = positions(n)
    start = time.perf_counter()
    galactic = icrs.galactic
    lon, lat = galactic.l.deg, galactic.b.deg
    elapsed = time.perf_counter() - start
    total = float(np.sum(lon) + np.sum(lat))
    return elapsed, f"{total:.6f}"


def icrs_altaz(n, path):
    """`SkyCoord.transform_to(AltAz)` of one array of `n` directions from Paranal at
    2024-06-01 04:00 UTC, without refraction."""
    icrs = positions(n)
    start = time.perf_counter()
    place = EarthLocation.from_geodetic(-70.4045 * u.deg, -24.6272 * u.deg, 2635.0 * u.m)
    frame = AltAz(obstime=Time("2024-06-01T04:00:00", scale="utc"), location=place)
    seen = icrs.transform_to(frame)
    lon, lat = seen.az.deg, seen.alt.deg
    elapsed = time.perf_counter() - start
    total = float(np.sum(lon) + np.sum(lat))
    return elapsed, f"{total:.6f}"


def utc_tdb(n, path):
    """`Time.tdb` of one array of `n` UTC times."""
    i = np.arange(n)
    jd1 = 2451544.5 + (i % 9000).astype(np.float64)
    jd2 = (((i * 7919) % n) + 0.5) / n
    start = time.perf_counter()
    utc = Time(jd1, jd2, format="jd", scale="utc")
    tdb = utc.tdb
    elapsed = time.perf_counter() - start
    total = float(np.sum(((tdb.jd1 - jd1) + (tdb.jd2 - jd2)) * 86400.0))
    return elapsed, f"{total:.6f}"


def bls_fast(n, path):
    """`BoxLeastSquares.power` by the fast method on one TESS sector's worth of a star, `n`
    periods: the same light curve and grid as `main.byn` builds."""
    dt = 2.0 / 1440.0
    t, y = [], []
    i = 0
    while i * dt < 27.4:
        x = i * dt
        if x < 13.2 or x > 14.4:
            t.append(x)
            dip = 2e-3 if math.fmod(x, 3.7) < 0.1 else 0.0
            y.append(1.0 + 1e-3 * math.sin(i * 12.9898) * math.sin(i * 0.731) - dip)
        i += 1
    periods = np.array([1.0 / (1.0 / 13.0 + j * (2.0 - 1.0 / 13.0) / (n - 1)) for j in range(n)])
    durations = [0.04, 0.06, 0.08, 0.12, 0.16, 0.2, 0.3]
    bls = BoxLeastSquares(np.array(t), np.array(y), 1e-3)
    start = time.perf_counter()
    results = bls.power(periods, durations)
    elapsed = time.perf_counter() - start
    return elapsed, f"{float(np.sum(results.power) + np.sum(results.transit_time)):.9e}"


def erfa_case(which):
    """A case calling pyerfa's `which` on arrays of `n` dates."""

    def case(n, path):
        day = 2451545.0 + 9000.0 * ((np.arange(n) + 0.5) / n)
        quarter = np.full(n, 0.25)
        start = time.perf_counter()
        if which == "era00":
            values = erfa.era00(day, quarter)
        elif which == "nut00a":
            values = erfa.nut00a(day, quarter)[0]
        elif which == "dtdb":
            values = erfa.dtdb(day, quarter, 0.3, 0.1, 5000.0, 1000.0)
        else:
            values = erfa.epv00(day, quarter)[0]["p"][:, 0]
        elapsed = time.perf_counter() - start
        return elapsed, f"{float(np.sum(values)):.9e}"

    return case


CASES = {
    "angle_parse": angle_parse,
    "angle_format": angle_format,
    "earth": earth,
    "fits_read": fits_read,
    "catalog_lookup": catalog_lookup,
    "icrs_galactic": icrs_galactic,
    "icrs_altaz": icrs_altaz,
    "utc_tdb": utc_tdb,
    "bls_fast": bls_fast,
    "erfa_era00": erfa_case("era00"),
    "erfa_nut00a": erfa_case("nut00a"),
    "erfa_dtdb": erfa_case("dtdb"),
    "erfa_epv00": erfa_case("epv00"),
}
