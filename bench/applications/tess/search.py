"""The TESS period search in AstroPy 8, step for step what `main.byn` does in Baryon, written
as AstroPy's documentation writes these calls: one call per star, no Python loop over points.

Usage: `python3 search.py <directory of *_lc.fits files> <catalog.fits> [--processes 4]`

With `--processes N`, the stars are shared out among N processes with `multiprocessing.Pool`,
as an astronomer with thousands of independent stars would do it.
"""

import argparse
import functools
import multiprocessing
import pathlib
import time

import numpy as np
from astropy.io import fits
from astropy.stats import sigma_clip
from astropy.table import Table
from astropy.timeseries import BoxLeastSquares, LombScargle
from scipy.ndimage import median_filter

BAD_QUALITY = 0b0101001010111111  # the flags the TESS archive advises dropping
DAY = 721  # points in the running median: one day of 2-minute points, made odd
DURATIONS = np.array([0.04, 0.06, 0.08, 0.12, 0.16, 0.2, 0.3])
COLUMNS = [
    "tic", "points", "wave_period", "wave_power", "wave_fap", "period", "duration",
    "transit_time", "depth", "depth_snr", "depth_odd", "depth_even", "transits",
]


def read(path):
    """The four columns the search uses of the light curve at `path`."""
    with fits.open(path) as hdus:
        lc = hdus[1].data
        return (lc["TIME"].astype(float), lc["PDCSAP_FLUX"].astype(float),
                lc["PDCSAP_FLUX_ERR"].astype(float), lc["QUALITY"].astype(int))


def cleaned(t, flux, error, quality):
    """The good points' times, fluxes and errors over the median flux; the flux flattened, NaN
    where clipped; and which points were not clipped."""
    good = np.isfinite(t) & np.isfinite(flux) & ((quality & BAD_QUALITY) == 0)
    t = t[good]
    level = np.median(flux[good])
    flux = flux[good] / level
    error = error[good] / level
    flat = sigma_clip(flux / median_filter(flux, DAY), sigma_lower=np.inf, sigma_upper=5.0,
                      masked=False, axis=0)
    return t, flux, error, flat, np.isfinite(flat)


def search(path, period_step, objective):
    """The catalog row of the light curve at `path`, with trial transit periods `period_step`
    times AstroPy's step apart and ranked by `objective`, and the seconds of its four steps."""
    start = time.perf_counter()
    columns = read(path)
    loaded = time.perf_counter()

    t, flux, error, flat, kept = cleaned(*columns)
    clean = time.perf_counter()

    ls = LombScargle(t, flux, error)
    band = {"minimum_frequency": 1.0 / 15.0, "maximum_frequency": 24.0}
    frequency, power = ls.autopower(**band)
    peak = power.argmax()
    fap = ls.false_alarm_probability(power[peak], **band)
    wave = time.perf_counter()

    bls = BoxLeastSquares(t[kept], flat[kept], error[kept])
    found = bls.autopower(DURATIONS, minimum_period=0.5, maximum_period=13.0,
                          frequency_factor=period_step, objective=objective)
    best = found.power.argmax()
    stats = bls.compute_stats(found.period[best], found.duration[best], found.transit_time[best])
    box = time.perf_counter()

    row = (tic_of(path), int(kept.sum()), 1.0 / frequency[peak], power[peak], float(fap),
           found.period[best], found.duration[best], found.transit_time[best],
           found.depth[best], found.depth_snr[best], stats["depth_odd"][0],
           stats["depth_even"][0], int((stats["per_transit_count"] > 0).sum()))
    return row, (loaded - start, clean - loaded, wave - clean, box - wave)


def tic_of(path):
    """The star's number, from a name `tess<start>-s<sector>-<TIC number>-<run>-s_lc.fits`."""
    return int(path.name.split("-")[2])


def attempt(path, period_step, objective):
    """`search`, or an empty row for a star that cannot be searched."""
    try:
        return search(path, period_step, objective)
    except (OSError, ValueError, np.linalg.LinAlgError):
        return (tic_of(path), 0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0), None


def main():
    """Searches every star, writes the catalog and prints where the time went."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("directory", type=pathlib.Path)
    parser.add_argument("catalog")
    parser.add_argument("--processes", type=int, default=1)
    parser.add_argument("--period-step", type=float, default=1.0)
    parser.add_argument("--objective", default="likelihood", choices=["likelihood", "snr"])
    args = parser.parse_args()
    paths = sorted(args.directory.glob("*_lc.fits"))
    one = functools.partial(attempt, period_step=args.period_step, objective=args.objective)
    start = time.perf_counter()
    if args.processes == 1:
        results = [one(path) for path in paths]
    else:
        with multiprocessing.Pool(args.processes) as pool:
            results = list(pool.imap(one, paths))
    Table(rows=[row for row, _ in results], names=COLUMNS).write(args.catalog, overwrite=True)
    print(f"total {time.perf_counter() - start:.3f}")
    spent = [seconds for _, seconds in results if seconds is not None]
    for name, seconds in zip(["read", "clean", "wave", "box"], np.sum(spent, axis=0)):
        print(f"{name} {seconds:.3f}")
    print(f"stars {len(results)}")
    print(f"failed {len(results) - len(spent)}")


if __name__ == "__main__":
    main()
