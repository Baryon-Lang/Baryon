"""Record AstroPy 8.0.3's `Model1DKernel` and `Model2DKernel` for the tests of
`astrobaryon.convolution` (roadmap 4.2.9.4).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record_models.py

Run it with AstroPy 8.0.3 and NumPy 2.5.5 installed; the variable turns off NumPy's AVX-512
code, as for `record.py`. It writes `models.txt` beside itself: 160 kernels, 16 of each of
`Gaussian1D`, `Lorentz1D`, `Moffat1D`, `Box1D`, `Trapezoid1D` and `Linear1D` through
`Model1DKernel`, and `Gaussian2D`, `Moffat2D`, `Box2D` and `Planar2D` through
`Model2DKernel`, of random parameters, odd or even sizes and sampling modes, one in eight
with a mode AstroPy does not know, then 30 with `mode="integrate"`, of the smooth models. Per
kernel three lines: the model's kind and parameters;
`x_size y_size mode factor`, `y_size` `None` where not given; the weights in C order with the
shape first, or `error` and AstroPy's message. AstroPy's polynomials are not
`Fittable1DModel`s, so its model kernels refuse them; Baryon's take them.

Every float is written with `repr`, so it reads back to the same bits.
"""

import math
import warnings
from pathlib import Path

import astropy
import numpy as np
from astropy.convolution import Model1DKernel, Model2DKernel
from astropy.modeling.models import (
    Box1D,
    Box2D,
    Gaussian1D,
    Gaussian2D,
    Linear1D,
    Lorentz1D,
    Moffat1D,
    Moffat2D,
    Planar2D,
    Trapezoid1D,
)

HERE = Path(__file__).parent
KINDS_1D = ["Gaussian1D", "Lorentz1D", "Moffat1D", "Box1D", "Trapezoid1D", "Linear1D"]
KINDS_2D = ["Gaussian2D", "Moffat2D", "Box2D", "Planar2D"]


def text(value):
    """A float as `repr` writes it, `nan`, `inf` and `-inf` as Python prints them."""
    return repr(float(value))


def model_1d(rng, kind):
    """A random one-dimensional model of `kind` and its numbers."""
    a = rng.uniform(0.5, 3.0)
    x0 = rng.uniform(-1.5, 1.5)
    w = rng.uniform(0.4, 4.0)
    if kind == "Gaussian1D":
        return Gaussian1D(a, x0, w), [a, x0, w]
    if kind == "Lorentz1D":
        return Lorentz1D(a, x0, w), [a, x0, w]
    if kind == "Moffat1D":
        alpha = rng.uniform(0.5, 4.0)
        return Moffat1D(a, x0, w, alpha), [a, x0, w, alpha]
    if kind == "Box1D":
        return Box1D(a, x0, 2.0 * w), [a, x0, 2.0 * w]
    if kind == "Trapezoid1D":
        slope = rng.uniform(0.2, 2.0)
        return Trapezoid1D(a, x0, w, slope), [a, x0, w, slope]
    slope = rng.uniform(-2.0, 2.0)
    return Linear1D(slope, a), [slope, a]


def model_2d(rng, kind):
    """A random two-dimensional model of `kind` and its numbers."""
    a = rng.uniform(0.5, 3.0)
    x0, y0 = rng.uniform(-1.5, 1.5, 2)
    w, h = rng.uniform(0.4, 4.0, 2)
    if kind == "Gaussian2D":
        theta = rng.uniform(-math.pi, math.pi)
        return Gaussian2D(a, x0, y0, w, h, theta), [a, x0, y0, w, h, theta]
    if kind == "Moffat2D":
        alpha = rng.uniform(0.5, 4.0)
        return Moffat2D(a, x0, y0, w, alpha), [a, x0, y0, w, alpha]
    if kind == "Box2D":
        return Box2D(a, x0, y0, 2.0 * w, 2.0 * h), [a, x0, y0, 2.0 * w, 2.0 * h]
    slope_x, slope_y = rng.uniform(-2.0, 2.0, 2)
    return Planar2D(slope_x, slope_y, a), [slope_x, slope_y, a]


def cases(rng):
    """The lines of `models.txt`."""
    lines = []
    for kind in KINDS_1D + KINDS_2D:
        for k in range(16):
            two = kind in KINDS_2D
            model, numbers = (model_2d if two else model_1d)(rng, kind)
            x_size = int(rng.integers(1, 12))
            y_size = int(rng.integers(1, 12)) if two and rng.uniform() < 0.6 else None
            mode = ["center", "linear_interp", "oversample"][k % 3]
            if k % 8 == 7:
                mode = "middle"
            factor = int(rng.integers(1, 12))
            keywords = {"x_size": x_size, "mode": mode, "factor": factor}
            if y_size is not None:
                keywords["y_size"] = y_size
            lines.append(" ".join([kind] + [text(v) for v in numbers]))
            lines.append(f"{x_size} {y_size} {mode} {factor}")
            try:
                kernel = (Model2DKernel if two else Model1DKernel)(model, **keywords)
                assert not kernel.is_bool and not kernel.separable
                array = kernel.array
                lines.append(" ".join([str(n) for n in array.shape]
                                      + [text(v) for v in array.ravel()]))
            except ValueError as error:
                lines.append(f"error {error}")
    return lines


def integrated(rng):
    """The lines of the kernels whose weights are integrals. AstroPy takes seconds or minutes
    over a model with an edge, so none has one."""
    lines = []
    for kind in ["Gaussian1D", "Lorentz1D", "Moffat1D", "Linear1D", "Gaussian2D", "Moffat2D"]:
        for _ in range(5):
            two = kind in KINDS_2D
            model, numbers = (model_2d if two else model_1d)(rng, kind)
            x_size = int(rng.integers(1, 6 if two else 12))
            keywords = {"x_size": x_size, "mode": "integrate"}
            kernel = (Model2DKernel if two else Model1DKernel)(model, **keywords)
            lines.append(" ".join([kind] + [text(v) for v in numbers]))
            lines.append(f"{x_size} None integrate 1")
            lines.append(" ".join([str(n) for n in kernel.array.shape]
                                  + [text(v) for v in kernel.array.ravel()]))
    return lines


def main():
    """Write `models.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    sample = np.random.default_rng(0).uniform(0, 1, 10000)
    assert all(sample**4 == [math.pow(x, 4.0) for x in sample]), "turn off NumPy's AVX-512"
    assert all(np.exp(-sample) == [math.exp(-x) for x in sample]), "turn off NumPy's AVX-512"
    warnings.simplefilter("ignore")
    lines = cases(np.random.default_rng(4295)) + integrated(np.random.default_rng(4296))
    (HERE / "models.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
