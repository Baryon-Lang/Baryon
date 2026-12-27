# Comparing models, success rates, exposure and clustering: `astrobaryon.stats`

The last of AstroPy's `astropy.stats` (roadmap 4.2.9.6), with AstroPy's names:

- **information criteria**, which choose between models fitted to the same data by weighing how
  well each fits against how many parameters it has;
- **counts and signal**: the signal-to-noise ratio of a star on a CCD, and the fraction of trials
  that succeed in bins, such as a survey's detection efficiency against magnitude;
- **`SigmaClippedStats`**, which clips data once and gives any statistic of what is left;
- **the biweight covariance and correlation**, which outliers hardly move;
- **uneven exposure**: how long each phase of a cycle was watched, for folded photons;
- **`RipleysKEstimator`**, which measures whether points on the sky cluster.

Results are AstroPy 8.0.3's to the bit, but for the exceptions under
[What differs from AstroPy](#what-differs-from-astropy).

```python
from astrobaryon.stats import (
    RipleysKEstimator,
    SigmaClippedStats,
    bayesian_info_criterion_lsq,
    binned_binom_proportion,
    biweight_midcorrelation,
    cdf_from_intervals,
    fold_intervals,
    kuiper,
    signal_to_noise_oir_ccd,
)


def main() -> Raises[None, ValueError]:
    # A line or a parabola through 30 points? The squared residuals left are 4.1 and 3.9.
    print(bayesian_info_criterion_lsq(4.1, 2, 30) < bayesian_info_criterion_lsq(3.9, 3, 30))

    # A star of 25 electrons a second, five minutes, 40 pixels.
    print(signal_to_noise_oir_ccd(300.0, 25.0, 2.0, 0.01, 5.0, 40.0))

    # Which of eight planted stars did the survey find?
    magnitudes = Array([20.1, 20.6, 21.2, 21.4, 21.9, 22.3, 22.5, 22.8])
    found = Array([True, True, True, True, False, True, False, False])
    centres, half_widths, fractions, errors = binned_binom_proportion(magnitudes, found, 3)
    print(centres, half_widths, fractions, errors[0, 0])

    # A sky level with a star in it.
    sky = SigmaClippedStats(Array([10.0, 11.0, 9.5, 10.5, 10.2, 9.8, 900.0]), sigma=2.0)
    print(sky.median(), sky.std(), sky.mode())

    # One wild point does not spoil the correlation.
    x = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    print(biweight_midcorrelation(x, Array([1.1, 1.9, 3.2, 3.9, 5.1, -40.0])))

    # Photon phases against the time each phase was watched, in cycles.
    breaks, totals = fold_intervals([(0.25, 1.5, 1.0), (3.0, 3.5, 2.0)])
    print(breaks, totals)
    print(kuiper(Array([0.1, 0.2, 0.3, 0.45, 0.7]), cdf_from_intervals(breaks, totals)))

    # Do the stars cluster? K above πr² says yes.
    field = RipleysKEstimator(area=4.0, x_max=2.0, y_max=2.0, x_min=0.0, y_min=0.0)
    stars = Array([[0.4, 0.5], [0.5, 0.6], [1.4, 1.5], [1.5, 1.4], [0.6, 1.7]])
    radii = Array([0.2, 0.5, 1.0])
    print(field(stars, radii, mode="ripley"), field.poisson(radii))
```

This prints:

```text
True
41.52592211179452
[20.55 21.45 22.35] [0.45 0.45 0.45] [1.         0.66666667 0.33333333] 0.3333337997470496
10.1 0.48534065928536774 9.966666666666665
0.6376213368836325
[0.   0.25 0.5  1.  ] [3. 4. 1.]
(0.3111111111111111, 0.9817101051668953)
[0.8        0.8        2.52173296] [0.12566371 0.78539816 3.14159265]
```

## What it holds

| Name | Gives |
| --- | --- |
| `akaike_info_criterion(log_likelihood, n_params, n_samples)` | The Akaike information criterion, with the small-sample correction below 40 samples a parameter; the smallest is the best model |
| `akaike_info_criterion_lsq(ssr, n_params, n_samples)` | The same from a least-squares fit's sum of squared residuals |
| `bayesian_info_criterion(log_likelihood, n_params, n_samples)`, `bayesian_info_criterion_lsq(ssr, n_params, n_samples)` | The Bayesian information criterion, which punishes parameters harder; a difference above 10 is very strong evidence |
| `signal_to_noise_oir_ccd(t, source_eps, sky_eps, dark_eps, rd, npix, gain=1.0)` | The signal-to-noise ratio after `t` seconds, a number or an array of them |
| `binned_binom_proportion(x, success, bins=10, range=None, confidence_level=0.68269, interval="wilson")` | For each bin that holds a trial: its centre, half its width, the fraction of successes, and the distances down (row 0) and up (row 1) to the ends of the [binomial interval](astrobaryon-stats-tests.md#what-it-holds). `bins` is a number or an array of edges |
| `SigmaClippedStats(data, *, mask=None, mask_value=None, sigma=3.0, ...)` | The values left after clipping, `data`, and the methods `min`, `max`, `sum`, `mean`, `median`, `mode(median_factor=3.0, mean_factor=2.0)`, `std(ddof=0)`, `var(ddof=0)`, `biweight_location(c=6.0, M=None)`, `biweight_scale(c=6.0, M=None)` and `mad_std` |
| `biweight_midcovariance(data, c=9.0, M=None, modify_sample_size=False)` | The covariance matrix of the variables in the rows of `data`, weighing measurements down with their distance from `M`: the medians, one number, or an array with one for each row |
| `biweight_midcorrelation(x, y, c=9.0, M=None, modify_sample_size=False)` | The correlation coefficient of paired measurements, −1 to 1 |
| `fold_intervals(intervals)` | From a list of (start, end, weight) in cycles, the phases where the exposure changes and the exposure between them |
| `cdf_from_intervals(breaks, totals)` | The distribution of events that arrive evenly over that exposure. Call it on a number or an array, or give it to [`kuiper`](astrobaryon-stats-tests.md) |
| `histogram_intervals(n, breaks, totals)` | The mean exposure of each of `n` phase bins: divide a folded light curve by it |
| `interval_overlap_length(i1, i2)` | The length two (start, end) intervals share |
| `RipleysKEstimator(area, x_max=None, y_max=None, x_min=None, y_min=None)` | Ripley's K of points in a rectangle: `estimator(data, radii, mode="none")`, also as `evaluate`; `Lfunction`, `Hfunction` and `poisson(radii)` |

- **Ripley's modes** correct for neighbours unseen beyond the edges: `"translation"`, `"ohser"`,
  `"var-width"` and `"ripley"` need all four edges, `"none"` needs none and is too low near them.
  The data are an array of two columns, x and y.
- **Cost**: Ripley's K looks at every pair of points, on every core, and holds none of them: 2,000
  points at 50 radii take 18 ms on four cores with `"translation"` and 50 with `"ripley"`, where
  AstroPy takes 0.24 s with the first. Every other function reads its data a few times.
- **Errors**: settings AstroPy refuses raise its `ValueError`, with its message.

## What differs from AstroPy

- **`SigmaClippedStats`** clips the whole array: there is no `axis=` or `grow=`, and `cenfunc` and
  `stdfunc` are names, as for [`SigmaClip`](astrobaryon-stats.md). `min` and `max` of no values are
  NaN, where NumPy raises.
- **The biweight covariance**'s products of two variables are summed pairwise, where NumPy leaves
  them to its BLAS library, whose order depends on the processor. An entry stays within 1e-14 of
  AstroPy's, relative to the product of the two standard deviations (8e-16 at worst in 80 recorded
  matrices).
- **`binned_binom_proportion`**'s intervals differ from AstroPy's by at most 1e-14, as
  [`binom_conf_interval`](astrobaryon-stats-tests.md#what-differs-from-astropy)'s do. `success` is
  an array of `bool`.
- **`cdf_from_intervals`** returns a struct, `IntervalsCDF`, that is called as AstroPy's function is.
- **Division by zero**: `akaike_info_criterion` of `n_params + 1` samples is infinite, where AstroPy
  raises `ZeroDivisionError`.
- **Missing edges**: a `RipleysKEstimator` mode that needs an edge not given raises `ValueError`,
  where AstroPy raises `TypeError`.

## Validation

[`record.py`](../../crates/driver/tests/fixtures/astrobaryon_stats_rest/record.py) runs AstroPy 8.0.3
on 240 random cases: criteria, binned rates, matrices with outliers, folded intervals, masked
images and points in rectangles. `crates/driver/tests/build/astrobaryon_stats_rest.rs` runs the
same calls and compares every number.
