# Models: `astrobaryon.modeling.models`

`astrobaryon.modeling.models` is AstroPy's models with AstroPy's names: a line profile, a star's
image or a flat sky written as a value that holds its parameters, called on points to give the
model there (roadmap 4.2.7.1). It holds `Gaussian1D`, `Gaussian2D`, `Moffat2D` and `Const2D`,
the models Photutils fits to stars, and every value and derivative has AstroPy 8.0.3's bits.
The fitters that move the parameters to fit data, `LevMarLSQFitter` and `TRFLSQFitter`, are in
[`astrobaryon.modeling.fitting`](astrobaryon-fitting.md).

```python
from astrobaryon.modeling.models import Const2D, Gaussian1D, Gaussian2D, Moffat2D


def main():
    line = Gaussian1D(amplitude=2.0, mean=0.5, stddev=0.1)
    print(line(0.5), line.fwhm)
    star = Gaussian2D(amplitude=10.0, x_mean=3.0, y_mean=4.0, x_stddev=1.5, y_stddev=1.0)
    star.x_mean.fixed = True
    print(star.x_fwhm, star.y_fwhm, star.x_mean.fixed, star.x_stddev.min)
    sky = Const2D(amplitude=0.25)
    x = Array([2.0, 3.0, 4.0])
    y = Array([4.0, 4.0, 4.0])
    print(star(x, y) + sky(x, y))
    psf = Moffat2D(amplitude=5.0, x_0=0.0, y_0=0.0, gamma=2.0, alpha=3.0)
    print(psf(2.0, 0.0), psf.param_names)
    print(line.fit_deriv(Array([0.5, 0.6]), 2.0, 0.5, 0.1))
```

It prints:

```text
2.0 0.23548200450309495
3.5322300675464238 2.3548200450309493 True 1.1754943508222875e-38
[ 8.25737403 10.25        8.25737403]
0.625 ['amplitude', 'x_0', 'y_0', 'gamma', 'alpha']
[[ 1.          0.60653066]
 [ 0.         12.13061319]
 [ 0.         12.13061319]]
```

Every line is what AstroPy 8.0.3 prints, but for `param_names`, which AstroPy gives as a tuple.
`fixed` and the lower bound on each standard deviation are what a fitter reads: a fixed
parameter keeps its value, and a bounded one stays within its bounds.

## What it holds

| Name | Parameters, in order, with defaults | The model |
| --- | --- | --- |
| `Gaussian1D` | `amplitude=1.0`, `mean=0.0`, `stddev=1.0` | `amplitude * exp(-0.5 * (x - mean)**2 / stddev**2)`; `fwhm` is `stddev` times 2 sqrt(2 ln 2) |
| `Gaussian2D` | `amplitude=1.0`, `x_mean=0.0`, `y_mean=0.0`, `x_stddev=1.0`, `y_stddev=1.0`, `theta=0.0` | An elliptical Gaussian whose `x_stddev` axis is turned `theta` radians counterclockwise from the x axis; `x_fwhm` and `y_fwhm` |
| `Moffat2D` | `amplitude=1.0`, `x_0=0.0`, `y_0=0.0`, `gamma=1.0`, `alpha=1.0` | `amplitude * (1 + r**2 / gamma**2)**(-alpha)`, `r` the distance from `(x_0, y_0)`; `fwhm` is `2 abs(gamma) sqrt(2**(1 / alpha) - 1)` |
| `Const2D` | `amplitude=1.0` | `amplitude` everywhere |
| `FittableModel`, `Fittable1DModel`, `Fittable2DModel` | — | The traits a fitter fits a model by, which every model here has and a program's own model can name ([a model of your own](astrobaryon-fitting.md#a-model-of-your-own)) |
| `Parameter` | `name`, `value`, `fixed=False`, `min=None`, `max=None` | One parameter: `model.amplitude.value` reads or sets the number, `fixed` holds it during a fit, `min` and `max` bound it, and `bounds` gives both |

Each model is called on one point, `model(x)` or `model(x, y)`; on a line of points, two arrays
of the same length; or on a grid, two two-dimensional arrays of the same shape such as
`numpy.mgrid` gives. It also has:

- `param_names`, the parameters' names in order, and `parameters`, their values as an array.
- `evaluate(x, ..., amplitude, ...)`, the model of the parameters given rather than its own, on
  a line of points, as a fitter calls it.
- `fit_deriv(x, ..., amplitude, ...)`, the derivatives of that model with respect to each
  parameter: one row per parameter, in the order of `param_names`, and one column per point.
  `Const2D` has none, as in AstroPy: a fitter differentiates it numerically.

The standard deviations of both Gaussians start with the lower bound AstroPy gives them,
1.1754943508222875e-38, the smallest normal `f32`, so a fit never makes one zero or negative.

## Cost

One `exp` per point for a Gaussian, and a `sin`, a `cos` and a `sin` of twice the angle per call
for `Gaussian2D`'s shape; one `pow` per point for a Moffat. `fit_deriv` makes one array of one
row per parameter and one column per point: a fit of a 25 by 25 cutout with `Gaussian2D` holds
6 by 625 numbers.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.modeling.models import Gaussian2D` | `from astrobaryon.modeling.models import Gaussian2D` | None |
| `g(x, y)`, `g.evaluate(...)`, `g.fit_deriv(...)`, `g.x_fwhm` | The same | None, to the last bit where the C library is glibc, elsewhere within 1e-14 of the value or of the amplitude when the value is smaller; `fit_deriv` gives one array with a row per parameter rather than a list of arrays |
| `g.amplitude * 2`, `g.amplitude = 3.0` | `g.amplitude.value * 2`, `g.amplitude.value = 3.0` | A parameter is not a number: read and set its `value` |
| `g.param_names` | The same | A list rather than a tuple |
| `print(g.amplitude)` | `print(g.amplitude.value)` | Printing a parameter shows every field, not AstroPy's `Parameter('amplitude', value=1.0)` |
| `g.amplitude.tied`, `Gaussian2D(cov_matrix=...)`, parameters with units | Not yet | Tied parameters are roadmap 4.2.7.2, since a parameter that holds a function needs a language change (decision 0026); `cov_matrix` is not provided; units on parameters follow roadmap 4.2.3 |
| `Gaussian1D() + Const1D()`, the other models of `astropy.modeling` | Not yet | Compound models and the rest of `astropy.modeling` are roadmap 4.2.7 |
