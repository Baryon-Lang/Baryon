"""Record the time series steps of AstroPy 8.0.3 for `steps.byn` (roadmap 4.2.15.2).

Run with AstroPy 8.0.3 and NumPy 2: `python3 record.py > steps.txt`. Each fold case is five
lines: the times' scale and the epoch's scale with the epoch's two Julian-date parts; the
times' first parts; their second parts; the period, epoch phase and wrap phase in seconds; then
AstroPy's seconds from the epoch and its folded seconds, the two lists joined by `;`. Each light
curve case is four lines: `curve` with BJDREFI and BJDREFF; the TIME column, `nan` for a
missing time; then the first and the second parts of AstroPy's Julian dates of the timed rows.
Fold cases run the expression of `TimeSeries.fold` on AstroPy's own `Time` objects, and are
checked against `fold` itself; light curves run the expression of AstroPy's Kepler and TESS
reader, `Time(BJDREFI, BJDREFF, format="jd", scale="tdb") + TimeDelta(TIME, format="jd")`.
"""

import numpy as np
from astropy import units as u
from astropy.time import Time, TimeDelta
from astropy.timeseries import TimeSeries

SEED = 4276
SCALES = ["tdb", "tt", "tai", "utc", "tcb", "tcg"]


def line(values):
    """Floats joined by spaces, each as Python writes it back exactly."""
    return " ".join(repr(float(v)) for v in values)


def fold_case(rng):
    """One fold case: random times in one scale, an epoch in another, a period and phases."""
    scale = SCALES[rng.integers(len(SCALES))]
    epoch_scale = SCALES[rng.integers(len(SCALES))]
    start = 2455000.0 + rng.uniform(0.0, 6000.0)
    count = int(rng.integers(1, 40))
    days = np.sort(rng.uniform(0.0, rng.choice([0.1, 1.0, 27.4, 400.0]), count))
    times = Time(start, days, format="jd", scale=scale)
    epoch = Time(start + rng.uniform(-30.0, 30.0), format="jd", scale=epoch_scale)
    period_days = rng.choice([rng.uniform(0.01, 1.0), rng.uniform(1.0, 30.0)])
    period = period_days * u.day
    period_sec = period.to_value(u.s)
    epoch_phase = rng.choice([0.0, rng.uniform(-1.0, 1.0) * period_sec])
    wrap = rng.choice([period_sec / 2, rng.uniform(0.0, 1.0) * period_sec])
    after = (times - epoch).sec
    folded = (after + epoch_phase + (period_sec - wrap)) % period_sec - (period_sec - wrap)
    series = TimeSeries(time=times, data={"flux": np.ones(count)})
    check = series.fold(
        period=period, epoch_time=epoch, epoch_phase=epoch_phase * u.s, wrap_phase=wrap * u.s,
    )
    assert np.allclose(check.time.sec, folded, rtol=0.0, atol=1e-6)
    print(f"{scale} {epoch_scale} {line([epoch.jd1, epoch.jd2])}")
    print(line(times.jd1))
    print(line(times.jd2))
    print(line([period_sec, epoch_phase, wrap]))
    print(line(after) + ";" + line(folded))


def curve_case(rng):
    """One light curve: TESS or Kepler reference dates and a TIME column with some NaNs."""
    whole, fraction = rng.choice([(2457000.0, 0.0), (2454833.0, 0.0)])
    if rng.uniform() < 0.3:
        fraction = float(rng.uniform(0.0, 1.0))
    count = int(rng.integers(1, 50))
    times = rng.uniform(100.0, 3000.0) + np.cumsum(rng.uniform(0.0, 0.01, count))
    times[rng.uniform(0.0, 1.0, count) < 0.15] = np.nan
    kept = times[~np.isnan(times)]
    reference = Time(whole, fraction, scale="tdb", format="jd")
    dates = reference + TimeDelta(kept, format="jd")
    print(f"curve {line([whole, fraction])}")
    print(line(times))
    print(line(dates.jd1) if len(kept) else "-")
    print(line(dates.jd2) if len(kept) else "-")


def main():
    rng = np.random.default_rng(SEED)
    for _ in range(120):
        fold_case(rng)
    for _ in range(40):
        curve_case(rng)


main()
