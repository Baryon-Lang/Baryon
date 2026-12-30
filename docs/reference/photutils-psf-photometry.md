# Photutils' PSF photometry

PSF photometry measures stars by fitting a model of a star's image, its point spread function
(PSF), to the pixels around each. It separates stars whose light overlaps, where an aperture would
take in both. `photutils.psf` is Photutils-Baryon's port of Photutils 3.1.1's (roadmap 4.7.11);
this page describes `PSFPhotometry`, which fits every star of an image, `IterativePSFPhotometry`,
which subtracts them and looks for more, `SourceGrouper`, which says which must be fitted
together, and `fit_2dgaussian` and `fit_fwhm`, for one star or a few. The models themselves have
[their own page](photutils-psf.md).

```python
from astrobaryon.modeling.fitting import NonFiniteValueError
from photutils.background import LocalBackground
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, IterativePSFPhotometry, PSFPhotometry
from photutils.psf import SourceGrouper


def main() -> Raises[None, RuntimeError | ValueError | NonFiniteValueError]:
    # A bright star, a faint one 3 pixels away, and one by itself, on a sky of 20.
    stars = [(15.2, 16.4, 5000.0), (18.0, 15.5, 700.0), (34.7, 12.1, 2000.0)]
    image: Array[f64, 2] = Array.zeros((32, 48))
    for i in range(32):
        for j in range(48):
            image[i, j] = 20.0 + 0.5 * f64((7 * i + 3 * j) % 5 - 2)  # a ripple for noise
            for x, y, flux in stars:
                star = CircularGaussianPRF(flux=flux, x_0=x, y_0=y, fwhm=2.7)
                image[i, j] += star(f64(j), f64(i))
    error = (image / 2.0 + 1.0) ** 0.5  # a gain of 2 electrons and a read noise of 1

    model = CircularGaussianPRF(fwhm=2.7)
    photometry = PSFPhotometry(
        model, (5, 5), finder=DAOStarFinder(6.0, 2.7), aperture_radius=4.0,
        local_bkg_estimator=LocalBackground(8.0, 12.0),
    )
    found = photometry(image - 20.0, error=error)
    if found is not None:
        for row in found.itertuples():
            print(f"{row.id}: ({row.x_fit:.3f}, {row.y_fit:.3f}) flux {row.flux_fit:.1f}")
    left = photometry.make_residual_image(image - 20.0)
    print(f"brightest pixel left {left.max():.1f}")

    again = IterativePSFPhotometry(
        model, (5, 5), DAOStarFinder(6.0, 2.7), grouper=SourceGrouper(8.0), mode="all",
        aperture_radius=4.0, local_bkg_estimator=LocalBackground(8.0, 12.0),
    )
    table = again(image - 20.0, error=error)
    if table is not None:
        for seen in table.itertuples():
            place = f"({seen.x_fit:.3f}, {seen.y_fit:.3f})"
            light = f"flux {seen.flux_fit:.1f} +/- {seen.flux_err:.1f}"
            print(f"{seen.id}: {place} {light}, pass {seen.iter_detected}")
    left = again.make_residual_image(image - 20.0)
    print(f"brightest pixel left {left.max():.1f}")
```

It prints, as Photutils does:

```text
1: (34.700, 12.100) flux 1999.6
2: (15.275, 16.368) flux 5201.3
brightest pixel left 69.6
1: (34.700, 12.100) flux 1999.6 +/- 36.5, pass 1
2: (15.199, 16.400) flux 4997.0 +/- 62.6, pass 1
3: (17.992, 15.507) flux 703.8 +/- 40.0, pass 2
brightest pixel left 1.1
```

The finder sees two stars, since the faint one hides in the bright one's wing, and the bright one's
place and flux come out wrong. With those two subtracted the faint star stands out, and a second
pass fits it together with its neighbour. The same program with Photutils:

```python
import numpy as np
from photutils.background import LocalBackground
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, IterativePSFPhotometry, PSFPhotometry
from photutils.psf import SourceGrouper

# A bright star, a faint one 3 pixels away, and one by itself, on a sky of 20.
stars = [(15.2, 16.4, 5000.0), (18.0, 15.5, 700.0), (34.7, 12.1, 2000.0)]
i, j = np.mgrid[:32, :48]
image = 20.0 + 0.5 * ((7 * i + 3 * j) % 5 - 2)  # a ripple for noise
for x, y, flux in stars:
    image += CircularGaussianPRF(flux=flux, x_0=x, y_0=y, fwhm=2.7)(j, i)
error = np.sqrt(image / 2.0 + 1.0)  # a gain of 2 electrons and a read noise of 1

model = CircularGaussianPRF(fwhm=2.7)
photometry = PSFPhotometry(
    model, (5, 5), finder=DAOStarFinder(6.0, 2.7), aperture_radius=4.0,
    local_bkg_estimator=LocalBackground(8.0, 12.0),
)
for star in photometry(image - 20.0, error=error):
    print(f"{star['id']}: ({star['x_fit']:.3f}, {star['y_fit']:.3f}) flux {star['flux_fit']:.1f}")
left = photometry.make_residual_image(image - 20.0)
print(f"brightest pixel left {left.max():.1f}")

again = IterativePSFPhotometry(
    model, (5, 5), DAOStarFinder(6.0, 2.7), grouper=SourceGrouper(8.0), mode="all",
    aperture_radius=4.0, local_bkg_estimator=LocalBackground(8.0, 12.0),
)
for star in again(image - 20.0, error=error):
    place = f"({star['x_fit']:.3f}, {star['y_fit']:.3f})"
    light = f"flux {star['flux_fit']:.1f} +/- {star['flux_err']:.1f}"
    print(f"{star['id']}: {place} {light}, pass {star['iter_detected']}")
left = again.make_residual_image(image - 20.0)
print(f"brightest pixel left {left.max():.1f}")
```

## Fitting the stars of an image

`PSFPhotometry(psf_model, fit_shape, ...)` holds the settings; calling it on an image fits.

| Argument | What it is |
| --- | --- |
| `psf_model` | Any of the [models](photutils-psf.md), or a struct of your own with the trait `PSFModel`. Its free parameters are fitted: `x_0`, `y_0` and `flux`, and the width if you free it |
| `fit_shape` | The box of pixels fitted around each star, `(rows, columns)`, both odd. The core is enough: 5 by 5 suits a star some 3 pixels wide |
| `finder` | A `DAOStarFinder`, `IRAFStarFinder` or `StarFinder` that finds the stars when no places are given. It moves into the photometry. [One of your own](#a-fitter-or-a-finder-of-your-own-choice) goes in the call |
| `grouper` | A `SourceGrouper`; without one each star is fitted alone |
| `fitter` | A [`TRFLSQFitter()` or a `LevMarLSQFitter()`](#a-fitter-or-a-finder-of-your-own-choice); the first without one. It moves into the photometry |
| `fitter_maxiters` | The most evaluations of a fit, 100 |
| `xy_bounds` | How far a star may move from its start along `x` and `y`, in pixels, each a number or `None` |
| `aperture_radius` | The circle the first fluxes are measured in, in pixels |
| `group_warning_threshold` | A group of more stars than this gives an `AstropyUserWarning`, as its fit is slow and unsure; 25 |
| `local_bkg_estimator` | A `LocalBackground`, which measures the sky in a ring around each star and subtracts it. It moves into the photometry |

`photometry(data, mask=..., error=..., init_params=...)` returns the table, or `None` when the
finder finds nothing. `data` should have its sky taken away, unless `local_bkg_estimator` does it.
Masked pixels, and any that are not finite, are left out. `error` holds each pixel's 1-sigma error;
the fit weights by it, and the table then has `reduced_chi2`. Without it the errors of the results
are scaled by how far the pixels scatter about the fit.

`data` can also be an [`NDData` or a `CCDData`](astrobaryon-nddata.md), as in `photometry(frame)`.
Its own mask is used, and its uncertainty of any kind, turned into standard deviations. The fluxes
are plain numbers in the frame's unit, whose name is then `photometry.unit`.

`init_params=PSFInitParams(x, y, ...)` gives the stars' first places, and if you have them their
`flux`, `id`, `group_id`, `local_bkg` and, in `extra`, other free parameters by name, as
`extra={"fwhm": widths}`. A place within a pixel or so of the star is close enough. A
`PSFInitParams` keeps what `extra` gave as `extra_names`, a `list[str]`, and `extra_values`, an
array with a row for each star and a column for each name.

## A fitter or a finder of your own choice

`fitter=LevMarLSQFitter()` fits by Levenberg and Marquardt's method in place of Trust Region
Reflective, `TRFLSQFitter()`, which fits when none is given. Both come from
[`astrobaryon.modeling.fitting`](astrobaryon-fitting.md). For stars that are well measured they
agree to about eight digits, and `LevMarLSQFitter` takes a fifth less time. Keep the default when
parameters have bounds: `LevMarLSQFitter` only clips a parameter to its bounds, and can stop at one
although a better place lies inside. An image in units of flux, with values near 1e-17, needs no
scaling ([very small data](astrobaryon-fitting.md#very-small-and-very-large-data)).

A star finder of your own is a struct with the trait `PSFFinder` and its one method,
`find_centroids(data, mask)`, which returns the stars' `x` and `y`, or `None` for no star. Its
fields are its settings. Give it when you call the photometry, not when you make it:

```python
from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError
from photutils.psf import CircularGaussianPRF, IterativePSFPhotometry, PSFFinder, SourceGrouper


class Peaks(Struct, PSFFinder):
    """Finds every pixel above `threshold` that no neighbour exceeds."""

    threshold: f64

    def find_centroids(
        self, data: Array[f64, 2], mask: Array[bool, 2] | None
    ) -> Raises[tuple[Array[f64, 1], Array[f64, 1]] | None, RuntimeError | ValueError]:
        x: list[f64] = []
        y: list[f64] = []
        for i in range(1, data.shape[0] - 1):
            for j in range(1, data.shape[1] - 1):
                around = data[i - 1:i + 2, j - 1:j + 2].max()
                if data[i, j] > self.threshold and data[i, j] == around:
                    x.append(f64(j))
                    y.append(f64(i))
        if len(x) == 0:
            return None
        return (Array(x), Array(y))


def main() -> Raises[None, RuntimeError | ValueError | NonFiniteValueError]:
    # Two stars 3 pixels apart, the second hidden in the first one's wing.
    bright = CircularGaussianPRF(flux=5000.0, x_0=15.2, y_0=16.4, fwhm=2.7)
    faint = CircularGaussianPRF(flux=700.0, x_0=18.0, y_0=15.5, fwhm=2.7)
    image: Array[f64, 2] = Array.zeros((32, 32))
    for i in range(32):
        for j in range(32):
            ripple = 0.5 * f64((7 * i + 3 * j) % 5 - 2)  # in place of noise
            image[i, j] = bright(f64(j), f64(i)) + faint(f64(j), f64(i)) + ripple

    photometry = IterativePSFPhotometry(
        CircularGaussianPRF(fwhm=2.7), (5, 5), fitter=LevMarLSQFitter(), aperture_radius=4.0,
        grouper=SourceGrouper(8.0), mode="all",
    )
    photometry(image, finder=Peaks(20.0))
    params = photometry.results_to_model_params()
    if params is not None:
        for k in range(len(params["flux"])):
            print(f"({params['x_0'][k]:.3f}, {params['y_0'][k]:.3f}) flux {params['flux'][k]:.1f}")
```

```text
(15.199, 16.401) flux 4999.1
(17.996, 15.501) flux 703.2
```

The same program with Photutils, where a finder is anything that is called with an image and gives a
table:

```python
import numpy as np
from astropy.modeling.fitting import LevMarLSQFitter
from astropy.table import QTable
from photutils.psf import CircularGaussianPRF, IterativePSFPhotometry, SourceGrouper


class Peaks:
    """Finds every pixel above `threshold` that no neighbour exceeds."""

    def __init__(self, threshold):
        self.threshold = threshold

    def __call__(self, data, mask=None):
        x, y = [], []
        for i in range(1, data.shape[0] - 1):
            for j in range(1, data.shape[1] - 1):
                around = data[i - 1:i + 2, j - 1:j + 2].max()
                if data[i, j] > self.threshold and data[i, j] == around:
                    x.append(j)
                    y.append(i)
        return QTable({"x_centroid": x, "y_centroid": y}) if x else None


# Two stars 3 pixels apart, the second hidden in the first one's wing.
bright = CircularGaussianPRF(flux=5000.0, x_0=15.2, y_0=16.4, fwhm=2.7)
faint = CircularGaussianPRF(flux=700.0, x_0=18.0, y_0=15.5, fwhm=2.7)
i, j = np.mgrid[:32, :32]
image = bright(j, i) + faint(j, i) + 0.5 * ((7 * i + 3 * j) % 5 - 2)

photometry = IterativePSFPhotometry(
    CircularGaussianPRF(fwhm=2.7), (5, 5), Peaks(20.0), fitter=LevMarLSQFitter(),
    aperture_radius=4.0, grouper=SourceGrouper(8.0), mode="all",
)
photometry(image)
for star in photometry.results_to_model_params():
    print(f"({star['x_0']:.3f}, {star['y_0']:.3f}) flux {star['flux']:.1f}")
```

## The table

| Column | What it holds |
| --- | --- |
| `id`, `group_id`, `group_size` | The star, the group it was fitted in and that group's size |
| `local_bkg` | The sky subtracted from its pixels |
| `x_init`, `y_init`, `flux_init` | Where the fit started |
| `x_fit`, `y_fit`, `flux_fit` | Where it ended, NaN for a star that could not be fitted |
| `x_err`, `y_err`, `flux_err` | The 1-sigma errors, NaN for a fixed parameter and for a star flagged 16 |
| `position_err_covariance_xy` | How far `x_err` and `y_err` go together, square pixels; NaN where either is ([Stars on the sky](#stars-on-the-sky)) |
| `n_pixels_fit` | The unmasked pixels fitted |
| `qfit` | The sum of the residuals' sizes over the flux; near 0 for a good fit |
| `cfit` | The central pixel's residual over the flux: well above 0 for something sharper than a star, such as a cosmic ray, and below 0 for something wider, such as a galaxy |
| `reduced_chi2` | The reduced chi-squared of its pixels, NaN without `error` |
| `flags` | What went wrong, bits added together; 0 for a clean fit |

The table is a `DataFrame[PSFSource]`. `IterativePSFPhotometry`'s is a
`DataFrame[IterativePSFSource]`, which adds `iter_detected`, the pass that found the star, from 1.

`photometry.results` is the last table again. `param_init(name)`, `param_fit(name)` and
`param_err(name)` give any parameter's first value, fitted value and error for each star, which is
how to read a width: `photometry.param_fit("fwhm")`. `fit_info` is a list with a `PSFFitInfo` for
each star: `status`, 1 to 4 when the fit converged, the same in words as `message`, and `param_cov`,
the covariance of its free parameters, or `None`.

`results_to_init_params()` gives the results as the start of another run, a `PSFInitParams`, and
`results_to_model_params()` gives the fitted parameters by the model's own names, `x_0`, `y_0`,
`flux` and any other that was free, which is what [`make_model_image`](photutils-datasets.md) of
`photutils.datasets` takes. Both leave out the stars without a finite fit unless you pass
`remove_invalid=False`. The first numbers the stars it keeps from 1; `reset_ids=False` keeps the
numbers they have in the table.

`photometry.decode_flags()` names each star's flags by its `id`, and `decode_psf_flags(flags)` does
it for one value, a list or an array. `decode_psf_flags(flags, return_bit_values=True)` gives the
bits as numbers:

| Bit | Name | Meaning |
| --- | --- | --- |
| 1 | `n_pixels_fit_partial` | Some of the box was masked or off the image |
| 2 | `position_outside_image` | The fitted place is off the image |
| 4 | `non_positive_flux` | The fitted flux is 0 or less |
| 8 | `no_convergence` | The fit ran out of evaluations, or its fitter gave up |
| 16 | `no_covariance` | No covariance is known, so no errors: no more pixels than free parameters, or [pixels that do not measure the star](#stars-the-pixels-do-not-measure) |
| 32 | `parameter_near_bound` | A free parameter ended within 0.01 of a bound |
| 64 | `no_overlap` | The box is off the image; not fitted |
| 128 | `fully_masked` | Every pixel of the box is masked; not fitted |
| 256 | `too_few_pixels` | Fewer pixels than free parameters; not fitted |
| 512 | `non_finite_position` | The fitted place is not finite |
| 1024 | `non_finite_flux` | The fitted flux is not finite |
| 2048 | `non_finite_local_bkg` | The local background is not finite, so none was subtracted |
| 4096 | `position_outside_fit_region` | The star moved out of the box it was fitted in |

## Stars on the sky

Give a call the image's [world coordinate system](astrobaryon-wcs.md) as `wcs=`, and the photometry
also has each star's place on the sky, in the order of the table. An `NDData` or a `CCDData` that
has one needs no argument.

| Property | What it holds |
| --- | --- |
| `sky_position` | One `SkyCoord` of every star, in the system's frame |
| `sky_position_lon_err`, `sky_position_lat_err` | The 1-sigma errors along longitude and latitude, arcseconds on the sky, so the longitude's has `cos(latitude)` in it |
| `sky_position_err_covariance_lon_lat` | How far those two go together, square arcseconds |

Each is `None` after a call without a system, and NaN for a star without a place or an error. The
table's `position_err_covariance_xy` is the same in pixels. Where a star's image is longer one way
than the other its place is less sure that way, and the two errors alone do not say so: the
covariance does, and with their squares it gives the error ellipse.

```python
from astrobaryon.modeling.fitting import NonFiniteValueError
from astrobaryon.wcs import WCS
from photutils.psf import GaussianPRF, PSFInitParams, PSFPhotometry


def main() -> Raises[None, RuntimeError | ValueError | NonFiniteValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([16.5, 16.5])
    w.wcs.crval = Array([150.1163, 2.2055])
    w.wcs.cdelt = Array([-0.0001, 0.0001])  # 0.36 arcseconds a pixel

    # A star that the telescope drew out along a slope of 30 degrees.
    model = GaussianPRF(x_fwhm=6.0, y_fwhm=2.5, theta=30.0)
    star = GaussianPRF(flux=900.0, x_0=15.3, y_0=16.4, x_fwhm=6.0, y_fwhm=2.5, theta=30.0)
    image: Array[f64, 2] = Array.zeros((32, 32))
    for i in range(32):
        for j in range(32):
            image[i, j] = star(f64(j), f64(i)) + 0.5 * f64((7 * i + 3 * j) % 5 - 2)

    photometry = PSFPhotometry(model, (9, 9), aperture_radius=6.0)
    start = PSFInitParams(Array([15.0]), Array([16.0]))
    table = photometry(image, error=image * 0.0 + 1.0, init_params=start, wcs=w)
    if table is None:
        return
    shared = table.position_err_covariance_xy[0]
    print(f"pixel ({table.x_fit[0]:.3f}, {table.y_fit[0]:.3f})")
    print(f"errors {table.x_err[0]:.4f} and {table.y_err[0]:.4f}, covariance {shared:.6f}")
    place = photometry.sky_position
    lon_err = photometry.sky_position_lon_err
    lat_err = photometry.sky_position_lat_err
    if place is not None and lon_err is not None and lat_err is not None:
        print(f"sky ({place.ra.degree[0]:.7f}, {place.dec.degree[0]:.7f})")
        print(f"errors {lon_err[0]:.4f} and {lat_err[0]:.4f} arcsec")
```

It prints, as Photutils 3.2.0 does:

```text
pixel (15.285, 16.401)
errors 0.0220 and 0.0151, covariance 0.000215
sky (150.1163215, 2.2055901)
errors 0.0079 and 0.0055 arcsec
```

The errors come from the fit alone: they do not hold how well the coordinate system itself is known.
[`pixel_to_sky_covariance`](photutils-utils.md#errors-of-positions-on-the-sky) does the same for
positions of your own. Photutils puts these four in the table; Baryon's tables have the same columns
for every call, so here they are properties, which go in
[a table of your own](astrobaryon-table.md#columns-of-positions).

## Stars that overlap

`SourceGrouper(min_separation)` links any two stars at most `min_separation` pixels apart, and
those linked to them, into one group, which is fitted at the same time. About 2.5 times the
star's width at half maximum is a good distance. Called on `x` and `y` it gives each star's group,
numbered from 1. With `return_groups_object=True` it gives a `SourceGroups`, which describes the
groups; `SourceGroups(x, y, groups)` makes one from the numbers:

| Field or method | Gives |
| --- | --- |
| `.n_sources`, `.n_groups` | How many stars and how many groups there are |
| `.sizes` | For each star, how many are in its group |
| `.size_map` | A `dict` from each group's number to its size |
| `.group_centers` | A `dict` from each group's number to the mean place of its stars, `(x, y)` |
| `.get_group_sources(group_id)` | The `x` and `y` of one group's stars, or `ValueError` for a number there is not |

A pixel in the boxes of several stars is one measurement, so it counts once in their fit, with the
mean of the skies measured around them taken off, [as in Photutils 3.2.0](photutils-coverage.md#faults-fixed-in-photutils-320).
Photutils 3.1.1 counts it once for each box, which gives errors that are too small.

In a dense field groups grow long chains, and a fit's cost rises steeply with its group:
keep `min_separation` as small as the field allows. `groups.plot(radius=5.0, ax=ax)` on a
`SourceGroups` draws a circle about each star on a [`byplot`](plotting.md) axes, one color to a group, and
with `label_groups=True` each group's number.

`IterativePSFPhotometry(psf_model, fit_shape, finder, aperture_radius=..., ...)` takes the same
arguments, with `maxiters` passes, 3 unless given, and `sub_shape`, the box each star is subtracted
over. It stops early when the finder finds nothing more. `mode` chooses what a pass fits:

- `"new"` fits the new stars alone, in the image less those before. It is fast, but the first
  stars keep the errors their hidden neighbours gave them.
- `"all"` fits every star again in the original image, those found before starting from where they
  ended. It needs a grouper, costs more and suits crowded fields.

## Stars the pixels do not measure

A fit can end where its pixels say nothing about one of a star's parameters: the star ran off the
image, say, so that moving it further changes no pixel of its box. No error is then known. Such a
star has NaN for every error, no `param_cov` in its fit's record, and flag 16, `no_covariance`,
usually with flags 2 and 4096 for its place. The rest of its group keep their errors.

A star that is only measured badly, such as one far below the noise, keeps its errors, however
large they are.

The test uses the singular values of the fit's Jacobian, the derivatives of every pixel by every
free parameter. Photutils drops the smallest of them, those at most 2.2e-16 times the largest and
the number of pixels, before it forms the errors, and so counts the directions they stand for as
known exactly: a star that ran off the image has errors of 0, or of a number like 1e40, and no
flag for it. Baryon gives a star no errors when more than 1e-8 of any of its parameters lies along
those directions. For a star that is measured that share is 0 to rounding. The fluxes are counted
in units of the group's brightest for this, so the errors are the same share of the flux in every
unit; Photutils gives errors of 0 for the place of a star of flux 1e-17.

The fit itself finds the same place and share of the flux in every unit too
([very small data](astrobaryon-fitting.md#very-small-and-very-large-data)). Without `error=`, Photutils
gives back the starting places for an image of values near 1e-17, and beyond some 1e-23 or 1e21 it
does so with errors as well.

## Images of the fit

`photometry.make_model_image(shape, *, psf_shape=..., include_local_bkg=...)` draws the fitted
stars, each on a box of `psf_shape` or, without it, one that holds its model's bounding box. With
`include_local_bkg=True` the sky measured around each star is added over its box, and where boxes
overlap the mean of theirs. `make_residual_image(data, ...)` gives `data` less that image. What
stands out in the residuals is what the fit did not explain: a missed star, a galaxy, or a model of
the wrong width.

## One star, or its width

`fit_2dgaussian(data, *, xypos=..., fwhm=..., fix_fwhm=True, fit_shape=..., mask=..., error=...)`
fits a round Gaussian and returns the `PSFPhotometry` that did it. `xypos` has a row `(x, y)` for
each star, or is a list of pairs `(x, y)`; without it the image is taken for a cutout of one star,
near its centre of mass. `fit_shape` is the box fitted: `7` for 7 by 7 pixels, or `(rows, columns)`.
`fit_fwhm(...)` takes the same arguments but `fix_fwhm`, and gives each star's full width at half
maximum, which is the width to give a model for the rest of the image.

## Cost

Each group's fit evaluates the model and its derivatives over the pixels of every star's box about
ten times, so the cost grows with the stars, the box and, for groups, about the square of the
group's size, and of its cube once a group is large. The groups are fitted on every core, and so is
a group of more than 42 stars, whose steps are made of matrix products: 100 stars 7 pixels apart
in one group take 0.7 s on one core and 0.6 on four (Photutils 3.2.0: 17 s), 200 take 4.3 and 2.7,
and 400 take 15 on four.

5,000 stars in an image of 1000 by 1000 pixels, boxes of 5 by 5, release build, four cores, Linux.
Photutils 3.1.1 took as long with `n_threads=4` as without:

| Step | Photutils | Photutils-Baryon | On one core |
| --- | --- | --- | --- |
| Each star alone | 13.0 to 14.0 s | 0.07 to 0.11 s | 0.20 to 0.31 s |
| In groups 10 pixels apart, up to 20 stars | 19 to 20 s | 0.42 to 0.55 s | 1.4 to 1.9 s |
| The model image | 0.8 to 1.1 s | 0.02 to 0.03 s | 0.06 s |

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.psf import PSFPhotometry` | The same | None |
| `init_params=QTable({"x": x, "y": y})` | `init_params=PSFInitParams(x, y)` | A struct, not a table whose columns may be named in several ways |
| `table["fwhm_fit"]` | `photometry.param_fit("fwhm")` | A table's columns are fixed when a program compiles, so other free parameters are read by name |
| `photometry(data, wcs=w)["sky_position"]` | `photometry(data, wcs=w)`, then `photometry.sky_position` | [Properties, not columns](#stars-on-the-sky); the errors are plain numbers of arcseconds |
| `init_params["fwhm_init"]` | `PSFInitParams(x, y, extra={"fwhm": widths})` | The same values |
| `fitter=LevMarLSQFitter()` | The same | `TRFLSQFitter`, the default, or `LevMarLSQFitter`; `DogBoxLSQFitter`, `LMLSQFitter` and the fitters without errors are not taken here. The fitter's own `fit_info` is not filled in |
| A PSF model with a `tied` parameter | `ValueError` that says so | Photutils does not fit one either: it stops with `cannot reshape array` |
| A group's fit | The same method with exact derivatives, and [each pixel once](photutils-coverage.md#faults-fixed-in-photutils-320), as in 3.2.0 | Photutils' model of a group has none, so its fitter estimates them. Places and fluxes agree to 1e-6 of their value; a star with no useful pixels can differ more |
| `PSFPhotometry(model, shape, finder=mine)(data)` | `PSFPhotometry(model, shape)(data, finder=mine)` | Only a finder [of your own](#a-fitter-or-a-finder-of-your-own-choice) goes in the call. It is a struct with the trait `PSFFinder`, not a function |
| `xy_bounds=0.5` | `xy_bounds=(0.5, 0.5)` | Always a pair, as is `fit_shape` |
| `fit_2dgaussian` and `fit_fwhm` on pixels so large that their squares overflow, above about 1e150 | NaN for that star, and the others are fitted | Photutils raises an error for the whole call |
| `x_err` of a star its pixels do not measure: 0, or a number of no meaning | NaN, and flag 16 | [No error is known](#stars-the-pixels-do-not-measure) |
| Blended stars, or stars off the edge, whose fit has several answers equally good | One of them | Each fitter can end at another; the fits' chi-squared are equal |
| `fit_fwhm` or `fit_2dgaussian` of a source with no usable pixel | NaN | Photutils raises `ValueError` |
| `PSF_FLAGS.NO_CONVERGENCE` | The bits in the table above | `decode_psf_flags` names them |
| `make_model_image`, `make_residual_image` | The same | The skies of overlapping boxes, and a model to one side of its place, [as in 3.2.0](photutils-coverage.md#faults-fixed-in-photutils-320) |
| `results_to_init_params(remove_invalid=, reset_ids=)` | The same | A `PSFInitParams`; `None`, not an empty table, when no star is left |
| `results_to_model_params(remove_invalid=)` | The same | A `dict` of arrays by name, so no `id` column and no `reset_ids`: the ids are in `results` |
| `IterativePSFPhotometry.fit_results` | `photometry`, the last pass | Earlier passes are in the table, by `iter_detected` |
| `groups.plot(5.0, ax=ax)` | `groups.plot(radius=5.0, ax=ax)` | `ax` is needed; the seeded colors are [Baryon's](photutils-utils.md); `cmap` is a colormap's name; no `label_kwargs`; nothing is returned |
| `make_psf_model` | Not provided | Deprecated in Photutils 3.1 |
| `photometry(nddata)` | The same, for an `NDData` or a `CCDData` | Fluxes are plain numbers in its unit, `photometry.unit`; `mask=` and `error=` beside it are a compile error, where Photutils raises `ValueError` |
| An image times a unit; `make_residual_image(nddata)` | A `CCDData` with its unit; `make_residual_image(nddata.data)` | The residual is a plain array in the frame's unit |
| Photutils' warnings | The same | The flags say the same, star by star |
| `n_threads`, `progress_bar` | Not taken | Every core is used |

## Validation

`crates/driver/tests/build/photutils_psf.rs` checks 49 cases that
`tests/fixtures/psf_photometry/record.py` recorded with Photutils 3.2.0: single stars and groups,
with and without errors, a sky, bounds, a free width, masked and missing pixels, stars off the edge,
fits stopped early, Gaussian and Moffat stars, a field of 150 stars from a finder, both modes of
`IterativePSFPhotometry`, model and residual images, `fit_2dgaussian` and `fit_fwhm`, both fitters,
a finder and a model of the program's own, and the tables the results turn into. For them the script
gives Photutils' groups the exact derivatives Baryon uses, so that both take the same steps: every
column then agrees to 1e-9, but to 1e-8 for a model without derivatives, and in the first 35 cases
on Linux to 1e-11, but for the error of one width that its pixels hardly constrain, and the errors
and flag of the four [stars their pixels do not measure](#stars-the-pixels-do-not-measure). Against
Photutils as it is, every column agrees to 1e-6 but the errors of one star with no light in its box,
which differ by 1e-3. In 264 other random cases every fitted star agreed to 3e-9; `fit_2dgaussian`
with a free width, given a place with no star, twice settled on another width than Photutils did. In
2,800 random images with NaN, infinite, zero and negative pixels, masks, errors of 0 and stars at or
off the edge, 4,645 of 4,717 fits of stars and groups equal Photutils 3.2.0's; in the other 72 no
star is there or too few pixels are good, and the two stop at different places. In
1,600 more random fields, 6,748 fits of a star chosen to go badly, 971 stars had no known error, and
1,866 with an error above a pixel kept it. Where both programs ended a fit at the same place, the
stars without errors were those that Photutils' own Jacobian says are not measured. The error
messages are Photutils' own, and the examples above print what Photutils prints.

`crates/driver/tests/build/sky_apertures.rs` checks the places on the sky of 64 stars through 20
coordinate systems, which `tests/fixtures/sky_apertures/stars.py` recorded with Photutils 3.2.0:
places within 1e-10 degrees, and errors and covariances within 1e-7 of the errors.
