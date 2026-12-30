# Bayesian blocks and fitted histograms: `astrobaryon.stats`

`astrobaryon.stats` partitions data into Bayesian blocks and fits histogram bins to data, with
AstroPy's names (roadmap 4.2.9.2). A *Bayesian block* is a stretch of time over which the
data are best described as constant: a constant rate of events, or a constant measured value.
`bayesian_blocks` finds the edges of the blocks by Scargle's dynamic programming (Scargle et
al. 2013, ApJ 764, 167), so a flare in photon arrival times or a step in a light curve shows
up as an edge without choosing a bin size. `histogram` bins data by those blocks, or by
Knuth's, Scott's or Freedman and Diaconis's rule for equal bins.

Every edge, count and width is AstroPy 8.0.3's to the bit.

```python
from astrobaryon.stats import bayesian_blocks, histogram, knuth_bin_width


def main() -> Raises[None, ValueError]:
    # Photon arrival times, seconds: a quiet start, a flare, then quiet again.
    arrivals = Array([0.4, 1.9, 3.1, 4.6, 5.0, 5.1, 5.15, 5.2, 5.3, 5.35, 5.4, 7.2, 8.8, 9.9])
    print(bayesian_blocks(arrivals, p0=0.05))

    # A brightness measured with errors, with a step in the middle.
    days = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0])
    flux = Array([10.1, 9.8, 10.2, 9.9, 14.8, 15.2, 15.1, 14.9])
    print(bayesian_blocks(days, flux, 0.3, fitness="measures"))

    counts, edges = histogram(arrivals, "blocks")
    print(counts, edges)
    print(knuth_bin_width(arrivals))
```

This prints:

```text
[0.4   5.05  5.375 9.9  ]
[1.  4.5 8. ]
[5 5 4] [0.4   5.05  5.375 9.9  ]
0.5588235294117647
```

## What it holds

| Name | Gives |
| --- | --- |
| `bayesian_blocks(t, x=None, sigma=None, fitness="events", p0=0.05, gamma=None, ncp_prior=None, dt=None)` | The edges of the optimal blocks of the times `t`, rising, from the first time to the last |
| `Events(p0=0.05, gamma=None, ncp_prior=None)` | The fitness for event times, where `x`, when given, counts the events at each time; `.fit(t, x, sigma)` gives the edges |
| `RegularEvents(dt, p0=0.05, gamma=None, ncp_prior=None)` | The fitness for events on ticks `dt` apart, `x` 1 at a tick with an event and 0 without |
| `PointMeasures(p0=0.05, gamma=None, ncp_prior=None)` | The fitness for values `x` measured at times `t` with errors `sigma` |
| `histogram(a, bins=10, range=None)` | The counts and edges of `a` in `bins` bins: a number of equal bins, an array of edges, or a rule, `"blocks"`, `"knuth"`, `"scott"` or `"freedman"`; NaNs in `a` or among the edges count as NumPy counts them |
| `calculate_bin_edges(a, bins, range=None)` | The edges a rule fits to `a` |
| `scott_bin_width(data)`, `freedman_bin_width(data)`, `knuth_bin_width(data)` | The rule's bin width; with `True` as a second argument, the width and the edges |

- **The prior on the number of blocks** is set one of three ways, as in AstroPy: `p0`, the
  false-alarm probability a new edge must beat (`4 - log(73.53 p0 n^-0.478)`); `gamma`, the
  prior odds of each extra block (`-log(gamma)`); or `ncp_prior` itself. `ncp_prior` wins
  over `gamma`, and `gamma` over `p0`. `.compute_ncp_prior(N)` of `Events`, `RegularEvents` or
  `PointMeasures` gives the prior `gamma` or `p0` stands for with `N` points.
- **Times are sorted for you**: `t` may come in any order, and `x` stands with it. `sigma` is not
  reordered, as in AstroPy 8.0.3, so give unsorted times with one error for all, or sort `t`,
  `x` and `sigma` together first.
  Repeated times are counted as several events when there is no `x`; with an `x`, they are an
  error, as in AstroPy.
- **Knuth's rule** maximises the posterior of a piecewise-constant density over the number of
  equal bins, searched by Nelder-Mead from the Freedman and Diaconis number, as AstroPy's
  `knuth_bin_width` searches with SciPy's `fmin`.
- **`histogram` with a rule and a `range`** fits the bins to the elements inside the range,
  then moves the first and last edge to its ends, and counts every element, as AstroPy does.

## Cost

`bayesian_blocks` takes about n² / 2 additions for n distinct times, as AstroPy's does: each
new time sums every block that could end there afresh, in AstroPy's order, so the edges are
AstroPy's bits. Ten thousand times take about 5 × 10⁷ additions. `knuth_bin_width` counts the
data into bins at each step of its search, each count a binary search of the sorted data.

Once the bins are known, `histogram` places each element by itself, on every core for 65,536
elements or more, and sorts nothing. A million values with `"scott"` take 6 ms on one core and 3 on
four, where AstroPy takes 8; with `"freedman"`, which also finds the quartiles, 13 and 11 ms, where
AstroPy takes 24.

## For AstroPy users

| AstroPy | AstroBaryon |
| --- | --- |
| `bayesian_blocks(t, x, sigma, fitness="measures", p0=0.01)` | The same |
| `bayesian_blocks(t, fitness="regular_events", dt=0.1)` | The same |
| `bayesian_blocks(t, fitness=Events(gamma=0.5))` | The same: `fitness=` is a keyword with an object |
| A `FitnessFunc` subclass of your own | Not built: the three fitness functions only |
| `sigma` as a number | The same in `bayesian_blocks`; the `fit` methods take an array (one value stands for all) |
| `x` or `sigma` of another length than `t` | `ValueError("x does not match shape of t")`, where AstroPy's NumPy raises its own message |
| No times, or a NaN time | `ValueError`; AstroPy raises `IndexError` for no times and returns meaningless edges for NaN |
| `fitness="regular_events"` without `dt` | `ValueError`; AstroPy raises `TypeError` |
| `dt` with another fitness | Ignored; AstroPy raises `TypeError` |
| `histogram(a, weights=w)`, `density=True` | Not built |
| `knuth_bin_width(data, quiet=False)` | Not built: the search prints nothing |
| `N/M > 1` warning of regular events, once at each step | Once a call, with the same text |
| Counts as an integer array `x` | `x` is an `Array[f64, 1]` of whole numbers |
| Data whose range overflows, `[1e308, -1e308]`, with a rule | `ValueError` when the rule's edges fall, as NumPy raises |
| A rule's width that needs 2**52 bins or more | `ValueError` with AstroPy's too-small message; NumPy would try to allocate them |
| One equal bin across a range wider than the largest `f64` | `ValueError("Too many bins for data range. ...")`, NumPy's message for more bins; NumPy fails with an `IndexError` |
| `histogram` with more than 2**60 bins | `ValueError`, where AstroPy raises `IndexError` or `MemoryError` |
| `histogram` of data with a NaN and `"knuth"` | NaN edges, as AstroPy, but no element counted: NaN is never counted, where NumPy's search puts every NaN in the last bin |

### Side by side with AstroPy

```python
# AstroPy
import numpy as np
from astropy.stats import bayesian_blocks, histogram

edges = bayesian_blocks(arrivals, p0=0.05)
counts, edges = histogram(arrivals, bins="blocks")
```

```python
# AstroBaryon
from astrobaryon.stats import bayesian_blocks, histogram

edges = bayesian_blocks(arrivals, p0=0.05)
counts, edges = histogram(arrivals, "blocks")
```

## Validation

[`record.py`](../../crates/driver/tests/fixtures/blocks/record.py) in `tests/fixtures/blocks/`
records AstroPy 8.0.3's answers for 200 random `bayesian_blocks` calls (events with and without
counts and repeated times, regular events, point measures with no, one or many errors, under each
way of setting the prior), 150 histograms (each rule and equal bins, with and without a range) and
60 bin widths. `blocks.byn` checks every edge, count and width to the bit, and every error message
word for word; `errors.byn` checks the error messages of bad calls. The recorder runs NumPy on
Baryon's [correctly rounded functions](array-functions.md#correct-rounding).
