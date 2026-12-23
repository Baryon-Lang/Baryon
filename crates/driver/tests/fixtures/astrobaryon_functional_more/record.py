"""Record AstroPy 8.0.3's values of the models of roadmap 4.2.7.8 for the tests of
`astrobaryon.modeling.models`.

Usage: python3 -I record.py, with the variables `../rounded/README.md` gives, so that AstroPy
runs on Baryon's correctly rounded functions.

It writes `models.txt` beside itself: 20 cases of each model, with random parameters at 1 to 20
random points, and the points where a model changes: a shape's middle and edge, a wave's largest
value and beyond, a power law far from its break and at negative points. Each model draws from
its own generator, seeded from its name, so adding a model leaves the others' cases as they were.
Per case five lines, as in `../astrobaryon_functional/record.py`: the model's name and its
parameters in the order of `param_names`; the x values; the y values, or `-` for a model of `x`
alone; the model's values there; and `fit_deriv` at the points, one parameter's row after another,
or `None` for a model without one. `Hermite1D` has its degree, domain (two NaNs for none) and
window before its coefficients. Every float is written with `repr`, so it reads back to the same
bits.
"""

import math
import zlib
from pathlib import Path

import astropy
import numpy as np
from astropy.modeling import models

HERE = Path(__file__).parent
CASES = 20


def text(values):
    """The floats of `values`, in C order, each as `repr` writes it."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def between(rng, *ranges):
    """One random number from each `(low, high)` of `ranges`."""
    return [float(rng.uniform(low, high)) for low, high in ranges]


def line(rng, low, high, *extra):
    """1 to 20 random points between `low` and `high`, then the points `extra`."""
    points = rng.uniform(low, high, int(rng.integers(1, 21)))
    return (np.concatenate([points, np.asarray(extra, dtype=float)]),)


def plane(rng, size, *extra):
    """1 to 20 random points of a square of half side `size`, then the points `extra`."""
    count = int(rng.integers(1, 21))
    x, y = rng.uniform(-size, size, count), rng.uniform(-size, size, count)
    more = np.asarray(extra, dtype=float).reshape(-1, 2)
    return np.concatenate([x, more[:, 0]]), np.concatenate([y, more[:, 1]])


def wave(rng):
    """Parameters and points for a wave."""
    return between(rng, (-5, 10), (0.05, 3), (-1, 1)), line(rng, -20, 20, 0.0)


def arc(rng):
    """Parameters and points for the inverse of a wave, some beyond its largest value."""
    p = between(rng, (0.5, 10), (0.05, 3), (-1, 1))
    return p, line(rng, -1.2 * p[0], 1.2 * p[0], 0.0, p[0])


def growth(rng):
    """Parameters and points for `Exponential1D`, with `tau` of either sign."""
    p = between(rng, (-5, 10), (0.5, 8))
    return [p[0], p[1] * float(rng.choice([-1, 1]))], line(rng, -10, 20, 0.0)


def logarithm(rng):
    """Parameters and points for `Logarithmic1D`, 0 and a negative one among them."""
    p = between(rng, (-5, 10), (0.1, 8))
    return p, line(rng, 0.01, 50, p[1], 0.0, -1.0)


def redshift(rng):
    """Parameters and points for `RedshiftScaleFactor`."""
    return between(rng, (-0.5, 10)), line(rng, 100, 10000)


def bend(rng):
    """Parameters and points for `SmoothlyBrokenPowerLaw1D`, on both sides of the distance where
    it takes one power alone, at the break, at 0 and at a negative point."""
    p = between(rng, (0.1, 10), (0.5, 50), (-3, 3), (-3, 3), (0.01, 2))
    far = [p[1] * math.exp(s * p[4]) for s in (-31, -29, 29, 31)]
    return p, line(rng, 0.01, 200, p[1], *far, 0.0, -1.0)


def schechter(rng):
    """Parameters and points for `Schechter1D`."""
    return between(rng, (0.001, 5), (-23, -18), (-2, 1)), line(rng, -26, -12)


def king(rng):
    """Parameters and points for `KingProjectedAnalytic1D`, inside the cluster and out."""
    p = between(rng, (0.1, 100), (0.1, 5), (5, 20))
    return p, line(rng, -2, 25, 0.0, p[2])


def plummer(rng):
    """Parameters and points for `Plummer1D`."""
    return between(rng, (0.1, 1000), (0.1, 10)), line(rng, 0, 30, 0.0)


def drude(rng):
    """Parameters and points for `Drude1D`, with its peak among the points."""
    p = between(rng, (-5, 10), (0.5, 20), (0.05, 5))
    return p, line(rng, 0.1, 30, p[1])


def ricker(rng):
    """Parameters and points for `RickerWavelet1D`, with its peak among the points."""
    p = between(rng, (-5, 10), (-3, 3), (0.1, 5))
    return p, line(rng, -15, 15, p[1])


def hermite(rng):
    """Settings and points for `Hermite1D`: the degree, the domain, the window and the
    coefficients."""
    degree = int(rng.integers(0, 7))
    low = between(rng, (-10, 5), (0.5, 10), (-10, 5), (0.5, 10))
    domain = [low[0], low[0] + low[1]] if rng.uniform() < 0.5 else [math.nan, math.nan]
    window = [low[2], low[2] + low[3]]
    coefficients = [float(c) for c in rng.uniform(-5, 5, degree + 1)]
    return [float(degree)] + domain + window + coefficients, line(rng, -10, 10)


def disk(rng):
    """Parameters and points for `Disk2D`, with its middle and an edge."""
    p = between(rng, (-5, 10), (-3, 3), (-3, 3), (0.1, 5))
    return p, plane(rng, 8, (p[1], p[2]), (p[1] + p[3], p[2]))


def ring(rng):
    """Parameters and points for `Ring2D`, with its middle and both edges."""
    p = between(rng, (-5, 10), (-3, 3), (-3, 3), (0, 4), (0, 4))
    return p, plane(rng, 8, (p[1], p[2]), (p[1] + p[3], p[2]), (p[1], p[2] - (p[3] + p[4])))


def trapezoid(rng):
    """Parameters and points for `TrapezoidDisk2D`, with its middle and both edges."""
    p = between(rng, (0.5, 10), (-3, 3), (-3, 3), (0.1, 4), (0.5, 5))
    foot = p[3] + p[0] / p[4]
    return p, plane(rng, 10, (p[1], p[2]), (p[1] + p[3], p[2]), (p[1], p[2] + foot))


def ellipse(rng):
    """Parameters and points for `Ellipse2D`, with its middle."""
    p = between(rng, (-5, 10), (-3, 3), (-3, 3), (0.5, 6), (0.5, 6), (-4, 4))
    return p, plane(rng, 7, (p[1], p[2]))


def lorentz(rng):
    """Parameters and points for `Lorentz2D`, with its peak."""
    p = between(rng, (-5, 10), (-3, 3), (-3, 3), (0.1, 5))
    return p, plane(rng, 12, (p[1], p[2]))


def sersic(rng):
    """Parameters and points for `GeneralSersic2D`, with its middle."""
    p = between(rng, (-5, 10), (0.5, 10), (0.5, 8), (-3, 3), (-3, 3), (0, 0.8), (-4, 4), (-1, 2))
    return p, plane(rng, 30, (p[3], p[4]))


# Each model's name and how to draw its parameters and points.
DRAWS = {
    "Sine1D": wave,
    "Cosine1D": wave,
    "Tangent1D": wave,
    "ArcSine1D": arc,
    "ArcCosine1D": arc,
    "ArcTangent1D": arc,
    "Exponential1D": growth,
    "Logarithmic1D": logarithm,
    "RedshiftScaleFactor": redshift,
    "SmoothlyBrokenPowerLaw1D": bend,
    "Schechter1D": schechter,
    "KingProjectedAnalytic1D": king,
    "Plummer1D": plummer,
    "Drude1D": drude,
    "RickerWavelet1D": ricker,
    "Hermite1D": hermite,
    "Disk2D": disk,
    "Ring2D": ring,
    "TrapezoidDisk2D": trapezoid,
    "Ellipse2D": ellipse,
    "Lorentz2D": lorentz,
    "RickerWavelet2D": disk,
    "GeneralSersic2D": sersic,
}


def model_of(kind, values):
    """The model `kind` with the parameters `values`."""
    if kind != "Hermite1D":
        return getattr(models, kind)(*values)
    domain = None if math.isnan(values[1]) else tuple(values[1:3])
    model = models.Hermite1D(int(values[0]), domain=domain, window=tuple(values[3:5]))
    model.parameters = values[5:]
    return model


def cases():
    """The lines of `models.txt`."""
    lines = []
    for kind, draw in DRAWS.items():
        rng = np.random.default_rng(zlib.crc32(kind.encode()))
        for _ in range(CASES):
            values, inputs = draw(rng)
            model = model_of(kind, values)
            lines.append(" ".join([kind] + [repr(v) for v in values]))
            lines.append(text(inputs[0]))
            lines.append(text(inputs[1]) if len(inputs) == 2 else "-")
            lines.append(text(model(*inputs)))
            if model.fit_deriv is None:
                lines.append("None")
            else:
                derivatives = np.asarray(model.fit_deriv(*inputs, *model.parameters))
                if not model.col_fit_deriv:
                    derivatives = derivatives.T
                lines.append(text(derivatives))
    return lines


def main():
    """Write `models.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    with np.errstate(all="ignore"):
        (HERE / "models.txt").write_text("\n".join(cases()) + "\n")


if __name__ == "__main__":
    main()
