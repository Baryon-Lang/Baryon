# Fitting models: `astrobaryon.modeling.fitting`

`astrobaryon.modeling.fitting` is AstroPy's fitters with AstroPy's names: it moves a model's
parameters until the model matches data in the least-squares sense, a line profile to a spectrum or
a star's image to its pixels (roadmap 4.2.7.1, 4.2.7.3, 4.2.7.8 and 4.2.7.9). It holds `LevMarLSQFitter` and
`TRFLSQFitter`, which fit any model step by step, and `LinearLSQFitter`, which solves a model linear
in its parameters, such as a polynomial, in one step; `SimplexLSQFitter`, which needs no
derivatives; and `FittingWithOutlierRemoval`, which drops the points far from the fit. They fit the models of
[`astrobaryon.modeling.models`](astrobaryon-modeling.md), and any model of a program's own that has
the [fitting traits](#a-model-of-your-own).

```python
import math

from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError, TRFLSQFitter
from astrobaryon.modeling.models import Gaussian1D, Gaussian2D


def main() -> Raises[None, NonFiniteValueError | ValueError]:
    x = Array([-2.0, -1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0])
    y = Array([0.2, 0.9, 2.4, 4.1, 5.0, 4.0, 2.5, 0.8, 0.3])
    levmar = LevMarLSQFitter()
    line = levmar(Gaussian1D(amplitude=4.0, mean=0.3, stddev=1.0), x, y)
    print(line.amplitude.value, line.mean.value, line.stddev.value)
    info = levmar.fit_info
    if info is not None:
        print(info.nfev, info.ierr)

    rows: Array[f64, 2] = Array.zeros((9, 9))
    columns: Array[f64, 2] = Array.zeros((9, 9))
    image: Array[f64, 2] = Array.zeros((9, 9))
    star = Gaussian2D(amplitude=10.0, x_mean=4.2, y_mean=3.7, x_stddev=1.5, y_stddev=1.1)
    for i in range(9):
        for j in range(9):
            rows[i, j] = f64(i)
            columns[i, j] = f64(j)
            image[i, j] = star(f64(j), f64(i)) + 0.05 * math.sin(f64(7 * i + 3 * j))
    guess = Gaussian2D(amplitude=8.0, x_mean=4.0, y_mean=4.0, x_stddev=1.0, y_stddev=1.0)
    guess.theta.fixed = True
    guess.amplitude.max = 9.5
    trf = TRFLSQFitter()
    fitted = trf(guess, columns, rows, image)
    print(fitted.amplitude.value, round(fitted.x_mean.value, 6), round(fitted.y_mean.value, 6))
    print(round(fitted.x_stddev.value, 6), round(fitted.y_stddev.value, 6), fitted.theta.value)
```

It prints:

```text
4.95664036479583 -0.0016602184410440695 0.8191742060957304
6 1
9.499999999999998 4.200128 3.700013
1.53891 1.128133 0.0
```

Every line is what AstroPy 8.0.3 prints for the same fits. The second fit holds `theta` at 0,
since it is `fixed`, and keeps the amplitude within its upper bound of 9.5, which the data would
take past.

## The fitters

| Name | Method | Bounds | Matches AstroPy |
| --- | --- | --- | --- |
| `LevMarLSQFitter` | MINPACK's Levenberg-Marquardt, `lmder`, or `lmdif` for a model without derivatives, as SciPy's `leastsq` runs it | Each try is clipped to the bounds, as AstroPy does: a fit can end on a bound without knowing it | To the last bit when AstroPy runs on Baryon's [correctly rounded functions](array-functions.md#correct-rounding), counts of calls included |
| `TRFLSQFitter` | SciPy's `least_squares` by Trust Region Reflective (roadmap 3.20.6), Photutils' default | Every step stays within the bounds | In the recorded fits, within 1e-12 with the model's derivatives. A fit stops once a step gains less than 1e-8 of the sum of squares, so one that settles slowly, or runs away from a poor start, can stop further from AstroPy's: 1.4e-10 on a line with outliers dropped, 1% on a runaway `Gaussian2D`. With derivatives by differences, the recorded parameters are within 1.1e-7 and `param_cov` within 4.4e-7: its singular value decompositions are Jacobi's, not LAPACK's, and a difference magnifies their last bits until the two fits stop at points the stopping tolerance `acc` apart. |
| `LinearLSQFitter` | One least-squares solve by singular value decomposition, as NumPy's `lstsq`, for a model with the trait `Linear1DModel` or `Linear2DModel` ([linear models](#linear-models)) | Refused: a bound raises `ValueError` with AstroPy's message | Within 1e-11 of each parameter on every platform (the chief designer, 2026-12-20, card 214): measured against exact solutions, ours are within 1.2e-13 and AstroPy's within 5.2e-13, since the decompositions differ in their last bits. From 1,000 points on, 156 fits of degrees 1 to 12, weighted and nearly dependent ones among them, were solved with 110 digits beside: the median error of ours is 4e-16, AstroPy's 1.2e-15, and the largest 6e-11 and 7e-10 |
| `SimplexLSQFitter` | SciPy's `fmin`, the Nelder-Mead simplex ([the simplex](#the-simplex)) | Each try is clipped to the bounds | To the last bit, as `LevMarLSQFitter`, counts included |
| `SLSQPLSQFitter` | SciPy's `fmin_slsqp`, sequential least squares programming ([its section](#sequential-least-squares)) | Every step stays within the bounds | Within 1e-8 of each parameter in the recorded fits: both end where a step gains less than `acc`, and slopes by differences carry the last bits there |
| `DogBoxLSQFitter` | SciPy's `least_squares` by the dogleg method in a box, which it advises for small problems with bounds (roadmap 4.2.19.14) | Every step stays within the bounds, and a parameter that meets one ends exactly on it | As `TRFLSQFitter`: in the recorded fits within 1e-11 with the model's derivatives and 2e-6 with differences, with AstroPy's counts of calls. A fit that uses up its calls, or has fewer points than parameters, ends wherever its last bits led it, in AstroPy too |
| `LMLSQFitter` | MINPACK's Levenberg-Marquardt as SciPy's `least_squares` runs it (roadmap 4.2.19.14): `LevMarLSQFitter`'s algorithm, ended by a gain below 1e-8, a change of the parameters below `acc` or a gradient below 1e-8 | Each try is clipped to the bounds, but the fitted parameter is not, so it can end past them. AstroPy deprecates this use, and a model with bounds gives its `AstropyDeprecationWarning` | To the last bit, counts included; `param_cov` within 1e-10 |

A fitter is a value: make one, call it on a model and the data, and read what the fit did in its
`fit_info`, which is None before the first fit. The call returns a copy of the model holding the
fitted values; the model it was given is left as it was.

| Call | Fits |
| --- | --- |
| `fitter(model, x, y)` | A model of one input, such as `Gaussian1D`, to the values `y` at the points `x` |
| `fitter(model, x, y, z)` | A model of two inputs to the values `z` at the points `(x[k], y[k])`, all three lines of the same length |
| `fitter(model, x, y, z)` with grids | A model of two inputs to an image `z`, with `x` and `y` the column and row of each pixel, all of one shape, as `numpy.mgrid` gives them |

Each call takes AstroPy's keywords:

| Keyword | Default | What it does |
| --- | --- | --- |
| `weights` | None | Each residual times its weight; `1 / sigma` for Gaussian errors. Of the shape of the data |
| `maxiter` | 100 | The calls of the model a fit may make |
| `acc` | 1e-7 | The relative change of the parameters that ends a fit |
| `epsilon` | √ε, 1.4901161193847656e-08 | The relative step of the differences that estimate derivatives |
| `estimate_jacobian` | False | Estimate derivatives by differences even where the model has them |
| `filter_non_finite` | False | Leave out the points where an input, a value or a weight is NaN or infinite |

A fixed parameter, `model.amplitude.fixed = True`, keeps its value through the fit, and one with
bounds, `model.amplitude.min` and `max`, stays within them. Both may be given when the model is
made, `Gaussian1D(fixed={"mean": True}, bounds={"amplitude": (0.0, 9.5)})`. The standard deviations
of the Gaussians start with AstroPy's lower bound, the smallest normal `f32`, so a fit never makes
one zero.

A fit that meets a residual that is not finite raises `NonFiniteValueError` with AstroPy's
message: NaN in the data, or parameters that make the model overflow. `TRFLSQFitter` alone raises it for
the starting values, and where no shorter step helps: a step it tries that makes the model NaN is
taken shorter instead, so a model that is not defined for every parameter, such as a power law
with a negative `x_0`, can end at a poor fit. Bounds keep it out of there. `filter_non_finite=True`
leaves such points out first, and raises `ValueError` when none is left. A fit that stops
without converging raises nothing but gives an `AstropyUserWarning`, as in AstroPy, and so does
one that left points out; a program reads `fit_info.ierr` (1 to 4 for success) or
`fit_info.success`.

### Very small and very large data

A fit gives the same answer whatever the data's unit: a spectrum near 1e-17 erg/s/cm² is fitted as
well as the same numbers near 1. SciPy's two methods behind `TRFLSQFitter` and `DogBoxLSQFitter` are
made for numbers near 1. They stop, and report success, once every derivative of the sum of squares
is below 1e-8, so AstroPy gives back the model it was given for such a spectrum, unless `weights`
bring the residuals near 1. Past some 1e14 their steps no longer move a place or a width.

Baryon counts data whose largest value, or largest weighted value, is below about 0.008 (2⁻⁷) or
above about 1e12 (2⁴⁰) in a unit near that value, a power of two, so that nothing is rounded. The
parameters in the data's unit, such as an amplitude, are counted in it too: those whose derivatives
come nearer to 1 by it. `fit_info` is in your units again; its `optimality` is then the largest
derivative of `grad`. Data between those limits are fitted step for step as by SciPy, to the same
digits.

Give a start in the data's unit all the same. From an amplitude of 1, data near 1e-17 are fitted in
several rounds, each in the unit of what is left, and each may take `maxiter` calls. For data above
1e12, a start whose model is below the square root of the largest value is fitted as it is, as in
AstroPy, and can come back unchanged.

### What `fit_info` holds

`LevMarLSQFitter`'s `fit_info` is a `LevMarFitInfo` with the names of AstroPy's dictionary:

| Field | What it is |
| --- | --- |
| `nfev`, `njev` | The calls of the model and of its derivatives; `njev` is None where differences estimated them |
| `fvec` | The residuals at the solution |
| `fjac`, `ipvt`, `qtf` | MINPACK's factors of the last Jacobian, as `leastsq` gives them: `fjac` transposed, `ipvt` counted from 1 |
| `ierr`, `message` | MINPACK's `info`, 1 to 4 for success, and `leastsq`'s words for it |
| `cov_x` | (JᵀJ)⁻¹ of the free parameters, or None where it is singular or the fit did not converge |
| `param_cov` | `cov_x` times the reduced chi-square, or `cov_x` as it is with weights; None with no more data than free parameters |

`TRFLSQFitter`'s is a `TRFFitInfo`: the fields of `least_squares`'s result, `x`, `fun`, `jac`,
`cost`, `nfev`, `njev`, `status`, `success`, `message` and the rest, read directly, and
`param_cov`, which AstroPy forms from `jac` by its singular values.

## Tied parameters

A *tied* parameter is not moved by the fit: a function of the other parameters sets it after
every step, as AstroPy's `tied` does. Two lines of a doublet keep their separation and share one
width; a spot keeps its axis ratio. Flag each tied parameter with `tied = True`, as `fixed` is
flagged, and pass the function that sets them to the fitter as `tied=`. The function takes the
model as `InOut` and changes it in place; a compound model reads and sets its parameters by name
with `value` and `set_value`:

```python
from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError
from astrobaryon.modeling.models import CompoundModel1D, Gaussian1D


def doublet(model: InOut[CompoundModel1D]):
    model.set_value("mean_1", model.value("mean_0") + 2.0)
    model.set_value("stddev_1", model.value("stddev_0"))


def main() -> Raises[None, ValueError | KeyError]:
    x = Array.linspace(-4.0, 6.0, 51)
    truth = Gaussian1D(amplitude=3.0, mean=-0.5, stddev=0.4) + Gaussian1D(
        amplitude=1.5, mean=1.5, stddev=0.4
    )
    y = truth(x)
    for k in range(len(y)):
        y[k] += 0.02 * f64(k % 5 - 2)
    lines = Gaussian1D(amplitude=2.0, mean=-0.3, stddev=0.5) + Gaussian1D(
        amplitude=1.0, mean=1.0, stddev=0.5
    )
    for name in ["mean_1", "stddev_1"]:
        tied = lines.parameter(name)
        tied.tied = True
        lines.set_parameter(name, tied)
    fitter = LevMarLSQFitter()
    try:
        fitted = fitter(lines, x, y, tied=doublet)
    except NonFiniteValueError as error:
        raise ValueError(error.message)
    for name in fitted.param_names:
        print(name, round(fitted.value(name), 6))
```

```text
amplitude_0 3.008064
mean_0 -0.498818
stddev_0 0.398209
amplitude_1 1.504721
mean_1 1.501182
stddev_1 0.398209
```

These are AstroPy's numbers for the same fit, where `mean_1.tied` and `stddev_1.tied` hold
`lambda m: m.mean_0 + 2.0` and `lambda m: m.stddev_0`. Both `LevMarLSQFitter` and
`TRFLSQFitter` take `tied=`; the fit is compiled for the function, so applying it costs a direct
call per step, plus a copy of the model. The function runs on every call of the model and of its
derivatives, as AstroPy runs the ties, and once more on the fitted model. A tied parameter's
derivative is left out of the Jacobian, as AstroPy leaves it out, and `param_cov` holds only the
parameters the fit moves.

A parameter flagged `tied` with no `tied=` given, or `tied=` given with no parameter flagged, is
a `ValueError`: AstroPy keeps the function in the parameter, so the two cannot disagree there.
`LinearLSQFitter` cannot hold a tied parameter, and raises AstroPy's `ValueError`, "Optimizer
cannot handle tied parameter constraints.". A model of your own carries `tied` from
`fit_parameters` to `with_parameters` as it carries `fixed`.

## Linear models

`LinearLSQFitter` fits the polynomials, `Const1D`, `Linear1D` and `Planar2D` in one solve, with
no starting values and no iterations: the model's `fit_deriv` is the matrix of the system, and
its singular value decomposition gives the coefficients that minimize the squared residuals.

```python
from astrobaryon.modeling.fitting import LinearLSQFitter
from astrobaryon.modeling.models import Chebyshev1D
from linalg import LinAlgError


def main() -> Raises[None, ValueError | LinAlgError]:
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y = Array([1.0, 3.1, 4.9, 7.2, 8.8])
    fitter = LinearLSQFitter()
    fitted = fitter(Chebyshev1D(1, domain=(0.0, 4.0)), x, y)
    print(fitted.parameters)
    info = fitter.fit_info
    if info is not None:
        print(info.rank, info.residuals)
```

It prints what AstroPy 8.0.3 prints:

```text
[5.   3.94]
2 [0.091]
```

It takes the calls of the other fitters, `fitter(model, x, y)`, `fitter(model, x, y, z)` and the
same on grids, with two keywords: `weights`, as the other fitters take it, and `rcond`, the ratio to
the largest singular value below which a singular value counts as zero, by default ε times the
larger side of the system, as `lstsq` has it. A fixed coefficient keeps its value and the rest are
fitted around it. A series with no domain is given the range of the points first. Its `fit_info` is
a `LinearFitInfo` with the names of AstroPy's dictionary: `residuals`, `rank`, `singular_values` and
`params`. A system of lower rank than its free coefficients still gives an answer, the smallest one,
with AstroPy's warning, `The fit may be poorly conditioned`: `fit_info.rank` says so too.

With `LinearLSQFitter(calc_uncertainties=True)` a fit also finds the covariance of its free
parameters, which AstroPy keeps in the model's `cov_matrix` and Baryon in `fit_info.param_cov`: (AᵀA)⁻¹
of the points' equations A, times the sum of the squared residuals over the degrees of freedom. The
square roots of its diagonal are the uncertainties, AstroPy's `model.slope.std`:

```python
from astrobaryon.modeling.fitting import LinearLSQFitter
from astrobaryon.modeling.models import Linear1D
from linalg import LinAlgError
from math import sqrt


def main() -> Raises[None, ValueError | LinAlgError]:
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y = Array([1.0, 3.1, 4.9, 7.2, 8.8])
    fitter = LinearLSQFitter(calc_uncertainties=True)
    line = fitter(Linear1D(), x, y)
    info = fitter.fit_info
    if info is not None:
        covariance = info.param_cov
        if covariance is not None:
            print(f"slope {line.slope.value:.3f} ± {sqrt(covariance[0, 0]):.3f}")
            print(f"intercept {line.intercept.value:.3f} ± {sqrt(covariance[1, 1]):.3f}")
```

```text
slope 1.970 ± 0.055
intercept 1.060 ± 0.135
```

It is None without a point more than there are free parameters, or where the points do not settle
them, as AstroPy then sets no `cov_matrix`.

## The simplex

`SimplexLSQFitter` walks a simplex, one point more than there are free parameters, downhill to
the least sum of squared residuals, from the model's values alone. It is for a model with
corners, such as `Trapezoid1D` or `Disk2D`, whose derivatives mislead the other fitters; elsewhere
it is slower than they are and gives no covariance.

It takes the calls of `LevMarLSQFitter`, with `weights`, `maxiter`, `acc` and `tied`. `maxiter`
is the steps of the simplex, 100 unless given, and few models settle in so few: a fit that stops
early gives AstroPy's `AstropyUserWarning`, so pass 1000 or so. `acc`, 1e-7, is how close the
simplex's points must come to each other. Its `fit_info` is a `SimplexFitInfo`: `final_func_val`,
the least sum of squares, `numiter`, `num_function_calls` and `exit_mode`, 0 for a fit that
settled, 1 for too many calls and 2 for too many steps.

## Sequential least squares

`SLSQPLSQFitter` runs SciPy's `fmin_slsqp`: each step solves for the least of a quadratic drawn
through the slopes seen so far, within the bounds. It takes the calls of `SimplexLSQFitter`, and
`epsilon`, the step of a difference. `acc`, 1e-7, is a change of the sum of squared residuals
itself, not a part of it, so data far below 1 end the fit at once: scale them, or use
[`TRFLSQFitter`](#the-fitters), the better first choice. Its `fit_info` is an `SLSQPFitInfo`:
`final_func_val`, `numiter`, `exit_mode`, 0 for a fit that settled, and `message`. It prints
nothing, where AstroPy writes SciPy's summary.

The four fitters of a `Spline1D` are with [splines](astrobaryon-modeling.md#splines).

## Dropping outliers

A cosmic ray or a bad pixel pulls a least-squares fit far off. `FittingWithOutlierRemoval` fits,
[sigma clips](astrobaryon-stats.md) the residuals, and fits the points left again, until no more
are clipped or `niter` times, 3 unless given. It gives the fitted model and a mask of the data,
True where a point was dropped:

```python
from astrobaryon.modeling.fitting import (
    FittingWithOutlierRemoval, LinearLSQFitter, NonFiniteValueError, TRFLSQFitter,
)
from astrobaryon.modeling.models import Gaussian1D, Polynomial1D
from astrobaryon.stats import SigmaClip
from linalg import LinAlgError


def main() -> Raises[None, NonFiniteValueError | ValueError | LinAlgError]:
    x = Array.linspace(-4.0, 4.0, 41)
    y = Gaussian1D(amplitude=3.0, mean=0.5, stddev=1.2)(x)
    y[5] = 9.0  # a cosmic ray
    robust = FittingWithOutlierRemoval(TRFLSQFitter(), SigmaClip(sigma=3.0), niter=3)
    line, clipped = robust(Gaussian1D(), x, y)
    print(f"{line.amplitude.value:.6f} {line.mean.value:.6f} {line.stddev.value:.6f}")
    print(clipped[5], clipped[6])
    info = robust.fit_info
    if info is not None:
        print(info.niter)

    sky = 2.0 + 0.5 * x
    sky[20] = 40.0
    straight = FittingWithOutlierRemoval(LinearLSQFitter(), SigmaClip(sigma=3.0))
    trend, _ = straight(Polynomial1D(1), x, sky)
    print(f"{trend.coefficients[0].value:.6f} {trend.coefficients[1].value:.6f}")
```

It prints what AstroPy 8.0.3 prints:

```text
3.000000 0.500000 1.200000
True False
2
2.000000 0.500000
```

It takes any fitter here and a `SigmaClip`, and is called as the fitter is, on lines, points or
grids, with `weights=`; one weight serves every point where the fitter takes one, and AstroPy raises
`IndexError`. `fit_info.niter` is how many times it clipped and fitted again, and
`fitter` is the fitter, whose own `fit_info` tells of the last fit. A linear fitter takes only linear
models, so `FittingWithOutlierRemoval` is a function that builds one of two structs:
`LinearOutlierRemoval` for a `LinearLSQFitter`, and `NonlinearOutlierRemoval` for the rest, whose
union is named `NonlinearFitter`. Both keep what they were given as `fitter`, `outlier_func` and
`niter`, and their `fit_info` is an `OutlierFitInfo`, None before the first fit.
Clipping finds a point only when it stands out from the spread of the residuals: with few points
or many outliers, a robust estimate of the start or a `SigmaClip` with `stdfunc="mad_std"` does
better.

## A model of your own

A fitter fits any struct with one of two traits, named as AstroPy's base classes are:
`Fittable1DModel` for a model of one input and `Fittable2DModel` for one of two. Both require
`FittableModel`. A model names its trait and has its four methods:

| Method | What it gives |
| --- | --- |
| `fit_parameters(self) -> list[Parameter]` | Its parameters, with their values, `fixed`, `tied` and bounds, in order |
| `with_parameters(self, values) -> Self` | A copy holding `values`, in that order, with the same constraints |
| `fit_evaluate(self, x, values)`, or `(self, x, y, values)` | The model of `values` at each point |
| `fit_derivatives(self, x, values)`, or `(self, x, y, values)` | Its derivatives, one row per parameter and one column per point, or None to have the fitter estimate them |

```python
from astrobaryon.modeling.models import Fittable1DModel, Parameter


class Line(Struct, Fittable1DModel):
    slope: Parameter
    intercept: Parameter

    def __init__(self, slope: f64 = 1.0, intercept: f64 = 0.0):
        self.slope = Parameter("slope", slope)
        self.intercept = Parameter("intercept", intercept)

    def fit_parameters(self) -> list[Parameter]:
        return [
            Parameter("slope", self.slope.value, self.slope.fixed),
            Parameter("intercept", self.intercept.value, self.intercept.fixed),
        ]

    def with_parameters(self, values: Array[f64, 1]) -> Line:
        line = Line(values[0], values[1])
        line.slope.fixed = self.slope.fixed
        line.intercept.fixed = self.intercept.fixed
        return line

    def fit_evaluate(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 1]:
        return values[0] * x + values[1]

    def fit_derivatives(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 2] | None:
        out: Array[f64, 2] = Array.zeros((2, len(x)))
        for k in range(len(x)):
            out[0, k] = x[k]
            out[1, k] = 1.0
        return out
```

`LevMarLSQFitter()(Line(), x, y)` then fits it. The fit is compiled for `Line`, so each call of
its methods is a direct call, as fast as a fit written for it by hand.

### A model linear in its parameters

`LinearLSQFitter` solves for the parameters in one step, so it takes only a model whose value is a
sum of its parameters, each times something that depends on the point alone. Such a model names the
trait `Linear1DModel`, or `Linear2DModel` for two inputs, where AstroPy's sets `linear = True`. It has
the four methods above and two more:

| Method | What it gives |
| --- | --- |
| `fit_domain(self, x) -> Raises[Self, ValueError]`, or `(self, x, y)` | A copy with the domain the fitter gives it: the range of the points for a model that has a domain and was given none, as the polynomials do, and otherwise the model as it is |
| `fit_mapped(self, x)`, or `(self, x, y)` | The points mapped from the domain to the window, or a copy of the points for a model without a domain. `fit_derivatives` gets these. Two inputs give a tuple of two arrays |

Its `fit_derivatives` must give the derivatives, which are the columns of the system the fitter
solves, and each point's column must depend on that point alone: with 1,000 points or more the fitter
asks for them a stretch of points at a time, on every core. Only `fit_domain` sees every point at once.

```python
from astrobaryon.modeling.fitting import LinearLSQFitter
from astrobaryon.modeling.models import Linear1DModel, Parameter
from linalg import LinAlgError


class Reciprocal(Struct, Linear1DModel):
    """`level + slope / x`, linear in both of its parameters."""

    level: Parameter
    slope: Parameter

    def __init__(self, level: f64 = 0.0, slope: f64 = 1.0):
        self.level = Parameter("level", level)
        self.slope = Parameter("slope", slope)

    def fit_parameters(self) -> list[Parameter]:
        return [
            Parameter("level", self.level.value, self.level.fixed),
            Parameter("slope", self.slope.value, self.slope.fixed),
        ]

    def with_parameters(self, values: Array[f64, 1]) -> Reciprocal:
        model = Reciprocal(values[0], values[1])
        model.level.fixed = self.level.fixed
        model.slope.fixed = self.slope.fixed
        return model

    def fit_evaluate(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 1]:
        return values[0] + values[1] / x

    def fit_derivatives(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 2] | None:
        out: Array[f64, 2] = Array.ones((2, len(x)))
        for k in range(len(x)):
            out[1, k] = 1.0 / x[k]
        return out

    def fit_domain(self, x: Array[f64, 1]) -> Raises[Reciprocal, ValueError]:
        return self.with_parameters(Array([self.level.value, self.slope.value]))

    def fit_mapped(self, x: Array[f64, 1]) -> Array[f64, 1]:
        return x.copy()


def main() -> Raises[None, ValueError | LinAlgError]:
    x = Array([1.0, 2.0, 4.0, 5.0, 8.0, 10.0])
    y = Array([5.1, 2.9, 2.1, 1.7, 1.6, 1.3])
    fitted = LinearLSQFitter()(Reciprocal(), x, y)
    print(f"{fitted.level.value:.6f} {fitted.slope.value:.6f}")
```

It prints `0.964653 4.097509`, what AstroPy 8.0.3 gives for the same model.

### A model with a bounding box

A model that is dark outside a rectangle names `Bounded2DModel` instead of `Fittable2DModel`, and
adds `fit_bounding_box(self, values)`: the rectangle of the model of `values`, as
`((y_low, y_high), (x_low, x_high))`. Photutils'
[`make_model_image`](photutils-datasets.md#the-box-of-each-source) then draws each source in its own
rectangle. One whose rectangle can be wider or narrower names `Scaled2DModel` and adds
`fit_bounding_box_at(self, values, factor)`, the rectangle of `factor` widths each way.
`Gaussian2D` has both and `Box2D` the first.

## Cost

Each step of either fitter calls the model once on every point. `LevMarLSQFitter` calls the
derivatives once per accepted step, or the model once more per free parameter where differences
estimate them, and factors the points-by-parameters Jacobian, about 2mn² operations for m points and
n parameters: a fit of `Gaussian2D` to a 25 by 25 cutout factors 625 by 6 numbers per step and takes
5 to 10 steps. `TRFLSQFitter` also decomposes that matrix by its singular values each step, a few
times the cost. From 1,000 points on it first factors the matrix to a square one of n by n, as
LAPACK does, which costs as much as a step of `LevMarLSQFitter`; from 8,192 points on it does so a
block of 4,096 points at a time, on every core. `TRFLSQFitter` fits a `Gaussian2D` to an image of a
million pixels in 0.69 s on one core and 0.37 on four, where AstroPy takes 1.75. `DogBoxLSQFitter`
costs what `TRFLSQFitter` does, and `LMLSQFitter` what `LevMarLSQFitter` does. `LinearLSQFitter`
decomposes the points-by-coefficients matrix by its singular values below 1,000 points. From there
on it solves the equations of 512 points at a time, so that they stay in a core's cache, and shares
them among the cores from about 20,000 points on: about 2mn² operations, and no matrix is decomposed
but one of n by n. A `Polynomial2D(2)` fitted to a million points takes 52 ms on one core and 20 on
four, where AstroPy takes 200, and a straight line 19 and 7 (AstroPy 39). Points that do not settle
every coefficient cost the decomposition of the whole matrix, several times as much.
`SimplexLSQFitter` calls the model about twice per step, and takes hundreds of steps.
`FittingWithOutlierRemoval` costs a fit for each time it clips, and one more. `Sersic2D` works its
values out on every core from 4,000 points on: a fit to 60,000 pixels takes about 0.1 s on four
cores. The data are copied once per fit, and a grid is flattened into lines of points.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.modeling.fitting import LevMarLSQFitter` | `from astrobaryon.modeling.fitting import LevMarLSQFitter` | None |
| `fitter(model, x, y, z, weights=w, maxiter=..., acc=..., epsilon=..., estimate_jacobian=..., filter_non_finite=...)` | The same | None |
| `fitter(model, ..., inplace=True)` | `model = fitter(model, ...)` | The fitted copy is always returned |
| `fitter.fit_info["nfev"]` | `fitter.fit_info.nfev`, after checking `fit_info` is not None | `fit_info` is a struct, not a dictionary; `LevMarLSQFitter`'s has no `param_jac`, which AstroPy leaves None |
| `except NonFiniteValueError` | The same | A value, not a subclass of `RuntimeError`: catch it by its own name |
| `TRFLSQFitter` raises `NonFiniteValueError` when any step it tries makes the model NaN | It tries a shorter step | As SciPy's `least_squares` does; most such fits then end well |
| A warning when a fit may have failed | The same | `"Model is linear in parameters; consider using linear fitting methods."` is not given: the fitters take any model of yours, and cannot tell a linear one |
| `model.stddev_1.tied = lambda m: m.stddev_0` | `stddev_1` flagged `tied = True`, and `fitter(model, x, y, tied=same_width)` with `def same_width(model: InOut[CompoundModel1D])` setting it | The function goes to the fitter's call, not the parameter, so a model does not carry its ties to the next fit (card 218); one function sets every tied parameter; Baryon has no lambdas, so it is a named function |
| `LevMarLSQFitter(calc_uncertainties=True)`, `model.cov_matrix`, `model.stds`, and the same of `TRFLSQFitter`, `DogBoxLSQFitter` and `LMLSQFitter` | The same fitter, `fitter.fit_info.param_cov` | `calc_uncertainties` changes nothing, since every fit finds the covariance; it is in `fit_info`, and the models do not hold it |
| `LinearLSQFitter(calc_uncertainties=True)`, `model.cov_matrix`, `model.slope.std` | `LinearLSQFitter(calc_uncertainties=True)`, `fitter.fit_info.param_cov` | The covariance is in `fit_info`, within 2e-11 of AstroPy's; the models do not hold it |
| `SimplexLSQFitter()(model, x, y, maxiter=..., acc=...)` | The same | `fmin`'s other keywords, `ftol`, `maxfun` and `verblevel`, are not taken; every parameter fixed is a `ValueError` |
| `FittingWithOutlierRemoval(fitter, sigma_clip, niter=3, sigma=3.0)` | `FittingWithOutlierRemoval(fitter, SigmaClip(sigma=3.0), niter=3)` | The clipper with its settings, which AstroPy takes too, not a function and its keywords; the fitter's own keywords but `weights` are not passed on ([dropping outliers](#dropping-outliers)) |
| `DogBoxLSQFitter()`, `LMLSQFitter()` | The same | A Gaussian's `stddev` starts with a bound, so `LMLSQFitter` warns for it, as in AstroPy |
| `SLSQPLSQFitter()(model, x, y, maxiter=..., acc=..., epsilon=...)` | The same | `verblevel` is not taken: it prints nothing; `model.eqcons` and `model.ineqcons` are not there; every parameter fixed is a `ValueError` |
| `JointFitter` | Coming | [Every name](astropy-coverage.md#astropymodeling) |
| A subclass of `Fittable2DModel` with `evaluate` and `fit_deriv` | A struct that names `Fittable2DModel` and has its four methods | Traits, not inheritance (decision 0031); the values come as one array |
| Parameters and data with units | Coming | Units on parameters follow roadmap 4.2.3 |
| `TRFLSQFitter` and `DogBoxLSQFitter` on data far from 1, such as fluxes near 1e-17 | Fitted in a unit of their own | AstroPy gives back the start ([very small data](#very-small-and-very-large-data)) |
| `IndexError` from `TRFLSQFitter` on no data | `ValueError`, with the same message | The fitters raise no `IndexError`; every bad input is a `ValueError` |
| `TypeError` from `LevMarLSQFitter` on fewer points than free parameters | `ValueError`, with `SciPy`'s message | Baryon has no `TypeError` |
