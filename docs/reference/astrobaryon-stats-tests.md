# Circular statistics, Kuiper tests, resampling and count intervals: `astrobaryon.stats`

The rest of AstroPy's `astropy.stats` (roadmap 4.2.9.3), with AstroPy's names:

- **circular statistics**, for angles, where 359° and 1° are 2° apart: their mean direction,
  spread, moments and correlation, the Rayleigh and V tests of whether they are spread evenly
  round the circle, and the von Mises fit;
- **Kuiper's test**, of a sample against a distribution or of two samples against each other.
  Its statistic adds the largest gaps above and below between the cumulative distributions,
  so unlike the Kolmogorov-Smirnov test it treats every point of a circle alike, as phases
  need;
- **resampling**: the bootstrap, which draws samples with replacement, and the jackknife,
  which leaves out one measurement at a time, to estimate a statistic's bias and error;
- **confidence intervals for counts**: binomial, for k successes in n trials, and Poisson,
  for a number of events, frequentist or Bayesian above a known background.

Angles are plain radians. Results computed by plain arithmetic are AstroPy 8.0.3's to the bit; the
circular statistics, which call `sin`, `cos` and `atan2`, are too when AstroPy runs on Baryon's
[correctly rounded functions](array-functions.md#correct-rounding); those that call a special
function of SciPy can differ in their last bits (see [What differs from
AstroPy](#what-differs-from-astropy)).

```python
from astrobaryon.stats import (
    binom_conf_interval,
    circmean,
    circstd,
    jackknife_stats,
    kuiper,
    poisson_conf_interval,
    rayleightest,
)


def mean(x: Array[f64, 1]) -> f64:
    return x.mean()


def main() -> Raises[None, ValueError]:
    # Wind directions, radians: clustered round north, across the 0/2π seam.
    winds = Array([5.5, 0.6, 6.0, 1.1, 0.2, 5.2, 0.9])
    print(circmean(winds), circstd(winds), rayleightest(winds))

    # Phases of a pulsar's photons: is the sample uniform on 0 to 1?
    phases = Array([0.11, 0.13, 0.15, 0.52, 0.12, 0.14, 0.9, 0.1])
    print(kuiper(phases))

    # A jackknife estimate of the mean and its 95% interval.
    print(jackknife_stats(Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 0.0]), mean))

    # 4 detections in 5 trials, and 7 photons over a background of 2.5.
    print(binom_conf_interval(4, 5, 0.95))
    print(poisson_conf_interval(7, "kraft-burrows-nousek", background=2.5, confidence_level=0.9))
```

This prints:

```text
0.11299600356333972 0.7463872486052988 0.019778960598655377
(0.7, 0.0026577372070312535)
(4.5, 0.0, 0.9574271077563383, [2.62347735 6.37652265])
[0.37553463 0.96377589]
[0.99763089 9.80052162]
```

## What it holds

| Name | Gives |
| --- | --- |
| `circmean(data, weights=None)` | The mean direction, −π to π |
| `circvar(data, weights=None)` | 1 minus the mean resultant length R, from 0 for equal angles to 1 |
| `circstd(data, weights=None, method="angular")` | `sqrt(2 (1 − R))`, or `sqrt(−2 ln R)` for `"circular"` |
| `circmoment(data, p=1.0, centered=False, *, weights=None)` | The `p`th moment's direction and length, about the mean direction when `centered` |
| `circcorrcoef(alpha, beta, weights_alpha=None, weights_beta=None)` | The circular correlation coefficient of paired angles |
| `rayleightest(data, weights=None)` | The Rayleigh test's p-value against one mean direction |
| `vtest(data, mu=0.0, *, weights=None)` | The V test's p-value against the known direction `mu` |
| `vonmisesmle(data, weights=None)` | The von Mises fit's mean direction and concentration κ |
| `kuiper(data)`, `kuiper(data, cdf)` | Kuiper's D and its false positive probability, against the uniform distribution on 0 to 1 or the distribution function `cdf` |
| `kuiper_two(data1, data2)` | Kuiper's D between two samples and its probability |
| `kuiper_false_positive_probability(D, N)` | The chance of a Kuiper statistic at least `D` from `N` points |
| `bootstrap(data, bootnum=100, samples=None, *, bootfunc=..., seed=None)` | `bootnum` resampled arrays, one to a row, or, with `bootfunc`, its value on each |
| `jackknife_resampling(data)` | The `n` samples that leave out one measurement each, one to a row |
| `jackknife_stats(data, statistic, confidence_level=0.95)` | The bias-corrected estimate, the bias, the standard error and the interval [lower, upper] |
| `binom_conf_interval(k, n, confidence_level=0.68269, interval="wilson")` | The interval of the success probability: `"wilson"`, `"wald"`, `"jeffreys"` or `"flat"` |
| `poisson_conf_interval(n, interval="root-n", sigma=1.0, background=0.0, confidence_level=None)` | The interval of the rate behind `n` events: `"root-n"`, `"root-n-0"`, `"pearson"`, `"sherpagehrels"`, `"frequentist-confidence"` or `"kraft-burrows-nousek"` |

- **Weights** weigh each angle in the sums of cosines and sines: one weight for all, or one
  for each angle. Called with weights, a statistic raises `ValueError` for weights of another
  length, so the call needs a `Raises` or a `try:`; without them it cannot fail.
- **Intervals** are an array [lower, upper] for one count, and for an array of counts a
  two-row array, lower bounds in row 0 and upper bounds in row 1, each count's in its column,
  as AstroPy returns them. Wrong settings for an interval raise AstroPy's `ValueError`.
- **The Kraft, Burrows and Nousek interval** (1991, ApJ 374, 344) is the shortest interval
  holding `confidence_level` of the posterior of the source's rate, found with SciPy's own
  `brentq` and `quad` steps.
- **`statistic`, `bootfunc` and `cdf`** are functions: `def mean(x: Array[f64, 1]) -> f64:`
  passed by name. `statistic` and `bootfunc` give one number; `cdf` gives an array as long as
  the one it is given, called once on the sorted sample.
- **Cost**: each statistic is one pass over the data. `jackknife_stats` calls `statistic`
  n + 1 times on copies of n − 1 elements, so it costs n² memory reads; `bootstrap` draws
  `bootnum × samples` elements. From 8,192 elements on, `statistic` and `bootfunc` run on every core,
  for several samples at a time, with the same result on any number of cores: the jackknife of the
  mean of 10,000 values takes 58 ms on one core and 19 on four, and a thousand bootstrap medians of
  as many 79 ms and 70, most of it for the random numbers, which one core draws.
  The intervals of an array of counts take a few nanoseconds a count,
  except those that solve for their bounds, at about a microsecond a count: `"jeffreys"` and
  `"flat"` run on every core from 128 counts on, and `"frequentist-confidence"` and
  `"kraft-burrows-nousek"` (20 microseconds and more) are worked out once for each different count.
  200,000 counts below 1,000 take `"frequentist-confidence"` 2 ms on one core, AstroPy 211.

## What differs from AstroPy

- **One dimension**: the angles, samples and data are one-dimensional arrays; there is no
  `axis`, and no `Quantity` angles.
- **`circstd`'s `method`** is checked when the program is compiled: another word is a compile
  error, where AstroPy raises `ValueError`.
- **`vtest`** calls the normal distribution's `ndtr`, `jackknife_stats` and the `"wilson"` and
  `"wald"` intervals `erfinv`, the `"jeffreys"` and `"flat"` intervals `betaincinv`, and the
  `"frequentist-confidence"` interval `gammaincinv`, `chdtri` and `ndtr`. Each is Baryon's,
  within 1e-14 of SciPy's (relative, or absolute for a probability near 0).
- **Kuiper's probability** uses `comb`, which in Baryon is exact to the last bit; SciPy's is
  off by up to 8e-13 relative for N below 400, so the probabilities can differ by as much
  (1.1e-13 seen over 118 recorded cases).
  Where AstroPy's formula gives a complex number, for an effective N below about 2 in
  `kuiper_two`, or raises `OverflowError`, for N above about 140 with D between 2/N and 3/N,
  Baryon gives NaN or the formula's floating-point value.
- **Errors on empty and NaN data** have NumPy's messages, as in AstroPy, but are always
  `ValueError`: AstroPy raises `IndexError` for an empty sample in `kuiper_two` and
  `ZeroDivisionError` for an `N` of 0 in `kuiper_false_positive_probability`.
- **The Kraft, Burrows and Nousek ends** follow AstroPy's search step by step, but SciPy's `brentq`
  stops within 2e-12 of the root, so a last-bit difference in `gammaln` can move an end by up to
  2e-12 relative (8.2e-13 seen over 30 cases). AstroPy fails with "math domain error" for no counts
  or no background; Baryon takes 0⁰ as 1 there and gives the paper's interval, [0, −ln(1 − CL)] for
  no counts. The counts, background and confidence level are single numbers here, not arrays.
- **The Kraft, Burrows and Nousek interval of one number** is the two ends, `[1.2, 9.8]`, as the
  other intervals give them. AstroPy gives this one alone as two rows of one number each.
- **`bootstrap`** draws from Baryon's `Philox` generator, which `seed=` sets, where AstroPy
  draws from NumPy's global generator: the samples are as random, not the same numbers.
  `bootfunc` gives one number, and the data are one-dimensional.
- **`jackknife_stats`'s `statistic`** gives one number; AstroPy also takes one that gives
  several.
- **`kuiper`'s `args`**, extra arguments to `cdf`, are not taken: write them into the function
  passed.
- **Counts** are whole numbers, `int` or `Array[int, 1]`; for `binom_conf_interval` the arrays
  `k` and `n` have one length, where AstroPy broadcasts them.
