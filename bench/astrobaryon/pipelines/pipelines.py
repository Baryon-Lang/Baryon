"""The AstroPy side of the AstroBaryon pipeline benchmark (roadmap 4.2.14.2), and the inputs
both sides read.

Usage:

    python3 pipelines.py make <dir> [--rows 1000000] [--sources 500]
    python3 pipelines.py catalog <dir>
    python3 pipelines.py crossmatch <dir>
    python3 pipelines.py timeseries <dir> [--exposures 2000] [--per-row]

`make` writes the inputs: `catalog.fits`, a Gaia-like table of `--rows` sources; `second.fits`,
the same sources moved by about 0.3 arcseconds and shuffled, and as many unrelated ones; and
`sources.fits`, `--sources` positions in one square degree for the time series. The other
commands run one pipeline as an astronomer writes it with AstroPy 8.0.3 and print one line per
stage, `<pipeline>  <stage>  <seconds>`, timed with `time.perf_counter` around the stage alone,
then the checksums `main.byn` of the same pipeline prints. Each runs on one core, as AstroPy
does. Imports are timed apart, as the stage `import`.

The time series is written the way an experienced AstroPy user writes it, one time per
exposure broadcast against the sources (the chief designer's choice, card 154); `--per-row`
writes it with a time per row instead, as the Baryon program is written, which takes AstroPy
minutes. Both read the Earth orientation table from AstroPy's bundled IERS-A file, the table
AstroBaryon reads, so the two sides use the same UT1 and polar motion.
"""

import argparse
import os
import sys
import time

START = time.perf_counter()
import numpy as np  # noqa: E402
import astropy.units as u  # noqa: E402
from astropy.coordinates import AltAz, EarthLocation, SkyCoord  # noqa: E402
from astropy.cosmology import Planck18  # noqa: E402
from astropy.io import fits  # noqa: E402
from astropy.table import Table, hstack  # noqa: E402
from astropy.time import Time  # noqa: E402
from astropy.utils import iers  # noqa: E402

IMPORT_SECONDS = time.perf_counter() - START
iers.conf.auto_download = False  # offline, as AstroBaryon is (card 146)
iers.earth_orientation_table.set(iers.IERS_A.open(iers.IERS_A_FILE))


class Stage:
    """Times the code in its `with` block and prints it as one stage of `pipeline`."""

    def __init__(self, pipeline, name):
        self.pipeline, self.name = pipeline, name

    def __enter__(self):
        self.start = time.perf_counter()

    def __exit__(self, *exc):
        seconds = time.perf_counter() - self.start
        print(f"{self.pipeline}  {self.name:<28} {seconds:9.4f}", flush=True)


def check(name, value):
    """Prints a checksum as `main.byn` prints it."""
    print(f"check {name} {value:.10e}")


def make(directory, rows, sources):
    """Writes the three input tables, from seeded random numbers."""
    rng = np.random.default_rng(1)
    ra = rng.uniform(0.0, 360.0, rows)
    dec = np.degrees(np.arcsin(rng.uniform(-1.0, 1.0, rows)))
    fits.BinTableHDU.from_columns([
        fits.Column("source_id", "K", array=np.arange(rows, dtype=np.int64)),
        fits.Column("ra", "D", array=ra),
        fits.Column("dec", "D", array=dec),
        fits.Column("pmra", "D", array=rng.normal(0.0, 5.0, rows)),
        fits.Column("pmdec", "D", array=rng.normal(0.0, 5.0, rows)),
        fits.Column("parallax", "D", array=np.abs(rng.normal(1.0, 0.5, rows)) + 0.05),
        fits.Column("flux", "D", array=rng.lognormal(0.0, 1.0, rows)),
        fits.Column("z", "D", array=rng.uniform(0.01, 3.0, rows)),
    ]).writeto(os.path.join(directory, "catalog.fits"), overwrite=True)
    rng = np.random.default_rng(2)
    order = rng.permutation(rows)
    jitter = 0.3 / 3600.0
    ra2 = np.concatenate([ra[order] + rng.normal(0.0, jitter, rows),
                          rng.uniform(0.0, 360.0, rows)])
    dec2 = np.concatenate([np.clip(dec[order] + rng.normal(0.0, jitter, rows), -90.0, 90.0),
                           np.degrees(np.arcsin(rng.uniform(-1.0, 1.0, rows)))])
    fits.BinTableHDU.from_columns([
        fits.Column("id2", "K", array=np.arange(2 * rows, dtype=np.int64)),
        fits.Column("ra", "D", array=ra2),
        fits.Column("dec", "D", array=dec2),
        fits.Column("kmag", "E", array=rng.normal(15.0, 2.0, 2 * rows).astype(np.float32)),
    ]).writeto(os.path.join(directory, "second.fits"), overwrite=True)
    rng = np.random.default_rng(3)
    fits.BinTableHDU.from_columns([
        fits.Column("ra", "D", array=rng.uniform(150.0, 151.0, sources)),
        fits.Column("dec", "D", array=rng.uniform(2.0, 3.0, sources)),
    ]).writeto(os.path.join(directory, "sources.fits"), overwrite=True)


def catalog(directory):
    """Pipeline A, the survey catalog."""
    with Stage("A", "fits read"):
        t = Table.read(os.path.join(directory, "catalog.fits"))
    with Stage("A", "SkyCoord build"):
        c = SkyCoord(ra=t["ra"] * u.deg, dec=t["dec"] * u.deg, frame="icrs",
                     pm_ra_cosdec=t["pmra"] * u.mas / u.yr, pm_dec=t["pmdec"] * u.mas / u.yr,
                     distance=(t["parallax"] * u.mas).to(u.pc, u.parallax()),
                     obstime=Time("J2016.0"))
    with Stage("A", "ICRS->Galactic"):
        g = c.galactic
        t["l"], t["b"] = g.l.deg, g.b.deg
    with Stage("A", "proper motion to J2000"):
        moved = c.apply_space_motion(new_obstime=Time("J2000.0"))
        t["ra2000"], t["dec2000"] = moved.ra.deg, moved.dec.deg
    with Stage("A", "units: flux->ABmag, dist"):
        t["mag"] = (t["flux"] * u.mJy).to(u.ABmag).value
        t["dist_pc"] = (t["parallax"] * u.mas).to(u.pc, u.parallax()).value
    with Stage("A", "fits write"):
        t.write(os.path.join(directory, "catalog_out_astropy.fits"), overwrite=True)
    check("galactic", np.sum(t["l"]) + np.sum(t["b"]))
    check("motion", np.sum(t["ra2000"]) + np.sum(t["dec2000"]))
    check("units", np.sum(t["mag"]) + np.sum(t["dist_pc"]))


def crossmatch(directory):
    """Pipeline B, cross-match and cosmology."""
    with Stage("B", "fits read x2"):
        a = Table.read(os.path.join(directory, "catalog.fits"))
        b = Table.read(os.path.join(directory, "second.fits"))
    with Stage("B", "SkyCoord build x2"):
        ca = SkyCoord(a["ra"], a["dec"], unit="deg")
        cb = SkyCoord(b["ra"], b["dec"], unit="deg")
    with Stage("B", "match_to_catalog_sky"):
        idx, sep, _ = ca.match_to_catalog_sky(cb)
    with Stage("B", "cut 1 arcsec + join"):
        ok = sep < 1 * u.arcsec
        joined = hstack([a[ok], b[idx[ok]]], table_names=["a", "b"])
        joined["sep_arcsec"] = sep[ok].arcsec
    with Stage("B", "Planck18 lum. distance"):
        joined["dl_mpc"] = Planck18.luminosity_distance(joined["z"]).value
    with Stage("B", "distmod"):
        joined["dm"] = Planck18.distmod(joined["z"]).value
    with Stage("B", "fits write"):
        joined.write(os.path.join(directory, "crossmatch_out_astropy.fits"), overwrite=True)
    with Stage("B", "csv write (100k rows)"):
        joined[:100000].write(os.path.join(directory, "crossmatch_out_astropy.csv"),
                              format="ascii.csv", overwrite=True)
    check("matched", float(len(joined)))
    check("separation", np.sum(joined["sep_arcsec"]))
    check("distance", np.sum(joined["dl_mpc"]))
    check("distmod", np.sum(joined["dm"]))


def timeseries(directory, exposures, per_row):
    """Pipeline C, the time series: one time per exposure broadcast against the sources, or
    with `per_row` a time per row."""
    sources = Table.read(os.path.join(directory, "sources.fits"))
    ra = np.asarray(sources["ra"])
    dec = np.asarray(sources["dec"])
    count = len(ra)
    site = EarthLocation.from_geodetic(-70.4045 * u.deg, -24.6272 * u.deg, 2635.0 * u.m)
    mjd = 60000.0 + np.arange(exposures) * (2.0 / 1440.0)
    if per_row:
        mjd = np.repeat(mjd, count)
        ra = np.tile(ra, exposures)
        dec = np.tile(dec, exposures)
    with Stage("C", "Time build (UTC)"):
        t = Time(mjd, format="mjd", scale="utc", location=site)
    with Stage("C", "UTC->TDB"):
        tdb = t.tdb
        tdb.jd1
    with Stage("C", "SkyCoord build"):
        c = SkyCoord(ra, dec, unit="deg")
    if not per_row:
        t, tdb, c = t[:, None], tdb[:, None], c[None, :]
    with Stage("C", "light_travel_time bary"):
        ltt = t.light_travel_time(c, kind="barycentric")
    with Stage("C", "BJD_TDB = tdb + ltt"):
        bjd = (tdb + ltt).jd
    with Stage("C", "AltAz (per-row obstime)"):
        altaz = c.transform_to(AltAz(obstime=t, location=site))
        az, alt = altaz.az.deg, altaz.alt.deg
    with Stage("C", "airmass"):
        secz = altaz.secz
    check("bjd", np.sum(bjd - 2460000.0))
    check("altaz", np.sum(az) + np.sum(alt))
    check("airmass", np.sum(secz))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("command", choices=["make", "catalog", "crossmatch", "timeseries"])
    parser.add_argument("dir")
    parser.add_argument("--rows", type=int, default=1_000_000)
    parser.add_argument("--sources", type=int, default=500)
    parser.add_argument("--exposures", type=int, default=2000)
    parser.add_argument("--per-row", action="store_true")
    args = parser.parse_args()
    if args.command == "make":
        make(args.dir, args.rows, args.sources)
        return 0
    print(f"-  {'import':<28} {IMPORT_SECONDS:9.4f}", flush=True)
    if args.command == "catalog":
        catalog(args.dir)
    elif args.command == "crossmatch":
        crossmatch(args.dir)
    else:
        timeseries(args.dir, args.exposures, args.per_row)
    return 0


if __name__ == "__main__":
    sys.exit(main())
