# Resampling and densities

`stats` has three ways to ask a question of data without a formula for it: `bootstrap` for how sure
a number is, `permutation_test` for whether two samples differ, and `monte_carlo_test` for whether
a sample could come from a distribution. They work for any function of a sample that you can write.
`gaussian_kde` draws a smooth density through a sample, and `odds_ratio` compares two groups by
counts. The names, arguments and results are SciPy's.

```python
from linalg import LinAlgError
from random import Generator
from stats import bootstrap, gaussian_kde, monte_carlo_test, odds_ratio, permutation_test, skew


def spread(x: Array[f64, 1]) -> f64:
    return x.std()


def gap(x: Array[f64, 1], y: Array[f64, 1]) -> f64:
    return x.mean() - y.mean()


def normal(rng: InOut[Generator], size: int) -> Array[f64, 1]:
    return rng.standard_normal(size)


def main() -> Raises[None, ValueError | LinAlgError]:
    x = Array([4.1, 5.2, 6.3, 5.8, 7.1, 2.2, 9.6, 4.4])
    y = Array([1.1, 2.0, 4.7, 5.5, 3.3, 2.6])

    sure = bootstrap((x.copy(),), spread, rng=1)
    low, high = sure.confidence_interval.low, sure.confidence_interval.high
    print(f"spread {x.std():.3f}, 95% sure it is from {low:.3f} to {high:.3f}")

    apart = permutation_test((x.copy(), y.copy()), gap)
    ways = len(apart.null_distribution)
    print(f"gap {apart.statistic:.3f}, p = {apart.pvalue:.4f}, of {ways} ways")

    even = monte_carlo_test(x, normal, skew, rng=1)
    print(f"skewness {even.statistic:.3f}, p = {even.pvalue:.4f}")

    density = gaussian_kde(x)
    print(density(Array([2.0, 5.0, 8.0])))

    smokers = odds_ratio(Array([[176, 230], [21035, 21018]]))
    ends = smokers.confidence_interval(0.95)
    print(f"odds ratio {smokers.statistic:.4f}, from {ends.low:.4f} to {ends.high:.4f}")
```

```text
spread 2.067, 95% sure it is from 1.346 to 3.246
gap 2.387, p = 0.0446, of 3003 ways
skewness 0.347, p = 0.5584
[0.05956892 0.16375057 0.08329096]
odds ratio 0.7646, from 0.6241 to 0.9354
```

The samples go in as a tuple, which takes the arrays. Write `x.copy()` for one you use again.

## `bootstrap`

`bootstrap((x,), statistic)` draws `n_resamples=9999` new samples from the values you have, each
value as often as chance has it, and sees how much `statistic(x)` varies. `confidence_interval` in
the result, a `BootstrapResult`, has its `low` and `high`, `standard_error` how much it varies, and
`bootstrap_distribution` every value. For a function of two samples give `(x, y)`, and
`paired=True` if value `i` of one belongs to value `i` of the other.

`method="BCa"` corrects for a lean, and is NaN if the statistic hardly varies, as for the largest
value of a sample; `"percentile"` and `"basic"` are plainer. `alternative="less"` gives an upper end
alone and `"greater"` a lower one.

## `permutation_test`

If two samples do not differ, their values could be shared out anyhow. `permutation_test((x, y),
statistic)` does that and counts how often the statistic is at least as extreme as yours. It tries
every way if there are no more than `n_resamples`, which makes the p-value exact, and otherwise
draws that many. `permutation_type` says what can be exchanged:

| Type | Exchanges | Use it for |
| --- | --- | --- |
| `"independent"` | Any values of the two samples | A difference of two groups |
| `"samples"` | The two values of each pair | A difference within pairs. Of one sample `(x,)`, the signs |
| `"pairings"` | Which value goes with which | How two things go together, such as a correlation |

## `monte_carlo_test`

`monte_carlo_test(x, rvs, statistic)` compares the statistic of `x` with that of samples from a
distribution. `rvs(rng, size)` is your function that draws one, as `normal` above. Draw from the
generator it is given, so that a seed gives the same test each time.

This test and `permutation_test` give a `ResamplingResult`: `statistic` of your samples, `pvalue`,
and `null_distribution`, the statistic of every other sample.

## `gaussian_kde`

`gaussian_kde(x)` puts a small Gaussian on every value and adds them up. Call it on the places
where you want the density. For points in a plane give an array with a row for each coordinate and
a column for each point, for the data and for the places. `bw_method` is the rule for the width,
`"scott"` or `"silverman"`, or a number: smaller shows more detail and more noise. `weights` counts
some points more. The result also has `logpdf`, `integrate_box_1d(low, high)`, `resample(size)`,
`factor` and `covariance`.

## `odds_ratio`

`odds_ratio(table)` of a table of two rows and two columns of counts gives an `OddsRatioResult`:
`statistic`, the ratio, and `confidence_interval(confidence_level=0.95, alternative="two-sided")`,
its `low` and `high`.

## Speed

| Work | Baryon | SciPy |
| --- | --- | --- |
| `bootstrap` of the spread of 1,000 values | 0.07 s | 0.13 s, and 0.28 s if the statistic takes one sample at a time |
| `permutation_test` of two samples of 1,000 | 0.29 s | 0.42 s |
| `gaussian_kde` of 10,000 values at 10,000 places | 0.27 s | 0.91 s |

One core of a 2.3 GHz Xeon, `--release`, with the default 9,999 samples.

`bootstrap` calls the statistic for one sample after the other, on one core, so what your function
prints or reads keeps its order. The median of 1,000 samples of 10,000 values, and of the 10,000 with
one value left out that `"BCa"` needs, takes 0.27 s.

## Tests of your own

SciPy has three more functions that do what these do in a few lines: `power`, which says how many
observations an experiment needs, `goodness_of_fit`, which fits a distribution before it compares,
and the `method=` of its tests, which replaces the formula of a p-value.

```python
from math import sqrt
from random import Generator, default_rng
from stats import kstest, monte_carlo_test, permutation_test, ttest_ind


def normal(rng: InOut[Generator], size: int) -> Array[f64, 1]:
    return rng.standard_normal(size)


def distance(x: Array[f64, 1]) -> f64:
    """How far `x` is from the normal distribution with its own mean and spread."""
    return kstest(x, "norm", args=(x.mean(), x.std(ddof=1))).statistic


def welch(x: Array[f64, 1], y: Array[f64, 1]) -> f64:
    return ttest_ind(x, y, equal_var=False).statistic


def main() -> Raises[None, ValueError]:
    # `power`: how often would 64 patients in each group show a difference of half a spread?
    rng = default_rng(1)
    seen = 0
    for _ in range(10000):
        control = rng.normal(0.0, 1.0, 64)
        treated = rng.normal(0.5, 1.0, 64)
        if ttest_ind(control, treated).pvalue < 0.05:
            seen += 1
    print(f"power {seen / 10000:.2f}")

    # `goodness_of_fit`: could this be a normal sample, of any mean and spread?
    x = Array([4.1, 5.2, 6.3, 5.8, 7.1, 2.2, 9.6, 4.4, 30.2])
    fit = monte_carlo_test(x, normal, distance, alternative="greater", rng=1)
    print(f"distance {fit.statistic:.3f}, p = {fit.pvalue:.4f}")

    # `ttest_ind(..., method=PermutationMethod())`: Welch's test without a formula for its p-value.
    y = Array([1.1, 2.0, 4.7, 5.5, 3.3, 2.6])
    apart = permutation_test((x.copy(), y.copy()), welch)
    print(f"t {apart.statistic:.3f}, p = {apart.pvalue:.4f}")
```

```text
power 0.80
distance 0.335, p = 0.0023
t 1.766, p = 0.0256
```

## Accuracy

With the same seed the samples are SciPy 1.18.1's, and so are the intervals, p-values and densities,
to 12 digits, and the odds ratios to 9.

## Differences from SciPy

- `statistic` takes one sample at a time and returns a number; there is no `axis`, `vectorized` or
  `batch`.
- `rng` is a seed and not a `Generator`. `monte_carlo_test` takes it too, and `rvs` gets the
  generator as its first argument; in SciPy `rvs` is the generator's own method. It tests one
  sample.
- `bootstrap` and `permutation_test` take one or two samples, and `bootstrap` has no
  `bootstrap_result`.
- `gaussian_kde`'s `bw_method` is not a function: work the number out from `len(x)` first. The
  numbers of `resample` differ from SciPy's for a seed, and `integrate_gaussian`, `integrate_kde`,
  `integrate_box` and `marginal` are not built.
- `odds_ratio` is in `stats`, where SciPy has `stats.contingency`.
- Not built: `goodness_of_fit`, `power` and the `method=` that gives another test a resampling
  method, which are [a few lines](#tests-of-your-own) each. `scipy.stats.qmc` is
  [`stats.qmc`](quasi-random-points.md).
