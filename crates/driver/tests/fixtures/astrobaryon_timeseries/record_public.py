"""Record AstroPy 8.0.3's `TimeSeries.fold` and `aggregate_downsample` for `public.byn` (roadmap
4.2.15.2), and write the small TESS light curve `light_curve.fits`, and `other.fits`, the same
table from a telescope AstroPy's reader refuses.

Run with AstroPy 8.0.3 and NumPy 2: `python3 -W ignore record_public.py > public.txt`. Each
case is three lines. The first names the case and its numbers: `fold` with the period, epoch
phase and wrap phase in days (`-` for none) and whether an epoch time follows; `phase` with the
period in days and the epoch and wrap phases as fractions; `bins` with the bin size in seconds,
the bin count (`-` for none), whether a start follows and the function's name; `starts` with
the function's name and whether an end follows. The second holds the times' Julian-date parts,
then any epoch, start or end, as `jd1 jd2` pairs, the binned column after `;`. The third is
AstroPy's answer: folded seconds or phases, or the bins' starts as `jd1 jd2` pairs, sizes and
values joined by `;`, or `error` and AstroPy's exception.
"""

import numpy as np
from astropy import units as u
from astropy.io import fits
from astropy.time import Time, TimeDelta
from astropy.timeseries import TimeSeries, aggregate_downsample

SEED = 4278
FUNCTIONS = {"nanmean": None, "mean": np.mean, "sum": np.add, "max": np.maximum,
             "nanmedian": np.nanmedian}


def line(values):
    """Floats joined by spaces, each as Python writes it back exactly; `-` for none."""
    return " ".join(repr(float(v)) for v in values) if len(values) else "-"


def pairs(times):
    """The Julian-date parts of each time, interleaved."""
    return line(np.ravel(np.column_stack([np.atleast_1d(times.jd1), np.atleast_1d(times.jd2)])))


def series(rng, shuffled=False):
    """Random TDB times and a column with some NaNs: the times in order, or `shuffled` and
    rounded to a thousandth of their span, so that some are equal."""
    count = int(rng.integers(2, 50))
    days = np.sort(rng.uniform(0.0, rng.choice([1.0, 27.4]), count))
    if shuffled:
        days = rng.permutation(np.round(days / days[-1], 3) * days[-1])
    times = Time(2459000.0 + rng.uniform(0.0, 900.0), days, format="jd", scale="tdb")
    column = rng.normal(size=count)
    column[rng.uniform(size=count) < 0.1] = np.nan
    return times, column


def fold_case(rng):
    times, column = series(rng)
    period = float(rng.uniform(0.05, 5.0))
    phase = float(rng.uniform(-1.0, 1.0)) * period if rng.uniform() < 0.5 else None
    wrap = float(rng.uniform(0.0, period)) if rng.uniform() < 0.5 else None
    epoch = None
    if rng.uniform() < 0.5:
        epoch = times[0] + TimeDelta(rng.uniform(-3.0, 3.0), format="jd")
    kwargs = {"period": period * u.day}
    if phase is not None:
        kwargs["epoch_phase"] = phase * u.day
    if wrap is not None:
        kwargs["wrap_phase"] = wrap * u.day
    if epoch is not None:
        kwargs["epoch_time"] = epoch
    folded = TimeSeries(time=times, data={"c": column}).fold(**kwargs)
    numbers = [period, "-" if phase is None else phase, "-" if wrap is None else wrap]
    print("fold " + " ".join(repr(n) if n != "-" else n for n in numbers) + f" {epoch is not None}")
    print(pairs(times) + (" " + pairs(epoch) if epoch is not None else ""))
    print(line(folded.time.sec))


def phase_case(rng):
    times, column = series(rng)
    period = float(rng.uniform(0.05, 5.0))
    phase = float(rng.uniform(-1.0, 1.0))
    wrap = float(rng.uniform(0.0, 1.0))
    folded = TimeSeries(time=times, data={"c": column}).fold(
        period=period * u.day, epoch_phase=phase, wrap_phase=wrap, normalize_phase=True)
    print(f"phase {period!r} {phase!r} {wrap!r}")
    print(pairs(times))
    print(line(np.asarray(folded.time)))


def answer(binned):
    """A binning's starts, sizes and values."""
    values = np.where(np.ma.getmaskarray(binned["c"]), np.nan, np.ma.filled(binned["c"], np.nan))
    sizes = binned.time_bin_size.to_value(u.s)
    return pairs(binned.time_bin_start) + ";" + line(sizes) + ";" + line(values)


def binned_or_error(times, column, kwargs):
    """AstroPy's answer to one binning, or `error` and its exception."""
    try:
        return answer(aggregate_downsample(TimeSeries(time=times, data={"c": column}), **kwargs))
    except IndexError as error:
        return f"error IndexError: {error}"


def bins_case(rng, shuffled=False):
    times, column = series(rng, shuffled)
    name = list(FUNCTIONS)[rng.integers(len(FUNCTIONS))]
    size = float(rng.choice([600.0, 3600.0, 21600.0, rng.uniform(100.0, 90000.0)]))
    count = int(rng.integers(1, 12)) if rng.uniform() < 0.4 else None
    start = None
    if rng.uniform() < 0.5:
        start = times[0] - TimeDelta(rng.uniform(0.0, 0.2), format="jd")
    kwargs = {"time_bin_size": size * u.s, "aggregate_func": FUNCTIONS[name]}
    if count is not None:
        kwargs["n_bins"] = count
    if start is not None:
        kwargs["time_bin_start"] = start
    result = binned_or_error(times, column, kwargs)
    print(f"bins {size!r} {'-' if count is None else count} {start is not None} {name}")
    print(pairs(times) + (" " + pairs(start) if start is not None else "") + ";" + line(column))
    print(result)


def starts_case(rng, shuffled=False):
    times, column = series(rng, shuffled)
    name = list(FUNCTIONS)[rng.integers(len(FUNCTIONS))]
    first, last = times.min(), times.max()
    offsets = np.sort(rng.uniform(-0.1, 1.0, int(rng.integers(1, 8)))) * (last - first).jd
    starts = first + TimeDelta(offsets, format="jd")
    end = None
    if rng.uniform() < 0.5:
        end = last + TimeDelta(rng.uniform(-0.1, 0.3), format="jd")
    kwargs = {"time_bin_start": starts, "aggregate_func": FUNCTIONS[name]}
    if end is not None:
        kwargs["time_bin_end"] = end
    result = binned_or_error(times, column, kwargs)
    print(f"starts {name} {end is not None}")
    extra = " " + pairs(end) if end is not None else ""
    print(pairs(times) + " " + pairs(starts) + extra + f" {len(offsets)}" + ";" + line(column))
    print(result)


def light_curve():
    """A TESS light curve of four rows, one with no time, as AstroPy's reader takes it."""
    primary = fits.PrimaryHDU()
    primary.header["TELESCOP"] = "TESS"
    columns = [
        fits.Column("TIME", "D", array=np.array([1.5, 1.51, np.nan, 1.53])),
        fits.Column("PDCSAP_FLUX", "E", array=np.array([1.0, 2.0, 3.0, 4.0])),
    ]
    table = fits.BinTableHDU.from_columns(columns, name="LIGHTCURVE")
    table.header["EXTVER"] = 1
    table.header["TELESCOP"] = "TESS"
    table.header["TIMESYS"] = "TDB"
    table.header["BJDREFI"] = 2457000
    table.header["BJDREFF"] = 0.0
    fits.HDUList([primary, table]).writeto("light_curve.fits", overwrite=True, checksum=False)
    other = fits.PrimaryHDU()
    other.header["TELESCOP"] = "HST"
    fits.HDUList([other, table]).writeto("other.fits", overwrite=True, checksum=False)


def main():
    rng = np.random.default_rng(SEED)
    for _ in range(40):
        fold_case(rng)
    for _ in range(20):
        phase_case(rng)
    for _ in range(40):
        bins_case(rng)
    for _ in range(30):
        starts_case(rng)
    for _ in range(40):
        bins_case(rng, shuffled=True)
    for _ in range(30):
        starts_case(rng, shuffled=True)
    light_curve()


main()
