"""Records AstroPy 8.0.3's box least-squares periodograms, models and transit statistics for
`bls.byn` to check AstroBaryon's against, in `bls.txt`.

Run with AstroPy 8.0.3 and NumPy 2.5 under
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR"`, so NumPy's `sin` and `cos` are
glibc's. Each line is one case, its parts split by " ; ": the call, then its inputs, then
AstroPy's results, every float written as Python's shortest text for it, or `error` and
AstroPy's message.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import numpy as np
from astropy.timeseries import BoxLeastSquares

RNG = np.random.default_rng(20261220)
EDGES = np.random.default_rng(20261221)  # the edge cases' own draws, so the rest stay as they were
HUGE = np.random.default_rng(20261224)  # the same for the cases of huge and tiny values
SCALES = [1e-151, 1e-140, 1e114, 1e118, 1e120, 1e122]


def words(values):
    """The numbers `values` as text, or `none`."""
    if values is None:
        return "none"
    return " ".join(repr(float(v)) for v in np.atleast_1d(values))


def light_curve(n):
    """Times, values and errors (`None`, one for all, or one each) of a star with transits:
    the times, period, duration, first transit and depth."""
    span = float(RNG.choice([5.0, 20.0, 80.0]))
    t = np.sort(RNG.uniform(0.0, span, n)) + float(RNG.choice([0.0, 0.0, 2459000.0]))
    period = float(RNG.uniform(0.1, 0.3) * span)
    duration = float(RNG.uniform(0.03, 0.15) * period)
    t0 = float(t.min() + RNG.uniform(0.0, period))
    y = 1.0 + RNG.normal(0.0, 0.002, n)
    inside = np.abs((t - t0 + 0.5 * period) % period - 0.5 * period) < 0.5 * duration
    y[inside] -= float(RNG.uniform(0.002, 0.02))
    kind = int(RNG.integers(0, 3))
    dy = None
    if kind == 1:
        dy = float(RNG.uniform(0.001, 0.004))
    elif kind == 2:
        dy = RNG.uniform(0.001, 0.004, n)
    return t, y, dy, ["none", "one", "each"][kind], period, duration, t0


def power_case(lines):
    """One `power` call by a random method and objective."""
    n = int(RNG.choice([20, 60, 120]))
    t, y, dy, kind, period, duration, t0 = light_curve(n)
    method = str(RNG.choice(["fast", "slow"]))
    objective = str(RNG.choice(["likelihood", "snr"]))
    oversample = int(RNG.choice([1, 3, 10])) if method == "fast" else int(RNG.choice([1, 3]))
    durations = duration * np.sort(RNG.uniform(0.5, 1.5, int(RNG.integers(1, 4))))
    count = 15 if method == "slow" else 50
    periods = period * np.sort(RNG.uniform(0.5, 2.0, count))
    bls = BoxLeastSquares(t, y, dy)
    results = bls.power(periods, durations, objective=objective, method=method,
                        oversample=oversample)
    if not np.all(np.isfinite(results.power)):
        return False
    call = f"power {method} {objective} {oversample} {kind}"
    parts = [call, words(t), words(y), words(dy), words(periods), words(durations)]
    for name in ["power", "depth", "depth_err", "duration", "transit_time", "depth_snr",
                 "log_likelihood"]:
        parts.append(words(results[name]))
    lines.append(" ; ".join(parts))
    return True


def auto_case(lines):
    """One `autoperiod` grid and its `autopower` periodogram by the fast method."""
    n = int(RNG.choice([30, 100]))
    t, y, dy, kind, period, duration, t0 = light_curve(n)
    bls = BoxLeastSquares(t, y, dy)
    transits = int(RNG.choice([2, 3, 5]))
    factor = float(RNG.choice([3.0, 10.0, 30.0]))
    span = float(t.max() - t.min())
    low = None if RNG.integers(0, 2) else float(RNG.uniform(0.05, 0.1) * span)
    high = None if RNG.integers(0, 2) else float(RNG.uniform(0.2, 0.4) * span)
    grid = bls.autoperiod(duration, minimum_period=low, maximum_period=high,
                          minimum_n_transit=transits, frequency_factor=factor)
    if len(grid) > 1500:
        return False
    results = bls.autopower(duration, minimum_n_transit=transits, minimum_period=low,
                            maximum_period=high, frequency_factor=factor)
    if not np.all(np.isfinite(results.power)):
        return False
    call = f"auto {kind} {duration!r} {transits} {factor!r} {low!r} {high!r}"
    lines.append(" ; ".join([call, words(t), words(y), words(dy), words(grid),
                             words(results.power), words(results.transit_time)]))
    return True


def stats_case(lines):
    """`compute_stats`, `model` and `transit_mask` for the box that made the data."""
    n = int(RNG.choice([40, 120]))
    t, y, dy, kind, period, duration, t0 = light_curve(n)
    bls = BoxLeastSquares(t, y, dy)
    fit = np.linspace(t.min(), t.max(), 15)
    try:
        stats = bls.compute_stats(period, duration, t0)
    except ValueError:
        return False
    model = bls.model(fit, period, duration, t0)
    mask = bls.transit_mask(fit, period, duration, t0)
    call = f"stats {kind} {period!r} {duration!r} {t0!r}"
    depths = []
    for name in ["depth", "depth_odd", "depth_even", "depth_half", "depth_phased"]:
        depths.extend(stats[name])
    lines.append(" ; ".join([
        call, words(t), words(y), words(dy), words(fit), words(model),
        " ".join("1" if m else "0" for m in mask),
        words(stats["transit_times"]),
        " ".join(str(int(c)) for c in stats["per_transit_count"]),
        words(stats["per_transit_log_likelihood"]), words(depths),
        words([stats["harmonic_amplitude"], stats["harmonic_delta_log_likelihood"]]),
    ]))
    return True


def edge_case(lines, grid):
    """One `power` call by the fast method on data that test its binning: times out of order,
    and, with `grid`, times, periods and durations that are whole numbers of a cadence apart,
    so many points fall a rounding away from a period's or a bin's edge."""
    n = int(EDGES.choice([200, 500]))
    offset = float(EDGES.choice([0.0, 2459000.0]))
    if grid:
        cadence = float(EDGES.choice([0.01, 0.02, 0.125]))
        t = np.arange(n) * cadence + offset
        durations = cadence * np.array([2.0, 4.0, 6.0])
        periods = cadence * np.arange(30.0, 130.0)
        oversample = int(EDGES.choice([1, 2, 4]))
    else:
        span = float(EDGES.choice([3.0, 30.0]))
        t = EDGES.uniform(0.0, span, n) + offset
        durations = np.sort(EDGES.uniform(0.01, 0.03, 3)) * span
        periods = np.sort(EDGES.uniform(0.05, 0.5, 100)) * span
        oversample = int(EDGES.choice([1, 3, 10]))
    EDGES.shuffle(t)
    y = 1.0 + EDGES.normal(0.0, 0.002, n)
    dy = EDGES.uniform(0.001, 0.004, n)
    objective = str(EDGES.choice(["likelihood", "snr"]))
    results = BoxLeastSquares(t, y, dy).power(
        periods, durations, objective=objective, method="fast", oversample=oversample
    )
    call = f"power fast {objective} {oversample} each"
    parts = [call, words(t), words(y), words(dy), words(periods), words(durations)]
    for name in ["power", "depth", "depth_err", "duration", "transit_time", "depth_snr",
                 "log_likelihood"]:
        parts.append(words(results[name]))
    lines.append(" ; ".join(parts))


def scale_case(lines, objective, scale):
    """One `power` call by the fast method on noise of the size `scale`, whose errors are 1e-10
    for some points and 1e-4 for others, so products of its sums can overflow or underflow."""
    n = 150
    t = np.sort(HUGE.uniform(0.0, 20.0, n))
    y = HUGE.normal(0.0, 1.0, n) * scale
    dy = np.where(HUGE.uniform(0.0, 1.0, n) < 0.3, 1e-10, 1e-4)
    periods = np.sort(HUGE.uniform(1.0, 9.0, 40))
    durations = np.sort(HUGE.uniform(0.05, 0.4, 3))
    results = BoxLeastSquares(t, y, dy).power(
        periods, durations, objective=objective, method="fast", oversample=10
    )
    assert np.all(np.isfinite(results.power))
    parts = [f"power fast {objective} 10 each", words(t), words(y), words(dy), words(periods),
             words(durations)]
    for name in ["power", "depth", "depth_err", "duration", "transit_time", "depth_snr",
                 "log_likelihood"]:
        parts.append(words(results[name]))
    lines.append(" ; ".join(parts))


def main():
    lines = []
    for record, count in [(power_case, 80), (auto_case, 30), (stats_case, 50)]:
        made = 0
        while made < count:
            if record(lines):
                made += 1
    for grid in [False, True] * 6:
        edge_case(lines, grid)
    for objective in ["likelihood", "snr"]:
        for scale in SCALES:
            scale_case(lines, objective, scale)
    with open("bls.txt", "w") as file:
        file.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
