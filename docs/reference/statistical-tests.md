# Statistical tests

The `stats` module has the tests of `scipy.stats` under their own names and with their arguments,
results and defaults (roadmap 3.23.2), so `from scipy.stats import ttest_ind` becomes
`from stats import ttest_ind`:

```python
from random import default_rng
from stats import ks_1samp, linregress, norm, t, ttest_ind


def heavy_tails(x: f64) -> f64:
    """The distribution function to test against: Student's t with 4 degrees of freedom."""
    return t.cdf(x, df=4.0)


def main() -> Raises[None, ValueError]:
    rng = default_rng(7)
    before = norm.rvs(loc=5.0, scale=1.0, size=40, random_state=rng)
    after = norm.rvs(loc=5.6, scale=1.4, size=50, random_state=rng)
    result = ttest_ind(before, after, equal_var=False)
    print(result.statistic, result.pvalue, result.df)
    interval = result.confidence_interval(0.95)
    print(interval.low, interval.high)
    x = Array([f64(i) for i in range(10)])
    line = linregress(x, 2.0 * x + rng.normal(0.0, 0.5, size=10))
    print(line.slope, line.intercept, line.rvalue**2, line.stderr)
    print(ks_1samp(before - 5.0, heavy_tails).pvalue)
```

```text
-4.810760618806165 6.353969049916152e-06 85.99317310607967
-1.4557935924018297 -0.6044465990998953
1.8860475973780346 0.3761223493852679 0.9951194872960317 0.046698481996619745
0.01360582480524919
```

A **p-value** is the probability of a result at least as extreme as the one seen if there were
nothing to find: no difference between the means, or no relation between the two series.

## The tests

| Question | Functions |
| --- | --- |
| Is the mean this? Are two means equal? | `ttest_1samp(a, popmean)`, `ttest_ind(a, b, equal_var)`, with `trim=` against [outliers](#samples-with-outliers), `ttest_ind_from_stats(...)`, and `ttest_rel(a, b)` for pairs |
| Are the means of two to six samples equal? | `f_oneway(a, b, ...)`, the analysis of variance |
| Which of the means differ? | `tukey_hsd(a, b, ...)` for every pair, `dunnett(a, ..., control=c)` for each against one ([Which means differ](#which-means-differ)) |
| Do the samples have the same spread? | `bartlett`, `levene`, `fligner` |
| Do values of one tend to be larger, whatever the distribution? | `mannwhitneyu(x, y)`, `kruskal` for more samples, and for pairs `wilcoxon(x, y)` and `friedmanchisquare` |
| Do two series go together? | `pearsonr`, `spearmanr`, `kendalltau`, and `linregress` for the line itself |
| Do the values follow this distribution? Do two samples share one? | `ks_1samp(x, cdf)`, `ks_2samp(a, b)`, by the largest distance; `cramervonmises(x, cdf)`, `cramervonmises_2samp(a, b)`, by all of them |
| Do the values follow a distribution of this kind, whatever its parameters? | `anderson(x, "norm")`, `"expon"`, `"logistic"`, `"gumbel_r"` or `"gumbel_l"`, where a far tail counts most |
| Is the sample normal? | `shapiro`, `normaltest`, `skewtest`, `kurtosistest`, `jarque_bera` |
| Do the counts fit? Are the rows and columns of a table related? | `chisquare(f_obs, f_exp)`, `chi2_contingency(observed)`, with `lambda_="log-likelihood"` the G-test, `power_divergence` for the same without a table, `fisher_exact(table)`, `boschloo_exact(table)` |

Most take `alternative`, `"two-sided"`, `"less"` or `"greater"`, as SciPy's do. `kstest(x, "norm")`,
`"expon"` or `"uniform"` is `ks_1samp` with that distribution, `args=(loc, scale)`, and
`kstest(a, b)` is `ks_2samp`.

## The results

A result is a struct with SciPy's fields: `statistic` and `pvalue` on all of them, `df` and
`confidence_interval(level)` on a t-test, `slope`, `intercept`, `rvalue`, `stderr` and
`intercept_stderr` on `linregress`, `dof` and `expected_freq` on `chi2_contingency`,
`statistic_location` and `statistic_sign` on a Kolmogorov-Smirnov test. It is not a tuple, so
`t, p = ttest_ind(a, b)` becomes:

```python
result = ttest_ind(a, b)
print(result.statistic, result.pvalue)
```

## Which means differ

`f_oneway` says that the means of several samples are not all equal, and not which. Comparing each
pair with a t-test at 5 % finds a difference that is not there far more often than that: with five
samples there are ten pairs. `tukey_hsd` asks how likely the largest gap among all means is, so its
p-values and ranges hold for all pairs at once. Three telescopes measured the same star:

```python
from stats import dunnett, f_oneway, tukey_hsd


def main():
    north = Array([24.5, 23.5, 26.4, 27.1, 29.9])
    south = Array([28.4, 34.2, 29.5, 32.2, 30.1])
    space = Array([26.1, 28.3, 24.3, 26.2, 27.8])
    print(f_oneway(north, south, space).pvalue)
    result = tukey_hsd(north, south, space)
    print(result.pvalue[0, 1])
    print(result)
    print(dunnett(north, south, control=space).pvalue)
```

```text
0.009073317468563076
0.014448326736403769
Pairwise Group Comparisons (95.0% Confidence Interval)
Comparison  Statistic  p-value  Lower CI  Upper CI
 (0 - 1)     -4.600     0.014    -8.249    -0.951
 (0 - 2)     -0.260     0.980    -3.909     3.389
 (1 - 0)      4.600     0.014     0.951     8.249
 (1 - 2)      4.340     0.020     0.691     7.989
 (2 - 0)      0.260     0.980    -3.389     3.909
 (2 - 1)     -4.340     0.020    -7.989    -0.691

[0.97392838 0.01479793]
```

`statistic`, `pvalue` and the ends of `confidence_interval(level)` are matrices: `[i, j]` is for the
mean of sample `i` minus that of sample `j`, and the first sample is 0. `equal_var=False` is the
test of Games and Howell, for samples whose spread differs.

`dunnett` compares each sample with a control and not with each other, so it finds smaller
differences. It takes `alternative`. Its p-value needs an integral that SciPy estimates with random
numbers, to about four digits; Baryon works it out, so there is no `rng` and every run gives the
same.

## Samples with outliers

One wild value can hide a difference between two means, since it widens the spread more than it
moves the mean. `ttest_ind(a, b, trim=0.2)` leaves out the lowest and the highest fifth of each
sample, and allows for it in the error (Yuen's test, with `equal_var=False`):

```python
from stats import ttest_ind


def main():
    control = Array([5.1, 4.9, 5.6, 5.0, 4.7, 5.3, 5.2, 4.8, 5.4, 12.9])
    treated = Array([6.0, 5.7, 6.3, 5.9, 6.4, 5.8, 6.1, 5.5, 6.2, 6.6])
    for trim in [0.0, 0.2]:
        found = ttest_ind(control, treated, equal_var=False, trim=trim)
        print(f"trim {trim}: t = {found.statistic:.2f}, p = {found.pvalue:.5f}")
```

```text
trim 0.0: t = -0.20, p = 0.84405
trim 0.2: t = -5.35, p = 0.00033
```

Choose `trim` before you look at the result. `df` and `confidence_interval()` are about the trimmed
means.

## Shares in two groups

`fisher_exact` and `boschloo_exact` both ask whether two groups, the columns of a 2 by 2 table, have
the same share in the first row, and both are right for the smallest counts. Fisher's test takes the
sums of the rows as given. Where only the sizes of the groups were chosen, as in a trial, Boschloo's
finds a smaller difference: for 7 of 15 against 12 of 15 Fisher's p-value is 0.13 and Boschloo's
0.07. Its time grows with the square of the counts: 1 ms for 180 and 0.4 s for 4,000.

## Shares in more groups

`fisher_exact` of a larger table asks whether the columns have the same shares in every row. It is
the test for small counts, where that of `chi2_contingency` is only roughly right. The `statistic`
is then the probability of the table itself, among all with the same sums of rows and columns, and
the p-value that of all tables no more likely:

```python
from stats import fisher_exact


def main():
    # Galaxies of three kinds in the middle, the outskirts and the surroundings of a cluster.
    found = fisher_exact(Array([[8, 3, 1], [4, 5, 4], [1, 3, 9]]))
    print(f"p = {found.pvalue:.6f}")
```

```text
p = 0.009905
```

The p-value is exact: every table counts, in groups, by the method of Mehta and Patel. That takes
microseconds for a table like this, 10 ms for 230 counts in 3 rows and 3 columns, and 25 ms for 104
in 4 and 4. Where it would take much longer, such as 900 counts in 4 and 4, the p-value is the share
among 9,999 random tables, good to about 0.01 and a little different each time. Take
`chi2_contingency` for so many.

## The shape of a sample

`describe(a)` gives the size, smallest and largest value, mean, variance, skewness and kurtosis at
once. `skew`, `kurtosis`, `moment`, `sem`, `zscore`, `iqr`, `mode`, `trim_mean`, `gmean`, `hmean`
and `rankdata` give one of them each.

`gmean` and `hmean` take `weights=`, how often each value counts, and `moment` takes `center=`.

## Missing values and samples in a matrix

NaN stands for a missing value. By default a sample that holds one gives NaN. `nan_policy="omit"`
leaves the NaNs out, and in a test of pairs the whole pair; `nan_policy="raise"` stops the program
with "The input contains nan values". Every test of samples takes it but `pearsonr`,
`tukey_hsd`, `dunnett` and `anderson`, as in SciPy, and so do the functions of one sample. In
`friedmanchisquare` a NaN takes what it was measured on out of every sample.

`ttest_1samp`, `ttest_ind`, `ttest_rel`, `sem` and `zscore` also take a matrix. Each column is a
sample, or with `axis=1` each row, and the result holds an array for each number:

```python
from math import nan
from stats import sem, ttest_rel, zscore


def main():
    # A row for each patient; one was not measured after the second drug.
    before = Array([[5.1, 4.9], [6.0, 5.2], [5.5, 6.1], [4.8, 5.0], [6.3, 5.8]])
    after = Array([[4.6, 5.0], [5.1, 5.1], [5.2, nan], [4.1, 5.2], [5.6, 5.7]])
    tested = ttest_rel(before, after, axis=0, nan_policy="omit")
    print(tested.pvalue.round(4))
    print(sem(after, nan_policy="omit").round(3))
    print(zscore(before, axis=1)[0, :])
```

```text
[0.0037 0.7608]
[0.26  0.155]
[ 1. -1.]
```

## Arguments out of range

An argument no call should have, such as an `alternative` of `"bigger"` or paired samples of
different lengths, stops the program with a message. A sample too small for a test, or one that
holds NaN, gives NaN, as in SciPy.

## How close to SciPy

The recorded tests agree with SciPy 1.18's to 1 part in 10^12, and the Kolmogorov-Smirnov p-values
to 1 in 10^11. Four things differ:

- `shapiro`'s p-value comes from a published fit that is good to a few digits. SciPy computes it in
  single precision and Baryon in double, so the two agree to about 6 digits or more. It is the
  same in every unit, fluxes near 1e-200 included, where SciPy gives NaN.
- `ks_2samp` with `method="exact"` or `"auto"` stays exact for a one-sided test of large samples,
  where SciPy can warn "Exact calculation unsuccessful" and return an estimate. For samples of 600
  and 800 values the exact 0.32624 is 0.32135 in SciPy. The exact method takes time in proportion
  to the product of the two sizes.
- Where the largest distance of `ks_2samp` is reached in several places, `statistic_location` is the
  first of them. SciPy's rounding picks one.
- `fisher_exact` keeps its digits for large counts. For four counts of about a thousand million,
  SciPy's p-value is right to 6 digits and Baryon's to 12. The time grows with the square root of
  the counts: a table of thirty million in each place takes about 4 ms.
- `fisher_exact` of a table larger than 2 by 2 gives the exact p-value, where SciPy takes the share
  among 9,999 random tables, which is good to about 0.01 and differs from call to call. It takes no
  `method`, and `alternative` only for 2 by 2.
- `tukey_hsd` keeps about 13 digits of a tiny p-value, where SciPy's integral stops at an absolute
  error: for 6 samples, 200 degrees of freedom and a statistic of 9 it keeps 5. From 100,000
  degrees of freedom on SciPy takes the error of the means as known, which changes the fourth digit
  of a p-value near 1e-5.
- `dunnett`'s p-values and ranges differ from SciPy's in the fourth digit or so, as SciPy's do from
  one `rng` to the next.
- `cramervonmises` adds up its series to the last digit and SciPy to 1e-7, so p-values under 1e-4
  differ from the ninth digit on. Both are 1 minus a probability: under about 1e-15 they are 0.
- `boschloo_exact` looks for the largest p-value over the whole range of shares, so `n`, which says
  how many places SciPy tries first, is not there.
- `anderson` fits a logistic distribution to the last digit, where SciPy stops after about six, and
  for two values finds none. It gives the p-value of `method="interpolate"`, `critical_values` and
  `significance_level` together, and no `fit_result`.
- `chi2_contingency` takes `lambda_` by name and not as a number. For a table with a 0 the
  "freeman-tukey" statistic is a number, where SciPy gives NaN.

## Coming

A matrix in the functions that are not named above: test each column in a loop. Where such a
function takes `axis`, it is 0, -1 or `None`, which mean the same for one sample. `keepdims=` is not
there. The tests of several samples take up to six. `method=`, with which SciPy makes the p-value of
a test from random samples, is [a call of its own](statistical-resampling.md#tests-of-your-own)
here. `anderson` for a Weibull distribution is not there. `kstest` and `cramervonmises` by name know
three distributions; for another pass its `cdf` in a function of your own, to `ks_1samp` or
`cramervonmises`.
