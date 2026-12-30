# Models: `astrobaryon.modeling.models`

`astrobaryon.modeling.models` is AstroPy's models with AstroPy's names: a line profile, a star's
image or a flat sky written as a value that holds its parameters, called on points to give the model
there (roadmap 4.2.7.1, 4.2.7.3 to 4.2.7.6, 4.2.7.8, 4.2.7.9, 4.2.7.12 and 4.2.19.12). It holds the
models Photutils fits to stars, `Gaussian1D`, `Gaussian2D`, `Moffat2D` and `Const2D`, and AstroPy's
other functional models: line profiles, power laws, waves, exponentials, star cluster profiles,
boxes, disks, rings, planes, the Airy disk, the Sersic profiles of galaxies, the polynomial series
in one and two dimensions, the black body, tables of values, [splines](#splines), the [halo of dark
matter](#halos-of-dark-matter) around a galaxy, and compounds: models joined by arithmetic, fed into
one another or with an input held ([what it holds](#what-it-holds)). Models side by side, rotations and
other models that give more than one value have a page of their own, [Models that give several
values](astrobaryon-transforms.md). Values and derivatives have
AstroPy 8.0.3's bits, but for the five models [accuracy](#accuracy) lists. The fitters that move the
parameters to fit data, such as `LevMarLSQFitter` and `TRFLSQFitter`, are in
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
parameter keeps its value, and a bounded one stays within its bounds. Both can also be given when
the model is made, as in AstroPy: `Gaussian1D(2.0, 0.5, 0.1, fixed={"mean": True},
bounds={"stddev": (None, 5.0)})`. A pair of bounds takes the place of the model's own, `None`
leaves a side open, and a name the model does not have stops the program with AstroPy's message.
Every model with parameters takes them but `BlackBody` and `NFW`.

A second example shows the models of roadmap 4.2.7.3:

```python
from astrobaryon.modeling.models import Lorentz1D, Polynomial1D, Sersic1D, Voigt1D


def main():
    trend = Polynomial1D(2, coefficients=[1.0, -2.0, 0.5])
    print(trend(2.0), trend.param_names)
    line = Lorentz1D(amplitude=3.0, x_0=1.0, fwhm=0.5)
    print(line(1.25))
    profile = Voigt1D(x_0=0.0, amplitude_L=1.0, fwhm_L=0.5, fwhm_G=0.3)
    print(profile(0.1))
    galaxy = Sersic1D(amplitude=2.0, r_eff=1.5, n=4.0)
    print(galaxy(3.0))
```

It prints:

```text
-1.0 ['c0', 'c1', 'c2']
1.5
0.77542092566864
0.46863578938733097
```

AstroPy 8.0.3 prints the same number for the Sersic profile and 0.7754209256686395 for the Voigt
profile, which is within the bounds of [accuracy](#accuracy).

## What it holds

| Name | Parameters, in order, with defaults | The model |
| --- | --- | --- |
| `Gaussian1D` | `amplitude=1.0`, `mean=0.0`, `stddev=1.0` | `amplitude * exp(-0.5 * (x - mean)**2 / stddev**2)`; `fwhm` is `stddev` times 2 sqrt(2 ln 2) |
| `Gaussian2D` | `amplitude=1.0`, `x_mean=0.0`, `y_mean=0.0`, `x_stddev=1.0`, `y_stddev=1.0`, `theta=0.0` | An elliptical Gaussian whose `x_stddev` axis is turned `theta` radians counterclockwise from the x axis; `x_fwhm` and `y_fwhm` |
| `Moffat2D` | `amplitude=1.0`, `x_0=0.0`, `y_0=0.0`, `gamma=1.0`, `alpha=1.0` | `amplitude * (1 + r**2 / gamma**2)**(-alpha)`, `r` the distance from `(x_0, y_0)`; `fwhm` is `2 abs(gamma) sqrt(2**(1 / alpha) - 1)` |
| `Const2D` | `amplitude=1.0` | `amplitude` everywhere |
| `Lorentz1D` | `amplitude=1.0`, `x_0=0.0`, `fwhm=1.0` | `amplitude * (fwhm / 2)**2 / ((x - x_0)**2 + (fwhm / 2)**2)` |
| `Moffat1D` | `amplitude=1.0`, `x_0=0.0`, `gamma=1.0`, `alpha=1.0` | `amplitude * (1 + ((x - x_0) / gamma)**2)**(-alpha)`; `fwhm` as `Moffat2D`'s |
| `Voigt1D` | `x_0=0.0`, `amplitude_L=1.0`, `fwhm_L=2/π`, `fwhm_G=ln 2` | A Lorentzian of height `amplitude_L` and width `fwhm_L` smoothed by a Gaussian of width `fwhm_G`, by the Faddeeva function `special.wofz` |
| `Const1D` | `amplitude=1.0` | `amplitude` everywhere |
| `Linear1D` | `slope=1.0`, `intercept=0.0` | `slope * x + intercept`; `inverse` is the line that gives `x` back |
| `PowerLaw1D` | `amplitude=1.0`, `x_0=1.0`, `alpha=1.0` | `amplitude * (x / x_0)**(-alpha)` |
| `BrokenPowerLaw1D` | `amplitude=1.0`, `x_break=1.0`, `alpha_1=1.0`, `alpha_2=1.0` | `amplitude * (x / x_break)**(-alpha_1)` below the break, `alpha_2` above |
| `ExponentialCutoffPowerLaw1D` | `amplitude=1.0`, `x_0=1.0`, `alpha=1.0`, `x_cutoff=1.0` | `amplitude * (x / x_0)**(-alpha) * exp(-x / x_cutoff)` |
| `LogParabola1D` | `amplitude=1.0`, `x_0=1.0`, `alpha=1.0`, `beta=0.0` | `amplitude * (x / x_0)**(-alpha - beta * ln(x / x_0))` |
| `Box1D` | `amplitude=1.0`, `x_0=0.0`, `width=1.0` | `amplitude` within `width / 2` of `x_0`, edges included, 0 elsewhere |
| `Trapezoid1D` | `amplitude=1.0`, `x_0=0.0`, `width=1.0`, `slope=1.0` | A flat top of `width` about `x_0` with sides of `slope` down to 0 |
| `Box2D` | `amplitude=1.0`, `x_0=0.0`, `y_0=0.0`, `x_width=1.0`, `y_width=1.0` | `amplitude` within the rectangle, edges included, 0 elsewhere |
| `Planar2D` | `slope_x=1.0`, `slope_y=1.0`, `intercept=0.0` | `slope_x * x + slope_y * y + intercept` |
| `AiryDisk2D` | `amplitude=1.0`, `x_0=0.0`, `y_0=0.0`, `radius=1.0` | The image of a point through a round aperture, `amplitude * (2 J1(πr') / (πr'))**2`, its first zero at `radius` |
| `Sersic1D` | `amplitude=1.0`, `r_eff=1.0`, `n=4.0` | A galaxy's brightness at radius `r`, `amplitude * exp(-b_n ((r / r_eff)**(1 / n) - 1))`, `b_n` from `special.gammaincinv` |
| `Sersic2D` | `amplitude=1.0`, `r_eff=1.0`, `n=4.0`, `x_0=0.0`, `y_0=0.0`, `ellip=0.0`, `theta=0.0` | The same on an ellipse of ellipticity `ellip` turned `theta` radians |
| `Polynomial1D`, `Chebyshev1D`, `Legendre1D` | `degree`, then `domain`, `window` and `coefficients`, or `c0=0.0` to `c9` by name | The series `c0 + c1 P1(x) + ...` of powers, Chebyshev or Legendre polynomials ([polynomials](#polynomials)) |
| `Polynomial2D` | `degree`, then `x_domain`, `y_domain`, `x_window`, `y_window`, `coefficients`, or `c0_0=0.0` to `c3_3` by name | Every power `x**i y**j` with `i + j <= degree` |
| `Hermite1D` | `degree`, then `domain`, `window` and `coefficients`, or `c0=0.0` to `c9` by name | The series of the physicists' Hermite polynomials, `H1(x) = 2 x` |
| `Sine1D`, `Cosine1D`, `Tangent1D` | `amplitude=1.0`, `frequency=1.0`, `phase=0.0` | `amplitude * sin(2π (frequency * x + phase))` and so on, the phase in whole oscillations; `inverse` is the model below |
| `ArcSine1D`, `ArcCosine1D`, `ArcTangent1D` | `amplitude=1.0`, `frequency=1.0`, `phase=0.0` | `(asin(x / amplitude) / 2π - phase) / frequency` and so on: where the wave of the same parameters is `x`; `inverse` is that wave |
| `Exponential1D`, `Logarithmic1D` | `amplitude=1.0`, `tau=1.0` | `amplitude * exp(x / tau)` and `amplitude * ln(x / tau)`, `tau` not 0; each other's `inverse` |
| `RedshiftScaleFactor` | `z=0.0` | `x * (1 + z)`, a wavelength redshifted; `inverse` takes it back |
| `SmoothlyBrokenPowerLaw1D` | `amplitude=1.0`, `x_break=1.0`, `alpha_1=-2.0`, `alpha_2=2.0`, `delta=1.0` | A power law whose index turns from `alpha_1` to `alpha_2` over a width `delta` in `ln x`; a fit keeps `amplitude` at least 0 and `delta` at least 0.001 |
| `Schechter1D` | `phi_star=1.0`, `m_star=-20.0`, `alpha=-1.0` | How many galaxies there are of absolute magnitude `x`: `0.4 ln(10) phi_star f**(alpha + 1) exp(-f)`, `f = 10**(-0.4 (x - m_star))` |
| `KingProjectedAnalytic1D` | `amplitude=1.0`, `r_core=1.0`, `r_tide=2.0` | A star cluster's density on the sky at radius `x`, 0 past `r_tide`; `concentration` is `log10(r_tide / r_core)` |
| `Plummer1D` | `mass=1.0`, `r_plum=1.0` | A star cluster's density at radius `x`, `3 mass / (4π r_plum**3) (1 + (x / r_plum)**2)**(-5 / 2)` |
| `Drude1D` | `amplitude=1.0`, `x_0=1.0`, `fwhm=1.0` | `amplitude (fwhm / x_0)**2 / ((x / x_0 - x_0 / x)**2 + (fwhm / x_0)**2)`, a dust feature, `x_0` not 0 |
| `RickerWavelet1D`, `RickerWavelet2D` | `amplitude=1.0`, `x_0=0.0`, (`y_0=0.0`,) `sigma=1.0` | The Mexican hat: a Gaussian's negative second derivative, scaled to `amplitude` |
| `Lorentz2D` | `amplitude=1.0`, `x_0=0.0`, `y_0=0.0`, `fwhm=1.0` | `Lorentz1D` of the distance from `(x_0, y_0)` |
| `Disk2D` | `amplitude=1.0`, `x_0=0.0`, `y_0=0.0`, `R_0=1.0` | `amplitude` within `R_0` of the middle, the edge included, 0 elsewhere |
| `Ring2D` | `amplitude=1.0`, `x_0=0.0`, `y_0=0.0`, `r_in=1.0`, `width=1.0` | `amplitude` from `r_in` to `r_in + width`, 0 elsewhere; `r_out=` may stand in for either |
| `TrapezoidDisk2D` | `amplitude=1.0`, `x_0=0.0`, `y_0=0.0`, `R_0=1.0`, `slope=1.0` | `amplitude` within `R_0`, then falling by `slope` per unit of radius to 0 |
| `Ellipse2D` | `amplitude=1.0`, `x_0=0.0`, `y_0=0.0`, `a=1.0`, `b=1.0`, `theta=0.0` | `amplitude` inside the ellipse of half axes `a` and `b`, turned `theta` radians, 0 elsewhere |
| `GeneralSersic2D` | `Sersic2D`'s, then `c=0.0` | `Sersic2D` with lines of equal brightness boxy for `c` above 0 and disky below |
| `BlackBody` | `temperature=5000 K`, `scale=1.0` | The Planck function `2 h nu**3 / (c**2 (exp(h nu / k T) - 1))` times `scale`, per unit frequency or, for a `scale` in `erg / (cm2 AA s sr)`, per unit wavelength ([black bodies](#black-bodies)) |
| `Chebyshev2D`, `Legendre2D` | `x_degree`, `y_degree`, then `x_domain`, `x_window`, `y_domain`, `y_window`, `coefficients`, or `c0_0=0.0` to `c3_3` by name | Every product `P_i(x) P_j(y)` with `i <= x_degree` and `j <= y_degree` |
| `Shift` | `offset=0.0` | `x + offset`, a coordinate moved; `inverse` moves it back |
| `Scale`, `Multiply` | `factor=1.0` | `factor * x`; `inverse` divides. AstroPy's two differ for units alone |
| `Tabular1D`, `Tabular2D` | `points=None`, `lookup_table`, `method="linear"`, `bounds_error=True`, `fill_value=nan` | A table of values read between its points ([tables as models](#tables-as-models)); no parameters |
| `Spline1D` | `knots`, `coeffs=None`, `degree=3`, `bounds=None` | Polynomials that join smoothly at the knots, found by the [spline fitters](#splines); no parameters |
| `NFW` | `mass=1 solMass`, `concentration=1.0`, `redshift=0.0`, `massfactor=("critical", 200.0)`, `cosmo=None` | The density of a [halo of dark matter](#halos-of-dark-matter) at a radius |
| `CompoundModel1D`, `CompoundModel2D` | Built by `+`, `-`, `*`, `/`, `**` and `\|`, by `fix_inputs`, or from a model of your own | Models of one input, or of two, joined as AstroPy's `CompoundModel` joins them ([compound models](#compound-models)) |
| `Model1D`, `Model2D`, `Operand1D`, `Operand2D`, `Submodel` | — | The unions of the models a compound joins ([compound models](#compound-models)) |
| `Bounded2DModel`, `Scaled2DModel` | — | The traits of a model with a bounding box, and of one whose box takes a factor, which Photutils' [`make_model_image`](photutils-datasets.md#the-box-of-each-source) draws each source in ([a model with a bounding box](astrobaryon-fitting.md#a-model-with-a-bounding-box)) |
| `FittableModel`, `Fittable1DModel`, `Fittable2DModel` | — | The traits a fitter fits a model by, which every model here has and a program's own model can name ([a model of your own](astrobaryon-fitting.md#a-model-of-your-own)) |
| `Linear1DModel`, `Linear2DModel` | — | The traits of a model linear in its parameters, which `LinearLSQFitter` solves in one step: the polynomials, `Const1D`, `Linear1D` and `Planar2D`; a program's own model can name them ([a model linear in its parameters](astrobaryon-fitting.md#a-model-linear-in-its-parameters)) |
| `Parameter` | `name`, `value`, `fixed=False`, `min=None`, `max=None` | One parameter: `model.amplitude.value` reads or sets the number, `fixed` holds it during a fit, `min` and `max` bound it, and `bounds` gives both |

Each model is called on one point, `model(x)` or `model(x, y)`; on a line of points, two arrays
of the same length; or on a grid, two two-dimensional arrays of the same shape such as
`numpy.mgrid` gives. It also has:

- `param_names`, the parameters' names in order, and `parameters`, their values as an array.
- `evaluate(x, ..., amplitude, ...)`, the model of the parameters given rather than its own, on
  a line of points, as a fitter calls it.
- `fit_deriv(x, ..., amplitude, ...)`, the derivatives of that model with respect to each
  parameter: one row per parameter, in the order of `param_names`, and one column per point.
  `Const2D`, the wavelets, and the boxes, disks, rings and ellipses have none, as in AstroPy: a
  fitter differentiates them numerically.
- `fwhm` on `Lorentz1D`, `Moffat1D` and `Voigt1D` reads the width; `input_units` and the other
  members of AstroPy's `Model` class are not provided.

The standard deviations of both Gaussians start with the lower bound AstroPy gives them,
1.1754943508222875e-38, the smallest normal `f32`, so a fit never makes one zero or negative.

## Polynomials

A polynomial model holds its degree and its coefficients, one `Parameter` each, named `c0`, `c1`
and so on as `param_names` gives them, or `c1_0` for `x` and `c0_1` for `y` in two variables. They
are given by name when the model is made and read by name, `model.c1.value`, as in AstroPy. To
change one afterwards, use the list `model.coefficients`, which holds them in the order of
`param_names`:

```python
from astrobaryon.modeling.models import Chebyshev2D, Polynomial1D


def main():
    trend = Polynomial1D(2, c0=1.0, c1=-2.0, c2=0.5, fixed={"c0": True})
    trend.coefficients[2].fixed = True
    print(trend.param_names, trend.c1.value, trend.c2)
    surface = Chebyshev2D(1, 1, x_domain=(0.0, 100.0), y_domain=(0.0, 50.0), c1_0=3.0)
    print(surface.param_names, surface.c1_0.value)
```

It prints:

```text
['c0', 'c1', 'c2'] -2.0 Parameter('c2', value=0.5, fixed=True)
['c0_0', 'c1_0', 'c0_1', 'c1_1'] 3.0
```

A program may read the degree while it runs, and the names of a class are fixed when it is
compiled. So the names go up to `c9`, and up to the power 3 of each variable in two; the list
goes on, `coefficients=[...]` when the model is made and `model.coefficients[12]` after. A name
past the degree stops the program, where AstroPy raises, and so does giving both the list and a
name. `model.c1` is a copy, so `model.c1.value = 3.0` is a compile error.

A point is first mapped from the model's `domain` to its `window`, as AstroPy does, so that a
series stays well conditioned far from 0. Windows are `(-1, 1)` unless given. `Polynomial1D` and
`Polynomial2D` keep AstroPy's default domain `(-1, 1)`, which maps nothing; the Chebyshev and
Legendre series have no domain unless given, and `LinearLSQFitter` then sets it to the range of
the points, as AstroPy's does. A negative degree, or a list of coefficients of the
wrong length, stops the program, since AstroPy raises there and a
polynomial whose degree does not match its coefficients is a mistake in the program, not in its
data. The sums run in AstroPy's order, Horner's rule for powers and Clenshaw's for the series,
so they keep its bits.

## Tables as models

`Tabular1D` is a curve known only as a table: a filter's transmission, an extinction curve, a
detector's response. Called, it draws straight lines between the points.

```python
from astrobaryon.modeling.models import Tabular1D, Tabular2D


def main() -> Raises[None, ValueError | RuntimeError]:
    wavelength = Array([400.0, 500.0, 600.0, 700.0])
    transmission = Tabular1D(points=wavelength, lookup_table=Array([0.0, 0.8, 0.6, 0.1]))
    print(transmission(550.0), transmission(Array([400.0, 425.0, 690.0])))
    try:
        print(transmission(350.0))
    except ValueError as error:
        print(error.message)
    transmission.bounds_error = False
    transmission.fill_value = 0.0
    print(transmission(350.0))
    pixel_to_wavelength = Tabular1D(lookup_table=wavelength)
    wavelength_to_pixel = pixel_to_wavelength.inverse
    print(wavelength_to_pixel(650.0), wavelength_to_pixel.bounding_box)
    flat = Tabular2D(lookup_table=Array([[1.0, 1.25], [0.75, 1.5]]), method="nearest")
    print(flat(0.25, 0.75))
```

It prints the values AstroPy 8.0.3 gives, which has no bounding box for an inverse:

```text
0.7 [0.   0.2  0.15]
One of the requested xi is out of bounds in dimension 0
0.0
2.5 (400.0, 700.0)
1.25
```

- **`points`** rise or fall, not necessarily evenly; 0, 1, 2, ... when left out. `Tabular2D` takes a
  pair, `points=(x, y)`, and `lookup_table[i, j]` is the value at `x[i]`, `y[j]`: for an image
  indexed `[row, column]`, call it as `table(row, column)`.
- **Outside the points**, and at NaN, a call raises `ValueError`. With `bounds_error=False` it gives
  `fill_value` outside, or carries the end's line on when `fill_value` is `None`; and NaN at NaN.
  Both can be set later, as above.
- **`method="nearest"`** gives the value of the nearest point, the lesser of two as near.
- **`inverse`** of a `Tabular1D` reads the table backwards. It raises `RuntimeError` unless the values
  all rise or all fall.
- **A bad table** raises `ValueError` when the model is made: no table, points out of order or of
  another count than the values, or a method SciPy does not know. The points are checked only then;
  a program that writes into `points` afterwards keeps them in order itself.
- **A table joins other models** with `&`, `|` and arithmetic, before them or after, as in AstroPy:
  `Tabular1D(...) & Shift(1.0)`, `Scale(0.5) | transmission`. That makes a
  [transform](astrobaryon-transforms.md), which holds a copy of the table as it is then. A
  transform's call does not raise: outside the points it stops the program with the same message,
  so give a table that may be asked there `bounds_error=False` first. A `Tabular2D` joins nothing.
- **A table takes no part in a fit**, since it has no parameters, and neither does a transform:
  divide the data by the table's values first.

## Splines

A spline is a smooth curve made of polynomials joined at points called knots. It suits data whose
formula is not known, such as the continuum of a spectrum. `Spline1D` holds one, and four fitters of
`astrobaryon.modeling.fitting` find it:

```python
from math import sin

from astrobaryon.modeling.fitting import SplineExactKnotsFitter, SplineSmoothingFitter
from astrobaryon.modeling.models import Spline1D


def main() -> Raises[None, ValueError | RuntimeError]:
    x = Array.linspace(0.0, 6.0, 40)
    y: Array[f64, 1] = Array.zeros(40)
    for k in range(40):
        y[k] = sin(x[k]) + 0.05 * sin(37.0 * x[k])
    smooth = SplineSmoothingFitter()(Spline1D(), x, y, s=0.1)
    print(len(smooth.t_interior), f"{smooth(1.5):.4f} {smooth(1.5, nu=1):.4f}")
    chosen = SplineExactKnotsFitter()(Spline1D(degree=2), x, y, t=[2.0, 4.0])
    print(chosen.t, f"{chosen(1.5):.4f}")
    print(f"{smooth.antiderivative()(3.0):.4f}")
```

```text
3 0.9943 -0.0313
[0. 0. 0. 2. 4. 6. 6. 6.] 1.0084
1.9602
```

| Fitter | Finds | SciPy's name |
| --- | --- | --- |
| `SplineInterpolateFitter()(model, x, y)` | The spline through every point | `InterpolatedUnivariateSpline` |
| `SplineSmoothingFitter()(model, x, y, s=...)` | The one with the fewest knots whose sum of squared residuals is at most `s` | `UnivariateSpline` |
| `SplineExactKnotsFitter()(model, x, y, t=...)` | The least-squares one on the interior knots `t`, or on those of a model made with knots | `LSQUnivariateSpline` |
| `SplineSplrepFitter()(model, x, y, s=..., t=..., task=...)` | The one FITPACK's `splrep` finds | `splrep` |

- The model given says the `degree`, 1 to 5, and may bring knots: `Spline1D(knots=[1.0, 2.0],
  bounds=(0.0, 3.0))`. Everything after `y` is passed by name. Every fitter takes `weights`, one
  over each point's error, and `bbox`, the two ends of the spline.
- `spline(x)` gives the values, `spline(x, nu=1)` those of the first derivative, and
  `spline.derivative()` and `spline.antiderivative()` new splines. `t`, `c`, `t_interior` and `tck`
  are its knots and coefficients.
- `fit_info` is None before the first fit; then `resid` is the weighted sum of squared residuals.
  `SplineSplrepFitter`'s has `fp`, `ier` and `msg`, FITPACK's.
- Knots, coefficients and values have AstroPy 8.0.3's bits in every recorded fit.

## Halos of dark matter

`NFW` is the profile of Navarro, Frenk and White (1996), the density of the dark matter around a
galaxy or in a cluster at a distance from its middle. A halo is given by its mass and by its
concentration, how much the matter crowds towards the middle:

```python
from astrobaryon import units as u
from astrobaryon.modeling.models import NFW


def main() -> Raises[None, ValueError]:
    halo = NFW(mass=1.0e12 * u.M_sun, concentration=10.0, massfactor="200c")
    print(f"{halo.r_virial:.1f} {halo.r_s:.1f} {halo.v_max:.1f}")
    print(f"{halo.circular_velocity(8.0 * u.kpc):.1f}")
    print(f"{halo(8.0 * u.kpc):.0f}")
```

```text
211.0 kpc 21.1 kpc 172.1 km / s
129.6 km / s
7889555 solMass / kpc3
```

- **`massfactor`** says which sphere holds `mass`: one 200 times as dense as the critical density of
  the universe, `"200c"` or `("critical", 200.0)`, 200 times as its mean density of matter,
  `"200m"` or `("mean", 200.0)`, or `"virial"`, the density of Bryan and Norman (1998). The densities
  are those at `redshift` in `cosmo`, [`Planck18()`](astrobaryon-cosmology.md) unless given.
- `r_virial` is that sphere's radius, `r_s` the scale radius, `rho_scale` the scale density,
  `r_max` and `v_max` where and how fast circular orbits are fastest.
- Radii are lengths in any unit, or plain numbers in kiloparsecs; densities are in solar masses per
  cubic kiloparsec. In a fit the parameters are plain numbers, `mass` in solar masses.
- The numbers agree with AstroPy 8.0.3's within 2e-14, and speeds far inside the scale radius within
  1e-12, where the formula subtracts two nearly equal numbers. AstroPy turns units with a cube root
  that is rounded; on the scale radius of the halo above Baryon's last digit is the exact one's.

## Two helpers

`astrobaryon.modeling.utils` has two of AstroPy's helpers. `ellipse_extent(a, b, theta)` is half the
width and half the height of the box around a turned ellipse, to size the image of an `Ellipse2D`.
`poly_map_domain(x, domain, window)` shifts and scales `x` as `Chebyshev1D` and `Legendre1D` do.

## Black bodies

`BlackBody(temperature, scale)` is AstroPy's black body: the Planck function of a temperature in
kelvins times `scale`, a surface brightness in `erg / (cm2 Hz s sr)`. Given a `scale` in
`erg / (cm2 AA s sr)` it gives its values in that unit instead, per unit wavelength, as AstroPy's
does. A Baryon value has one type, so the two kinds are two structs, `BlackBodyNu` and
`BlackBodyLambda`, and `BlackBody`, under AstroPy's class name, is the function that builds the
one its `scale` asks for (the chief designer, 2026-12-20, card 217: models whose parameters have
fixed units now):

```python
from astrobaryon import units as u
from astrobaryon.modeling.models import BlackBody


def main() -> Raises[None, ValueError]:
    sun = BlackBody(temperature=5778.0 * u.K)
    print(sun(6000.0 * u.AA))
    print(sun(Array([1.0, 2.0]) * u.eV))
    print(sun.lambda_max.to(u.nm), sun.bolometric_flux)
    slam = u.erg / (u.cm ** 2 * u.AA * u.s * u.sr)
    star = BlackBody(temperature=9500.0 * u.K, scale=2.0 * slam)
    print(star(5500.0))
```

It prints what AstroPy 8.0.3 prints, to the last digit:

```text
2.9455199417788118e-05 erg / (Hz s sr cm2)
[3.23114312e-05 3.05857685e-05] erg / (Hz s sr cm2)
501.51816462187134 nm 20117407539.97121 erg / (s cm2)
32198546.81505872 erg / (Angstrom s sr cm2)
```

- The temperature is a quantity in kelvins: another unit of temperature, such as `u.deg_C`, does
  not compile. Its parameter holds the number of kelvins, `sun.temperature.value`, with a lower
  bound of 0, as does `scale`; `print(sun.temperature)` shows it without the unit AstroPy adds.
  `BlackBody` raises `ValueError` with AstroPy's message for a temperature below zero; `BlackBodyNu(...)` and `BlackBodyLambda(...)` build without the
  check and stop the program with that message when called. A NaN temperature gives NaN.
- A frequency or wavelength that is negative or not finite gives an `AstropyUserWarning`, as in
  AstroPy, and a frequency of 0 does too.
- A black body is called on a frequency, a wavelength or a photon energy, one quantity or an
  array of them, and on a plain number or array: Hz for `BlackBodyNu`, Å for `BlackBodyLambda`,
  as AstroPy takes a number without a unit. It converts as AstroPy does, through `c / λ` and
  `E / h`, for every unit of frequency, wavelengths in Å and energies in eV given to
  `BlackBodyNu`, and every unit of length, frequencies in Hz and energies in eV given to
  `BlackBodyLambda`. Another unit is converted to the one named first, as a quantity in a
  parameter is ([units](units.md#where-a-unit-is-converted-for-you)), so a wavelength in μm
  given to `BlackBodyNu` can differ from AstroPy's result in its last bits.
- `bolometric_flux` in `erg / (cm2 s)`, `lambda_max` in metres and `nu_max` in Hz are
  AstroPy's properties.
- `evaluate(x, temperature, scale)` takes plain numbers, Hz or Å, and returns plain numbers in
  the model's unit, so a fitter fits a black body as any other model, by differences, since
  AstroPy gives it no `fit_deriv`.

## Compound models

Two one-input models joined by `+`, `-`, `*`, `/` or `**` make a `CompoundModel1D`, as they make
AstroPy's `CompoundModel`, and so do a compound and a model, so a sum of as many lines as a peak
finder returns is built in a loop. A compound holds its models, its leaves, in one list, so it
has one type however it was built, and a fitter fits it as any other model (the chief designer,
2026-12-20, card 216: a run-time tree in one struct):

```python
from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError
from astrobaryon.modeling.models import Const1D, Gaussian1D
from math import exp


def main() -> Raises[None, KeyError | NonFiniteValueError | ValueError]:
    x = Array.zeros(60)
    y = Array.zeros(60)
    for i in range(60):
        x[i] = 0.1 * i
        y[i] = 0.5 + 2.0 * exp(-0.5 * ((x[i] - 2.0) / 0.3) ** 2)
        y[i] += 1.0 * exp(-0.5 * ((x[i] - 4.0) / 0.4) ** 2)
    model = Const1D(0.4) + Gaussian1D(1.5, 2.1, 0.5)
    for centre in [3.9]:
        model = model + Gaussian1D(1.0, centre, 0.5)
    print(model.param_names)
    floor = model.parameter("amplitude_0")
    floor.fixed = True
    model.set_parameter("amplitude_0", floor)
    fitted = LevMarLSQFitter()(model, x, y)
    print(f"{fitted.parameter('mean_1').value:.6f} {fitted.parameter('mean_2').value:.6f}")
```

It prints what AstroPy 8.0.3 prints for the same fit:

```text
['amplitude_0', 'amplitude_1', 'mean_1', 'stddev_1', 'amplitude_2', 'mean_2', 'stddev_2']
1.999060 4.001934
```

- The leaves are every model here but `BlackBody`, the unions `Model1D` and `Model2D`, and
  [models of your own](#models-of-your-own-in-a-compound), which a `BlackBody` joins as.
  `Operand1D` is the first and `CompoundModel1D`, the type each operator takes on its right, and
  `Operand2D` the same of two inputs. Each leaf is copied in, so the models a compound was built
  from stay as they were.
- `param_names` gives each leaf's names followed by `_` and the leaf's number from 0, as AstroPy
  names them, and `parameters` their values. `parameter("mean_1")` gives a copy of one parameter, to
  read its value, `fixed` and bounds, and `set_parameter("mean_1", p)` puts another's value and
  constraints in its place; both raise `KeyError` for a name the compound does not have.
  `value("mean_1")` and `set_value("mean_1", 2.0)` read and set a value alone and panic for an
  unknown name, for a [tie function](astrobaryon-fitting.md#tied-parameters), which cannot raise.
  `model[1]`, or `model.submodel(1)`, gives a copy of a leaf, holding the compound's values, as a
  `Submodel`, the union of every model, to take apart with `match`, and `n_submodels` counts the
  leaves. End such a `match` with `case _:`, as any `match` on this page's unions: a later 1.x
  release may add models to them, and a `match` that lists every member would stop compiling.
- Values join the leaves' values point by point, as NumPy does, so they are AstroPy's to the
  last bit. `fit_derivatives` follows AstroPy's sum, difference, product and quotient rules
  from the leaves' derivatives, and is None, so that a fitter estimates by differences, when a
  leaf has none, as `Const2D`, or the compound has `**`, `|` or `fix_inputs`, as in AstroPy.
- A variable keeps the type it first held, so a loop that grows a compound starts from one:
  `model = Const1D(0.4) + Gaussian1D(...)`, then `model = model + ...` in the loop, where
  AstroPy can start from a single model.

### Models of images

Two-input models join the same way into a `CompoundModel2D`, for stars that touch, on their sky:

```python
from astrobaryon.modeling.fitting import NonFiniteValueError, TRFLSQFitter
from astrobaryon.modeling.models import Const2D, Gaussian2D


def main() -> Raises[None, KeyError | NonFiniteValueError | ValueError]:
    x = Array.zeros((12, 15))
    y = Array.zeros((12, 15))
    for i in range(12):
        for j in range(15):
            x[i, j] = f64(j)
            y[i, j] = f64(i)
    sky = Const2D(10.0)
    image = (sky + Gaussian2D(50.0, 5.0, 6.0) + Gaussian2D(30.0, 8.0, 5.0))(x, y)
    scene = Const2D(8.0) + Gaussian2D(40.0, 4.6, 6.3) + Gaussian2D(20.0, 8.3, 5.3)
    for name in ["theta_1", "theta_2"]:
        angle = scene.parameter(name)
        angle.fixed = True
        scene.set_parameter(name, angle)
    fitted = TRFLSQFitter()(scene, x, y, image)
    for name in ["amplitude_0", "amplitude_1", "x_mean_1", "amplitude_2", "x_mean_2"]:
        print(name, f"{fitted.value(name):.4f}")
```

```text
amplitude_0 10.0000
amplitude_1 50.0000
x_mean_1 5.0000
amplitude_2 30.0000
x_mean_2 8.0000
```

### One model into another

`a | b` calls `b` on the values of `a`, so `Shift` and `Scale` before a profile move and stretch
it, and after it scale its height. `b` takes one input; `a` may take two, which makes a
`CompoundModel2D`. `fix_inputs`, from `astrobaryon.modeling` as in AstroPy, holds one input of a
two-input model, which leaves a `CompoundModel1D`: a cut across an image.

```python
from astrobaryon.modeling import fix_inputs
from astrobaryon.modeling.models import Const1D, Gaussian1D, Gaussian2D, Scale, Shift


def main() -> Raises[None, ValueError]:
    moved = Shift(-5.0) | Gaussian1D(1.0, 0.0, 0.5) | Scale(3.0)
    print(moved.param_names)
    print(f"{moved(5.0):.4f} {moved(5.5):.4f}")
    star = Gaussian2D(2.0, 5.0, 6.0, 1.0, 1.0)
    cut = fix_inputs(star, {"y": 7.0}) + Const1D(0.5)
    print(cut.param_names[6], f"{cut(5.0):.4f}")
```

```text
['offset_0', 'amplitude_1', 'mean_1', 'stddev_1', 'factor_2']
3.0000 1.8196
amplitude_2 1.7131
```

The input held takes a number of its own, as in AstroPy, though it has no parameters: `Const1D`
is number 2 here, and `n_submodels` is 3. `fix_inputs` raises `ValueError` for a name other than
`"x"` and `"y"`, with AstroPy's message, and unless it is given exactly one of them. A compound
made with it can be fitted.

### Models of your own in a compound

A struct with the [fitting trait](astrobaryon-fitting.md#a-model-of-your-own) of its number of
inputs joins a compound once it is put into one, `CompoundModel1D(Hump(2.0, 0.7))`. From there
the operators work as on the models here, with a library model on either side:

```python
from astrobaryon.modeling.models import (
    CompoundModel1D, Const1D, Fittable1DModel, Gaussian1D, Parameter,
)


class Hump(Struct, Fittable1DModel):
    """`height / (1 + (x / width)**2)`."""

    height: f64
    width: f64

    def fit_parameters(self) -> list[Parameter]:
        return [Parameter("height", self.height), Parameter("width", self.width)]

    def with_parameters(self, values: Array[f64, 1]) -> Hump:
        return Hump(values[0], values[1])

    def fit_evaluate(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 1]:
        out: Array[f64, 1] = Array.zeros(len(x))
        for k in range(len(x)):
            ratio = x[k] / values[1]
            out[k] = values[0] / (1.0 + ratio * ratio)
        return out

    def fit_derivatives(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 2] | None:
        return None  # a fitter then estimates them by differences


def main():
    hump = CompoundModel1D(Hump(2.0, 1.0))
    model = Const1D(0.5) + hump + Gaussian1D(1.0, 3.0, 0.2)
    print(model.param_names)
    print(model(1.0), model.own_submodel(1).height)
```

```text
['amplitude_0', 'height_1', 'width_1', 'amplitude_2', 'mean_2', 'stddev_2']
1.5 2.0
```

The compound's type names the model, `CompoundModel1D[Hump]`, so a function that takes one
writes that; `CompoundModel1D` alone is a compound of the models here. A compound holds one type
of your own models, as many of them as you like. `own_submodel(1)` gives such a leaf back, where
`submodel` gives a model of the library. The struct's constraints, `fixed`, bounds and `tied`, are
those its `fit_parameters` gives when it goes in; set others with `set_parameter`. What your model
costs is what its methods cost: they are called directly.

## Printing a model

`print(model)` writes AstroPy's text: what the model is, how a compound joins its models, and a table
of the parameters.

```python
from astrobaryon.modeling.models import Const1D, Gaussian1D


def main():
    print(Gaussian1D(amplitude=2.0, mean=6562.8, stddev=1.5) + Const1D(0.5))
```

It prints:

```text
Model: CompoundModel
Inputs: ('x',)
Outputs: ('y',)
Model set size: 1
Expression: [0] + [1]
Components: 
    [0]: <Gaussian1D(amplitude=2., mean=6562.8, stddev=1.5)>

    [1]: <Const1D(amplitude=0.5)>
Parameters:
    amplitude_0 mean_0 stddev_0 amplitude_1
    ----------- ------ -------- -----------
            2.0 6562.8      1.5         0.5
```

- **The table holds every digit** of a parameter; the line of a part rounds to eight decimals, so a
  width of 1e-20 reads `0.` there.
- **A table wider than 80 columns** leaves out the parameters in its middle and shows `...`. AstroPy
  does so at the width of the terminal, or at 80 when it writes to a file. `model.param_names` and
  `model.parameters` hold them all.
- **The expression** has AstroPy's parentheses: none between operators of the same strength, so
  `a - (b - c)` reads `[0] - [1] - [2]`. The value is that of the program's own parentheses.
- **A domain or a window** is written as floats, `(0.0, 5.0)`, where AstroPy writes the numbers it was
  given.
- **A model of your own** prints as its class says ([how a class
  prints](structs.md#how-a-class-prints-__str__-and-__repr__)), and in a compound as its class's name
  and its parameters.

## Accuracy

Every model gives the bits of AstroPy 8.0.3 on Baryon's [correctly rounded
functions](array-functions.md#correct-rounding), values and derivatives. A black body given a unit
it converts to another first is within 1e-15 of its largest value in the recorded cases, and is
held to 1e-14 ([black bodies](#black-bodies)). Five models use special functions whose last bits
differ from SciPy's, and are held to wider bounds, each of the value or of the amplitude where the
value is smaller, on every platform (the chief designer, 2026-12-20, card 214):

| Models | Bound | Why |
| --- | --- | --- |
| `AiryDisk2D` | 1e-13 | Baryon's Bessel function `j1` against SciPy's: measured against exact values, ours is within 3.1 ulp, SciPy's within 19.8; the two differ by up to 1.3e-14 |
| `Sersic1D`, `Sersic2D`, `GeneralSersic2D` | 1e-13 | Baryon's `gammaincinv` against SciPy's for `b_n`: ours within 6.7 ulp of exact values, SciPy's within 4.0; the two differ by up to 1.3e-14 |
| `Voigt1D` | 1e-12 | Baryon's own Faddeeva function `wofz` against SciPy's: the values differ by up to 2.0e-15, the derivatives, which subtract nearly equal terms, by up to 3.0e-13 |

## Cost

One `exp` per point for a Gaussian, and a `sin`, a `cos` and a `sin` of twice the angle per call for
`Gaussian2D`'s shape; one `pow` per point for a Moffat or a power law; one `j1` per point for
`AiryDisk2D`; one function of `math` or two per point for a wave, an exponential, a wavelet or a
cluster profile, and none for a disk or a ring; one `gammaincinv` per call for a Sersic profile; one `wofz` per point for `Voigt1D`,
about 32 complex terms; and one term per coefficient per point for a polynomial; one `pow` and one
`expm1` per point for a black body. A table finds its cell with one division
per axis where its points have even steps, and bisects the axis where they do not. A compound makes
an array per leaf and per operator, and its derivatives a row per parameter per operator. `fit_deriv` makes one array of one row per parameter
and one column per point: a fit of a 25 by 25 cutout with `Gaussian2D` holds 6 by 625 numbers.

`Chebyshev2D` and `Legendre2D` take 256 points through each step together, and all seven polynomials
share 16,384 points or more out between the cores, with the bits of one point alone. A
`Chebyshev2D(2, 1)` image of a million pixels takes 19 ms on one core and 14 on four, where AstroPy
takes 35, and a `Polynomial1D(5)` along a million points 5 and 2.5, where it takes 11.
A functional model called at many points works them out on every core: a grid from 32,768 points on,
about 181 by 181 pixels, and a line from 131,072 on, or from 4,000 for `Sersic2D`. The bits are
those of one core. Smaller grids and lines, as a fit of one star has, stay on one core, where
sharing them out would cost more than it saves. A 1000 by 1000 image or a line of a million points,
in milliseconds, on a four-core 2.1 GHz Xeon beside AstroPy 8.0.3, which uses one core:

| Model | One core | Four cores | AstroPy |
| --- | --- | --- | --- |
| `Gaussian2D` | 3.9 | 2.5 | 11 |
| `Moffat2D` | 12 | 3.7 | 8.0 |
| `Sersic2D` | 14 | 5.4 | 22 |
| `AiryDisk2D` | 35 | 11 | 40 |
| `Voigt1D` | 61 | 16 | 133 |
| `PowerLaw1D` | 10 | 5.9 | 5.5 |
| `Tabular1D` | 9.0 | 4.1 | 24 |

On a 2.3 GHz Xeon a `BlackBody` at a million wavelengths takes 18 ms on one core and 10 on four, where
AstroPy takes 21, and a compound, two `Gaussian1D`s and a `Const1D`, 9 and 4, where it takes 10. A
compound joins its models' values in place, on every core from 131,072 points on.

On one core `PowerLaw1D`, `Sersic1D` and `Moffat2D` take 1.5 to 2 times AstroPy's time: it goes
into `pow`, which Baryon rounds [correctly](array-functions.md#correct-rounding).

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.modeling.models import Gaussian2D` | `from astrobaryon.modeling.models import Gaussian2D` | None |
| `Gaussian2D(...).bounding_box(factor=2)`, `Box2D(...).bounding_box` | `Gaussian2D(...).bounding_box(factor=2.0)`, `Box2D(...).bounding_box` | The same numbers as `((y_low, y_high), (x_low, x_high))`, a tuple; read only, and the other models have none yet |
| `g(x, y)`, `g.evaluate(...)`, `g.fit_deriv(...)`, `g.x_fwhm` | The same | None, to the last bit when AstroPy runs on Baryon's [correctly rounded functions](array-functions.md#correct-rounding); `fit_deriv` gives one array with a row per parameter rather than a list of arrays |
| `g.amplitude * 2`, `g.amplitude = 3.0` | `g.amplitude.value * 2`, `g.amplitude.value = 3.0` | A parameter is not a number: read and set its `value` |
| `g.param_names` | The same | A list rather than a tuple |
| `print(g)`, `print(g1 + g2)` | The same | The same text ([printing](#printing-a-model)); `f"{g!r}"` and a list of models show the fields of the struct |
| `(Tabular1D(...) & Shift(1.0))(9.0, 1.0)`, outside the points | The same | Stops the program with the message AstroPy raises; `Tabular2D` joins no other model ([tables as models](#tables-as-models)) |
| `Tabular1D(points, table)` with a fault in it | The same | Raises `ValueError` when made, where AstroPy raises it on the first call; `t.inverse` raises `RuntimeError` for `NotImplementedError`; the spline methods, such as `method="cubic"`, are not built yet and stop the program |
| `print(Tabular1D(...))` | The same | The points as `([0. 1. 2.],)`, where AstroPy writes `(array([0., 1., 2.]),)` |
| `Spline1D(knots=5)`, `spline(x)` after `evaluate(nu=1)` | `Spline1D(degree=3)`, `spline(x, nu=1)` | A number of knots spread evenly is not taken: give a list, or let a fitter find them; `x` past the ends goes on with the outermost pieces, as in AstroPy |
| `SplineSmoothingFitter()(spline, x, y, s=0.5)` | The same | The options are passed by name; data SciPy refuses, such as `x` that falls, stop the program |
| `NFW(mass=..., massfactor=("critical", 200))` | `NFW(mass=..., massfactor=("critical", 200.0))` | The number is a float; `mass` has a unit; `A_NFW` is not public |
| `tabular_model(2)`, `points` with units | `Tabular2D`; plain numbers | The two classes are there from the start, for one and two axes; no table of three |
| `print(g.amplitude)` | The same | `Parameter('amplitude', value=1.0)`, with the constraints that are set; `tied=True` for a tied one, which AstroPy shows as its function, and no unit for a black body's temperature |
| `Polynomial1D(2, c0=1.0, c1=-2.0)`, `p.c1.value` | The same | Names up to `c9`, and `c3_3` in two variables; past them the list `coefficients` ([polynomials](#polynomials)) |
| `p.c1 = 3.0`, `p.c1.fixed = True` | `p.coefficients[1].value = 3.0`, `p.coefficients[1].fixed = True` | `p.c1` is a copy, for reading |
| `Gaussian1D(fixed={"mean": True}, bounds={"stddev": (0, 5)})` | The same | `tied=` is not taken: set `tied` on the parameter and pass the function to the fitter ([tied parameters](astrobaryon-fitting.md#tied-parameters)); `BlackBody` and `NFW` take neither yet |
| `Polynomial1D(-1)` | The same | Stops the program with AstroPy's message, rather than raising |
| `Exponential1D(tau=0.0)`, `Logarithmic1D(tau=0.0)`, `Drude1D(x_0=0.0)`, `Ring2D(r_in=3.0, r_out=1.0)`, `SmoothlyBrokenPowerLaw1D(delta=0.0)` | The same | Stops the program and names the fault, rather than raising; setting a parameter's `value` afterwards is not checked |
| `Sine1D().inverse(1.0)` | `back = Sine1D().inverse`, then `back(1.0)` | A property's value is called from a variable |
| `Hermite2D` | Coming | AstroPy 8.0.3 gives wrong values from a `y_degree` of 2: `Hermite2D(1, 3, c0_2=1.0)(0.3, 0.5)` is -5.0 where `H2(0.5)` is -1. It waits for AstroPy's fix |
| `AiryDisk2D(radius=0.0)` | The same | Its limit, a point: `amplitude` at the centre and 0 elsewhere, where AstroPy gives NaN off the centre, since Baryon's `j1` is 0 at infinity and SciPy's NaN ([Bessel functions](special-bessel-functions.md#at-the-ends)) |
| `Voigt1D(method="humlicek2")` | `Voigt1D()` | One method, Baryon's `wofz`; AstroPy's other method, `humlicek2`, is deprecated |
| `BlackBody(temperature=5000 * u.K, scale=...)` | `BlackBody(temperature=5000.0 * u.K, scale=...)` | A function that builds a `BlackBodyNu` or a `BlackBodyLambda`; the temperature is in kelvins only; a `scale` in another unit of surface brightness, such as `u.Jy / u.sr`, does not compile; a negative temperature raises when the model is built rather than when it is called ([black bodies](#black-bodies)) |
| `g.amplitude.tied = function` | `g.amplitude.tied = True`, and the function passed to the fitter as `tied=` | The function goes to the fitter, not the parameter ([tied parameters](astrobaryon-fitting.md#tied-parameters)) |
| `Gaussian2D(cov_matrix=...)` | Not provided | Give `x_stddev`, `y_stddev` and `theta` |
| Parameters with units | Coming | On any model: idea I.91, after the run-time unit of roadmap 4.2.3 |
| `g = Gaussian1D() + Const1D()`, `g.amplitude_0`, `g[1]` | `g = Gaussian1D() + Const1D()`, `g.parameter("amplitude_0")`, `g[1]` | A parameter is read by name and set with `set_parameter`; a leaf is a copy, to take apart with `match`, its parameters not shared with the compound; a union on the left of an operator takes the operator's method, `left.__add__(right)`, for now ([compound models](#compound-models)) |
| `fix_inputs(g, {"y": 1.0})`, `fix_inputs(g, {1: 1.0})` | `fix_inputs(g, {"y": 1.0})` | The input by name only, and exactly one, a number; every two-input model takes it, where AstroPy's two-input polynomials refuse it; and the compounds made with it can be fitted, where AstroPy 8.0.3 raises `AttributeError` |
| `model[i]` of an input `fix_inputs` holds | `model[i]` stops the program | It is not a model |
| `LinearLSQFitter()(Shift(), x, y)` | Does not compile | `Shift` has a term its parameter does not multiply, which `LinearLSQFitter` does not take yet; `Scale` and `Multiply` are fitted |
| `MyModel() + Gaussian1D()` | `CompoundModel1D(MyModel(...)) + Gaussian1D()` | A model of your own, or a `BlackBody`, is put into a compound first. A compound holds one type of them; `fix_inputs` takes none, and `\|` feeds an image model into one-input models of the library alone. A `BlackBody` gives its plain number, without its unit, inside a compound ([models of your own](#models-of-your-own-in-a-compound)) |
| `a & b`, `Mapping`, `Rotation2D`, `RotateNative2Celestial`, `SIP` and the others of several values | The same | [Models that give several values](astrobaryon-transforms.md), which has their differences |
| The other models of `astropy.modeling` | Coming | Such as the projections of the sky, roadmap 4.2.7; [every name](astropy-coverage.md#astropymodeling) |
