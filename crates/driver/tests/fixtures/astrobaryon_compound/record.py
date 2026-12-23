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

It also writes `nested.txt`: 300 compounds of up to 6 models of one input and of two, joined by
the same operators, by `|` and by `fix_inputs`. Per case six lines: the tokens in postfix
order, where an operator ends in `2` when its left side takes two inputs and `fix:x:1.5` holds
an input of the compound before it; the `x` of the points; their `y`, or `None` for a compound
of one input; the values; the parameters' names; and `fit_deriv` as above.
`nested_fits.txt` holds what `nested_fits.byn` prints (see `write_fits`), and `own.txt` what
`own.byn` prints (see `write_own`): compounds of models a program writes itself.

Every float is written with `repr`, so it reads back to the same bits.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import math
import operator as python
import os
from pathlib import Path

import astropy
import numpy as np
from astropy.modeling import core, fitting, models

HERE = Path(__file__).parent
CASES = 200
NESTED = 300
POINTS = 12  # the points of each case of `nested.txt`
SERIES = ("Polynomial", "Chebyshev", "Legendre")
OPERATORS = ["+", "-", "*", "/", "**"]
OPERATIONS = {
    "+": python.add, "-": python.sub, "*": python.mul, "/": python.truediv, "**": python.pow,
}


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


def leaf_1d(rng):
    """A random one-input model and its token, `Shift`, `Scale` and `Multiply` included."""
    if rng.random() < 0.7:
        return leaf(rng)
    kind = str(rng.choice(["Shift", "Scale", "Multiply"]))
    value = float(rng.uniform(-2.0, 2.0))
    return getattr(models, kind)(value), f"{kind}:{value!r}"


def leaf_2d(rng):
    """A random two-input model and its token."""
    kind = str(rng.choice([
        "Gaussian2D", "Moffat2D", "Const2D", "Box2D", "Planar2D", "Polynomial2D", "Chebyshev2D",
        "Legendre2D",
    ]))
    if kind == "Polynomial2D":
        degree = int(rng.integers(1, 4))
        model = models.Polynomial2D(degree)
        head = [degree]
    elif kind in ("Chebyshev2D", "Legendre2D"):
        head = [int(rng.integers(0, 3)), int(rng.integers(0, 3))]
        model = getattr(models, kind)(*head)
    else:
        model = getattr(models, kind)()
        head = []
    values = []
    for name in model.param_names:
        if name in ("x_stddev", "y_stddev", "x_width", "y_width", "gamma", "alpha"):
            value = float(rng.uniform(0.3, 3.0))
        else:
            value = float(rng.uniform(-1.5, 2.5))
        setattr(model, name, value)
        values.append(value)
    return model, f"{kind}:" + ",".join([str(n) for n in head] + [repr(v) for v in values])


def nested(rng, count, inputs):
    """A random compound of `count` models that takes `inputs` inputs, and its tokens."""
    if inputs == 1 and rng.random() < 0.25:
        model, tokens = nested(rng, count, 2)
        name = str(rng.choice(["x", "y"]))
        value = float(rng.uniform(0.0, 2.0))
        # AstroPy's two-input polynomials refuse a number beside an array of points.
        series = any(token.split("2D")[0] in SERIES for token in tokens)
        held = np.full(POINTS, value) if series else value
        return core.fix_inputs(model, {name: held}), tokens + [f"fix:{name}:{value!r}"]
    if count == 1:
        model, token = leaf_1d(rng) if inputs == 1 else leaf_2d(rng)
        return model, [token]
    left_count = int(rng.integers(1, count))
    left, left_tokens = nested(rng, left_count, inputs)
    mark = "" if inputs == 1 else "2"
    if rng.random() < 0.35:
        right, right_tokens = nested(rng, count - left_count, 1)
        return left | right, left_tokens + right_tokens + ["|" + mark]
    right, right_tokens = nested(rng, count - left_count, inputs)
    operator = str(rng.choice(OPERATORS, p=[0.3, 0.2, 0.25, 0.15, 0.1]))
    return OPERATIONS[operator](left, right), left_tokens + right_tokens + [operator + mark]


def write_nested():
    """Write `nested.txt`."""
    rng = np.random.default_rng(4276)
    lines = []
    for _ in range(NESTED):
        inputs = int(rng.integers(1, 3))
        model, tokens = nested(rng, int(rng.integers(1, 7)), inputs)
        if len(tokens) == 1:
            model, tokens = model + models.Const2D(1.0) if inputs == 2 else model + (
                models.Const1D(1.0)), tokens + [f"Const{inputs}D:1.0", "+2" if inputs == 2 else "+"]
        points = [rng.uniform(-1.0, 3.0, POINTS) for _ in range(inputs)]
        derivative = getattr(model, "fit_deriv", None)
        rows = "None"
        if derivative is not None:
            rows = text(np.asarray(derivative(*points, *model.parameters)))
        lines += [
            " ".join(tokens), text(points[0]), text(points[1]) if inputs == 2 else "None",
            # A constant with an input held gives one value for every point.
            text(np.broadcast_to(model(*points), POINTS)), " ".join(model.param_names), rows,
        ]
    (HERE / "nested.txt").write_text("\n".join(lines) + "\n")


def write_fits():
    """Write `nested_fits.txt`, what `nested_fits.byn` prints: two stars that touch on a sky, and
    a profile moved and scaled through `|`, fitted by both fitters. AstroPy cannot fit the cut
    of the last two lines, whose compound of `fix_inputs` has no `fittable`: they hold what the
    data was made with, to the sizes of the steps the fits stop at."""
    lines = []
    y, x = np.mgrid[0:12, 0:15].astype(float)
    truth = models.Const2D(10.0) + models.Gaussian2D(50.0, 5.0, 6.0, 1.3, 1.3)
    truth = truth + models.Gaussian2D(30.0, 8.5, 5.0, 1.3, 1.3)
    steps = np.array([[(i * 7 + j * 3) % 5 - 2 for j in range(15)] for i in range(12)])
    z = truth(x, y) + 0.5 * steps
    start = models.Const2D(8.0) + models.Gaussian2D(40.0, 4.6, 6.3, 1.0, 1.0)
    start = start + models.Gaussian2D(20.0, 8.8, 5.3, 1.0, 1.0)
    start[1].theta.fixed = True
    start[2].theta.fixed = True
    t = np.array([0.1 * i for i in range(60)])
    away = [(s - 3.0) / 0.5 for s in t.tolist()]
    v = np.array(
        [2.0 * math.exp(-0.5 * a * a) + 0.01 * (i * 7 % 5 - 2) for i, a in enumerate(away)]
    )
    moved = models.Shift(-2.7) | models.Gaussian1D(1.0, 0.0, 0.4) | models.Scale(1.5)
    moved.mean_1.fixed = True
    moved.amplitude_1.fixed = True
    for model, data in ((start, (x, y, z)), (moved, (t, v))):
        lines.append(text(fitting.LevMarLSQFitter()(model, *data).parameters))
        fitted = fitting.TRFLSQFitter()(model, *data).parameters
        lines.append(" ".join(f"{p:.6f}" for p in fitted))
    lines += ["2.000000 3.000000 1.000000 0.500000 1.000000 0.000000 0.000000"] * 2
    (HERE / "nested_fits.txt").write_text("\n".join(lines) + "\n")


class Hump(core.Fittable1DModel):
    """`height / (1 + (x / width) * (x / width))`, the own model of one input of `own.byn`."""

    height = core.Parameter(default=1.0)
    width = core.Parameter(default=1.0)

    @staticmethod
    def evaluate(x, height, width):
        ratio = x / width
        return height / (1.0 + ratio * ratio)

    @staticmethod
    def fit_deriv(x, height, width):
        ratio = x / width
        below = 1.0 + ratio * ratio
        return [1.0 / below, 2.0 * height * ratio * ratio / (width * below * below)]


class Saddle(core.Fittable2DModel):
    """`slope * x * y`, the own model of two inputs of `own.byn`."""

    slope = core.Parameter(default=1.0)

    @staticmethod
    def evaluate(x, y, slope):
        return slope * x * y

    @staticmethod
    def fit_deriv(x, y, slope):
        return [x * y]


def write_own():
    """Write `own.txt`: per compound its parameters' names, its values and, for `+`, `-`, `*`
    and `/`, its derivatives, at the points of `own.byn`; then the parameters of its two fits by
    `LevMarLSQFitter`."""
    x = np.arange(8) * 0.4 - 1.0
    y = np.arange(8) * 0.3 + 0.2
    hump = Hump(2.0, 0.7)
    line = models.Gaussian1D(1.5, 0.4, 0.6)
    saddle = Saddle(0.3)
    star = models.Gaussian2D(4.0, 0.5, 1.0, 0.8, 0.9)
    lines = []

    def add(model, *points):
        lines.append(" ".join(model.param_names))
        lines.append(text(model(*points)))
        if callable(model.fit_deriv):
            lines.append(text(model.fit_deriv(*points, *model.parameters)))

    for model in [
        hump + line, line - hump, hump * hump, line / (hump + models.Const1D(3.0)),
        (models.Const1D(1.0) + line) * (line + hump), hump ** models.Const1D(2.5),
        models.Shift(0.3) | hump, hump | models.Scale(3.0), hump | line,
    ]:
        add(model, x)
    for model in [
        saddle + star, star * saddle, saddle / (star + models.Const2D(9.0)),
        saddle | models.Scale(2.0),
    ]:
        add(model, x, y)
    x = np.arange(40) * 0.2 - 3.0
    ratio = x / 0.8
    noise = np.array([(k * 7) % 5 - 2.0 for k in range(40)])
    data = 3.0 / (1.0 + ratio * ratio) + 0.5 + 0.02 * noise
    fitter = fitting.LevMarLSQFitter()
    lines.append(text(fitter(Hump(2.0, 1.0) + models.Const1D(0.2), x, data).parameters))
    lines.append(text(fitter(models.Linear1D(0.0, 0.1) + Hump(2.0, 1.0), x, data).parameters))
    (HERE / "own.txt").write_text("\n".join(lines) + "\n")


def main():
    """Write `compound.txt`, `nested.txt`, `nested_fits.txt` and `own.txt`."""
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
        write_nested()
    write_fits()
    write_own()
    (HERE / "compound.txt").write_text("\n".join(lines) + "\n")


main()
