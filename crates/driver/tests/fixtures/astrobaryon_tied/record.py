"""Record AstroPy 8.0.3's fits with tied parameters for the tests of
`astrobaryon.modeling.fitting` (roadmap 4.2.7.2).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with AstroPy 8.0.3, NumPy 2.5.5 and SciPy 1.18 installed; the variable turns off NumPy's
AVX-512 code, as for `astrobaryon_fitting/record.py`, and the script checks that it is off. It
writes `ties.txt` beside itself: 48 fits, half by `LevMarLSQFitter` and half by `TRFLSQFitter`,
each with one of four ties, to noisy data drawn from a model that obeys the tie, from a start
near it, with and without weights, a fixed parameter, a bound and `estimate_jacobian`:

- `width`: two `Gaussian1D` added, `stddev_1` tied to `stddev_0`;
- `ratio`: two `Gaussian1D` added, `amplitude_1` tied to `0.5 * amplitude_0`;
- `doublet`: two `Gaussian1D` added, `mean_1` tied to `mean_0 + 2.0` and `stddev_1` to
  `stddev_0`;
- `elongated`: one `Gaussian2D`, `y_stddev` tied to `2.0 * x_stddev`. (Tied to `x_stddev`
  itself, a round spot, `theta` would change nothing and its fit would be arbitrary.)

Per fit, ten lines:

1. the fitter, the tie and `estimate_jacobian`, 0 or 1;
2. the parameters at the start, in the order of `param_names`;
3. which are fixed, 0 or 1 each;
4. each parameter's lower bound, `None` for none; 5. each upper bound;
6. the x values; 7. the y values of a `Gaussian2D`, or `None`; 8. the data; 9. the weights, or
   `None`;
10. the fitted parameters, the calls of the model, the calls of `fit_deriv` (`None` where none
    were counted) and MINPACK's `ierr` or `least_squares`'s `status`, then `param_cov` in C
    order, `;` between the parts.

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
from astropy.modeling.models import Gaussian1D, Gaussian2D

HERE = Path(__file__).parent
TIES = ["width", "ratio", "doublet", "elongated"]


def text(values):
    """The floats of `values`, in C order, each as `repr` writes it, or `None`."""
    if values is None:
        return "None"
    return " ".join(repr(float(v)) for v in np.ravel(values))


def tie(model, kind):
    """Ties the parameters of `model` as the tie `kind` does."""
    if kind == "width":
        model.stddev_1.tied = lambda m: m.stddev_0
    elif kind == "ratio":
        model.amplitude_1.tied = lambda m: 0.5 * m.amplitude_0
    elif kind == "doublet":
        model.mean_1.tied = lambda m: m.mean_0 + 2.0
        model.stddev_1.tied = lambda m: m.stddev_0
    else:
        model.y_stddev.tied = lambda m: 2.0 * m.x_stddev


def made(rng, kind, near=None):
    """A model of the tie `kind` that obeys it: random, or each parameter of `near` moved by
    up to a fifth of itself, by up to 0.3 for a centre."""

    def moved(value, centre):
        if near is None:
            return value
        if centre:
            return value + float(rng.uniform(-0.3, 0.3))
        return value * float(rng.uniform(0.8, 1.2))

    if kind == "elongated":
        if near is None:
            values = [
                float(rng.uniform(5, 50)), float(rng.uniform(3, 7)), float(rng.uniform(3, 7)),
                float(rng.uniform(0.8, 2.5)), 0.0, float(rng.uniform(-1.5, 1.5)),
            ]
            values[4] = 2.0 * values[3]
        else:
            values = list(near.parameters)
            values = [moved(v, i in (1, 2, 5)) for i, v in enumerate(values)]
        return Gaussian2D(*values)
    if near is None:
        first = [float(rng.uniform(5, 50)), float(rng.uniform(-3, -1)), float(rng.uniform(0.3, 1))]
        second = [float(rng.uniform(5, 50)), float(rng.uniform(0.5, 3)), float(rng.uniform(0.3, 1))]
        if kind in ("width", "doublet"):
            second[2] = first[2]
        if kind == "ratio":
            second[0] = 0.5 * first[0]
        if kind == "doublet":
            second[1] = first[1] + 2.0
        values = first + second
    else:
        values = [moved(v, i in (1, 4)) for i, v in enumerate(near.parameters)]
    return Gaussian1D(*values[:3]) + Gaussian1D(*values[3:])


def case(rng, fitter_name, kind, plan):
    """The lines of one fit."""
    real = made(rng, kind)
    if kind == "elongated":
        rows, columns = int(rng.integers(6, 12)), int(rng.integers(6, 12))
        y, x = np.mgrid[0:rows, 0:columns]
        x = np.ravel(x.astype(float) * 10.0 / columns)
        y = np.ravel(y.astype(float) * 10.0 / rows)
        clean = real(x, y)
    else:
        x = np.sort(rng.uniform(-5, 5, int(rng.integers(30, 60))))
        y = None
        clean = real(x)
    noise = float(rng.uniform(0.01, 0.05)) * float(np.max(clean))
    data = clean + rng.normal(0, noise, clean.shape)
    weights = rng.uniform(0.5, 2.0, clean.shape) if plan == "weights" else None
    model = made(rng, kind, real)
    names = model.param_names
    if plan == "fixed":
        getattr(model, names[0]).fixed = True
    if plan == "bounds":
        name = names[2]
        value = getattr(model, name).value
        getattr(model, name).bounds = (value * 0.9, value * 1.1)
    tie(model, kind)
    estimate = plan == "estimate"
    fixed = [int(getattr(model, n).fixed) for n in names]
    lower = [getattr(model, n).bounds[0] for n in names]
    upper = [getattr(model, n).bounds[1] for n in names]
    lines = [
        f"{fitter_name} {kind} {int(estimate)}", text(model.parameters),
        " ".join(str(f) for f in fixed),
        " ".join("None" if v is None else repr(float(v)) for v in lower),
        " ".join("None" if v is None else repr(float(v)) for v in upper),
        text(x), text(y), text(data), text(weights),
    ]
    fitter = getattr(fitting, fitter_name)()
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        if y is None:
            fitted = fitter(model, x, data, weights=weights, estimate_jacobian=estimate)
        else:
            fitted = fitter(model, x, y, data, weights=weights, estimate_jacobian=estimate)
    info = fitter.fit_info
    if fitter_name == "LevMarLSQFitter":
        counts = [str(info["nfev"]), str(info.get("njev", "None")), str(info["ierr"])]
    else:
        counts = [str(info.nfev), str(info.njev), str(info.status)]
    parts = [text(fitted.parameters), " ".join(counts), text(info["param_cov"])]
    return lines + [";".join(parts)]


def main():
    """Write `ties.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    assert scipy.__version__.startswith("1.18"), scipy.__version__
    sample = np.random.default_rng(0).uniform(0, 1, 10000)
    assert all(sample**4 == [math.pow(x, 4.0) for x in sample]), "turn off NumPy's AVX-512"
    assert all(np.exp(-sample) == [math.exp(-x) for x in sample]), "turn off NumPy's AVX-512"
    rng = np.random.default_rng(4272)
    plans = ["plain", "weights", "fixed", "bounds", "estimate", "plain"]
    lines = []
    for fitter_name in ("LevMarLSQFitter", "TRFLSQFitter"):
        for k in range(24):
            lines += case(rng, fitter_name, TIES[k % 4], plans[(k // 4) % len(plans)])
    (HERE / "ties.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
