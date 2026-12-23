"""Records AstroPy 8.0.3's multiband Lomb-Scargle periodograms and models for `multiband.byn`
to check AstroBaryon's against, in `multiband.txt`.

Run with AstroPy 8.0.3, NumPy 2.5 and SciPy 1.18 on Baryon's correctly rounded functions in
place of the C library's: `../rounded/README.md` gives the variables to set. Each line is one
case, its parts split by " ; ": the call and its settings, the times, the values, the bands, the
errors, the frequencies or the model's times, AstroPy's result, and the fit's condition number.
Every float is written as Python's shortest text for it.

AstroPy's `model` looks a band's mean up by the band's place among the observations, so it adds
the wrong mean unless the observations begin with one of each band in sorted order. The model
cases here begin so, where AstroPy's answer is the fit it means to give.
"""

import numpy as np
from astropy.timeseries import LombScargleMultiband
from astropy.timeseries.periodograms.lombscargle_multiband.implementations.mle import (
    construct_regularization,
    design_matrix,
)

RNG = np.random.default_rng(20261223)
NAMES = ["g", "r", "i", "z", "Ks", "u"]


def words(values):
    """The floats `values` as text, or `none`."""
    if values is None:
        return "none"
    return " ".join(repr(float(v)) for v in np.atleast_1d(values))


def data(ordered):
    """Times, values, bands and errors (`None`, one for all, or one each) of a noisy sinusoid
    whose size, phase and mean differ with the band; with `ordered`, the first observations are
    one of each band in sorted order."""
    count = int(RNG.integers(1, 5))
    names = np.sort(RNG.choice(NAMES, count, replace=False))
    n = int(RNG.choice([12, 16, 24])) * count
    span = float(RNG.choice([1.0, 10.0, 100.0]))
    t = RNG.uniform(0.0, span, n) + float(RNG.choice([0.0, 0.0, 100.0]))
    place = np.concatenate([np.arange(count), RNG.integers(0, count, n - count)])
    if not ordered:
        # Every band keeps at least ten observations, in a random order.
        place = RNG.permutation(np.concatenate([np.tile(np.arange(count), 10), place]))[:n]
    size, phase = RNG.uniform(0.5, 2.0, count), RNG.uniform(0, 1, count)
    mean = RNG.uniform(5, 20, count)
    frequency = RNG.uniform(0.5, 5.0) / span
    y = mean[place] + size[place] * np.sin(2 * np.pi * frequency * t + phase[place])
    y = y + RNG.normal(0, 0.2, n)
    kind = int(RNG.integers(0, 3))
    dy = [None, float(RNG.uniform(0.2, 2.0)), RNG.uniform(0.2, 2.0, n)][kind]
    return t, y, names[place], dy, span


def condition(ls, frequency):
    """The largest condition number of the regularized normal equations over `frequency`, over
    the singular values that count: how much rounding can grow in the fit."""
    worst = 1.0
    dy = np.ones(len(ls.t)) if ls.dy is None else ls.dy
    for f in np.atleast_1d(frequency):
        x = design_matrix(ls.t, ls.bands, f, dy, ls.nterms_base, ls.nterms_band)
        m = x.T @ x
        held = construct_regularization(
            ls.bands, ls.nterms_base, ls.nterms_band, ls.reg_base, ls.reg_band
        )
        m = m + np.diag(np.ones(len(m)) * held * (np.trace(m) if ls.regularize_by_trace else 1.0))
        s = np.linalg.svd(m, compute_uv=False)
        s = s[s > 2.220446049250313e-16 * len(s) * s[0]]
        worst = max(worst, float(s[0] / s[-1]))
    return worst


def built(ordered, harmonics):
    """A `LombScargleMultiband` of random data and settings, its case's words, and its span."""
    t, y, bands, dy, span = data(ordered)
    settings = {
        "nterms_base": int(RNG.choice(harmonics)),
        "nterms_band": int(RNG.choice([0, 1, 1, 2])),
        "reg_base": None if RNG.integers(0, 3) else float(RNG.choice([1e-8, 1e-4])),
        "reg_band": float(RNG.choice([1e-6, 1e-6, 1e-3])),
        "regularize_by_trace": bool(RNG.integers(0, 4)),
        "center_data": bool(RNG.integers(0, 4)),
        "fit_mean": bool(RNG.integers(0, 4)),
    }
    if settings["nterms_base"] == 0 and settings["nterms_band"] == 0:
        settings["nterms_band"] = 1
    ls = LombScargleMultiband(t, y, bands, dy, **settings)
    shown = [words(t), words(y), " ".join(bands), words(dy)]
    return ls, " ".join(str(v) for v in settings.values()), shown, span


def power_case(lines, method):
    """One `power` call by `method`."""
    ls, settings, shown, span = built(False, [0, 1, 1, 2] if method == "flexible" else [1, 1, 2])
    count = int(RNG.choice([1, 5, 30]))
    frequency = np.sort(RNG.uniform(0.2, 12.0, count)) / span
    normalization, sb_method = "standard", "auto"
    if method == "fast":
        normalization = str(RNG.choice(["standard", "standard", "model", "log", "psd"]))
        sb_method = str(RNG.choice(["auto", "chi2"] if ls.nterms_base > 1 else ["auto", "slow"]))
    power = ls.power(frequency, method, sb_method, normalization)
    scale = condition(ls, frequency)
    call = f"power {method} {sb_method} {normalization} {settings}"
    lines.append(" ; ".join([call, *shown, words(frequency), words(power), words(scale)]))


def zero_case(lines):
    """A `power` call at the frequency 0, whose fit is singular: AstroPy's shortest solution.
    The data is not centred, since a constant removes nothing from centred data."""
    ls, settings, shown, _ = built(False, [1, 2])
    ls.reg_base, ls.center_data = None, False
    changed = settings.split(" ")
    changed[2], changed[5] = "None", "False"
    call = f"power flexible auto standard {' '.join(changed)}"
    power = ls.power(np.array([0.0]))
    lines.append(
        " ; ".join([call, *shown, words(0.0), words(power), words(condition(ls, 0.0))])
    )


def grid_case(lines):
    """One `autofrequency` grid."""
    ls, settings, shown, _ = built(False, [1])
    peak, nyquist = float(RNG.choice([1.0, 3.0, 5.0])), float(RNG.choice([1.0, 2.0]))
    grid = ls.autofrequency(samples_per_peak=peak, nyquist_factor=nyquist)
    call = f"grid {peak!r} {nyquist!r} none {settings}"
    lines.append(" ; ".join([call, *shown, "none", words(grid), "1.0"]))


def model_case(lines):
    """One frequency's `model`, `model_parameters` and `offset`, a line each."""
    ls, settings, shown, span = built(True, [0, 1, 1, 2])
    frequency = float(RNG.uniform(0.5, 8.0) / span)
    times = RNG.uniform(0.0, span, 7) + ls.t.min()
    scale = words(condition(ls, frequency))
    results = {
        "model": ls.model(times, frequency).ravel(),
        "parameters": ls.model_parameters(frequency),
        "offset": np.broadcast_to(ls.offset(), ls.t.shape),
    }
    for kind, values in results.items():
        call = f"{kind} {frequency!r} none none {settings}"
        lines.append(" ; ".join([call, *shown, words(times), words(values), scale]))


def main():
    """Writes `multiband.txt`."""
    lines = []
    for _ in range(80):
        power_case(lines, "flexible")
    for _ in range(50):
        power_case(lines, "fast")
    for _ in range(12):
        zero_case(lines)
    for _ in range(12):
        grid_case(lines)
    for _ in range(40):
        model_case(lines)
    with open("multiband.txt", "w", encoding="utf-8") as file:
        file.write("\n".join(lines) + "\n")


main()
