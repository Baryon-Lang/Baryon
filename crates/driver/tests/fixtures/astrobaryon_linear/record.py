"""Record AstroPy 8.0.3's `LinearLSQFitter` for the tests of `astrobaryon.modeling.fitting`
(roadmap 4.2.7.3).

Usage: python3 -I record.py

Run it with AstroPy 8.0.3 and NumPy 2.5.5 installed. It writes `fits.txt` beside itself: 10
fits of each linear model, a model with random coefficients plus noise at 20 to 60 random
points, with weights in half of them and one coefficient held fixed in a third. The
one-dimensional polynomials of the Chebyshev and Legendre kinds start without a domain half the
time, so the fit gives them the range of the points, and otherwise have their points within
their domain. Per fit six lines: the model's name, the
place of its fixed coefficient (-1 for none), its settings (as `astrobaryon_functional`'s
`record.py` writes them) and its starting coefficients; the x values; the y values, or `-` for
a model of `x` alone; the measured values; the weights, or `-`; and the fitted coefficients
followed by a polynomial's fitted domains, two values each, NaN for none.

Every float is written with `repr`, so it reads back to the same bits.
"""

import math
import sys
import zlib
from pathlib import Path

import astropy
import numpy as np
from astropy.modeling import fitting, models

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parent / "astrobaryon_functional"))
from record import maybe_span, polynomial_model, span  # noqa: E402

FITS = 10


def text(values):
    """The floats of `values`, in C order, each as `repr` writes it."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def settings(kind, rng):
    """The settings and starting coefficients of a random model `kind`, and its coefficient
    count."""
    if kind in ("Polynomial1D", "Chebyshev1D", "Legendre1D"):
        degree = int(rng.integers(0, 5 if kind == "Polynomial1D" else 7))
        domain = [-1.0, 1.0] if kind == "Polynomial1D" else maybe_span(rng)
        values = [float(degree)] + domain + [-1.0, 1.0]
        count = degree + 1
    elif kind == "Polynomial2D":
        degree = int(rng.integers(0, 4))
        values = [float(degree), -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0]
        count = (degree + 1) * (degree + 2) // 2
    elif kind in ("Chebyshev2D", "Legendre2D"):
        x_degree, y_degree = int(rng.integers(0, 3)), int(rng.integers(0, 3))
        values = [float(x_degree), float(y_degree)] + maybe_span(rng) + span(rng)
        values += maybe_span(rng) + span(rng)
        count = (x_degree + 1) * (y_degree + 1)
    else:
        values = []
        count = {"Const1D": 1, "Linear1D": 2, "Planar2D": 3}[kind]
    return values + [float(c) for c in rng.uniform(-3, 3, count)], count


def ranges(kind, values):
    """Where the points of a fit lie: within a series' domain where it has one, as in a fit
    that is well posed, within (-3, 3) for `Polynomial1D` and `Polynomial2D`, whose powers are not scaled, and
    within (-10, 10) otherwise."""
    if kind == "Polynomial1D":
        return (-3.0, 3.0), None
    if kind == "Polynomial2D":
        return (-3.0, 3.0), (-3.0, 3.0)
    plain = (-10.0, 10.0)
    if kind in ("Chebyshev1D", "Legendre1D"):
        return (plain if math.isnan(values[1]) else tuple(values[1:3])), None
    if kind in ("Chebyshev2D", "Legendre2D"):
        x_span = plain if math.isnan(values[2]) else tuple(values[2:4])
        y_span = plain if math.isnan(values[6]) else tuple(values[6:8])
        return x_span, y_span
    return plain, plain


def model_of(kind, values, count):
    """The model `kind` of the settings and coefficients `values`."""
    if kind in ("Const1D", "Linear1D", "Planar2D"):
        return getattr(models, kind)(*values)
    model = polynomial_model(kind, values)
    model.parameters = values[len(values) - count:]
    return model


def domains(model):
    """The model's domains after the fit, two values each, NaN for none."""
    if not hasattr(model, "domain") and not hasattr(model, "x_domain"):
        return []
    names = ["domain"] if hasattr(model, "domain") else ["x_domain", "y_domain"]
    out = []
    for name in names:
        value = getattr(model, name, None)
        out += [math.nan, math.nan] if value is None else [float(v) for v in value]
    return out


def fits():
    """The lines of `fits.txt`."""
    lines = []
    kinds = ("Const1D", "Linear1D", "Planar2D", "Polynomial1D", "Chebyshev1D", "Legendre1D",
             "Polynomial2D", "Chebyshev2D", "Legendre2D")
    for kind in kinds:
        rng = np.random.default_rng(zlib.crc32(kind.encode()))
        for number in range(FITS):
            values, count = settings(kind, rng)
            truth = model_of(kind, values, count)
            size = int(rng.integers(20, 61))
            two = kind.endswith("2D")
            x_span, y_span = ranges(kind, values)
            x = rng.uniform(*x_span, size)
            y = rng.uniform(*y_span, size) if two else None
            inputs = (x, y) if two else (x,)
            measured = truth(*inputs) + rng.normal(0, 0.1, size)
            weights = rng.uniform(0.5, 2, size) if number % 2 == 1 else None
            start = model_of(kind, values, count)
            start.parameters = start.parameters * 0.5
            fixed = int(rng.integers(0, count)) if number % 3 == 2 else -1
            if fixed >= 0:
                start.fixed[start.param_names[fixed]] = True
            fitted = fitting.LinearLSQFitter()(start, *inputs, measured, weights=weights)
            head = [kind, str(fixed)] + [repr(v) for v in values[:len(values) - count]]
            lines.append(" ".join(head + [repr(float(v)) for v in start.parameters]))
            lines.append(text(x))
            lines.append(text(y) if two else "-")
            lines.append(text(measured))
            lines.append(text(weights) if weights is not None else "-")
            lines.append(text(list(fitted.parameters) + domains(fitted)))
    return lines


def main():
    """Write `fits.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    (HERE / "fits.txt").write_text("\n".join(fits()) + "\n")


if __name__ == "__main__":
    main()
