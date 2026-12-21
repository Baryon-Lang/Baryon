"""Record AstroPy 8.0.3's `aggregate_downsample` binning for `bins.byn` (roadmap 4.2.15.2).

Run with AstroPy 8.0.3 and NumPy 2: `python3 record_bins.py > bins.txt`. Each case is five lines:
the function's name and the number of bins; the times as seconds from the first time; the bins'
starts and ends in the same seconds, joined by `;`; the column; then AstroPy's binned column
(`nan` for a bin no row falls in), or `error` and the exception's type and message, the bins
recorded as AstroPy made them before it refused. The seconds are AstroPy's own `long double`
seconds rounded to `f64`. Times are whole milliseconds from the first, so that rounding loses
nothing a bin's edge compares.
"""

import warnings

import numpy as np
from astropy import units as u
from astropy.time import Time, TimeDelta
from astropy.timeseries import BinnedTimeSeries, TimeSeries, aggregate_downsample
from astropy.timeseries import downsample

MADE = []


class Recorded(BinnedTimeSeries):
    """AstroPy's `BinnedTimeSeries`, remembered when made, so that a case AstroPy refuses after
    making its bins still records them."""

    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        MADE.append(self)


downsample.BinnedTimeSeries = Recorded

SEED = 4277
FUNCTIONS = {
    "nanmean": None, "mean": np.mean, "median": np.median, "nanmedian": np.nanmedian,
    "sum": np.add, "nansum": np.nansum, "min": np.minimum, "max": np.maximum,
    "nanmin": np.nanmin, "nanmax": np.nanmax, "std": np.std, "nanstd": np.nanstd,
}


def line(values):
    """Floats joined by spaces, each as Python writes it back exactly; `-` for none."""
    return " ".join(repr(float(v)) for v in values) if len(values) else "-"


def seconds(times, base):
    """AstroPy's relative seconds, rounded to `f64`."""
    return np.asarray((times - base).to_value(format="sec", subfmt="long"), dtype=np.float64)


def case(rng):
    """One series binned one way, chosen at random."""
    count = int(rng.integers(1, 60))
    steps = np.sort(rng.integers(0, 200_000, count)) / 1000.0
    base = Time(2459000.5 + rng.uniform(0.0, 100.0), format="jd", scale="tdb")
    times = base + TimeDelta(steps, format="sec")
    column = rng.normal(size=count)
    column[rng.uniform(size=count) < 0.15] = np.nan
    series = TimeSeries(time=times, data={"flux": column})
    name = list(FUNCTIONS)[rng.integers(len(FUNCTIONS))]
    kind = rng.integers(4)
    edges = np.sort(rng.integers(-5_000, 210_000, 8)) / 1000.0
    if kind == 0:
        arguments = {"time_bin_size": rng.choice([1.0, 7.5, 20.0, 60.0]) * u.s}
    elif kind == 1:
        arguments = {"time_bin_start": base + TimeDelta(edges[0], format="sec"),
                     "n_bins": int(rng.integers(1, 9))}
    elif kind == 2:
        arguments = {"time_bin_start": base + TimeDelta(edges[:-1], format="sec"),
                     "time_bin_end": base + TimeDelta(edges[-1], format="sec")}
    else:
        starts = np.sort(rng.integers(-5_000, 200_000, 5)) / 1000.0
        sizes = rng.integers(500, 60_000, 5) / 1000.0
        arguments = {"time_bin_start": base + TimeDelta(starts, format="sec"),
                     "time_bin_size": sizes * u.s}
    MADE.clear()
    try:
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            binned = aggregate_downsample(series, aggregate_func=FUNCTIONS[name], **arguments)
    except Exception as error:  # noqa: BLE001 - every refusal is recorded
        if not MADE:
            return  # refused before any bin was made: a matter for the bins' maker
        made = MADE[-1]
        print(f"{name} {len(made)}")
        print(line(seconds(times, base)))
        starts = seconds(made.time_bin_start, base)
        print(line(starts) + ";" + line(seconds(made.time_bin_end, base)))
        print(line(column))
        print(f"error {type(error).__name__}: {error}")
        return
    starts = seconds(binned.time_bin_start, base)
    ends = seconds(binned.time_bin_end, base)
    values = np.ma.filled(np.ma.masked_invalid(np.asarray(binned["flux"])), np.nan)
    values = np.where(np.ma.getmaskarray(binned["flux"]), np.nan, values)
    print(f"{name} {len(binned)}")
    print(line(seconds(times, base)))
    print(line(starts) + ";" + line(ends))
    print(line(column))
    print(line(values))


def main():
    rng = np.random.default_rng(SEED)
    for _ in range(200):
        case(rng)


main()
