# Box least-squares periodograms: `astrobaryon.timeseries`

`astrobaryon.timeseries` searches light curves for periodic transits with AstroPy's
`BoxLeastSquares` class (roadmap 4.2.9.2). A *transit* is the short, flat-bottomed dip in a
star's brightness while a planet passes in front of it. The box least-squares (BLS)
periodogram (Kovacs, Zucker and Mazeh 2002) fits, at each trial period, a box: one level out
of transit and a lower one for a stretch of each period. For each period it keeps the best
duration and phase, judged by the log likelihood of the box over a constant or by the
signal-to-noise ratio of its depth.

Every result is AstroPy 8.0.3's to the bit, but the sinusoid `compute_stats` compares against
the box; [Validation](#validation) gives its bound.

```python
from linalg import LinAlgError
from math import sin

from astrobaryon.timeseries import BoxLeastSquares


def main() -> Raises[None, ValueError | LinAlgError]:
    # A star's brightness every 0.1 days, dimmed by 1% for 0.25 days every 3.2 days.
    t = Array.zeros(200)
    flux = Array.zeros(200)
    for j in range(200):
        t[j] = 0.1 * f64(j) + 0.03 * sin(f64(j * j))
        flux[j] = 1.0 + 0.001 * sin(7.0 * f64(j))
        if t[j] % 3.2 < 0.25:
            flux[j] -= 0.01
    bls = BoxLeastSquares(t, flux, 0.002)
    results = bls.autopower(0.2)
    best = results.power.argmax()
    period = results.period[best]
    t0 = results.transit_time[best]
    print(f"{len(results.period)} periods; best {period:.4f} days, transit at {t0:.2f}")
    print(f"depth {results.depth[best]:.5f} +/- {results.depth_err[best]:.5f}")
    stats = bls.compute_stats(period, 0.2, t0)
    print(stats.per_transit_count)
    print(f"odd {stats.depth_odd[0]:.5f}, even {stats.depth_even[0]:.5f}")
```

This prints:

```text
4738 periods; best 3.1892 days, transit at 0.16
depth 0.00982 +/- 0.00052
[2 2 2 2 2 3 3]
odd 0.00973, even 0.00990
```

## What it holds

| Name | Gives |
| --- | --- |
| `BoxLeastSquares(t, y, dy=None)` | The periodogram of values `y` at times `t`, with errors `dy`: an array, one number for all, or None for equal weights |
| `.autoperiod(duration, minimum_period=None, maximum_period=None, minimum_n_transit=3, frequency_factor=1.0)` | Periods evenly spaced in frequency, finely enough that a transit of the shortest duration cannot slip between two over the baseline, longest first |
| `.power(period, duration, objective=None, method=None, oversample=10)` | A `BoxLeastSquaresResults`: for each period, the best box's objective (`power`), `depth`, `depth_err`, `duration`, `transit_time`, `depth_snr` and `log_likelihood` |
| `.autopower(duration, objective=None, method=None, oversample=10, minimum_n_transit=3, minimum_period=None, maximum_period=None, frequency_factor=1.0)` | `power` on the `autoperiod` grid |
| `.model(t_model, period, duration, transit_time)` | The best-fit box at the times `t_model` |
| `.transit_mask(t, period, duration, transit_time)` | Whether each time falls in transit |
| `.compute_stats(period, duration, transit_time)` | A `BoxLeastSquaresStats`: the depth, the depths of odd and even transits, at half the period and half a period away, each transit's time, count and log likelihood, and the best sinusoid at the period |

The fields of a `BoxLeastSquaresStats`, each depth a pair of the depth and its uncertainty:

| Field | Holds |
| --- | --- |
| `depth` | The depth of the transits |
| `depth_odd`, `depth_even` | The depth of the odd or the even transits alone |
| `depth_half` | The depth of a transit at half the period |
| `depth_phased` | The depth half a period away from the transits |
| `transit_times` | The middle of each transit, from the first to the last |
| `per_transit_count` | The observations in each transit |
| `per_transit_log_likelihood` | Each transit's log likelihood over a constant |
| `harmonic_amplitude` | The amplitude of the best sinusoid at the period |
| `harmonic_delta_log_likelihood` | Its log likelihood less the box's |

- **`duration`** is one number or an array; `power` tries each.
- **`objective`** is `"likelihood"` (the default), the log likelihood of the box over a
  constant, or `"snr"`, the depth over its uncertainty.
- **`method`** is `"fast"` (the default), which bins the folded light curve into bins
  `1 / oversample` of the shortest duration, as AstroPy's C does, or `"slow"`, which tries
  phases `duration / oversample` apart and sums each side afresh.
- **The values have their median taken off** before the search, as in AstroPy, so `depth` is
  the drop below the out-of-transit level.
- **Checking a candidate.** Odd and even transits of very different depth, or a dip at half
  the period or half a period away, suggest an eclipsing binary rather than a planet; a
  sinusoid that fits nearly as well as the box suggests a variable star.

## Cost

`"fast"` takes n additions to bin each period, then about `period / bin` steps for each
duration, where a bin is `1 / oversample` of the shortest duration: 5000 periods of a year's
light curve searched for transits of a few hours take seconds. `"slow"` takes n operations
for each phase of each duration of each period.

`"fast"` is faster than AstroPy's C with the same answers to the bit. AstroPy bins one period at a
time, and each point waits for the sum of the point before it in its bin. AstroBaryon bins eight
periods at a time, which fills that wait, and works out the bins of 128 points at once with the
processor's vector instructions. It takes 128 bytes on each core for each bin of the longest of
those eight periods, where AstroPy takes 16 for each bin of the longest period of the search. On one
star's light curve from TESS (16,556 points every 2 minutes, 33,301 periods from 0.5 to 13 days, 7
durations), one core of a 2.1 GHz Xeon, release build, best of four:

| Objective | AstroBaryon | AstroPy 8.0.3 |
| --- | --- | --- |
| `"likelihood"` | 1.82 s | 3.16 s |
| `"snr"` | 1.93 s | 3.63 s |

The signal to noise takes five divisions and a square root for each box, the likelihood two.
AstroBaryon first holds the boxes, 64 at a time, against the best one so far with products alone,
and works the objective out only where a box may beat it, so the two cost nearly the same.

Groups of eight periods run on every core, each core with bins of its own, and give the same bits on
any number of cores: 16,556 points at 8,000 periods and 3 durations take 0.44 s on one core of that
machine and 0.12 s on four. A search inside a `prange` loop over many stars stays on the core that
its star has.

What is left is mostly the additions, one for each point at each period, in the order that keeps
AstroPy's bits, and the division that finds each point's bin. Wider vector instructions than every
x86-64 processor has would speed up the divisions alone.

## For AstroPy users

| AstroPy | AstroBaryon |
| --- | --- |
| `BoxLeastSquares(t, y, dy).autopower(0.2)` | The same |
| `results.power`, `results["power"]` | `results.power`: a struct, read by attribute |
| `stats["depth_odd"]` | `stats.depth_odd`, a pair of the depth and its uncertainty |
| Times as `Time` or `TimeDelta`, values as a `Quantity` | Not built: plain numbers |
| `model`, `transit_mask` and `compute_stats` with arrays for `period` and `duration` | One number each; AstroPy uses the first element |
| `t`, `y` and `dy` broadcast together | `y` and `dy` have one value per time, or one for all; another length raises `ValueError` with AstroBaryon's message |
| A period with no box that has points both in and out of transit | `power` minus infinity and NaN for the rest; AstroPy's `"fast"` leaves those entries unset and `"slow"` raises `TypeError` |
| `oversample` as a float | An `int` |
| Errors `dy` above some 1e7, whose weights `dy**-2` sum to less than 2.2e-16 | `power` minus infinity, as in AstroPy, which takes a box of so little weight for an empty one; give `y` and `dy` in a larger unit |
| `power` with a NaN or infinite time | `ValueError` with AstroBaryon's message; AstroPy's `"fast"` crashes Python and `"slow"` raises `TypeError` |
| Times more than 2**52 periods apart | Folded into one period and searched; AstroPy's C may leave entries unset |
| `compute_stats` with a transit number past the largest `int` | `ValueError` with AstroBaryon's message |
| `compute_stats` of times that span more transits than an array holds, 2**60 | `ValueError`, as in AstroPy, with AstroBaryon's message |
| `power` with an infinite period, or one of 2**49 bins | `ValueError`; AstroPy raises `MemoryError` |

## Validation

[`record.py`](../../crates/driver/tests/fixtures/bls/record.py) in `tests/fixtures/bls/` records
AstroPy 8.0.3's answers for 80 `power` calls on light curves with transits (both methods and
objectives, one to three durations, `oversample` 1, 3 and 10, errors none, one or many, times offset
up to 2459000), 12 more `"fast"` calls whose times are out of order, half of them on a grid of whole
cadences so that points fall on the edges of bins, 30 `autoperiod` grids with their `autopower`
periodograms, and 50 sets of `model`, `transit_mask` and `compute_stats`. `bls.byn` checks every
result to the bit, but the sinusoid in `compute_stats`, which AstroPy solves with BLAS and LAPACK,
whose order of addition depends on the machine: its amplitude within 1e-14 of the largest value and
its log likelihood within 1e-12 of its size (5e-16 and 2e-13 seen), bounds the chief designer
approved on 2026-12-21. `errors.byn` checks the message of each error AstroPy raises. The recorder
runs NumPy on Baryon's [correctly rounded functions](array-functions.md#correct-rounding).
