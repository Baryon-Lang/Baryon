"""Records AstroPy 8.0.3's circular statistics, Kuiper tests, jackknife and confidence
intervals for `statistics.byn` to check AstroBaryon's against, in `statistics.txt`.

Run with AstroPy 8.0.3, NumPy 2.5 and SciPy 1.16 under
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR"`, so NumPy's `cos`, `sin` and `pow`
are glibc's. Each line is one case, its parts split by " ; ": the kind of case, then its
inputs, then AstroPy's results, every float written as Python's shortest text for it.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import numpy as np
from astropy.stats import (
    binom_conf_interval,
    circcorrcoef,
    circmean,
    circmoment,
    circstd,
    circvar,
    jackknife_stats,
    kuiper,
    kuiper_false_positive_probability,
    kuiper_two,
    poisson_conf_interval,
    rayleightest,
    vonmisesmle,
    vtest,
)


def words(values):
    """The numbers `values` as text."""
    return " ".join(repr(float(v)) for v in np.atleast_1d(values))


def integers(values):
    """The whole numbers `values` as text."""
    return " ".join(str(int(v)) for v in np.atleast_1d(values))


def angles(rng, n):
    """Angles in radians, clustered round a direction or spread over the circle."""
    if rng.random() < 0.5:
        return rng.vonmises(rng.uniform(-np.pi, np.pi), rng.choice([0.5, 2.0, 10.0]), n)
    return rng.uniform(-10.0, 10.0, n)


def circular_case(rng, out):
    """Every circular statistic of one set of angles, weighted or not."""
    n = int(rng.integers(2, 80))
    data = angles(rng, n)
    other = angles(rng, n)
    weights = None if rng.random() < 0.5 else rng.uniform(0.1, 3.0, n)
    keyword = {} if weights is None else {"weights": weights}
    p = float(rng.choice([2.0, 3.0, 0.5]))
    mu = float(rng.uniform(-np.pi, np.pi))
    results = [
        circmean(data, **keyword),
        circvar(data, **keyword),
        circstd(data, **keyword),
        circstd(data, method="circular", **keyword),
        *circmoment(data, p, False, **keyword),
        *circmoment(data, p, True, **keyword),
        rayleightest(data, **keyword),
        *vonmisesmle(data, **keyword),
        circcorrcoef(data, other, weights_alpha=weights, weights_beta=weights),
        vtest(data, mu, **keyword),
    ]
    given = "none" if weights is None else words(weights)
    inputs = f"{words(data)} ; {words(other)} ; {given} ; {p!r} {mu!r}"
    out.append(f"circular ; {inputs} ; {words(results)}")


def kuiper_case(rng, out):
    """Kuiper's test of a sample against the uniform distribution and against x², and of two
    samples against each other, with repeated values in some."""
    n = int(rng.integers(1, 60))
    data = rng.uniform(0.0, 1.0, n) ** rng.choice([1.0, 1.5, 3.0])
    other = rng.uniform(0.0, 1.0, int(rng.integers(1, 60)))
    if rng.random() < 0.3:
        data = np.round(data, 1)
        other = np.round(other, 1)
    results = [*kuiper(data), *kuiper(data, lambda x: x**2), *kuiper_two(data, other)]
    if any(isinstance(value, complex) for value in results):
        return  # AstroPy's probability is complex for an effective N below about 2
    out.append(f"kuiper ; {words(data)} ; {words(other)} ; {words(results)}")


def probability_case(rng, out):
    """The false positive probability across all four of Stephens's ranges."""
    n = int(rng.integers(1, 300))
    choices = [rng.uniform(0.0, 3.0 / n), rng.uniform(0.0, 2.0), rng.uniform(0.4, 1.0)]
    d = float(rng.choice(choices))
    d = min(d, 2.0)
    if 2.0 / n <= d < 3.0 / n and n > 140:
        return  # AstroPy's whole-number N ** (N - 2) overflows: OverflowError
    probability = float(kuiper_false_positive_probability(d, n))
    out.append(f"probability ; {d!r} {float(n)!r} ; {probability!r}")


def jackknife_case(rng, out):
    """The jackknife estimate of the mean and of the standard deviation."""
    n = int(rng.integers(1, 50))
    data = rng.normal(rng.uniform(-5, 5), rng.uniform(0.1, 3), n)
    level = float(rng.choice([0.95, 0.68, 0.5, 0.999]))
    results = []
    for statistic in [np.mean, np.std]:
        estimate, bias, error, interval = jackknife_stats(data, statistic, level)
        results += [estimate, bias, error, *interval]
    out.append(f"jackknife ; {words(data)} ; {level!r} ; {words(results)}")


def binomial_case(rng, out):
    """Every binomial interval for several counts of successes, the ends included."""
    n = rng.integers(1, 200, 6)
    k = np.array([0, n[1], *[int(rng.integers(0, m + 1)) for m in n[2:]]])
    level = float(rng.choice([0.68269, 0.95, 0.5, 0.999, 0.0, 1.0]))
    for interval in ["wilson", "wald", "jeffreys", "flat"]:
        bounds = binom_conf_interval(k, n, level, interval)
        out.append(
            f"binomial ; {interval} {level!r} ; {integers(k)} ; {integers(n)} ; "
            f"{words(bounds[0])} ; {words(bounds[1])}"
        )


def poisson_case(rng, out):
    """Every frequentist Poisson interval for several counts, 0 included."""
    n = np.array([0, *rng.integers(0, 2000, 5)])
    for interval in ["root-n", "root-n-0", "pearson", "sherpagehrels", "frequentist-confidence"]:
        sigma = float(rng.choice([1.0, 2.0, 3.0])) if interval == "frequentist-confidence" else 1.0
        bounds = poisson_conf_interval(n, interval, sigma)
        rows = f"{words(bounds[0])} ; {words(bounds[1])}"
        out.append(f"poisson ; {interval} {sigma!r} ; {integers(n)} ; {rows}")


def bayesian_case(rng, out):
    """The Kraft, Burrows and Nousek interval above a background."""
    n = int(rng.choice([rng.integers(1, 20), rng.integers(1, 200)]))
    b = float(np.round(rng.uniform(0.1, 1.5 * n + 5.0), 2))
    level = float(rng.choice([0.68, 0.9, 0.95, 0.99]))
    bounds = poisson_conf_interval(n, "kraft-burrows-nousek", background=b, confidence_level=level)
    out.append(f"bayesian ; {n} {b!r} {level!r} ; {words(bounds[:, 0])}")


def main():
    """Writes `statistics.txt` beside this script."""
    rng = np.random.default_rng(42093)
    out = []
    for _ in range(80):
        circular_case(rng, out)
    for _ in range(60):
        kuiper_case(rng, out)
    for _ in range(120):
        probability_case(rng, out)
    for _ in range(40):
        jackknife_case(rng, out)
    for _ in range(15):
        binomial_case(rng, out)
    for _ in range(10):
        poisson_case(rng, out)
    for _ in range(30):
        bayesian_case(rng, out)
    with open(__file__.replace("record.py", "statistics.txt"), "w") as file:
        file.write("\n".join(out) + "\n")


main()
