"""Record AstroPy 8.0.3's functional models for the tests of `astrobaryon.modeling.models`
(roadmap 4.2.7.3).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with AstroPy 8.0.3 and NumPy 2.5.5 installed. The variable turns off NumPy's AVX-512
code, whose `power`, `exp` and `log` can round the last bit differently from the C library's,
so every value is what NumPy gives on any other processor; the script checks that it is off.
It writes `models.txt` beside itself: 20 cases of each model, with random parameters at 1 to
20 random points, and the points where a model's pieces meet: a box's edges or corners, a
trapezoid's corners, a broken power law's break, a disk's or a profile's middle. Each
model draws from its own generator, seeded from its name, so adding a model leaves the others'
cases as they were. Per case five lines: the model's name and its parameters in the order of
`param_names`; the x values; the y values, or `-` for a model of `x` alone; the model's values
there; and `fit_deriv` of the parameters at the points, one parameter's row after another, or
`None` for a model without one.

Every float is written with `repr`, so it reads back to the same bits.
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


def amplitude(rng):
    """A random amplitude, of either sign."""
    return float(rng.uniform(-5, 10))


def points(rng, low, high):
    """1 to 20 random points between `low` and `high`."""
    return rng.uniform(low, high, int(rng.integers(1, 21)))


def lorentz(rng):
    """Parameters and points for `Lorentz1D`."""
    p = [amplitude(rng), float(rng.uniform(-3, 3)), float(rng.uniform(0.05, 4))]
    return p, points(rng, -20, 20)


def moffat(rng):
    """Parameters and points for `Moffat1D`, with `gamma` of either sign."""
    gamma = float(rng.choice([-1, 1]) * rng.uniform(0.1, 4))
    p = [amplitude(rng), float(rng.uniform(-3, 3)), gamma, float(rng.uniform(0.3, 6))]
    return p, points(rng, -20, 20)


def const(rng):
    """Parameters and points for `Const1D`."""
    return [amplitude(rng)], points(rng, -20, 20)


def linear(rng):
    """Parameters and points for `Linear1D`."""
    return [float(rng.uniform(-4, 4)), float(rng.uniform(-10, 10))], points(rng, -20, 20)


def box(rng):
    """Parameters and points for `Box1D`, with its two edges among the points."""
    p = [amplitude(rng), float(rng.uniform(-3, 3)), float(rng.uniform(0.1, 5))]
    edges = [p[1] - p[2] / 2.0, p[1] + p[2] / 2.0]
    return p, np.concatenate([points(rng, -6, 6), edges])


def trapezoid(rng):
    """Parameters and points for `Trapezoid1D`, with the four points where its pieces meet."""
    p = [float(rng.uniform(0.5, 10)), float(rng.uniform(-3, 3)), float(rng.uniform(0.1, 5)),
         float(rng.uniform(0.2, 5))]
    x2, x3 = p[1] - p[2] / 2.0, p[1] + p[2] / 2.0
    edges = [x2 - p[0] / p[3], x2, x3, x3 + p[0] / p[3]]
    return p, np.concatenate([points(rng, -12, 12), edges])


def power(rng):
    """Parameters and points for `PowerLaw1D`, at positive points."""
    p = [amplitude(rng), float(rng.uniform(0.5, 5)), float(rng.uniform(-3, 3))]
    return p, points(rng, 0.1, 50)


def broken(rng):
    """Parameters and points for `BrokenPowerLaw1D`, with the break among the points."""
    p = [amplitude(rng), float(rng.uniform(1, 20)), float(rng.uniform(-3, 3)),
         float(rng.uniform(-3, 3))]
    return p, np.concatenate([points(rng, 0.1, 50), [p[1]]])


def cutoff(rng):
    """Parameters and points for `ExponentialCutoffPowerLaw1D`."""
    p = [amplitude(rng), float(rng.uniform(0.5, 5)), float(rng.uniform(-3, 3)),
         float(rng.uniform(1, 100))]
    return p, points(rng, 0.1, 50)


def parabola(rng):
    """Parameters and points for `LogParabola1D`."""
    p = [amplitude(rng), float(rng.uniform(0.5, 5)), float(rng.uniform(-3, 3)),
         float(rng.uniform(-1, 1))]
    return p, points(rng, 0.1, 50)


def sersic(rng):
    """Parameters and points for `Sersic1D`, at radii from 0."""
    p = [amplitude(rng), float(rng.uniform(0.5, 10)), float(rng.uniform(0.5, 8))]
    return p, np.concatenate([[0.0], points(rng, 0, 40)])


def plane_points(rng, low, high):
    """1 to 20 random points `(x, y)`, each coordinate between `low` and `high`."""
    count = int(rng.integers(1, 21))
    return rng.uniform(low, high, count), rng.uniform(low, high, count)


def box2d(rng):
    """Parameters and points for `Box2D`, with its four corners among the points."""
    p = [amplitude(rng), float(rng.uniform(-3, 3)), float(rng.uniform(-3, 3)),
         float(rng.uniform(0.1, 5)), float(rng.uniform(0.1, 5))]
    x, y = plane_points(rng, -6, 6)
    edges_x = [p[1] - p[3] / 2.0, p[1] + p[3] / 2.0]
    edges_y = [p[2] - p[4] / 2.0, p[2] + p[4] / 2.0]
    corners_x = [edges_x[0], edges_x[0], edges_x[1], edges_x[1]]
    corners_y = [edges_y[0], edges_y[1], edges_y[0], edges_y[1]]
    return p, (np.concatenate([x, corners_x]), np.concatenate([y, corners_y]))


def planar(rng):
    """Parameters and points for `Planar2D`."""
    p = [float(rng.uniform(-4, 4)), float(rng.uniform(-4, 4)), float(rng.uniform(-10, 10))]
    return p, plane_points(rng, -20, 20)


def airy(rng):
    """Parameters and points for `AiryDisk2D`, with its middle among the points."""
    p = [amplitude(rng), float(rng.uniform(-3, 3)), float(rng.uniform(-3, 3)),
         float(rng.uniform(0.2, 5))]
    x, y = plane_points(rng, -12, 12)
    return p, (np.concatenate([x, [p[1]]]), np.concatenate([y, [p[2]]]))


def sersic2d(rng):
    """Parameters and points for `Sersic2D`, with its middle among the points."""
    p = [amplitude(rng), float(rng.uniform(0.5, 10)), float(rng.uniform(0.5, 8)),
         float(rng.uniform(-3, 3)), float(rng.uniform(-3, 3)), float(rng.uniform(0, 0.8)),
         float(rng.uniform(-4, 4))]
    x, y = plane_points(rng, -30, 30)
    return p, (np.concatenate([x, [p[3]]]), np.concatenate([y, [p[4]]]))


# Each model's name and how to draw its parameters and points: one array of points for a
# model of `x`, a pair of arrays for a model of `(x, y)`.
DRAWS = {
    "Lorentz1D": lorentz,
    "Moffat1D": moffat,
    "Const1D": const,
    "Linear1D": linear,
    "Box1D": box,
    "Trapezoid1D": trapezoid,
    "PowerLaw1D": power,
    "BrokenPowerLaw1D": broken,
    "ExponentialCutoffPowerLaw1D": cutoff,
    "LogParabola1D": parabola,
    "Sersic1D": sersic,
    "Box2D": box2d,
    "Planar2D": planar,
    "AiryDisk2D": airy,
    "Sersic2D": sersic2d,
}


def cases():
    """The lines of `models.txt`."""
    lines = []
    for kind, draw in DRAWS.items():
        rng = np.random.default_rng(zlib.crc32(kind.encode()))
        model_class = getattr(models, kind)
        for _ in range(CASES):
            values, at = draw(rng)
            model = model_class(*values)
            inputs = at if isinstance(at, tuple) else (at,)
            lines.append(" ".join([kind] + [repr(v) for v in values]))
            lines.append(text(inputs[0]))
            lines.append(text(inputs[1]) if len(inputs) == 2 else "-")
            lines.append(text(model(*inputs)))
            if model.fit_deriv is None:
                lines.append("None")
            else:
                lines.append(text(model.fit_deriv(*inputs, *values)))
    return lines


def main():
    """Write `models.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    sample = np.random.default_rng(0).uniform(0, 1, 10000)
    assert all(sample**4 == [math.pow(x, 4.0) for x in sample]), "turn off NumPy's AVX-512"
    assert all(np.exp(-sample) == [math.exp(-x) for x in sample]), "turn off NumPy's AVX-512"
    (HERE / "models.txt").write_text("\n".join(cases()) + "\n")


if __name__ == "__main__":
    main()
