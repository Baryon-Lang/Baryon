# Outliers, bins, directions and shares

These functions of the `stats` module sum up a sample where a mean and a standard deviation mislead:
values with outliers, series to be put in bins, directions that go round, and counts of successes.
They have the names, arguments and results of `scipy.stats` (roadmap 3.23.9), so
`from scipy.stats import theilslopes` becomes `from stats import theilslopes`:

```python
from stats import binned_statistic, binomtest, circmean, median_abs_deviation, theilslopes


def main():
    readings = Array([9.8, 10.1, 9.9, 10.0, 47.0, 10.2])
    print(readings.std(), median_abs_deviation(readings, scale="normal"))
    print(f"{circmean(Array([23.0, 0.5, 1.0]), high=24.0):.3f}")

    hours = Array([0.5, 1.2, 1.9, 2.2, 3.7, 3.9])
    found = binned_statistic(hours, readings, "median", bins=4, range=(0.0, 4.0))
    print(found.statistic, found.bin_edges)

    line = theilslopes(readings, hours)
    print(f"{line.slope:.4f}, from {line.low_slope:.4f} to {line.high_slope:.4f}")

    result = binomtest(9, 12)
    interval = result.proportion_ci(0.95)
    print(f"p-value {result.pvalue:.4f}, share {interval.low:.3f} to {interval.high:.3f}")
```

```text
13.789690190702457 0.2223903327758395
0.170
[ 9.8 10.  10.  28.6] [0. 1. 2. 3. 4.]
0.1176, from -0.2857 to 20.6111
p-value 0.1460, share 0.428 to 0.945
```

The 47.0 makes the standard deviation 13.8, and leaves the median absolute deviation at 0.22. The
mean of 23:00, 0:30 and 1:00 is 0:10, not 8:10. The line's slope is 0.12, where the least squares of
`linregress` would follow the outlier.

## The functions

| To | Take |
| --- | --- |
| Give the spread of values with outliers | `median_abs_deviation(x)`, and with `scale="normal"` in units of a standard deviation; of each column of a matrix, or with `axis=1` of each row |
| Drop the outliers | `sigmaclip(a, low, high)`, whose `clipped` are the values left between `lower` and `upper` |
| Fit a line that outliers do not turn | `theilslopes(y, x)`, with the ends of the slope's range, or `siegelslopes(y, x)`, which stands more of them. `y` comes first |
| Sum up `values` in bins of `x` | `binned_statistic(x, values, statistic, bins, range)`, where `statistic` is `"mean"`, `"median"`, `"std"`, `"min"`, `"max"`, `"sum"` or `"count"` and `bins` is a number or an array of edges |
| Average angles or times of day | `circmean(samples, high, low)`, `circstd` and `circvar`. `high` and `low` are where the values start again, a turn in radians unless given |
| Compare spreads of different sizes | `variation(a)`, the standard deviation over the mean, and `gstd(a)`, the factor by which values spread around `gmean(a)` |
| Say how unsure an outcome is | `entropy(pk)`, in bits with `base=2.0`; `entropy(pk, qk)` is how far one distribution is from another |
| Say how far apart two samples are | `wasserstein_distance(u, v)`, in the unit of the values, with weights if each value has one |
| Place a score among others | `percentileofscore(a, score, kind)`, for one score or an array of them |
| Test a share, and give its range | `binomtest(k, n, p, alternative)`, and `proportion_ci(confidence_level, method)` of its result |
| Test whether one sample tends to be larger | `ranksums(x, y)`; [`mannwhitneyu`](statistical-tests.md) is right with equal values too |
| Join the p-values of several tests | `combine_pvalues(pvalues, method, weights)`, by `"fisher"`, `"pearson"`, `"tippett"`, `"stouffer"` or `"mudholkar_george"` |
| Test many things at once | `false_discovery_control(ps)`, which adjusts the p-values so that keeping those up to 0.05 keeps about 5% false finds |

Each takes rank-1 `Array[f64, 1]`s and returns a new value. NaN or an empty sample gives NaN, as in
SciPy, except where the table below says that the program stops.

## Cost

Most read the sample once or twice. `median_abs_deviation` selects twice in a copy, and
`wasserstein_distance`, `false_discovery_control` and `binned_statistic` with `"median"` sort it.
`theilslopes` works out a slope for each pair of points and holds them all: 8 million numbers, 64 MB,
for 4,000 points. `siegelslopes` takes as long and holds one line of them at a time.

## For SciPy users

| SciPy | Baryon | Differences |
| --- | --- | --- |
| `nan_policy=` | The same in `median_abs_deviation`, `variation`, `gstd` and `ranksums` | The others give NaN for a sample with a NaN: leave it out first, `x[~isnan(x)]` |
| `axis=`, `keepdims=` | `axis=` in `median_abs_deviation` of a matrix | The others take one sample; a loop goes over columns |
| `median_abs_deviation(x, center=np.mean)` | Coming | The centre is the median |
| `result = binned_statistic(x, v, np.ptp)`, `binned_statistic_2d` | Coming | The seven statistics by name |
| `binned_statistic(x, v, "mean", [0, 1, 5])` | `binned_statistic(x, v, "mean", Array([0.0, 1.0, 5.0]))` | The edges are an array and must rise |
| `slope, intercept, low, high = theilslopes(y, x)` | `line = theilslopes(y, x)`, then `line.slope` | A result is a struct with SciPy's field names, not a tuple |
| `binomtest(5, 3)`, whose p-value is NaN | The program stops: `k must be from 0 to n` | Such a call is a mistake |
| `binomtest(...).proportion_ci()` | The same | The exact ends come from the inverse of the incomplete beta function, where SciPy searches for them; they agree to 12 digits |
| `binomtest(...).proportion_estimate` | `statistic` | One name for the share |
| `combine_pvalues(ps, weights=w)` | `combine_pvalues(ps, "stouffer", w)` | Only `"stouffer"` uses weights |
| A bad `method`, `kind` or length raising `ValueError` | The program stops with SciPy's message | As for the [tests](statistical-tests.md) |

## Validation

[`sample_measures.byn`](../../crates/driver/tests/fixtures/scipy/sample_measures.byn) runs in both
languages and prints 1,452 lines. They agree with SciPy 1.18.1's to 1 part in 10^12.
