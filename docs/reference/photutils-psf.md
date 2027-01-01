# Photutils' PSF models

`photutils.psf` is Photutils-Baryon's port of Photutils 3.1.1's models of a star's image
(roadmap 4.7.11). A star is a point; what a detector records is the telescope's point spread
function (PSF), the point blurred by the optics and the air. Fitting a model of it to the pixels
gives the star's place and brightness, in crowded fields too, where an aperture would take in
the neighbours. This page describes the models, how a pixel's value differs from a point's, the
readers for Hubble and Webb models, what everything costs, and what differs from Photutils. The
photometry that fits whole images of stars is on
[its own page](photutils-psf-photometry.md), and so has
[building a model from the stars of an image](photutils-epsf.md).
[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and what
Baryon has for it.

```python
from astrobaryon.modeling.fitting import NonFiniteValueError, TRFLSQFitter
from photutils.psf import CircularGaussianPRF, ImagePSF


def main() -> Raises[None, ValueError | NonFiniteValueError]:
    star = CircularGaussianPRF(flux=1000.0, x_0=12.3, y_0=11.8, fwhm=2.5)
    x: Array[f64, 2] = Array.zeros((25, 25))
    y: Array[f64, 2] = Array.zeros((25, 25))
    for i in range(25):
        for j in range(25):
            x[i, j] = f64(j)
            y[i, j] = f64(i)
    image = star(x, y)
    print(f"total {image.sum():.4f}, pixel [12, 12] {image[12, 12]:.4f}")

    # Fit a star of the same width from a guess a pixel away.
    guess = CircularGaussianPRF(flux=800.0, x_0=11.5, y_0=12.5, fwhm=2.5)
    fitter = TRFLSQFitter()
    found = fitter(guess, x, y, image)
    print(f"flux {found.flux.value:.4f} at ({found.x_0.value:.4f}, {found.y_0.value:.4f})")

    # The same star from an image of it, four times finer than the detector's pixels.
    fine = CircularGaussianPRF(flux=16.0, x_0=20.0, y_0=20.0, fwhm=10.0)
    picture: Array[f64, 2] = Array.zeros((41, 41))
    for i in range(41):
        for j in range(41):
            picture[i, j] = fine(f64(j), f64(i))
    drawn = ImagePSF(picture, flux=1000.0, x_0=12.3, y_0=11.8, oversampling=4)
    print(f"at (12, 12) {drawn(12.0, 12.0):.4f}")
```

It prints, as Photutils does:

```text
total 1000.0000, pixel [12, 12] 124.4423
flux 1000.0000 at (12.3000, 11.8000)
at (12, 12) 132.7128
```

## The functional models

| Model | Its shape | Width parameters |
| --- | --- | --- |
| `GaussianPSF`, `GaussianPRF` | An elliptical Gaussian turned by `theta`, a number of degrees or an angle with a unit | `x_fwhm`, `y_fwhm`, `theta` |
| `CircularGaussianPSF`, `CircularGaussianPRF` | A round Gaussian | `fwhm` |
| `CircularGaussianSigmaPRF` | A round Gaussian by its standard deviation | `sigma` |
| `MoffatPSF`, `MoffatPRF` | `(1 + r^2 / alpha^2) ** -beta`, with the wide wings of a star seen through air | `alpha`, `beta` |
| `AiryDiskPSF`, `AiryDiskPRF` | The rings of a perfect round telescope, the first dark one at `radius` | `radius` |

The Gaussians that turn also give their standard deviations along the two axes, `x_sigma` and
`y_sigma`, in pixels.

Each also has `flux`, its total light, and `x_0` and `y_0`, its centre in pixels, whole numbers
being the middles of pixels. Lengths are in pixels.

**A PSF or a PRF.** A `...PSF` model gives the brightness at a point. A `...PRF` (pixel response
function) gives the light in the whole pixel centred on the point, which is what a detector
records. For a star less than about two pixels wide the two differ a lot, and only the PRF's
pixels sum to `flux`. The Gaussian PRFs have a closed form, an elliptical one with Owen's T
function; the Moffat and Airy PRFs add `n_nodes` by `n_nodes` points of each pixel by
Gauss-Legendre quadrature, 9 by 9 unless you ask for another `n_nodes`.

Call a model on a point, two arrays of points, or the two grids of an image. As with AstroBaryon's
[fittable models](astrobaryon-modeling.md), each parameter has a `value`, `fixed` and `bounds`,
`with_parameters` gives a copy with other values, and the fitters take any of them. By default the
width parameters are fixed, as in Photutils, so a fit moves `flux`, `x_0` and `y_0`; write
`star.fwhm.fixed = False` to fit a width too. `star.fwhm.min` and `star.fwhm.max` keep a fit
between two values, where Photutils sets `star.fwhm.bounds`. `evaluate` and `fit_deriv` take the
parameters as arguments, `bounding_box` is the rectangle, `((y_low, y_high), (x_low, x_high))`,
past which the model is taken as dark, and `bbox_factor` sets its size. `fit_bounding_box(values)`
is that rectangle for other parameter values, an array of them in the order in which `evaluate`
takes them after `x` and `y`.

## Models from images

`ImagePSF(data, *, flux=1.0, x_0=0.0, y_0=0.0, origin=None, oversampling=1, fill_value=0.0)` takes
its shape from an image. A bicubic spline through the pixels gives the values between them.
`origin`, the image's middle unless given, is the point that lies at `(x_0, y_0)`.
`oversampling` says how many of the image's pixels make one of the detector's, as one number or
as `(y, x)`. Points outside the image have `fill_value`, or with `None` the value at the nearest
edge. For `flux` to be the total light, `data` should sum to the product of its two oversampling
factors.

`GriddedPSFModel(data, grid_xypos, *, oversampling=..., flux=1.0, x_0=0.0, y_0=0.0,
fill_value=0.0)` takes one image for each of a grid of places on the detector, since a star's
image changes across a wide field. `grid_xypos` has a row `(x, y)` for each image, in any order;
the places must be every crossing of two or more `x` and two or more `y`, or one place alone.
At `(x_0, y_0)` the model mixes the four images around it, linearly along each axis, and beyond
the grid it takes the nearest edge's. Its derivatives count the change of shape as well as the
shift.

`PSFModel` is the trait all eleven models share, for a function that takes any of them:
`def draw[M: PSFModel](star: M)`.
Seven of them are averaged over the pixel already: those whose names end in `PRF`, `ImagePSF` and
`GriddedPSFModel`. `photutils.simulation` blurs galaxies with
[these alone](photutils-simulation.md#how-a-pixel-is-worked-out).

### A star of your own

A struct of your own with the trait `PSFModel` is fitted and drawn like the models above. It gives
its parameters, a copy with other values, its light at a list of points, the derivatives or `None`,
and the rectangle outside which it is dark. This is the star of Photutils' user guide, a narrow
core with faint wings, whose shape is held while its place and flux are fitted:

```python
from astrobaryon.modeling import Parameter
from math import exp, pi
from photutils.psf import PSFModel


class DoubleGaussianPSF(Struct, PSFModel):
    """A star with a narrow core and faint wings, each a round Gaussian."""

    flux: f64
    x_0: f64
    y_0: f64
    sigma_core: f64
    sigma_wing: f64
    wing_ratio: f64

    def fit_parameters(self) -> list[Parameter]:
        return [
            Parameter("flux", self.flux), Parameter("x_0", self.x_0), Parameter("y_0", self.y_0),
            Parameter("sigma_core", self.sigma_core, fixed=True),
            Parameter("sigma_wing", self.sigma_wing, fixed=True),
            Parameter("wing_ratio", self.wing_ratio, fixed=True),
        ]

    def with_parameters(self, values: Array[f64, 1]) -> Self:
        return DoubleGaussianPSF(
            values[0], values[1], values[2], values[3], values[4], values[5],
        )

    def fit_evaluate(
        self, x: Array[f64, 1], y: Array[f64, 1], values: Array[f64, 1]
    ) -> Array[f64, 1]:
        core, wing, ratio = values[3], values[4], values[5]
        total = 2.0 * pi * (core**2 + ratio * wing**2)
        out: Array[f64, 1] = Array.zeros(len(x))
        for k in range(len(x)):
            r2 = (x[k] - values[1])**2 + (y[k] - values[2])**2
            light = exp(-0.5 * r2 / core**2) + ratio * exp(-0.5 * r2 / wing**2)
            out[k] = values[0] * light / total
        return out

    def fit_derivatives(
        self, x: Array[f64, 1], y: Array[f64, 1], values: Array[f64, 1]
    ) -> Array[f64, 2] | None:
        return None  # the fitter measures them by small steps

    def fit_bounding_box(self, values: Array[f64, 1]) -> tuple[tuple[f64, f64], tuple[f64, f64]]:
        reach = 5.0 * values[4]
        return (
            (values[2] - reach, values[2] + reach), (values[1] - reach, values[1] + reach),
        )
```

`PSFPhotometry(DoubleGaussianPSF(1.0, 0.0, 0.0, 1.2, 3.5, 0.1), (9, 9), aperture_radius=4.0)` then
measures stars with it. Give the derivatives, one row for each parameter, for a faster fit.

### A grid of models and a cutout

A `GriddedPSFModel` takes a star's shape from its place on the detector, and a cutout of the image
counts its pixels from its own corner. `grid.make_cutout_model(xyorigin)` gives the model for the
cutout whose first pixel is at `xyorigin`, `(x, y)` on the detector: `(x0, y0)` for
`image[y0:y1, x0:x1]`, or the `xyorigin` of a [`CutoutImage`](photutils-utils.md#cutoutimage). Its
grid, its star and any bounds on the star's place are moved together.

```python
from photutils.psf import CircularGaussianPRF, GriddedPSFModel


def main() -> Raises[None, ValueError]:
    # Stars are wider toward the right and the top of the detector.
    places = Array([[0.0, 0.0], [100.0, 0.0], [0.0, 100.0], [100.0, 100.0]])
    images: Array[f64, 3] = Array.zeros((4, 25, 25))
    for k in range(4):
        shape = CircularGaussianPRF(flux=1.0, x_0=12.0, y_0=12.0, fwhm=3.0 + f64(k))
        for i in range(25):
            for j in range(25):
                images[k, i, j] = shape(f64(j), f64(i))
    grid = GriddedPSFModel(images, places, oversampling=1, flux=100.0, x_0=70.0, y_0=40.0)

    # The model for the cutout `image[30:51, 60:81]`.
    small = grid.make_cutout_model((60.0, 30.0))
    print(f"the star is at ({small.x_0.value}, {small.y_0.value})")
    print(f"whole image {grid(71.0, 40.0):.4f}, cutout {small(11.0, 10.0):.4f}")

    wrong = GriddedPSFModel(images, places, oversampling=1, flux=100.0, x_0=10.0, y_0=10.0)
    print(f"without it {wrong(11.0, 10.0):.4f}")
```

It prints, as Photutils 3.2.0 does:

```text
the star is at (10.0, 10.0)
whole image 4.1554, cutout 4.1554
without it 6.3439
```

Without it the fit of a cutout uses the shape of a star near the detector's corner, here one a
quarter narrower, and so gives a wrong flux.

## Reading Hubble and Webb models

`stdpsf_reader(filename, detector_id=None)` reads a file of STScI's `STDPSF` library, Jay
Anderson's models of Hubble's and Webb's stars, 4 times finer than the pixels. A file that covers
several detectors needs `detector_id`:

| File | `detector_id` |
| --- | --- |
| ACS/WFC, WFC3/UVIS | 1 or 2, the file's lower and upper half: 1 is chip 2 and 2 is chip 1 |
| WFPC2 | 1 to 4: PC, WF2, WF3, WF4 |
| NIRCam short wavelengths, `NRCSW` | 1 to 8: A1 to A4, B1 to B4 |

`webbpsf_reader(filename)` reads the grid STPSF, once called WebbPSF, writes. Both give a
`GriddedPSFModel` whose `meta` holds the instrument, detector and filter as text. They raise
`OSError` for a file that cannot be read and `ValueError` for one that is something else.

## Looking at a grid of models

`grid.plot_grid(ax)` draws a `GriddedPSFModel`'s images side by side on a
[`byplot`](plotting.md) axes, each at its place on the detector, on a logarithmic scale of four
decades. `STDPSFGrid(filename)` holds every image of an `STDPSF` file, those of all its detectors,
for looking only, and has the same `plot_grid`:

```python
import byplot as plt
from photutils.psf import STDPSFGrid


def main() -> Raises[None, OSError | ValueError]:
    images = STDPSFGrid("STDPSF_ACSWFC_F814W.fits")
    print(images.grid_shape, images.meta["filter"])
    fig = plt.subplots(1, 2, figsize=(14.0, 6.0))
    images.plot_grid(fig.axes[0])
    images.plot_grid(fig.axes[1], deltas=True, cmap="RdBu_r")
    fig.savefig("grid.png")
```

| Argument | What it does |
| --- | --- |
| `deltas` | Draws each image less the mean of them all, which shows how the PSF changes; blank images stay at 0 and are left out of the mean |
| `peak_norm` | Divides by the brightest pixel, or with `deltas` by the mean image's |
| `vmax_scale` | Where the colors end, as a share of the largest value: 1, or 0.03 with `deltas` |
| `cmap` | The [colormap](plotting.md#images)'s name |
| `dividers`, `divider_color`, `divider_ls` | Whether lines part the images, and their color and style |

NIRCam's short-wavelength file holds eight detectors: orange lines part them, and each is named.

## Cost

A point of a Gaussian or Moffat PSF costs one exponential or power; a PRF costs four error functions
for a round Gaussian, two Owen's T for a turned one, or eight where no neighbour has found its
corners, and 81 points for a Moffat or Airy disk. The cores share a grid of 32,768 pixels or more: a
turned `GaussianPRF` on 1024 by 1024 pixels takes 0.08 seconds on four cores and 0.33 on one, built
with `--release`, where Photutils takes 0.28. An `ImagePSF` point costs 16 multiply-adds after the
two bases, a `GriddedPSFModel` point four times that; the bases of a row of pixels are found once
for a cutout. On a 2.8 GHz Xeon a cutout of 11 by 11 pixels takes 3.0 microseconds with an
`ImagePSF` and 7.0 with a `GriddedPSFModel`, its derivatives 3.4 and 9.7. Making an image model fits
its splines, about 50 operations a pixel of every image: Photutils fits a grid's splines when a star
first needs them, Baryon all at the start. `with_parameters` copies the images, so a fitter copies a
large grid at the start and end of each fit.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.psf import CircularGaussianPRF` | The same | None |
| `model.flux = 5` | `model.flux.value = 5.0` | A parameter is a field with a `value` |
| `flux` or `x_0` as a `Quantity` | Plain numbers | Not built |
| `CircularGaussianPRF.n_nodes = 7` after making it | `n_nodes` when making it | Fixed at construction; below 1 it stops the program, where Photutils raises `ValueError` |
| `GriddedPSFModel(NDData(data, meta=meta))` | `GriddedPSFModel(data, places, oversampling=4)` | Baryon's `NDData` holds one image, so the images and places are arguments |
| `grid.make_cutout_model((60, 30))` | `grid.make_cutout_model((60.0, 30.0))` | New in 3.2.0; a copy of the images, which Photutils shares |
| `grid.data` | The same | Read back from the splines, to about 1e-16 of the largest pixel; `grid.psf_shape` costs nothing |
| `ImagePSF.data` | The same | Read back from the spline, to about 1e-16 of the largest pixel |
| `image.origin = (3, 4)` | `ImagePSF(data, origin=(3.0, 4.0))` | `origin` and `oversampling` are fixed at construction |
| `interpolator=` of `ImagePSF` | The bicubic spline | A custom interpolator is not built |
| `webbpsf_reader(...).meta` with every header card | `instrume`, `detector` and `filter` | `fits.getheader` has the others |
| `GriddedPSFModel.read(filename)` | `stdpsf_reader(filename)` or `webbpsf_reader(filename)` | You say which kind of file it is |
| `fig = grid.plot_grid(ax=ax)` | `grid.plot_grid(ax)` | `ax` is needed, as `byplot` has no current axes, so there is no `figsize`; nothing is returned; colors are `byplot`'s names |
| `PSFPhotometry` and what goes with it | [Photutils' PSF photometry](photutils-psf-photometry.md) | Described there |

## Validation

`crates/driver/tests/build/photutils_psf.rs` checks 78 cases that Photutils 3.1.1 recorded. In 36
of them the nine functional models have random parameters, a centre on a pixel's corner, and
points on and far from the star (`tests/fixtures/psf_models/record.py`). In 24, `ImagePSF` and
`GriddedPSFModel` have images of 4 by 4 to 11 by 11 pixels with every kind of oversampling,
origin, fill value and grid, and stars between, on and outside the places
(`tests/fixtures/psf_images/record.py`). In 18, Photutils' own small test files are read for every
detector. Every value, derivative and bounding box agrees to 1e-13 of the largest of its row.
Photutils' error messages are checked too, and the page's example runs and prints what the page
shows.
