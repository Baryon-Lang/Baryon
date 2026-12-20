"""Record AstroPy 8.0.3's compound models for the tests of `astrobaryon.modeling.models`
(roadmap 4.2.7.5).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with AstroPy 8.0.3 and NumPy 2.5.5 installed. The variable turns off NumPy's AVX-512
code, whose `power`, `exp` and `log` can round the last bit differently from the C library's,
so every value is what NumPy gives on any other processor; the script checks that it is off.
It writes `compound.txt` beside itself: 200 compound models of 2 to 6 one-input models joined
by `+`, `-`, `*`, `/` and `**` in random trees, with random parameters, at 1 to 20 random
points. The models are every one-input model of `astrobaryon.modeling.models` whose values
are AstroPy's bits on every platform's glibc: all but `Voigt1D` and `Sersic1D`, whose special
functions are Baryon's own and are tested on their own. Per case four lines: the model in
postfix order, each model as its name, a colon and its parameters joined by commas (a
polynomial's degree first, then its coefficients) and each operator as itself; the points; the
model's values there; and `fit_deriv` of its parameters at the points, one parameter's row
after another, or `None` where AstroPy gives none.

Every float is written with `repr`, so it reads back to the same bits.
"""

import os
from pathlib import Path

import astropy
import numpy as np
from astropy.modeling import models

HERE = Path(__file__).parent
CASES = 200
OPERATORS = ["+", "-", "*", "/", "**"]


def text(values):
    """The floats of `values`, in C order, each as `repr` writes it."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def leaf(rng):
    """A random one-input model and its token."""
    kind = str(rng.choice([
        "Gaussian1D", "Lorentz1D", "Moffat1D", "Const1D", "Linear1D", "PowerLaw1D",
        "BrokenPowerLaw1D", "ExponentialCutoffPowerLaw1D", "LogParabola1D", "Box1D",
        "Trapezoid1D", "Polynomial1D", "Chebyshev1D", "Legendre1D",
    ]))
    if kind in ("Polynomial1D", "Chebyshev1D", "Legendre1D"):
        degree = int(rng.integers(0, 4))
        coefficients = [float(c) for c in rng.uniform(-2, 2, degree + 1)]
        model = getattr(models, kind)(degree, **{f"c{i}": c for i, c in enumerate(coefficients)})
        return model, f"{kind}:{degree}," + ",".join(repr(c) for c in coefficients)
    model = getattr(models, kind)()
    values = []
    for name in model.param_names:
        if name in ("stddev", "fwhm", "gamma", "width", "x_cutoff", "alpha_1", "alpha_2"):
            value = float(rng.uniform(0.3, 3.0))
        elif name in ("x_0", "mean", "x_break"):
            value = float(rng.uniform(0.5, 3.0))
        elif name in ("alpha", "beta", "slope"):
            value = float(rng.uniform(0.2, 2.0))
        else:
            value = float(rng.uniform(-2.0, 4.0))
        setattr(model, name, value)
        values.append(value)
    return model, f"{kind}:" + ",".join(repr(v) for v in values)


def tree(rng, count):
    """A random compound of `count` models, and its postfix tokens."""
    if count == 1:
        model, token = leaf(rng)
        return model, [token]
    left_count = int(rng.integers(1, count))
    left, left_tokens = tree(rng, left_count)
    right, right_tokens = tree(rng, count - left_count)
    operator = str(rng.choice(OPERATORS, p=[0.3, 0.2, 0.25, 0.15, 0.1]))
    joined = {
        "+": lambda: left + right, "-": lambda: left - right, "*": lambda: left * right,
        "/": lambda: left / right, "**": lambda: left ** right,
    }[operator]()
    return joined, left_tokens + right_tokens + [operator]


def main():
    """Write `compound.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert "AVX512_SPR" in os.environ.get("NPY_DISABLE_CPU_FEATURES", "")
    rng = np.random.default_rng(4275)
    lines = []
    with np.errstate(all="ignore"):
        for _ in range(CASES):
            model, tokens = tree(rng, int(rng.integers(2, 7)))
            x = rng.uniform(0.2, 4.0, int(rng.integers(1, 21)))
            derivative = model.fit_deriv
            rows = "None"
            if derivative is not None:
                rows = text(np.asarray(derivative(x, *model.parameters)))
            lines += [" ".join(tokens), text(x), text(model(x)), rows]
    (HERE / "compound.txt").write_text("\n".join(lines) + "\n")


main()
