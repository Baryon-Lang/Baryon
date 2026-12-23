"""Record AstroPy 8.0.3's fits by `SimplexLSQFitter` and `FittingWithOutlierRemoval` for the
tests of `astrobaryon.modeling.fitting` (roadmap 4.2.7.8).

Usage: python3 -I record.py, with the variables `../rounded/README.md` gives, so that AstroPy
runs on Baryon's correctly rounded functions.

It writes `fits.txt` beside itself: fits of noisy data drawn from a random model, from a start
near it, on lines of points, on points of a plane and on grids, half of them with weights and a
third with a fixed parameter. A fit that drops outliers has a tenth of its points moved far
from the model. Per fit nine lines:

1. the fitter (`simplex` alone, or `LevMar`, `Simplex`, `TRF` or `Linear` with outliers
   removed), the model, the form (`line`, `points` or `grid`), the grid's rows and columns, and
   `maxiter` for `simplex`, or the clipper's `sigma` and `niter`;
2. the parameters at the start, a polynomial's coefficients; 3. which are fixed, 0 or 1 each;
4. the x values; 5. the y values; 6. the z values, or `None`; 7. the weights, or `None`;
8. the fitted parameters;
9. for `simplex`, the least sum of squares, the steps, the calls of the model and the exit
   mode; otherwise the times it clipped, then the mask, 0 or 1 for each point.

Every float is written with `repr`, so it reads back to the same bits.
"""

import warnings
from pathlib import Path

import astropy
import numpy as np
from astropy.modeling import fitting, models
from astropy.stats import SigmaClip

HERE = Path(__file__).parent
# Each fitter with the models it fits.
CASES = {
    "simplex": ("Gaussian1D", "Trapezoid1D", "Gaussian2D", "Disk2D"),
    "LevMar": ("Gaussian1D", "Sine1D", "Gaussian2D"),
    "Simplex": ("Gaussian1D", "Gaussian2D"),
    "TRF": ("Gaussian1D", "Gaussian2D"),
    "Linear": ("Polynomial1D", "Hermite1D", "Polynomial2D"),
}
# The low and high of each parameter of a random model.
RANGES = {
    "Gaussian1D": [(2, 9), (-1, 1), (0.7, 2)],
    "Trapezoid1D": [(2, 9), (-1, 1), (1, 3), (2, 6)],
    "Sine1D": [(2, 9), (0.1, 0.3), (-0.2, 0.2)],
    "Gaussian2D": [(2, 9), (-1, 1), (-1, 1), (0.7, 2), (0.7, 2), (-0.5, 0.5)],
    "Disk2D": [(2, 9), (-1, 1), (-1, 1), (1, 3)],
    "Polynomial2D": [(-3, 3)] * 3,
    "Polynomial1D": [(-3, 3)] * 3,
    "Hermite1D": [(-3, 3)] * 4,
}


def text(values):
    """The floats of `values`, in C order, each as `repr` writes it, or `None`."""
    if values is None:
        return "None"
    return " ".join(repr(float(v)) for v in np.ravel(values))


def flags(values):
    """The truths of `values`, in C order, each 0 or 1."""
    return " ".join(str(int(v)) for v in np.ravel(values))


def model_of(kind, values):
    """The model `kind` holding `values`."""
    if kind in ("Polynomial1D", "Hermite1D"):
        model = getattr(models, kind)(len(values) - 1)
        model.parameters = values
        return model
    if kind == "Polynomial2D":
        model = models.Polynomial2D(1)
        model.parameters = values
        return model
    return getattr(models, kind)(*values)


def points(rng, kind, form):
    """The coordinates of a fit, and a grid's rows and columns."""
    if form == "line":
        return (np.sort(rng.uniform(-4, 4, 40)),), (0, 0)
    if form == "points":
        return (rng.uniform(-3, 3, 60), rng.uniform(-3, 3, 60)), (0, 0)
    rows, columns = int(rng.integers(7, 10)), int(rng.integers(7, 10))
    y, x = np.mgrid[0:rows, 0:columns].astype(float)
    return (x - columns // 2, y - rows // 2), (rows, columns)


def recorded(rng, name, kind, form):
    """The nine lines of one fit."""
    truth = [float(rng.uniform(low, high)) for low, high in RANGES[kind]]
    coordinates, shape = points(rng, kind, form)
    data = model_of(kind, truth)(*coordinates)
    data = data + rng.normal(0, 0.05, data.shape)
    if name != "simplex":
        far = rng.uniform(size=data.shape) < 0.1
        data = np.where(far, data + rng.choice([-1, 1]) * rng.uniform(5, 20, data.shape), data)
    start = [value * float(rng.uniform(0.9, 1.1)) for value in truth]
    if name == "Linear":
        start = [0.0] * len(truth)
    model = model_of(kind, start)
    fixed = [False] * len(truth)
    if rng.uniform() < 1 / 3 and name != "Linear":
        fixed[1] = True
        getattr(model, model.param_names[1]).fixed = True
    weights = rng.uniform(0.5, 2, data.shape) if rng.uniform() < 0.5 else None
    if name == "simplex":
        maxiter = int(rng.choice([20, 100, 600]))
        fitter = fitting.SimplexLSQFitter()
        fitted = fitter(model, *coordinates, data, weights=weights, maxiter=maxiter)
        info = fitter.fit_info
        settings = [maxiter]
        last = f"{float(info['final_func_val'])!r} {info['numiter']} "
        last += f"{info['num_function_calls']} {info['exit_mode']}"
    else:
        settings = [float(rng.choice([2.0, 3.0, 4.0])), int(rng.integers(0, 5))]
        inner = getattr(fitting, f"{name}LSQFitter")()
        fitter = fitting.FittingWithOutlierRemoval(
            inner, SigmaClip(sigma=settings[0]), niter=settings[1]
        )
        fitted, mask = fitter(model, *coordinates, data, weights=weights)
        last = f"{fitter.fit_info['niter']} {flags(mask)}"
    head = " ".join([name, kind, form, *map(str, shape), *map(repr, settings)])
    arrays = [*coordinates, data] if len(coordinates) == 2 else [*coordinates, data, None]
    return [head, text(start), flags(fixed), *map(text, arrays), text(weights),
            text(fitted.parameters), last]


def main():
    """Write `fits.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(4278)
    lines = []
    for name, kinds in CASES.items():
        for kind in kinds:
            for form in ("line",) * 4 if kind.endswith("1D") else ("points", "grid") * 2:
                lines += recorded(rng, name, kind, form)
    (HERE / "fits.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
