# Probability distributions

The `stats` module has the common probability distributions under `scipy.stats`' names and with its
arguments ([decision 0042](../decisions/0042-statistics.md), roadmap 3.23.1, 3.23.4 and 3.23.10), so
`from scipy.stats import norm` becomes `from stats import norm` and the calls stay as they are:

```python
from stats import norm, t


def main():
    print(norm.cdf(1.96))                       # the chance of a value of at most 1.96
    print(norm.ppf(Array([0.025, 0.975])))      # where 2.5% and 97.5% of the values lie
    heights = norm(loc=178.0, scale=7.0)        # a mean of 178 and a standard deviation of 7
    print(heights.sf(190.0), heights.interval(0.95))
    print(t.ppf(0.975, df=9))
```

```text
0.9750021048517795
[-1.95996398  1.95996398]
0.04323813274683282 (164.28025210821963, 191.71974789178037)
2.262157162798205
```

| Name | Distribution | Its own parameters |
| --- | --- | --- |
| `norm` | Normal: mean `loc`, standard deviation `scale` | |
| `uniform` | Uniform from `loc` to `loc + scale` | |
| `expon` | Exponential: the wait for a random event, of mean `scale` | |
| `t` | Student's t | `df` |
| `chi2` | Chi-squared | `df` |
| `f` | F, of an analysis of variance | `dfn, dfd` |
| `gamma` | Gamma | `a` |
| `beta` | Beta, of a value from 0 to 1 | `a, b` |
| `lognorm` | Log-normal: the logarithm is normal with standard deviation `s` | `s` |
| `weibull_min` | Weibull | `c` |
| `truncnorm` | Normal, cut off at `a` and `b` standard deviations from `loc` | `a, b` |
| `cauchy` | Cauchy, or Lorentz: a peak at `loc`, `2 * scale` wide at half its height, with no mean | |
| `laplace` | Laplace: exponential on both sides of `loc` | |
| `logistic` | Logistic: like the normal distribution, with heavier tails | |
| `gumbel_r` | Gumbel, of the largest of many values, with its peak at `loc` | |
| `rayleigh` | Rayleigh: the length of a vector of two normal parts | |
| `maxwell` | Maxwell: the length of a vector of three normal parts, as a molecule's speed | |
| `halfnorm` | The size of a normal value of mean 0 | |
| `pareto` | Pareto: a power law from `loc + scale` up, `sf` falling as `x**-b` | `b` |
| `powerlaw` | A power law from `loc` to `loc + scale`, the density rising as `x**(a - 1)` | `a` |
| `triang` | Triangular, with its peak a share `c` of the way from `loc` to `loc + scale` | `c` |
| `loguniform` | Log-uniform from `a` to `b`: each factor of ten as likely as the next | `a, b` |
| `binom` | Binomial: successes in `n` tries of probability `p` | `n, p` |
| `poisson` | Poisson: events where `mu` are expected | `mu` |
| `hypergeom` | Hypergeometric: marked things among `N` drawn at once from `M`, of which `n` are marked | `M, n, N` |

After its own parameters each takes `loc`, which is added to every value, and `scale`, which every
value is multiplied by. `binom`, `poisson` and `hypergeom` take whole numbers and have a `loc`
alone.

The ends of `truncnorm` are easy to get wrong, in SciPy too: they count standard deviations. To cut
a normal distribution of mean 10 and standard deviation 2 to the values from 9 to 15, subtract the
mean and divide:

```python
from stats import truncnorm


def main():
    a = (9.0 - 10.0) / 2.0
    b = (15.0 - 10.0) / 2.0
    cut = truncnorm(a, b, loc=10.0, scale=2.0)
    print(cut.ppf(Array([0.0, 0.5, 1.0])))
    print(cut.mean(), cut.std())
```

```text
[ 9.         10.77692952 15.        ]
10.97639010960271 1.3279007512718917
```

The speeds of the molecules of a gas follow `maxwell`, whose `scale` is the square root of `k T / m`.
For nitrogen at 300 K:

```python
from constants import atomic_mass, k
from math import sqrt
from stats import gumbel_r, maxwell


def main():
    speeds = maxwell(scale=sqrt(k * 300.0 / (28.0134 * atomic_mass)))
    print(f"mean {speeds.mean():.1f} m/s, median {speeds.median():.1f} m/s")
    print(f"faster than 1 km/s: {speeds.sf(1000.0):.4%}")
    floods = gumbel_r(loc=4.2, scale=0.6)       # the highest water of a year, in metres
    print(f"the flood of 100 years: {floods.isf(0.01):.2f} m")
```

```text
mean 476.2 m/s, median 459.0 m/s
faster than 1 km/s: 1.0541%
the flood of 100 years: 6.96 m
```

## The two ways to call

As in SciPy, a distribution is used in one of two ways, with the same methods and results:

- **Parameters in the call**, after the method's own argument: `gamma.pdf(x, 2.5, scale=3.0)`.
- **Fixed parameters**: `waits = gamma(2.5, scale=3.0)`, then `waits.pdf(x)` and `waits.mean()`.
  `waits` is a small [copy type](copy-types.md), which a struct can hold and a function can take as
  `waits: gamma`.

## The methods

| Method | Gives |
| --- | --- |
| `pdf(x)` | The density at `x`; `binom`, `poisson` and `hypergeom` have `pmf(k)`, the probability of `k`, instead |
| `logpdf(x)`, `logpmf(k)` | Its logarithm, finite where the density is too small for an `f64` |
| `cdf(x)` | The probability of a value of at most `x` |
| `sf(x)` | The probability of a value above `x`. It keeps its digits where `1 - cdf(x)` has none left, so take p-values from it |
| `logcdf(x)`, `logsf(x)` | Their logarithms; not on `binom`, `poisson` and `hypergeom` |
| `ppf(q)` | The value whose `cdf` is `q`; for whole numbers the smallest whose `cdf` is at least `q`, as an `f64` |
| `isf(q)` | The value whose `sf` is `q` |
| `mean()`, `var()`, `std()`, `median()` | One number each |
| `stats()` | The mean and the variance, as a tuple |
| `interval(confidence)` | The two ends of the range about the median that holds `confidence` of the values |
| `rvs(size, random_state)` | `size` values drawn at random |
| `fit(data)` | On `norm`, `uniform` and `expon`: the `loc` and `scale` under which `data` is most likely |

An argument `x`, `k` or `q` is a number, which gives a number, or a rank-1 array, which gives an
array. For an array the parameters are single numbers.

A parameter out of its range, such as a `scale` of 0, gives NaN, and so does a `q` outside 0 to 1,
as in SciPy. A mean or variance that does not exist, as for `t(1.0)`, is infinite or NaN, as SciPy
gives it.

## Drawing at random

`rvs` takes a generator from [`default_rng`](random-numbers.md#default_rng) as `random_state`:

```python
from random import default_rng
from stats import norm


def main() -> Raises[None, ValueError]:
    rng = default_rng(42)
    print(norm.rvs(loc=10.0, scale=2.0, size=3, random_state=rng))
```

```text
[10.60943416  7.92003179 11.50090239]
```

`norm`, `uniform`, `expon`, `lognorm`, `halfnorm`, `gumbel_r`, `pareto`, `powerlaw`, `cauchy`,
`loguniform` and `poisson` draw the numbers SciPy draws from the same generator. The others give `ppf` of the generator's next numbers, where NumPy has a method of its
own for each, so their numbers have the right distribution but are not SciPy's. `size` and
`random_state` are always given by name in the first form: SciPy's `random_state=42` is
`random_state=default_rng(42)` held in a variable, and there is no hidden generator to draw from
without one.

## How close to SciPy

The results agree with SciPy 1.18's to about 1 part in 10^13 for everyday parameters. Densities use
Catherine Loader's formulas, which keep their digits for large parameters: `poisson.pmf(100000,
100000.0)` is right to 13 digits. For the F distribution a small `q` in `isf` keeps its digits too,
where SciPy 1.18's `f.isf(1e-20, 3, 10)` is infinite. `truncnorm` works with logarithms, so a cut
30 standard deviations out keeps its digits, and so do `mean` and `var` on an interval however
narrow, where SciPy 1.18's can lose them all. For `t` with a million degrees of freedom
`cdf` is right to about 11 digits. The eleven from `cauchy` to `loguniform` agree to 12 digits, and
`logcdf` and `logsf` of `laplace`, `logistic`, `maxwell`, `halfnorm`, `rayleigh` and `gumbel_r` stay
finite where SciPy's logarithm of a probability of 0 is minus infinity. At its left end, with `a`
below 1, `powerlaw.pdf` is infinite, the limit there, where SciPy gives 0.

Each method costs what its special function costs, from a few nanoseconds for `expon` and `norm` to
about a microsecond for `ppf` of `beta`, `gamma` or `f`; `ppf` of `binom`, `poisson` and `hypergeom`
halves a range until one number is left, about 20 calls of `cdf`. Where exactly half
of the probability lies at or below one number, `median` gives that number, whatever the last digit
of `cdf`. `cdf` of `hypergeom` adds up the
shorter tail, a few hundred terms for numbers in the thousands.

## Tests

The tests that use these distributions, from `ttest_ind` to `shapiro`, are in
[Statistical tests](statistical-tests.md).

## Coming

The other distributions of `scipy.stats`; arrays for the parameters; `fit` of the distributions with
parameters of their own; `entropy`, `moment`, `expect`, `support` and `stats(moments=...)`; `rvs` of
a grid, `size=(m, n)`, for which draw `m * n` values and `reshape` them; and a distribution written
by subclassing `rv_continuous`, for which write a function of your own.
