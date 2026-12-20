"""Record AstroPy 8.0.3's two-dimensional models for the tests of
`astrobaryon.modeling.models` (roadmap 4.2.7.1).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with AstroPy 8.0.3 and NumPy 2.5.5 installed. The variable turns off NumPy's AVX-512
code, whose `power`, `exp`, `sin` and `cos` can round the last bit differently from the C
library's, so every value is what NumPy gives on any other processor; the script checks that it
is off. It writes `models.txt` beside itself: 100 cases, 25 of each of `Gaussian1D`,
`Gaussian2D`, `Moffat2D` and `Const2D`, with random parameters at 1 to 20 random points, some
far enough out that the model underflows to zero. Per case five lines: `kind` and the
parameters in the order of `param_names`; the x values; the y values, or `None` for
`Gaussian1D`; the model's values there; and `fit_deriv` of the parameters at the points, one
parameter's row after another, or `None` for `Const2D`, which has none.

Every float is written with `repr`, so it reads back to the same bits.
"""

import math
from pathlib import Path

import astropy
import numpy as np
from astropy.modeling.models import Const2D, Gaussian1D, Gaussian2D, Moffat2D

HERE = Path(__file__).parent


def text(values):
    """The floats of `values`, in C order, each as `repr` writes it."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def parameters(rng, kind):
    """Random parameters for a model of `kind`, in the order of its `param_names`."""
    amplitude = float(rng.uniform(-5, 10))
    if kind == "Gaussian1D":
        return [amplitude, float(rng.uniform(-3, 3)), float(rng.uniform(0.05, 4))]
    if kind == "Gaussian2D":
        return [
            amplitude, float(rng.uniform(-3, 3)), float(rng.uniform(-3, 3)),
            float(rng.uniform(0.05, 4)), float(rng.uniform(0.05, 4)),
            float(rng.uniform(-2 * math.pi, 2 * math.pi)),
        ]
    if kind == "Moffat2D":
        return [
            amplitude, float(rng.uniform(-3, 3)), float(rng.uniform(-3, 3)),
            float(rng.choice([-1, 1]) * rng.uniform(0.1, 4)), float(rng.uniform(0.3, 6)),
        ]
    return [amplitude]


def cases(rng):
    """The lines of `models.txt`."""
    models = {
        "Gaussian1D": Gaussian1D, "Gaussian2D": Gaussian2D, "Moffat2D": Moffat2D,
        "Const2D": Const2D,
    }
    lines = []
    for kind, model_class in models.items():
        for _ in range(25):
            values = parameters(rng, kind)
            model = model_class(*values)
            n = int(rng.integers(1, 21))
            spread = float(rng.choice([2.0, 6.0, 40.0]))
            x = rng.uniform(-spread, spread, n)
            y = rng.uniform(-spread, spread, n)
            lines.append(" ".join([kind] + [repr(v) for v in values]))
            lines.append(text(x))
            if kind == "Gaussian1D":
                lines.append("None")
                lines.append(text(model(x)))
                lines.append(text(model.fit_deriv(x, *values)))
                continue
            lines.append(text(y))
            lines.append(text(model(x, y)))
            if kind == "Const2D":
                lines.append("None")
            else:
                lines.append(text(model.fit_deriv(x, y, *values)))
    return lines


def main():
    """Write `models.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    sample = np.random.default_rng(0).uniform(0, 1, 10000)
    assert all(sample**4 == [math.pow(x, 4.0) for x in sample]), "turn off NumPy's AVX-512"
    assert all(np.exp(-sample) == [math.exp(-x) for x in sample]), "turn off NumPy's AVX-512"
    rng = np.random.default_rng(42071)
    (HERE / "models.txt").write_text("\n".join(cases(rng)) + "\n")


if __name__ == "__main__":
    main()
