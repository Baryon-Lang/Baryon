"""Records AstroPy 8.0.3's Lomb-Scargle periodograms, models and false-alarm statistics for
`lombscargle.byn` to check AstroBaryon's against, in `lombscargle.txt`.

Run with AstroPy 8.0.3, NumPy 2.5 and SciPy 1.18 under
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR"`, so NumPy's `sin`, `cos`, `log`
and `pow` are glibc's. Each line is one case, its parts split by " ; ": the call, then its
inputs, then AstroPy's results, every float written as Python's shortest text for it, or
`error` and AstroPy's message.

The bootstrap cases draw their resamplings as AstroBaryon does, `floor(n * u)` for the
uniform draws `u` of NumPy's `Generator(Philox(key=seed))`, in place of AstroPy's PCG64.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import numpy as np
from astropy.timeseries import LombScargle
from astropy.timeseries.periodograms.lombscargle.implementations.mle import design_matrix

RNG = np.random.default_rng(20261219)


def words(values):
    """The floats `values` as text, or `none`."""
    if values is None:
        return "none"
    return " ".join(repr(float(v)) for v in np.atleast_1d(values))


def data(n, offset):
    """Times, values and errors (`None`, one for all, or one each) of a noisy sinusoid."""
    span = float(RNG.choice([1.0, 10.0, 100.0]))
    t = np.sort(RNG.uniform(0.0, span, n)) + offset
    frequency = RNG.uniform(0.5, 5.0) / span * n / 4.0
    y = 1.5 + np.sin(2 * np.pi * frequency * t + RNG.uniform(0, 6)) + RNG.normal(0, 0.5, n)
    kind = int(RNG.integers(0, 3))
    if kind == 0:
        return t, y, None, "none"
    if kind == 1:
        value = float(RNG.uniform(0.2, 2.0))
        return t, y, value, "one"
    dy = RNG.uniform(0.2, 2.0, n)
    return t, y, dy, "each"


def errors_text(dy):
    """`dy` as the recorder writes it."""
    return words(dy)


def condition(t, dy, frequency, fit_mean, nterms):
    """The largest condition number of the normal equations `X.T X` over `frequency`: how
    much any method's rounding can grow in the power, so the checker's bound scales by it."""
    if dy is not None:
        dy = np.broadcast_to(dy, t.shape)
    if nterms == 0 and not fit_mean:
        return 1.0
    worst = 1.0
    for f in np.atleast_1d(frequency):
        x = design_matrix(t, f, dy, bias=fit_mean, nterms=nterms)
        worst = max(worst, float(np.linalg.cond(x.T @ x)))
    return worst


def outcome(call):
    """The floats `call()` gives as text, or `error` and its message."""
    try:
        return words(call())
    except (ValueError, NotImplementedError, np.linalg.LinAlgError) as error:
        return f"error {error}"


def power_case(lines):
    """One `power` call with a random method and settings."""
    method = str(RNG.choice(["slow", "cython", "scipy", "chi2", "fast", "fastchi2"]))
    normalization = str(RNG.choice(["standard", "model", "log", "psd"]))
    fit_mean = bool(RNG.integers(0, 2))
    center = bool(RNG.integers(0, 2))
    nterms = int(RNG.integers(1, 4)) if method.endswith("chi2") else 1
    if method.endswith("chi2") and not fit_mean and RNG.integers(0, 8) == 0:
        nterms = 0
    n = int(RNG.choice([6, 12, 30, 80, 150]))
    n = max(n, 4 * (2 * nterms + 1))
    offset = float(RNG.choice([0.0, 0.0, 100.0, 59000.0]))
    t, y, dy, kind = data(n, offset)
    if method == "scipy":
        fit_mean = False
        if kind == "each":
            dy = None
            kind = "none"
    ls = LombScargle(t, y, dy, fit_mean=fit_mean, center_data=center, nterms=nterms)
    regular = method.startswith("fast") or RNG.integers(0, 2) == 0
    count = int(RNG.choice([1, 5, 30, 90]))
    if regular:
        f0 = ls.autofrequency()[0] * float(RNG.choice([1.0, 3.0]))
        if count == 1 and RNG.integers(0, 4) == 0:
            f0 = 0.0
        df = ls.autofrequency()[1] - ls.autofrequency()[0]
        frequency = f0 + df * np.arange(count)
    else:
        frequency = np.sort(RNG.uniform(0.01, 3.0, count)) * n / (t.max() - t.min() + 1e-300)
    use_fft = bool(RNG.integers(0, 4) != 0)
    algorithm = str(RNG.choice(["lra", "fasper"]))
    kwds = None
    if method.startswith("fast"):
        kwds = {"use_fft": use_fft, "algorithm": algorithm}
    result = outcome(
        lambda: ls.power(frequency, normalization=normalization, method=method, method_kwds=kwds)
    )
    call = f"power {method} {normalization} {fit_mean} {center} {nterms} {kind}"
    call += f" {use_fft} {algorithm}"
    lines.append(
        " ; ".join(
            [call, words(t), words(y), errors_text(dy), words(frequency), result,
             words(condition(t, dy, frequency, fit_mean, nterms))]
        )
    )


def auto_case(lines):
    """One `autopower` call with method `"auto"`, which picks AstroPy's method."""
    n = int(RNG.choice([5, 20, 60, 150]))
    offset = float(RNG.choice([0.0, 100.0]))
    t, y, dy, kind = data(n, offset)
    fit_mean = bool(RNG.integers(0, 2))
    nterms = int(RNG.choice([1, 1, 1, 2]))
    ls = LombScargle(t, y, dy, fit_mean=fit_mean, nterms=nterms)
    spp = float(RNG.choice([1.0, 2.0, 5.0]))
    nyquist = float(RNG.choice([1.0, 2.0]))
    low = None if RNG.integers(0, 2) else float(RNG.uniform(0.0, 1.0) / (t.max() - t.min()))
    span = t.max() - t.min()
    high = None if RNG.integers(0, 2) else float(RNG.uniform(0.5, 2.0) * n / span)
    frequency, power = ls.autopower(
        samples_per_peak=spp, nyquist_factor=nyquist, minimum_frequency=low,
        maximum_frequency=high,
    )
    limits = ls.autofrequency(
        samples_per_peak=spp, nyquist_factor=nyquist, minimum_frequency=low,
        maximum_frequency=high, return_freq_limits=True,
    )
    call = f"auto {fit_mean} {nterms} {kind} {spp!r} {nyquist!r} {low!r} {high!r}"
    lines.append(
        " ; ".join(
            [call, words(t), words(y), errors_text(dy), words(limits), words(frequency),
             words(power), words(condition(t, dy, frequency, fit_mean, nterms))]
        )
    )


def model_case(lines):
    """`model`, `model_parameters` and `offset` at one frequency."""
    fit_mean = bool(RNG.integers(0, 2))
    center = bool(RNG.integers(0, 2))
    nterms = int(RNG.integers(1, 4))
    n = max(int(RNG.choice([6, 20, 60])), 4 * (2 * nterms + 1))
    t, y, dy, kind = data(n, float(RNG.choice([0.0, 100.0])))
    ls = LombScargle(t, y, dy, fit_mean=fit_mean, center_data=center, nterms=nterms)
    frequency = float(RNG.uniform(0.1, 3.0) / (t.max() - t.min()))
    fit = np.linspace(t.min(), t.max(), 7)
    call = f"model {fit_mean} {center} {nterms} {kind} {frequency!r}"
    lines.append(
        " ; ".join(
            [call, words(t), words(y), errors_text(dy), words(fit),
             outcome(lambda: ls.model(fit, frequency)),
             outcome(lambda: ls.model_parameters(frequency)), words(ls.offset()),
             words(condition(t, dy, frequency, fit_mean, nterms))]
        )
    )


def statistics_case(lines):
    """The distribution, false-alarm probabilities and levels by one method."""
    n = int(RNG.choice([10, 40, 100]))
    t, y, dy, kind = data(n, float(RNG.choice([0.0, 100.0])))
    normalization = str(RNG.choice(["standard", "model", "log", "psd"]))
    fit_mean = bool(RNG.integers(0, 2))
    center = bool(RNG.integers(0, 2)) or fit_mean is False
    ls = LombScargle(t, y, dy, fit_mean=fit_mean, center_data=center,
                     normalization=normalization)
    method = str(RNG.choice(["single", "naive", "davies", "baluev"]))
    top = {"standard": 0.9, "model": 3.0, "log": 3.0, "psd": 12.0}[normalization]
    powers = np.sort(RNG.uniform(0.01, top, 5))
    probabilities = np.array([1e-6, 0.001, 0.01, 0.1, 0.5])
    maximum = None if RNG.integers(0, 2) else float(RNG.uniform(2.0, 8.0) * n / (t.max() - t.min()))
    call = f"stats {normalization} {fit_mean} {center} {kind} {method} {maximum!r}"
    lines.append(
        " ; ".join(
            [call, words(t), words(y), errors_text(dy), words(powers),
             words(probabilities),
             outcome(lambda: ls.distribution(powers)),
             outcome(lambda: ls.distribution(powers, cumulative=True)),
             outcome(lambda: ls.false_alarm_probability(
                 powers, method=method, maximum_frequency=maximum)),
             outcome(lambda: ls.false_alarm_level(
                 probabilities, method=method, maximum_frequency=maximum))]
        )
    )


class Draws:
    """AstroBaryon's resampling, standing in for `np.random.default_rng`."""

    def __init__(self, seed):
        self.generator = np.random.Generator(np.random.Philox(key=seed))

    def integers(self, low, high, size):
        return np.floor(high * self.generator.random(size)).astype(int)


def bootstrap_case(lines, seed):
    """`false_alarm_probability` and `false_alarm_level` by bootstrap, 20 resamplings."""
    n = int(RNG.choice([10, 30]))
    t, y, dy, kind = data(n, 0.0)
    ls = LombScargle(t, y, dy)
    powers = np.sort(RNG.uniform(0.05, 0.6, 4))
    probabilities = np.array([0.01, 0.2, 0.5, 0.9])
    kwds = {"n_bootstraps": 20, "random_seed": seed}
    original = np.random.default_rng
    np.random.default_rng = Draws
    try:
        fap = ls.false_alarm_probability(powers, method="bootstrap", method_kwds=kwds)
        level = ls.false_alarm_level(probabilities, method="bootstrap", method_kwds=kwds)
    finally:
        np.random.default_rng = original
    call = f"bootstrap {kind} {seed}"
    lines.append(
        " ; ".join(
            [call, words(t), words(y), errors_text(dy), words(powers),
             words(probabilities), words(fap), words(level)]
        )
    )


def main():
    lines = []
    for _ in range(220):
        power_case(lines)
    for _ in range(30):
        auto_case(lines)
    for _ in range(40):
        model_case(lines)
    for _ in range(60):
        statistics_case(lines)
    for seed in range(4):
        bootstrap_case(lines, seed + 7)
    with open("lombscargle.txt", "w") as file:
        file.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
