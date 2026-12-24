"""Record AstroPy 8.0.3's fits for the tests of `astrobaryon.modeling.fitting` (roadmap
4.2.7.1).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with AstroPy 8.0.3, NumPy 2.5.5 and SciPy 1.18 installed. The variable turns off NumPy's
AVX-512 code, whose `exp` and `power` can round the last bit differently from the C library's,
so every fit is what AstroPy gives on any other processor; the script checks that it is off. It
writes `fits.txt` beside itself, and `least_squares.txt` with as many fits by `LMLSQFitter` and
`DogBoxLSQFitter` (roadmap 4.2.19.14): 120 fits, half by `LevMarLSQFitter` and half by
`TRFLSQFitter`, of `Gaussian1D`, `Gaussian2D`, `Moffat2D` and `Const2D` to noisy data drawn
from a random model, from a start near it: on lines of points and on grids, with and without
weights, with fixed parameters, with bounds that bind, with few calls allowed, with
`estimate_jacobian`, with `filter_non_finite`, and with data that are not finite.

Per fit, eleven lines:

1. the fitter, the model, the form (`line`, `points` for a two-input model on a line of
   points, or `grid`), the grid's rows and columns, `maxiter`, `estimate_jacobian` and
   `filter_non_finite`, each 0 or 1;
2. the parameters at the start, in the order of `param_names`;
3. which are fixed, 0 or 1 each;
4. each parameter's lower bound, `None` for none; 5. each upper bound;
6. the x values; 7. the y values; 8. the z values, `None` for `Gaussian1D`; 9. the weights,
   or `None`; each array in C order;
10. `error` and AstroPy's message, or the fitted parameters;
11. the calls of the model, the calls of `fit_deriv` (`None` where none were counted), MINPACK's
    `ierr` or `least_squares`'s `status`, then `param_cov` in C order or `None`. For an error,
    `None`.

Every float is written with `repr`, so it reads back to the same bits.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import math
import warnings
from pathlib import Path

import astropy
import numpy as np
import scipy
from astropy.modeling import fitting
from astropy.modeling.models import Const2D, Gaussian1D, Gaussian2D, Moffat2D

HERE = Path(__file__).parent
MODELS = {
    "Gaussian1D": Gaussian1D, "Gaussian2D": Gaussian2D, "Moffat2D": Moffat2D,
    "Const2D": Const2D,
}


def text(values):
    """The floats of `values`, in C order, each as `repr` writes it, or `None`."""
    if values is None:
        return "None"
    return " ".join(repr(float(v)) for v in np.ravel(values))


def truth(rng, kind):
    """Random parameters for a model of `kind` that data are drawn from."""
    amplitude = float(rng.uniform(2, 50))
    if kind == "Gaussian1D":
        return [amplitude, float(rng.uniform(-2, 2)), float(rng.uniform(0.3, 2))]
    if kind == "Gaussian2D":
        return [
            amplitude, float(rng.uniform(3, 7)), float(rng.uniform(3, 7)),
            float(rng.uniform(0.8, 2.5)), float(rng.uniform(0.8, 2.5)),
            float(rng.uniform(-1.5, 1.5)),
        ]
    if kind == "Moffat2D":
        return [
            amplitude, float(rng.uniform(3, 7)), float(rng.uniform(3, 7)),
            float(rng.uniform(1.0, 3.0)), float(rng.uniform(1.5, 4.5)),
        ]
    return [amplitude]


def started(rng, values, kind):
    """A start near `values`: each parameter moved by up to a fifth of itself, or by up to
    0.3 for a centre, which may be near zero."""
    out = []
    for name, value in zip(MODELS[kind]().param_names, values):
        if name in ("mean", "x_mean", "y_mean", "x_0", "y_0", "theta"):
            out.append(value + float(rng.uniform(-0.3, 0.3)))
        else:
            out.append(value * float(rng.uniform(0.8, 1.2)))
    return out


def inputs(rng, kind, form):
    """The points of a fit: x, and y for a two-input model, as a line or a grid."""
    if kind == "Gaussian1D":
        n = int(rng.integers(8, 40))
        return np.sort(rng.uniform(-5, 5, n)), None, (1, n)
    if form == "grid":
        rows, columns = int(rng.integers(5, 14)), int(rng.integers(5, 14))
        y, x = np.mgrid[0:rows, 0:columns]
        return x.astype(float) * 10.0 / columns, y.astype(float) * 10.0 / rows, (rows, columns)
    n = int(rng.integers(20, 80))
    return rng.uniform(0, 10, n), rng.uniform(0, 10, n), (1, n)


def constrained(rng, model, kind, values, plan):
    """Fixes or bounds parameters of `model` as `plan` asks, moving the amplitude inside the
    bound it is given, as `least_squares` asks of a start."""
    names = model.param_names
    if plan == "fixed" and len(names) > 1:
        for name in rng.choice(names, size=int(rng.integers(1, len(names))), replace=False):
            getattr(model, name).fixed = True
    if plan == "bounds":
        top = values[0] * float(rng.uniform(0.7, 0.95))
        model.amplitude.value = min(model.amplitude.value, 0.9 * top)
        model.amplitude.bounds = (None, top)
        if len(names) > 1:
            other = names[int(rng.integers(1, len(names)))]
            value = getattr(model, other).value
            getattr(model, other).bounds = (value - 0.2, value + 0.2)


def case(rng, fitter_name, kind, plan):
    """The lines of one fit."""
    form = "line"
    if kind != "Gaussian1D":
        form = "grid" if rng.uniform() < 0.6 else "points"
    x, y, (rows, columns) = inputs(rng, kind, form)
    real = MODELS[kind](*truth(rng, kind))
    clean = real(x) if y is None else real(x, y)
    noise = float(rng.uniform(0.01, 0.1)) * real.amplitude.value
    data = clean + rng.normal(0, noise, clean.shape)
    weights = None
    if plan == "weights":
        weights = rng.uniform(0.5, 2.0, clean.shape)
    if plan in ("filter", "nonfinite"):
        data = data.copy()
        data.flat[int(rng.integers(0, data.size))] = np.nan
        if weights is None and rng.uniform() < 0.5:
            weights = rng.uniform(0.5, 2.0, clean.shape)
            weights.flat[int(rng.integers(0, data.size))] = np.inf
    model = MODELS[kind](*started(rng, list(real.parameters), kind))
    constrained(rng, model, kind, list(real.parameters), plan)
    start = list(model.parameters)
    maxiter = 5 if plan == "few" else 100
    estimate = plan == "estimate"
    keep = plan == "filter"
    fixed = [int(getattr(model, n).fixed) for n in model.param_names]
    lower = [getattr(model, n).bounds[0] for n in model.param_names]
    upper = [getattr(model, n).bounds[1] for n in model.param_names]
    head = [
        fitter_name, kind, form, str(rows), str(columns), str(maxiter), str(int(estimate)),
        str(int(keep)),
    ]
    lines = [
        " ".join(head), text(start), " ".join(str(f) for f in fixed),
        " ".join("None" if v is None else repr(float(v)) for v in lower),
        " ".join("None" if v is None else repr(float(v)) for v in upper),
    ]
    if kind == "Gaussian1D":
        lines += [text(x), text(data), "None", text(weights)]
    else:
        lines += [text(x), text(y), text(data), text(weights)]
    fitter = getattr(fitting, fitter_name)()
    try:
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            if kind == "Gaussian1D":
                fitted = fitter(
                    model, x, data, weights=weights, maxiter=maxiter,
                    estimate_jacobian=estimate, filter_non_finite=keep,
                )
            else:
                fitted = fitter(
                    model, x, y, data, weights=weights, maxiter=maxiter,
                    estimate_jacobian=estimate, filter_non_finite=keep,
                )
    except fitting.NonFiniteValueError as error:
        return lines + ["error " + str(error).replace("\n", "\\n"), "None"]
    info = fitter.fit_info
    if fitter_name == "LevMarLSQFitter":
        counts = [str(info["nfev"]), str(info.get("njev", "None")), str(info["ierr"])]
    else:
        counts = [str(info.nfev), str(info.njev), str(info.status)]
    cov = info["param_cov"]
    return lines + [text(fitted.parameters), " ".join(counts + [text(cov)])]


def main():
    """Write `fits.txt` and `least_squares.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    assert scipy.__version__.startswith("1.18"), scipy.__version__
    sample = np.random.default_rng(0).uniform(0, 1, 10000)
    assert all(sample**4 == [math.pow(x, 4.0) for x in sample]), "turn off NumPy's AVX-512"
    assert all(np.exp(-sample) == [math.exp(-x) for x in sample]), "turn off NumPy's AVX-512"
    files = (
        ("fits.txt", 20261220, ("LevMarLSQFitter", "TRFLSQFitter")),
        ("least_squares.txt", 20261224, ("LMLSQFitter", "DogBoxLSQFitter")),
    )
    for name, seed, fitters in files:
        (HERE / name).write_text("\n".join(fits(seed, fitters)) + "\n")


def fits(seed, fitters):
    """The lines of 60 fits by each of the `fitters`, drawn from `seed`."""
    rng = np.random.default_rng(seed)
    plans = ["plain", "plain", "weights", "fixed", "bounds", "few", "estimate", "filter"]
    lines = []
    for fitter_name in fitters:
        for k in range(60):
            kind = list(MODELS)[k % 4]
            plan = plans[(k // 4) % len(plans)]
            if k in (57, 58):
                plan = "nonfinite"
            found = case(rng, fitter_name, kind, plan)
            while seed != 20261220 and found[-1].startswith("100 "):
                # One that runs out of calls ends wherever its last bits led it: draw another.
                found = case(rng, fitter_name, kind, plan)
            lines += found
    return lines


if __name__ == "__main__":
    main()
