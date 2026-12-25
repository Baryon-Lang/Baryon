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
-4.810760618806165 6.353969049916163e-06 85.99317310607967
-1.4557935924018297 -0.6044465990998953
1.8860475973780346 0.3761223493852679 0.9951194872960317 0.046698481996619745
0.01360582480524919
```

A **p-value** is the probability of a result at least as extreme as the one seen if there were
nothing to find: no difference between the means, or no relation between the two series.

## The tests

| Question | Functions |
| --- | --- |
| Is the mean this? Are two means equal? | `ttest_1samp(a, popmean)`, `ttest_ind(a, b, equal_var)`, `ttest_ind_from_stats(...)`, and `ttest_rel(a, b)` for pairs |
| Are the means of two to six samples equal? | `f_oneway(a, b, ...)`, the analysis of variance |
| Do the samples have the same spread? | `bartlett`, `levene`, `fligner` |
| Do values of one tend to be larger, whatever the distribution? | `mannwhitneyu(x, y)`, `kruskal` for more samples, and for pairs `wilcoxon(x, y)` and `friedmanchisquare` |
| Do two series go together? | `pearsonr`, `spearmanr`, `kendalltau`, and `linregress` for the line itself |
| Do the values follow this distribution? Do two samples share one? | `ks_1samp(x, cdf)`, `ks_2samp(a, b)` |
| Is the sample normal? | `shapiro`, `normaltest`, `skewtest`, `kurtosistest`, `jarque_bera` |
| Do the counts fit? Are the rows and columns of a table related? | `chisquare(f_obs, f_exp)`, `chi2_contingency(observed)`, `fisher_exact(table)` |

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

## The shape of a sample

`describe(a)` gives the size, smallest and largest value, mean, variance, skewness and kurtosis at
once. `skew`, `kurtosis`, `moment`, `sem`, `zscore`, `iqr`, `mode`, `trim_mean`, `gmean`, `hmean`
and `rankdata` give one of them each.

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

## Coming

`axis=`, `nan_policy=` and `keepdims=`: the functions take rank-1 `Array[f64, 1]`s, and a test of
each column is a loop over the columns. The tests of several samples take up to six. `ttest_ind`'s
`trim` and `method`, `chi2_contingency`'s `lambda_`, `power_divergence`, `fisher_exact` of larger
tables, `tukey_hsd`, `anderson` and `cramervonmises` are not there. `kstest` by name knows three
distributions; for another pass its `cdf` to `ks_1samp` in a function of your own, as above.
